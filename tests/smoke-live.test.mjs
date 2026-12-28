import assert from 'node:assert/strict';
import { after, before, beforeEach, test } from 'node:test';
import http from 'node:http';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';

import { resolveBaseUrls, runSmokeSuite } from '../scripts/smoke-live.mjs';
import { articleTitleCheck, normalizeExtractedText } from '../scripts/lib/live-smoke-suite.mjs';

let baseUrl;
let externalBaseUrl;
let server;
let sitemap;

function urlset(...locations) {
  return '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">' +
    locations.map(url => '<url><loc>' + url + '</loc></url>').join('') + '</urlset>';
}

beforeEach(() => {
  sitemap = urlset('https://example.test/canonical-share/');
});

const page = ({ path = '/', body = '', links = '' } = {}) => `<!doctype html>
<html><head>
<title>Test page</title>
<meta name="description" content="Smoke fixture">
<meta property="og:title" content="Test page">
<meta property="og:description" content="Smoke fixture">
<meta property="og:type" content="website">
<meta property="og:url" content="${baseUrl}${path}">
<meta property="og:image" content="${baseUrl}/share.jpg">
<link rel="canonical" href="${baseUrl}${path}">
</head><body>${body}${links}</body></html>`;

before(async () => {
  server = http.createServer((request, response) => {
    const send = (status, contentType, body = '') => {
      response.writeHead(status, { 'content-type': contentType });
      response.end(request.method === 'HEAD' ? '' : body);
    };

    if (request.url?.startsWith('/share.jpg')) return send(200, 'image/jpeg', 'image');
    if (request.url === '/sitemap.xml') return send(200, 'application/xml', sitemap);
    if (request.url === '/film.mp4') return send(200, 'video/mp4', 'video');
    if (request.url === '/paper.pdf') return send(200, 'application/pdf', 'pdf');
    if (request.url === '/denied.pdf') return send(403, 'text/html', 'Access denied');
    if (request.url === '/external-paper/') {
      return send(200, 'text/html', page({
        path: '/external-paper/',
        body: '<a href="' + externalBaseUrl + '/denied.pdf">Paper</a>',
      }));
    }
    if (request.url === '/missing.mp4') return send(404, 'text/plain', 'missing');
    if (request.url === '/missing-share.jpg') return send(404, 'text/plain', 'missing');
    if (request.url === '/infrastructure/') return send(503, 'text/plain', 'temporarily unavailable');
    if (request.url === '/healthy/') {
      return send(200, 'text/html', page({
        path: '/healthy/',
        body: '<h1>Healthy</h1><video><source src="/film.mp4" type="video/mp4"></video>',
        links: '<a href="/paper.pdf" download>Paper</a>'
      }));
    }
    if (request.url === '/broken-video/') {
      return send(200, 'text/html', page({
        path: '/broken-video/',
        links: '<a href="/missing.mp4">Film</a>'
      }));
    }
    if (request.url === '/missing-metadata/') {
      return send(200, 'text/html', '<!doctype html><html><head><title>Incomplete</title></head><body></body></html>');
    }
    if (request.url === '/broken-share-urls/') {
      return send(200, 'text/html', `<!doctype html><html><head>
        <title>Broken share URLs</title>
        <meta property="og:title" content="Broken share URLs">
        <meta property="og:description" content="Smoke fixture">
        <meta property="og:type" content="website">
        <meta property="og:url" content="${baseUrl}/missing-og-page/">
        <meta property="og:image" content="${baseUrl}/missing-share.jpg">
        <link rel="canonical" href="${baseUrl}/missing-canonical-page/">
      </head><body></body></html>`);
    }
    if (request.url === '/canonical-share/') {
      return send(200, 'text/html', `<!doctype html><html><head>
        <title>Canonical share</title>
        <meta name="description" content="Smoke fixture">
        <meta property="og:title" content="Canonical share">
        <meta property="og:description" content="Smoke fixture">
        <meta property="og:type" content="article">
        <meta property="og:url" content="https://example.test/canonical-share/">
        <meta property="og:image" content="https://example.test/share.jpg?v=3">
        <link rel="canonical" href="https://example.test/canonical-share/">
      </head><body><h1>Canonical share</h1></body></html>`);
    }
    if (request.url === '/relative-og-image/') {
      return send(200, 'text/html', `<!doctype html><html><head>
        <title>Relative image</title>
        <meta name="description" content="Smoke fixture">
        <meta property="og:title" content="Relative image">
        <meta property="og:description" content="Smoke fixture">
        <meta property="og:type" content="article">
        <meta property="og:url" content="${baseUrl}/relative-og-image/">
        <meta property="og:image" content="/share.jpg">
        <link rel="canonical" href="${baseUrl}/relative-og-image/">
      </head><body><h1>Relative image</h1></body></html>`);
    }
    if (request.url === '/malformed-og-image/') {
      return send(200, 'text/html', `<!doctype html><html><head>
        <title>Malformed image</title>
        <meta name="description" content="Smoke fixture">
        <meta property="og:title" content="Malformed image">
        <meta property="og:description" content="Smoke fixture">
        <meta property="og:type" content="article">
        <meta property="og:url" content="${baseUrl}/malformed-og-image/">
        <meta property="og:image" content="https://[">
        <link rel="canonical" href="${baseUrl}/malformed-og-image/">
      </head><body><h1>Malformed image</h1></body></html>`);
    }
    if (request.url === '/external-share/') {
      return send(200, 'text/html', `<!doctype html><html><head>
        <title>External share</title>
        <meta name="description" content="Smoke fixture">
        <meta property="og:title" content="External share">
        <meta property="og:description" content="Smoke fixture">
        <meta property="og:type" content="article">
        <meta property="og:url" content="https://example.test/external-share/">
        <meta property="og:image" content="${externalBaseUrl}/share.jpg?v=4">
        <link rel="canonical" href="https://example.test/external-share/">
      </head><body><h1>External share</h1></body></html>`);
    }
    if (request.url === '/canonical-media/' || request.url === '/canonical-missing/') {
      const route = request.url;
      const media = route === '/canonical-media/'
        ? '<img src="https://example.test/share.jpg?v=7" alt=""><video src="https://example.test/film.mp4"></video><a href="https://example.test/paper.pdf">Paper</a>'
        : '<video src="https://example.test/missing.mp4"></video>';
      return send(200, 'text/html', page({ path: route, body: media })
        .replaceAll(baseUrl, 'https://example.test'));
    }
    if (request.url === '/encoded-title/') {
      return send(200, 'text/html', page({ path: '/encoded-title/' })
        .replace('<title>Test page</title>', '<title>Copper’s error &lt; reference &amp; forecast</title>')
        .replace('property="og:title" content="Test page"', 'property="og:title" content="Copper’s error &lt; reference &amp; forecast"'));
    }
    if (request.url === '/different-title/') {
      return send(200, 'text/html', page({ path: '/different-title/' })
        .replace('property="og:title" content="Test page"', 'property="og:title" content="A different claim"'));
    }
    return send(404, 'text/plain', 'missing');
  });

  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  baseUrl = `http://127.0.0.1:${address.port}`;
  externalBaseUrl = `http://localhost:${address.port}`;
});

