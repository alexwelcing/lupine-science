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
  assert.ok(size < 20 * 1024, 'regular and italic display faces exceed 20 KiB');
  assert.ok(read('/fonts/plex-legend.woff2').length < 6 * 1024);
});

test('the cover and the study version the scripts, styles and responsive plates by content', () => {
  for (const route of ['/index.html', '/studies/copper-110/index.html']) {
    const html = read(route).toString();
    const refs = [...html.matchAll(/(\/assets\/copper\/[a-z-]+\.(?:css|js|avif))(?:\?v=([a-f0-9]+))?/g)];
    assert.ok(refs.length >= 5);
    for (const [, file, v] of refs) {
      assert.equal(v, createHash('sha256').update(read(file)).digest('hex').slice(0, 12), file);
    }
  }
});
