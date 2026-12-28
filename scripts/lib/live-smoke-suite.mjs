import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { JSDOM } from 'jsdom';
import { renderArticleMarkdown } from './article-markdown.mjs';

const MEDIA_TYPES = {
  audio: 'audio/',
  image: 'image/',
  video: 'video/',
  pdf: 'application/pdf',
};

const normalize = (value) => value.replace(/<script\b[\s\S]*?<\/script>/gi, ' ')
  .replace(/<style\b[\s\S]*?<\/style>/gi, ' ')
  .replace(/<[^>]+>/g, ' ')
  .replace(/&nbsp;/gi, ' ')
  .replace(/&amp;/gi, '&')
  .replace(/&quot;/gi, '"')
  .replace(/&#(?:39|x27);/gi, "'")
  .replace(/\s+/g, ' ')
  .trim();

export const normalizeExtractedText = (value) => value.replace(/\s+/g, ' ').trim();

const classifyFailure = (status, error) => {
  if (error || status === 0 || status === 408 || status === 429 || status >= 500) return 'infrastructure';
  return 'content';
};

const summaryFor = (checks) => {
  const summary = { total: checks.length, passed: 0, failed: 0, infrastructureFailures: 0, contentFailures: 0 };
  for (const check of checks) {
    if (check.status === 'pass') summary.passed += 1;
    else {
      summary.failed += 1;
      if (check.classification === 'infrastructure') summary.infrastructureFailures += 1;
      else summary.contentFailures += 1;
    }
  }
  return summary;
};

function addCheck(checks, { id, category, target, url, ok, expected, actual, message, classification = 'content' }) {
  checks.push({
    id,
    category,
    target,
    url,
    status: ok ? 'pass' : 'fail',
    classification: ok ? null : classification,
    expected,
    actual,
    message: ok ? null : message,
  });
}

async function fetchWithRetry(url, { attempts, delayMs, timeoutMs, headers = {}, read = 'text' }) {
  let last = { ok: false, status: 0, error: 'request did not run', bytes: 0, contentType: '' };
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    try {
      const response = await fetch(url, {
        headers,
        redirect: 'follow',
        signal: AbortSignal.timeout(timeoutMs),
      });
      const contentType = response.headers.get('content-type') || '';
      const contentLength = Number(response.headers.get('content-length') || 0);
      let body;
      let bytes = 0;
      if (read === 'buffer') {
        body = Buffer.from(await response.arrayBuffer());
        bytes = body.length;
      } else if (read === 'sample') {
        const reader = response.body?.getReader();
        const chunk = reader ? await reader.read() : { value: null };
        bytes = chunk.value?.byteLength || 0;
        await reader?.cancel();
      } else {
        body = await response.text();
        bytes = Buffer.byteLength(body);
      }
      last = {
        ok: response.ok,
        status: response.status,
        statusText: response.statusText,
        contentType,
        contentLength,
        bytes,
        body,
        finalUrl: response.url,
      };
    } catch (error) {
      last = { ok: false, status: 0, error: error.message, bytes: 0, contentType: '' };
    }
    if (last.ok || attempt === attempts) return last;
    if (delayMs) await new Promise(resolve => setTimeout(resolve, delayMs));
  }
  return last;
}