after(async () => {
  await new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
});

test('resolveBaseUrls accepts preview and production targets', () => {
  assert.deepEqual(resolveBaseUrls({
    SMOKE_PREVIEW_BASE_URL: 'https://preview.example.test/',
    SMOKE_PRODUCTION_BASE_URL: 'https://example.test'
  }), [
    'https://preview.example.test',
    'https://example.test'
  ]);
});

test('resolveBaseUrls keeps the legacy single-target variable as a fallback', () => {
  assert.deepEqual(resolveBaseUrls({ SMOKE_BASE_URL: 'https://legacy.example.test/' }), [
    'https://legacy.example.test'
  ]);
});

test('PDF text normalization preserves sections between mathematical angle operators', () => {
  const extracted = 'energy < threshold\nFive Materials That Could Unlock\nconfidence > baseline';
  assert.equal(
    normalizeExtractedText(extracted),
    'energy < threshold Five Materials That Could Unlock confidence > baseline'
  );
});

test('runSmokeSuite validates pages, OG metadata, canonical/share URLs, videos, and downloads', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/healthy/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.equal(result.failures.length, 0, result.failures.map(failure => failure.message).join('\n'));
  assert.equal(result.outcome, 'pass');
  assert.equal(result.summary.total, result.checks.length);
  assert.ok(result.checks.every(check => check.status === 'pass'));
  assert.equal(result.pagesChecked, 1);
  assert.deepEqual(result.assetsChecked.sort(), [
    `${baseUrl}/film.mp4`,
    `${baseUrl}/paper.pdf`,
    `${baseUrl}/share.jpg`
  ].sort());
});

