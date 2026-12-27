#!/usr/bin/env node
// Rebuild the marketing surfaces without loading the article Markdown stack.
// The committed article-page shells remain the source for shared head/script
// markup; the full build produces those same shells in build-articles.mjs.
// Article and Atlas content and media are not rendered. Shared header
// taglines are refreshed without changing any bytes outside those headers;
// --headers-only limits the command to that positioning update.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import {
  loadCompany, loadCorrections, normalizeArticles, asOfDate, escapeHtml, SITE,
  renderResultsMain, resultsJsonLd, RESULTS_LEDE, renderAboutMain, aboutJsonLd,
  renderCorrectionsMain, correctionsJsonLd, renderLlmsTxt, renderAtomFeed,
  renderFoundRegion, renderNextRegion, organizationGraph, jsonLdScript, injectBetween,
} from './lib/discovery.mjs';
import { renderMarketingHeader, renderSiteFooter, refreshSiteHeaderTagline } from './lib/brand-header.mjs';
import { marketingPageDefinitions } from './lib/marketing-pages.mjs';
import { listedFilmSlugs } from './lib/film-listing.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PUBLIC = process.env.LUPINE_BUILD_PUBLIC_ROOT
  ? path.resolve(process.env.LUPINE_BUILD_PUBLIC_ROOT)
  : path.join(ROOT, 'public');
const CHECK = process.argv.includes('--check');
const HEADERS_ONLY = process.argv.includes('--headers-only');
const SRC = path.join(ROOT, 'articles');
const company = loadCompany(ROOT);
const corrections = loadCorrections(ROOT);

