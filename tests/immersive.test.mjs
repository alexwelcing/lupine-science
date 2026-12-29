import { strict as assert } from 'node:assert';
import { readFileSync, existsSync } from 'node:fs';
import { test } from 'node:test';
import { JSDOM } from 'jsdom';
import { assetVersion } from '../scripts/lib/asset-version.mjs';
import { coreRadius, homeTilt, section, radius } from '../public/offset/geometry.js';

const root = new URL('../public/', import.meta.url);
const path = route => new URL('.' + route + (route.endsWith('/') ? 'index.html' : ''), root);
const get = route => readFileSync(path(route), 'utf8');
const origin = 'https://lupine.science';
const page = route => new JSDOM(get(route), { url: origin + route }).window.document;
const { metals, source } = JSON.parse(readFileSync(new URL('../data/copper-study.json', import.meta.url)));
const home = page('/');
const cut = page('/copper/');

test('linked spheres retain the original signed pairs with a common scale', () => {
  const data = JSON.parse(home.querySelector('.metal').dataset.records);
  const models = ['CHGNet', 'MACE-MP-0 medium'];
  assert.deepEqual(Object.keys(data), Object.keys(metals));
  assert.equal(Object.keys(data).length, 9);
  assert.deepEqual([...home.querySelectorAll('#film figure')].map(n => n.dataset.model), models);
  for (const [symbol, row] of Object.entries(data)) {
    assert.deepEqual(Object.keys(row), models);
    for (const model of models) {
      const [estimate, error] = metals[symbol][model];
      assert.deepEqual(row[model], [estimate, error]);
      const core = coreRadius(error, estimate);
      assert.ok(Math.abs((core / radius) ** 2 - Math.abs(error - estimate) / .35) < 1e-10);
      for (const [cls, value] of [['axis', error], ['estimate', estimate]]) {
        const ring = section(value, homeTilt);
        assert.ok(Math.abs(-ring.cy / (radius * Math.cos(Math.PI / 10)) - value / .60) < 1e-10);
        if (symbol === 'Cu') {
          const el = home.querySelector(`[data-model="${model}"] .${cls}`);
          assert.equal(Number(el.getAttribute('cy')), ring.cy);
        }
      }
    }
  }
  assert.throws(() => coreRadius(1, 0));
  assert.throws(() => section(.61, 0));
  assert.equal(home.querySelector('#study-data').getAttribute('href'), '/studies/copper-110/#copper');
});

test('the illustrated (100) cut introduces the distinct (110) forecast and correction', () => {
  const points = [...cut.querySelectorAll('.observation')];
  assert.equal(points.length, 36);
  assert.equal(new Set(points.map(n => n.dataset.label)).size, 36);
  for (const p of points) {
    const [symbol, model] = p.dataset.label.split(' · ');
    const [forecast, error] = metals[symbol][model];
    assert.equal(Number(p.dataset.prediction), forecast);
    assert.equal(Number(p.dataset.observed), error);
    assert.equal(p.getAttribute('cx'), (190 + 220 * forecast).toFixed(3));
    assert.equal(p.getAttribute('cy'), (292 - 220 * error).toFixed(3));
  }
  assert.ok(cut.querySelector(`.plot-source a[href="${source}"]`));
  assert.match(cut.querySelector('#inside').textContent, /\(100\)/);
  assert.match(cut.querySelector('#prediction').textContent, /linearly.*seven.*eleven.*\(110\)/);
  assert.match(cut.querySelector('#correction-scope').textContent, /separate.*cubic.*CHGNet.*proxy/);
});

test('all edition destinations and fragments exist, including the static and source links', () => {
  for (const route of ['/', '/research/', '/copper/', '/approach/', '/software/', '/contact/']) {
    const doc = page(route);
    assert.equal(doc.querySelectorAll('h1').length, 1);
    assert.equal(doc.querySelector('[rel=canonical]').href, origin + route);
    assert.ok(get('/sitemap.xml').includes('<loc>' + origin + route + '</loc>'));
    const ids = [...doc.querySelectorAll('[id]')].map(n => n.id);
    assert.equal(ids.length, new Set(ids).size, route);
    for (const el of doc.querySelectorAll('a[href], link[href], script[src], img[src]')) {
      const url = new URL(el.href || el.src);
      if (url.origin !== origin) continue;
      assert.ok(existsSync(path(url.pathname)), url.href);
      if (url.hash) assert.ok(get(url.pathname).includes('id="' + url.hash.slice(1) + '"'), url.href);
    }
    for (const [, file, digest] of get(route).matchAll(/(\/(?:media\/|offset\/)?[a-z-]+\.(?:avif|mjs|webp|mp4|css|js|svg))\?v=([a-f0-9]+)/g)) {
      if (existsSync(path(file))) assert.equal(digest, assetVersion(path(file)), file);
    }
  }
  assert.equal(page('/software/').querySelector('#try-lupi + p + p a').href, page('/articles/').querySelector('#water').href);
});