test('runSmokeSuite returns actionable diagnostics for an unresolved video', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/broken-video/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.equal(result.failures.length, 1);
  assert.match(result.failures[0].message, /video asset/);
  assert.equal(result.failures[0].url, `${baseUrl}/missing.mp4`);
  assert.equal(result.failures[0].classification, 'content');
  const failedCheck = result.checks.find(check => check.id === result.failures[0].checkId);
  assert.equal(failedCheck.actual, 404);
  assert.equal(result.outcome, 'content_failure');
});

test('runSmokeSuite reports every required Open Graph and canonical tag', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/missing-metadata/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.deepEqual(result.failures.map(failure => failure.checkId).sort(), [
    'meta:/missing-metadata/:canonical',
    'meta:/missing-metadata/:description',
    'meta:/missing-metadata/:ogDescription',
    'meta:/missing-metadata/:ogImage',
    'meta:/missing-metadata/:ogTitle',
    'meta:/missing-metadata/:ogType',
    'meta:/missing-metadata/:ogUrl',
    'meta:/missing-metadata/:title-consistency'
  ]);
});

test('runSmokeSuite distinguishes infrastructure failures from content failures', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/infrastructure/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.equal(result.failures.length, 1);
  assert.equal(result.failures[0].classification, 'infrastructure');
  assert.equal(result.outcome, 'infrastructure_failure');
  assert.equal(result.summary.infrastructureFailures, 1);
  assert.equal(result.summary.contentFailures, 0);
});

test('runSmokeSuite resolves canonical and Open Graph share URLs', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/broken-share-urls/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  const checkIds = result.failures.map(failure => failure.checkId);
  assert.ok(checkIds.includes('meta:/broken-share-urls/:canonical'));
  assert.ok(checkIds.includes('meta:/broken-share-urls/:ogUrl'));
  assert.ok(checkIds.includes('asset:http://127.0.0.1:' + new URL(baseUrl).port + '/missing-share.jpg:http'));
});

test('an extra route cannot mask an empty, PDF-only or malformed sitemap', async () => {
  const expectations = { routes: [{ path: '/healthy/', sitemap: false }] };
  for (const xml of [urlset(), urlset(baseUrl + '/paper.pdf'), '<urlset>', '<urlset><!-- <loc>' + baseUrl + '/healthy/</loc> --></urlset>']) {
    sitemap = xml;
    const result = await runSmokeSuite({ baseUrl, expectations });
    assert.equal(result.outcome, 'content_failure', xml);
    assert.deepEqual(result.failures.map(failure => failure.checkId), ['sitemap:pages'], xml);
    assert.ok(result.checks.some(check => check.id === 'route:/healthy/:http' && check.status === 'pass'));
  }
});