// These frontmatter fields use the same single-line convention and fallback
// order as build-articles.mjs. Titles in this repository are plain H1 text.
const articles = normalizeArticles(fs.readdirSync(SRC).filter((name) => name.endsWith('.md')).sort().map((name) => {
  const raw = fs.readFileSync(path.join(SRC, name), 'utf8');
  const slug = name.replace(/\.md$/, '');
  const title = raw.match(/^# (.+)$/m)?.[1];
  if (!title || /[*`]|\[[^\]]+\]\(/.test(title)) {
    throw new Error(`${name}: focused build requires a plain-text H1; use the full article build for Markdown titles`);
  }
  const meta = {};
  for (const [key, label] of [
    ['date', 'Date'], ['updated', 'Updated'], ['summary', 'Summary'],
    ['description', 'Description'], ['deck', 'Deck'], ['scope', 'Scope'], ['status', 'Status'],
  ]) {
    const match = raw.match(new RegExp(`^> \\*\\*${label}:\\*\\*\\s*(.+?)\\s*$`, 'm'));
    if (match) meta[key] = match[1];
  }
  return { slug, title, meta, description: meta.summary || meta.description || meta.deck || meta.scope || `A Lupine Science article: ${title}` };
}));
const asOf = asOfDate(company, articles);
const filmsListed = listedFilmSlugs({ articlesDir: SRC, videosDir: path.join(PUBLIC, 'videos') }).length > 0;
const styleHash = crypto.createHash('sha256').update(fs.readFileSync(path.join(ROOT, 'public', 'articles', 'styles.css'))).digest('hex').slice(0, 8);
const outputs = new Map();

function replaceOne(html, pattern, replacement, label) {
  const matches = [...html.matchAll(new RegExp(pattern.source, `${pattern.flags.replace('g', '')}g`))];
  if (matches.length !== 1) throw new Error(`${label}: expected one match, found ${matches.length}`);
  return html.replace(pattern, () => replacement);
}

function marketingPage(dir, { title, description, jsonld, main, current, url = `${SITE}/${dir}/`, shell = dir }) {
  const file = path.join(PUBLIC, dir, 'index.html');
  const shellFile = path.join(PUBLIC, shell, 'index.html');
  if (!fs.existsSync(shellFile)) throw new Error(`Missing committed shell for /${dir}/; run the full build first`);
  let html = fs.readFileSync(shellFile, 'utf8');
  html = replaceOne(html, /<title>[\s\S]*?<\/title>/, `<title>${escapeHtml(title)}</title>`, `${dir} title`);
  for (const key of ['name="description"', 'property="og:description"', 'name="twitter:description"']) {
    html = replaceOne(html, new RegExp(`<meta ${key} content="[^"]*">`), `<meta ${key} content="${escapeHtml(description)}">`, `${dir} ${key}`);
  }
  for (const key of ['property="og:title"', 'name="twitter:title"']) {
    html = replaceOne(html, new RegExp(`<meta ${key} content="[^"]*">`), `<meta ${key} content="${escapeHtml(title)}">`, `${dir} ${key}`);
  }
  html = replaceOne(html, /<link rel="canonical" href="[^"]*">/, `<link rel="canonical" href="${escapeHtml(url)}">`, `${dir} canonical`);
  html = replaceOne(html, /<meta property="og:url" content="[^"]*">/, `<meta property="og:url" content="${escapeHtml(url)}">`, `${dir} Open Graph URL`);
  html = replaceOne(html, /<script type="application\/ld\+json">[\s\S]*?<\/script>/, jsonLdScript(jsonld), `${dir} JSON-LD`);
  html = replaceOne(html, /<header class="site-header">[\s\S]*?<\/header>/, renderMarketingHeader({ ariaCurrentPath: current }), `${dir} header`);
  html = replaceOne(html, /<main\b[^>]*id="content"[^>]*>[\s\S]*?<\/main>/, main.trimStart(), `${dir} main`);
  html = replaceOne(html, /<footer class="foot">[\s\S]*?<\/footer>/, renderSiteFooter(company), `${dir} footer`);
  html = replaceOne(html, /<body(?: class="[^"]*")?>/, '<body class="marketing-page">', `${dir} body`);
  html = replaceOne(html, /<link rel="stylesheet" href="\/articles\/styles\.css\?v=[a-f0-9]+">/, `<link rel="stylesheet" href="/articles/styles.css?v=${styleHash}">`, `${dir} article stylesheet`);
  if (!html.includes('<link rel="stylesheet" href="/marketing.css">')) {
    html = html.replace(/(<link rel="stylesheet" href="\/articles\/styles\.css\?v=[a-f0-9]+">)/, '$1\n  <link rel="stylesheet" href="/marketing.css">');
  }
  outputs.set(file, html);
}

if (!HEADERS_ONLY) {
  marketingPage('results', {
    title: `Results — ${company.name}`,
    description: `${RESULTS_LEDE} Every test ${company.name} has published, failures included.`,
    jsonld: resultsJsonLd(company, asOf), main: renderResultsMain(company, { asOf }), current: '/results/',
  });
  marketingPage('about', {
    title: `About ${company.name} — company facts`,
    description: `${company.oneLiner} Stage, founder, how we work and how to get in touch.`,
    jsonld: aboutJsonLd(company, asOf), main: renderAboutMain(company, articles, { asOf }), current: '/about/',
  });
  marketingPage('corrections', {
    title: `Corrections — ${company.name}`, description: corrections.description,
    jsonld: correctionsJsonLd(corrections), main: renderCorrectionsMain(corrections), current: null,
  });
  for (const { dir, ...definition } of marketingPageDefinitions(company)) {
    marketingPage(dir, { ...definition, shell: 'about' });
  }
  outputs.set(path.join(PUBLIC, 'llms.txt'), renderLlmsTxt(company, articles, { asOf, filmsListed }));
  outputs.set(path.join(PUBLIC, 'feed.xml'), renderAtomFeed(company, articles, { asOf }));

  const homePath = path.join(PUBLIC, 'index.html');
  if (fs.existsSync(homePath)) {
    let home = fs.readFileSync(homePath, 'utf8');
    home = injectBetween(home, 'jsonld', jsonLdScript(organizationGraph(company, { asOf })));
    home = injectBetween(home, 'index', renderMarketingHeader({ ariaCurrentPath: '/' }));
    home = injectBetween(home, 'found', renderFoundRegion(company));
    home = injectBetween(home, 'next', renderNextRegion(company, { asOf }));
    home = injectBetween(home, 'footer', `\n  ${renderSiteFooter(company)}\n  `);
    outputs.set(homePath, home);
  }
}

function* htmlPages(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const file = path.join(dir, entry.name);
    if (entry.isDirectory()) yield* htmlPages(file);
    else if (entry.name.endsWith('.html')) yield file;
  }
}

for (const file of htmlPages(PUBLIC)) {
  const html = outputs.get(file) ?? fs.readFileSync(file, 'utf8');
  const refreshed = refreshSiteHeaderTagline(html);
  if (refreshed !== html) outputs.set(file, refreshed);
}

let changed = 0;
for (const [file, contents] of outputs) {
  if (fs.existsSync(file) && fs.readFileSync(file, 'utf8') === contents) continue;
  changed += 1;
  if (CHECK) {
    console.error(`out of date: ${path.relative(ROOT, file)}`);
  } else {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    const tmp = `${file}.tmp-${process.pid}`;
    fs.writeFileSync(tmp, contents);
    fs.renameSync(tmp, file);
    console.log(`built ${path.relative(ROOT, file)}`);
  }
}
if (CHECK && changed) process.exitCode = 1;
else console.log(`${HEADERS_ONLY ? 'shared headers' : 'marketing surfaces and shared headers'} ${CHECK ? 'match their sources' : 'built'} (${articles.length} listed articles, as of ${asOf}).`);
