import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import sharp from 'sharp';

const read = path => readFileSync(new URL('../public' + path, import.meta.url));
const home = new JSDOM(read('/index.html'), { url: 'https://lupine.science/' }).window.document;

test('the first image hint and visible plate select one identical high-priority request', async () => {
  const hint = home.querySelector('link[rel=preload][as=image]');
  const crystal = home.querySelector('img.lattice');
  assert.equal(hint.getAttribute('imagesrcset'), crystal.srcset);
  assert.equal(hint.getAttribute('imagesizes'), crystal.sizes);
  assert.equal(hint.getAttribute('fetchpriority'), 'high');
  assert.equal(crystal.getAttribute('fetchpriority'), 'high');
  assert.notEqual(crystal.getAttribute('loading'), 'lazy');
  const candidates = crystal.srcset.split(',').map(item => item.trim().split(/\s+/));
  assert.deepEqual(candidates.map(([, descriptor]) => descriptor), ['740w', '1300w']);
  for (const [src, descriptor] of candidates) {
    const width = parseInt(descriptor, 10);
    const file = read(new URL(src, home.URL).pathname);
    const image = await sharp(file).metadata();
    assert.equal(image.width, width);
    assert.equal(image.height, width * 4 / 5);
    assert.ok(image.hasAlpha, 'the cutaway must retain its transparent background');
    assert.ok(file.length <= (width === 740 ? 28 : 45) * 1024, src + ' exceeds its byte budget');
  }
});

test('the two cover font hints stay small and the uppercase key keeps its own subset', () => {
  const fonts = [...home.querySelectorAll('link[rel=preload][as=font]')];
  assert.equal(fonts.length, 2);
  let size = 0;
  for (const hint of fonts) {
    assert.ok(hint.hasAttribute('crossorigin'));
    size += read(new URL(hint.href).pathname).length;
  }
  assert.ok(size < 15 * 1024, 'regular and italic display faces exceed 15 KiB');
  assert.ok(read('/fonts/plex-legend.woff2').length < 6 * 1024);
});

test('the cover discovers blocking CSS and two matching font subsets before the plate', () => {
  const critical = [...home.querySelectorAll('link[rel=stylesheet], link[rel=preload]')];
  const css = read('/assets/copper/edition.css').toString();
  assert.deepEqual(critical.map(el => el.getAttribute('as') || el.rel), ['stylesheet', 'font', 'font', 'image']);
  assert.deepEqual(critical.slice(1, 3).map(el => new URL(el.href).pathname),
    ['/fonts/newsreader-cover.woff2', '/fonts/newsreader-emphasis.woff2']);
  for (const hint of critical.slice(1, 3)) {
    assert.ok(css.includes('url("' + new URL(hint.href).pathname + '")'));
  }
  assert.match(css, /--display: Cover, Newsreader, Georgia/);
  assert.ok(css.includes('url("/fonts/newsreader-plate.woff2")'));
});

test('the cover and the study version the scripts, styles and responsive plates by content', () => {
  for (const route of ['/index.html', '/studies/copper-110/index.html']) {
    const html = read(route).toString();
    const refs = [...html.matchAll(/(\/assets\/copper\/[a-z-]+\.(?:css|js|avif))(?:\?v=([a-f0-9]+))?/g)];
    assert.ok(refs.length >= 5);
    for (const [, file, v] of refs) {
      assert.equal(v, createHash('sha256').update(read(file)).digest('hex').slice(0, 16), file);
    }
  }
});

test('the release check waits for all four HTML pages before requesting any assets', async () => {
  const { checkEdition } = await import('../scripts/lib/check-edition.mjs');
  const paths = [];
  await assert.rejects(checkEdition(async path => {
    paths.push(path);
    return path === '/studies/alloy-lattice/' ? Buffer.from('earlier build') : read(path + 'index.html');
  }), /has not reached the built revision/);
  assert.deepEqual(paths, ['/', '/studies/copper-110/', '/results/', '/studies/alloy-lattice/']);
});

test('the release check verifies both image sizes and detects a cached stylesheet', async () => {
  const { checkEdition } = await import('../scripts/lib/check-edition.mjs');
  const fromBuild = async path => read(path.endsWith('/') ? path + 'index.html' : path.split('?')[0]);
  assert.equal(await checkEdition(fromBuild), 13);
  const calls = [];
  await assert.rejects(checkEdition(async path => {
    calls.push(path.split('?')[0]);
    return path.startsWith('/articles/styles.css?') ? Buffer.from('earlier stylesheet') : fromBuild(path);
  }), /Unexpected bytes for \/articles\/styles\.css/);
  assert.ok(calls.includes('/assets/copper/small.avif'));
  assert.ok(calls.includes('/assets/alloy/series.svg'));
  assert.ok(calls.includes('/assets/alloy/order.svg'));
  assert.ok(calls.includes('/assets/alloy/study.css'));
  assert.ok(calls.includes('/assets/elastic/cells.svg'));
  assert.ok(calls.includes('/assets/elastic/results.css'));
  assert.ok(calls.includes('/assets/elastic/compare.js'));
  assert.ok(calls.includes('/assets/copper/facet.avif'));
});

test('the TMS article preloads its own roman face and keeps both full fallbacks', () => {
  const html = read('/articles/tms-2027-measuring-what-we-can-trust/index.html').toString();
  const doc = new JSDOM(html).window.document;
  assert.match(doc.querySelector('style[media="screen"]').textContent, /font-family:Conference/);
  assert.ok(doc.querySelector('.guide-link[href="#cell-guide"]'));
  assert.equal(doc.querySelector('h2#cell-guide').textContent, 'Would you run the larger cell?');
  const keys = ['newsreader-tms', 'newsreader-tms-italic'].map(face => {
    const file = '/fonts/' + face + '.woff2';
    const key = file + '?v=' + createHash('sha256').update(read(file)).digest('hex').slice(0, 16);
    assert.ok(html.includes('url("' + key + '")'), key);
    return key;
  });
  const hints = [...doc.querySelectorAll('link[as="font"]')].map(l => l.getAttribute('href'));
  assert.deepEqual(hints, [keys[0], '/fonts/plex-mono-400.woff2']);
  for (const full of ['newsreader-var', 'newsreader-italic-var']) {
    assert.ok(html.includes('url("/fonts/' + full + '.woff2")'));
  }
  const total = keys.reduce((bytes, key) => bytes + read(key.split('?')[0]).length, 0);
  assert.ok(total <= 110 * 1024);
  assert.ok(!read('/articles/the-small-cell-held-mlip-elastic-benchmark/index.html').toString().includes('newsreader-tms'));
});