test('smoke checks a real sitemap page and the extra routes once each', async () => {
  sitemap = urlset(baseUrl + '/encoded-title/', baseUrl + '/paper.pdf', baseUrl + '/encoded-title/');
  const result = await runSmokeSuite({ baseUrl, expectations: { routes: [{ path: '/healthy/', sitemap: false }] } });
  assert.deepEqual(result.failures, []);
  assert.equal(result.pagesChecked, 2);
  assert.deepEqual(result.checks.filter(check => check.id.endsWith('/:http')).map(check => check.id),
    ['route:/encoded-title/:http', 'route:/healthy/:http']);
});

test('the noindex copper study is covered explicitly by artifact smoke', () => {
  const expectations = JSON.parse(readFileSync(new URL('./fixtures/live-smoke-expectations.json', import.meta.url)));
  assert.ok(expectations.routes.some(route => route.path === '/copper/' && route.sitemap === false));
});

test('runSmokeSuite checks canonical-origin OG images on the preview target', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    expectations: {
      canonicalOrigin: 'https://example.test',
      routes: [{ path: '/canonical-share/', marker: 'Canonical share', sitemap: false }]
    },
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.equal(result.failures.length, 0, result.failures.map(failure => failure.message).join('\n'));
  assert.ok(result.assetsChecked.includes(`${baseUrl}/share.jpg?v=3`));
  assert.equal(result.assetsChecked.includes('https://example.test/share.jpg?v=3'), false);
});

test('runSmokeSuite reports a relative OG image without aborting the smoke report', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/relative-og-image/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.deepEqual(result.failures.map(failure => failure.checkId), [
    'meta:/relative-og-image/:ogImage'
  ]);
  assert.equal(result.outcome, 'content_failure');
});

test('runSmokeSuite reports a malformed absolute OG image without skipping it', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    paths: ['/malformed-og-image/'],
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.deepEqual(result.failures.map(failure => failure.checkId), [
    'meta:/malformed-og-image/:ogImage'
  ]);
  assert.equal(result.outcome, 'content_failure');
});

test('runSmokeSuite leaves external OG images on their declared origin', async () => {
  const result = await runSmokeSuite({
    baseUrl,
    expectations: {
      canonicalOrigin: 'https://example.test',
      routes: [{ path: '/external-share/', marker: 'External share', sitemap: false }]
    },
    attempts: 1,
    delayMs: 0,
    timeoutMs: 1_000
  });

  assert.equal(result.failures.length, 0, result.failures.map(failure => failure.message).join('\n'));
  assert.ok(result.assetsChecked.includes(`${externalBaseUrl}/share.jpg?v=4`));
  assert.equal(result.assetsChecked.includes(`${baseUrl}/share.jpg?v=4`), false);
});


test('local artifacts check canonical-origin inline media and downloads locally', async () => {
  const result = await runSmokeSuite({ baseUrl, expectations: {
    canonicalOrigin: 'https://example.test', routes: [{ path: '/canonical-media/', sitemap: false }],
  }, attempts: 1, delayMs: 0, timeoutMs: 1_000 });
  assert.deepEqual(result.failures, []);
  for (const asset of ['/share.jpg?v=7', '/film.mp4', '/paper.pdf']) {
    assert.ok(result.assetsChecked.includes(baseUrl + asset), asset);
  }
  assert.ok(result.assetsChecked.every(url => url.startsWith(baseUrl + '/')));
});

test('local canonical media failures remain actionable content failures', async () => {
  const result = await runSmokeSuite({ baseUrl, expectations: {
    canonicalOrigin: 'https://example.test', routes: [{ path: '/canonical-missing/', sitemap: false }],
  }, attempts: 1, delayMs: 0, timeoutMs: 1_000 });
  assert.equal(result.outcome, 'content_failure');
  assert.equal(result.failures.length, 1);
  assert.equal(result.failures[0].url, baseUrl + '/missing.mp4');
  assert.match(result.failures[0].message, /video asset is unreachable/);
});