function extractResources(pageUrl, html) {
  const found = [];
  const push = (raw, kind) => {
    if (!raw || /^(?:data:|mailto:|javascript:|#)/i.test(raw)) return;
    try {
      found.push({ kind, url: new URL(raw, pageUrl).toString() });
    } catch {
      found.push({ kind, url: raw, invalid: true });
    }
  };
  const patterns = [
    [/<img\b[^>]*\bsrc=["']([^"']+)["'][^>]*>/gi, 'image'],
    [/<video\b[^>]*\bposter=["']([^"']+)["'][^>]*>/gi, 'image'],
    [/<(?:video|source)\b[^>]*\bsrc=["']([^"']+)["'][^>]*>/gi, 'source'],
    [/<audio\b[^>]*\bsrc=["']([^"']+)["'][^>]*>/gi, 'audio'],
    [/<a\b[^>]*\bhref=["']([^"']+\.(?:mp4|webm|mov|mkv|mp3|wav|ogg|m4a|flac|pdf)(?:[?#][^"']*)?)["'][^>]*>/gi, 'linked'],
  ];
  for (const [regex, initialKind] of patterns) {
    for (const match of html.matchAll(regex)) {
      let kind = initialKind;
      if (kind === 'source' || kind === 'linked') {
        if (/\.(?:mp4|webm|mov|mkv)(?:[?#]|$)/i.test(match[1])) kind = 'video';
        else if (/\.(?:mp3|wav|ogg|m4a|flac)(?:[?#]|$)/i.test(match[1])) kind = 'audio';
        else if (/\.pdf(?:[?#]|$)/i.test(match[1])) kind = 'pdf';
        else if (kind === 'source') continue;
      }
      push(match[1], kind);
    }
  }
  for (const match of html.matchAll(/<(?:img|source)\b[^>]*\bsrcset=["']([^"']+)["'][^>]*>/gi)) {
    for (const part of match[1].split(',')) push(part.trim().split(/\s+/)[0], 'image');
  }
  return found;
}

function expectedAssetType(kind) {
  return MEDIA_TYPES[kind] || '';
}

function isAbsoluteHttpUrl(rawUrl) {
  try {
    return ['http:', 'https:'].includes(new URL(rawUrl).protocol);
  } catch {
    return false;
  }
}

function assetUrlForTarget(rawUrl, canonicalOrigin, target) {
  try {
    const assetUrl = new URL(rawUrl);
    const canonical = new URL(canonicalOrigin);
    if (assetUrl.origin !== canonical.origin) return assetUrl.toString();
    const local = new URL(target);
    local.pathname = assetUrl.pathname;
    local.search = assetUrl.search;
    local.hash = assetUrl.hash;
    return local.toString();
  } catch {
    return null;
  }
}

// Article titles come from the matching checkout, never the artifact being tested.
// The rendered Markdown H1 supplies the page title. Only a declared OG Title
// in the opening metadata block changes both social titles.
export function articleTitleCheck(document, source) {
  const h1 = renderArticleMarkdown(source).match(/<h1>.*?<\/h1>/s)?.[0];
  const heading = h1 && JSDOM.fragment(h1).textContent.trim();
  const metadata = source.match(/^(?:> .*(?:\r?\n|$))+/m)?.[0] || '';
  const overrides = [...metadata.matchAll(/^> \*\*OG Title:\*\*(.*)$/gm)];
  const title = heading && heading + ' — Lupine Science';
  const social = overrides.length ? overrides[0][1].trim() : title;
  const expected = { heading, title, ogTitle: social, twitterTitle: social };
  const unique = (selector) => {
    const nodes = document.querySelectorAll(selector);
    return nodes.length === 1 ? (nodes[0].content ?? nodes[0].textContent).trim() : null;
  };
  const actual = {
    heading: unique('h1'),
    title: unique('head > title'),
    ogTitle: unique('meta[property="og:title"]'),
    twitterTitle: unique('meta[name="twitter:title"]'),
  };
  return {
    ok: overrides.length <= 1 && Object.keys(expected).every(key => Boolean(expected[key]) && actual[key] === expected[key]),
    expected, actual,
    message: 'Article heading, page title and social titles must match the Markdown source',
  };
}

function validateMetadata(checks, { html, pageUrl, route, canonicalOrigin, target }) {
  // Parse quoted attributes and HTML entities as the browser does. Scientific
  // titles may contain apostrophes or encoded comparison signs.
  const dom = new JSDOM(html);
  const document = dom.window.document;
  const tagValue = (attribute, name, valueAttribute = 'content') =>
    document.querySelector(`meta[${attribute}="${name}"], link[${attribute}="${name}"]`)?.getAttribute(valueAttribute)?.trim() || '';
  const title = document.title.replace(/\s+/g, ' ').trim();
  const values = {
    title,
    description: tagValue('name', 'description'),
    ogTitle: tagValue('property', 'og:title'),
    ogDescription: tagValue('property', 'og:description'),
    ogType: tagValue('property', 'og:type'),
    ogUrl: tagValue('property', 'og:url'),
    ogImage: tagValue('property', 'og:image'),
    canonical: tagValue('rel', 'canonical', 'href'),
  };
  const slug = route.path.match(/^\/articles\/([a-z0-9-]+)\/$/)?.[1];
  const source = slug && new URL('../../articles/' + slug + '.md', import.meta.url);
  const article = source && articleTitleCheck(document, fs.existsSync(source) ? fs.readFileSync(source, 'utf8') : '');
  dom.window.close();
  const expectedCanonical = new URL(route.path, `${canonicalOrigin}/`).toString();
  const required = [
    ['title', 'non-empty <title>'],
    ['description', 'non-empty description'],
    ['ogTitle', 'non-empty og:title'],
    ['ogDescription', 'non-empty og:description'],
    ['ogType', 'non-empty og:type'],
    ['ogUrl', expectedCanonical],
    ['ogImage', 'absolute HTTP(S) image URL'],
    ['canonical', expectedCanonical],
  ];
  for (const [name, expected] of required) {
    let ok = Boolean(values[name]);
    if (name === 'ogUrl' || name === 'canonical') ok = values[name] === expectedCanonical;
    if (name === 'ogImage') ok = isAbsoluteHttpUrl(values[name]);
    addCheck(checks, {
      id: `meta:${route.path}:${name}`,
      category: 'metadata', target, url: pageUrl, ok, expected,
      actual: values[name] || null,
      message: `${name} is missing or incorrect`,
    });
  }
  addCheck(checks, {
    id: `meta:${route.path}:title-consistency`, category: 'metadata', target, url: pageUrl,
    ...(article || {
      ok: Boolean(title && values.ogTitle && (values.ogTitle === title || values.ogTitle.startsWith(`${title} —`))),
      expected: title, actual: values.ogTitle || null,
      message: 'og:title does not match the page title',
    }),
  });
  return values;
}

function extractPdfText(bytes) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'lupine-live-smoke-'));
  const pdfPath = path.join(directory, 'document.pdf');
  try {
    fs.writeFileSync(pdfPath, bytes);
    const result = spawnSync('pdftotext', ['-layout', pdfPath, '-'], {
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
    });
    if (result.error?.code === 'ENOENT') return { error: 'pdftotext is not installed' };
    if (result.status !== 0) return { error: result.stderr.trim() || `pdftotext exited ${result.status}` };
    return { text: normalizeExtractedText(result.stdout) };
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
}

export function resolveBaseUrls(env = process.env) {
  const bases = [];
  if (env.SMOKE_PREVIEW_BASE_URL) bases.push(env.SMOKE_PREVIEW_BASE_URL.replace(/\/$/, ''));
  if (env.SMOKE_PRODUCTION_BASE_URL) bases.push(env.SMOKE_PRODUCTION_BASE_URL.replace(/\/$/, ''));
  if (!bases.length && env.SMOKE_BASE_URL) bases.push(env.SMOKE_BASE_URL.replace(/\/$/, ''));
  return [...new Set(bases)];
}

function sitemapPages(xml) {
  const dom = new JSDOM(xml, { contentType: 'application/xml' });
  try {
    const locations = dom.window.document.querySelectorAll('urlset > url > loc');
    return [...locations].map(loc => new URL(loc.textContent.trim()).pathname)
      .filter(routePath => !routePath.toLowerCase().endsWith('.pdf'));
  } finally {
    dom.window.close();
  }
}

export async function runSmokeSuite({
  baseUrl,
  expectations,
  paths,
  attempts = 1,
  delayMs = 0,
  timeoutMs = 10_000,
}) {
  const target = new URL(baseUrl).toString().replace(/\/$/, '');
  const canonicalOrigin = expectations?.canonicalOrigin || target;
  const pdfs = expectations?.pdfs || [];
  const checks = [];
  const assets = new Map();

  // Routes are DERIVED from the published sitemap, not mirrored by hand.
  //
  // This file used to carry one entry per published route — 52 of its 54 entries
  // were a manual duplicate of data the build already generates from articles/.
  // Every new page then had to be registered here in lockstep or smoke failed,
  // which is a tax on exactly the work we want to be doing, and it caught nothing
  // that the per-route checks below don't already catch. New pages are now
  // covered automatically.
  //
  // `expectations.routes` remains for the two things the sitemap cannot tell us:
  // routes deliberately absent from it (including /copper/) and per-route overrides.
  const declared = expectations?.routes || (paths || []).map(routePath => ({ path: routePath }));
  const overrides = new Map(declared.map(route => [route.path, route]));
  let routes = declared;

  if (expectations) {
    const sitemapUrl = new URL('/sitemap.xml', `${target}/`).toString();
    const sitemap = await fetchWithRetry(sitemapUrl, { attempts, delayMs, timeoutMs });
    addCheck(checks, {
      id: 'sitemap:reachable', category: 'route', target, url: sitemapUrl,
      ok: sitemap.ok, expected: 'HTTP 200', actual: sitemap.status || sitemap.error,
      message: 'sitemap is unreachable', classification: classifyFailure(sitemap.status, sitemap.error),
    });
    if (sitemap.ok) {
      // Extra routes must never mask empty or malformed publication coverage.
      let livePaths = [];
      let parseError;
      try {
        livePaths = sitemapPages(sitemap.body);
      } catch (error) {
        parseError = error.message;
      }
      addCheck(checks, {
        id: 'sitemap:pages', category: 'route', target, url: sitemapUrl,
        ok: livePaths.length > 0, expected: '>= 1 non-PDF sitemap route', actual: parseError || livePaths.length,
        message: 'sitemap did not yield a valid set of published pages',
      });
      const derived = livePaths.map(routePath => overrides.get(routePath) ?? { path: routePath });
      const extras = declared.filter(route => route.sitemap === false);
      const seen = new Set();
      routes = [...derived, ...extras].filter(route => !seen.has(route.path) && seen.add(route.path));
    }
  }

  // Keep the combined route check for direct path callers as well.
  addCheck(checks, {
    id: 'routes:non-empty', category: 'route', target, url: target,
    ok: routes.length > 0, expected: '>= 1 route to check', actual: `${routes.length}`,
    message: 'no routes resolved from the sitemap or expectations — nothing was smoke-tested',
  });

  for (const route of routes) {
    const pageUrl = new URL(route.path, `${target}/`).toString();
    const result = await fetchWithRetry(pageUrl, { attempts, delayMs, timeoutMs });
    addCheck(checks, {
      id: `route:${route.path}:http`, category: 'route', target, url: pageUrl,
      ok: result.ok && result.status === 200, expected: 'HTTP 200', actual: result.status || result.error,
      message: 'published route did not return HTTP 200', classification: classifyFailure(result.status, result.error),
    });
    if (!result.ok) continue;
    const contentTypeOk = result.contentType.includes('text/html');
    addCheck(checks, {
      id: `route:${route.path}:content-type`, category: 'route', target, url: pageUrl,
      ok: contentTypeOk, expected: 'text/html', actual: result.contentType,
      message: 'published route returned non-HTML content',
    });
    const bodyText = normalize(result.body);
    // Substance + rendering-integrity, not exact prose. Asserting editorial copy
    // made every copy edit a CI failure across every open branch, which measured
    // vocabulary drift rather than correctness. These two checks only ever catch
    // regressions: a route that stopped rendering, or one leaking broken output.
    // Opt-in: only the production expectations file sets a floor, so unit
    // fixtures and legacy `paths` callers are not held to a page-size threshold.
    const minBodyChars = expectations?.minBodyChars ?? 0;
    const substanceOk = bodyText.length >= minBodyChars;
    addCheck(checks, {
      id: `route:${route.path}:substance`, category: 'content', target, url: pageUrl,
      ok: substanceOk, expected: `>= ${minBodyChars} chars of rendered text`, actual: `${bodyText.length} chars`,
      message: 'published route rendered too little text to be a real page',
    });
    const forbidden = (expectations?.forbiddenText ?? []).filter((token) => bodyText.includes(token));
    addCheck(checks, {
      id: `route:${route.path}:rendering`, category: 'content', target, url: pageUrl,
      ok: forbidden.length === 0, expected: 'no unrendered or placeholder tokens', actual: forbidden.join(', ') || 'clean',
      message: `published route leaks unrendered or placeholder text: ${JSON.stringify(forbidden)}`,
    });
    const metadata = validateMetadata(checks, { html: result.body, pageUrl, route, canonicalOrigin, target });
    if (metadata.ogImage) {
      const ogImageUrl = assetUrlForTarget(metadata.ogImage, canonicalOrigin, target);
      if (ogImageUrl) assets.set(ogImageUrl, { kind: 'image', source: pageUrl });
    }
    for (const resource of extractResources(pageUrl, result.body)) {
      // Check the artifact's own copy, even when an article uses an absolute
      // production URL. External media retain their declared origin.
      const url = resource.invalid ? resource.url : assetUrlForTarget(resource.url, canonicalOrigin, target) ?? resource.url;
      if (!assets.has(url)) assets.set(url, { kind: resource.kind, invalid: resource.invalid, source: pageUrl });
    }
  }

  for (const [assetUrl, asset] of assets) {
    if (asset.invalid) {
      addCheck(checks, {
        id: `asset:${assetUrl}:url`, category: 'media', target, url: assetUrl,
        ok: false, expected: 'valid URL', actual: assetUrl, message: `invalid ${asset.kind} URL on ${asset.source}`,
      });
      continue;
    }
    const result = await fetchWithRetry(assetUrl, {
      attempts, delayMs, timeoutMs,
      headers: { Range: 'bytes=0-1023' },
      read: 'sample',
    });
    addCheck(checks, {
      id: `asset:${assetUrl}:http`, category: 'media', target, url: assetUrl,
      ok: result.ok, expected: 'HTTP 2xx', actual: result.status || result.error,
      message: `${asset.kind} asset is unreachable (linked from ${asset.source})`,
      classification: classifyFailure(result.status, result.error),
    });
    if (!result.ok) continue;
    const expectedType = expectedAssetType(asset.kind);
    addCheck(checks, {
      id: `asset:${assetUrl}:content-type`, category: 'media', target, url: assetUrl,
      ok: !expectedType || result.contentType.includes(expectedType), expected: expectedType || 'non-HTML media',
      actual: result.contentType, message: `${asset.kind} asset has the wrong content type`,
    });
    addCheck(checks, {
      id: `asset:${assetUrl}:non-empty`, category: 'media', target, url: assetUrl,
      ok: result.bytes > 0 || result.contentLength > 0, expected: 'at least one response byte',
      actual: { sampledBytes: result.bytes, contentLength: result.contentLength },
      message: `${asset.kind} asset is empty`,
    });
  }

  for (const pdf of pdfs) {
    const pdfUrl = new URL(pdf.path, `${target}/`).toString();
    const result = await fetchWithRetry(pdfUrl, { attempts, delayMs, timeoutMs, read: 'buffer' });
    addCheck(checks, {
      id: `pdf:${pdf.path}:http`, category: 'pdf', target, url: pdfUrl,
      ok: result.ok, expected: 'HTTP 2xx', actual: result.status || result.error,
      message: 'expected PDF is unreachable', classification: classifyFailure(result.status, result.error),
    });
    if (!result.ok) continue;
    addCheck(checks, {
      id: `pdf:${pdf.path}:content-type`, category: 'pdf', target, url: pdfUrl,
      ok: result.contentType.includes('application/pdf'), expected: 'application/pdf', actual: result.contentType,
      message: 'PDF URL returned the wrong content type',
    });
    addCheck(checks, {
      id: `pdf:${pdf.path}:non-empty`, category: 'pdf', target, url: pdfUrl,
      ok: result.bytes >= pdf.minimumBytes, expected: `at least ${pdf.minimumBytes} bytes`, actual: result.bytes,
      message: 'PDF is missing or unexpectedly small',
    });
    const extracted = extractPdfText(result.body);
    addCheck(checks, {
      id: `pdf:${pdf.path}:opens`, category: 'pdf', target, url: pdfUrl,
      ok: !extracted.error, expected: 'pdftotext opens document', actual: extracted.error || 'opened',
      message: `PDF could not be opened: ${extracted.error}`,
      classification: extracted.error === 'pdftotext is not installed' ? 'infrastructure' : 'content',
    });
    if (extracted.error) continue;
    for (const section of pdf.requiredSections) {
      addCheck(checks, {
        id: `pdf:${pdf.path}:section:${section}`, category: 'pdf', target, url: pdfUrl,
        ok: extracted.text.includes(section), expected: section,
        actual: extracted.text.includes(section) ? section : null,
        message: `PDF is missing expected section: ${JSON.stringify(section)}`,
      });
    }
  }

  const summary = summaryFor(checks);
  const failures = checks.filter(check => check.status === 'fail').map(check => ({
    url: check.url,
    message: check.message,
    classification: check.classification,
    checkId: check.id,
  }));
  return {
    schemaVersion: 1,
    generatedAt: new Date().toISOString(),
    target,
    outcome: summary.infrastructureFailures ? 'infrastructure_failure' : summary.contentFailures ? 'content_failure' : 'pass',
    summary,
    checks,
    failures,
    pagesChecked: routes.length,
    assetsChecked: [...assets.keys()],
  };
}

export function writeSmokeReport(reportPath, report) {
  fs.mkdirSync(path.dirname(reportPath), { recursive: true });
  fs.writeFileSync(reportPath, `${JSON.stringify(report, null, 2)}\n`);
}