test('metadata comparisons decode entities without accepting different OG titles', async () => {
  for (const [route, failures] of [['/encoded-title/', []], ['/different-title/', ['meta:/different-title/:title-consistency']]]) {
    const result = await runSmokeSuite({ baseUrl, paths: [route], attempts: 1, delayMs: 0, timeoutMs: 1_000 });
    assert.deepEqual(result.failures.map(failure => failure.checkId), failures);
  }
});

test('article titles use the source heading and exact declared social title', () => {
  const heading = '# Copper & nickel';
  const title = 'Copper &amp; nickel — Lupine Science';
  const short = 'Two metals — Lupine Science';
  const field = '> **OG Title:** ' + short;
  const source = heading + '\n\n> **Type:** Note\n' + field;
  const check = (markdown, { h1 = 'Copper &amp; nickel', pageTitle = title, og = short, twitter = short, extra = '' } = {}) => {
    const dom = new JSDOM('<title>' + pageTitle + '</title><meta property="og:title" content="' + og +
      '"><meta name="twitter:title" content="' + twitter + '">' + extra + '<h1>' + h1 + '</h1>');
    const result = articleTitleCheck(dom.window.document, markdown);
    dom.window.close();
    return result.ok;
  };
  assert.equal(check(source), true);
  assert.equal(check(heading, { og: title, twitter: title }), true);
  assert.equal(check(heading), false, 'no override declared');
  assert.equal(check(''), false, 'missing source');
  assert.equal(check(source + '\n' + field), false, 'duplicate declaration');
  assert.equal(check(source.replace(short, '')), false, 'empty declaration');
  assert.equal(check(source, { pageTitle: short }), false, 'social title replaces page title');
  assert.equal(check(source, { h1: 'Stale heading' }), false);
  assert.equal(check(source, { og: title, twitter: title }), false, 'silently dropped override');
  assert.equal(check(source, { og: short + ' — extra' }), false);
  assert.equal(check(source, { twitter: 'Different' }), false);
  assert.equal(check(source, { extra: '<meta property="og:title" content="Second">' }), false);
});

test('title expectations follow Markdown emphasis and typographic apostrophes', () => {
  const source = "# Copper's *surface*";
  const title = 'Copper’s surface — Lupine Science';
  const dom = new JSDOM('<title>' + title + '</title><meta property="og:title" content="' + title +
    '"><meta name="twitter:title" content="' + title + '"><h1>Copper’s <em>surface</em></h1>');
  assert.equal(articleTitleCheck(dom.window.document, source).ok, true);
  assert.equal(articleTitleCheck(dom.window.document, '# Different *surface*').ok, false);
  dom.window.close();
});

test('an external PDF access denial fails the smoke gate on its original origin', async () => {
  const result = await runSmokeSuite({ baseUrl, paths: ['/external-paper/'], attempts: 1 });
  assert.equal(result.summary.failed, 1);
  const failure = result.checks.find(check => check.status === 'fail');
  assert.equal(failure.id, 'asset:' + externalBaseUrl + '/denied.pdf:http');
  assert.equal(failure.actual, 403);
  assert.notEqual(result.outcome, 'pass');
});

test('local artifact runs retain required PDF failures', async () => {
  sitemap = urlset(baseUrl + '/healthy/');
  const result = await runSmokeSuite({ baseUrl, expectations: {
    routes: [{ path: '/healthy/', sitemap: false }],
    pdfs: [{ path: '/missing.pdf', minimumBytes: 100000, requiredSections: ['Required section'] }],
  }, attempts: 1, delayMs: 0, timeoutMs: 1_000 });
  assert.ok(result.failures.some(failure => failure.checkId === 'pdf:/missing.pdf:http'));
  assert.equal(result.outcome, 'content_failure');
});
