import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const { metals, source } = JSON.parse(read('data/copper-study.json'));
const { document } = new JSDOM(read('public/studies/copper-110/index.html')).window;
const text = selector => document.querySelector(selector).textContent;
const path = '/studies/copper-110/';

test('the nine-metal panel pins the public forecast record and includes all 36 pairs without JS', () => {
  assert.equal(source, 'https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/data/y_matrix_runs/analysis/statistical_hardening.json');
  // Compare against part1_blind_gamma110.cells before updating the digest.
  assert.equal(createHash('sha256').update(JSON.stringify(metals)).digest('hex'),
    'aa77c149ae5497fa273740a0e825418086c07c66289608c70f4988fc86eadb71');
  assert.ok(document.querySelector(`a[href^="${source}#"]`));
  assert.equal(document.querySelectorAll('table[data-metal]:not([hidden])').length, 9);
  assert.equal(document.querySelectorAll('.scatter circle').length, 36);
  for (const [symbol, data] of Object.entries(metals)) {
    const dots = document.querySelectorAll(`circle[data-symbol="${symbol}"]`);
    const rows = document.querySelectorAll(`table[data-metal="${symbol}"] tbody tr`);
    assert.equal(rows.length, 4);
    assert.equal(dots.length, 4);
    rows.forEach((row, i) => {
      const [x, y] = data[row.cells[0].textContent];
      assert.equal(dots[i].getAttribute('cx'), (178 + 200 * x).toFixed(2));
      assert.equal(dots[i].getAttribute('cy'), (260 - 200 * y).toFixed(2));
      assert.deepEqual([...row.querySelectorAll('td')].map(td => Number(td.textContent.replace('−', '-'))),
        [x, y].map(v => Number(v.toFixed(3))));
    });
  }
});

test('the held-out forecast and the energy-only correction stay separate', () => {
  const [forecast, measured] = metals.Cu.CHGNet;
  assert.match(text('.forecast'), /keeping the \(110\) face out of the fit/);
  assert.ok(text('.instrument > h3').includes(forecast.toFixed(3).replace('-', '−')));
  assert.ok(text('.reading h3').includes(measured.toFixed(3).replace('-', '−')));
  assert.ok(text('.reading').includes(Math.abs(forecast - measured).toFixed(3) + ' J/m²'));
  assert.match(text('.credit'), /density functional theory/);
  assert.match(text('#compare'), /0\.906.*0\.82–0\.96.*0\.44.*three of the four models/);
  assert.match(text('#compare'), /MACE-MP-0 medium.*p = 0\.10/);
  assert.ok(document.querySelector('a[href$="envfield_experiment/report.json"]'));
  assert.match(text('.bars'), /Copper[\s\S]*28\.0%[\s\S]*13\.7%[\s\S]*Nickel[\s\S]*9\.7%[\s\S]*1\.5%/);
  assert.doesNotMatch(text('.bars'), /0\.041/);
  assert.match(text('.fine'), /Not yet peer-reviewed/);
});

test('the study is discoverable with a canonical URL and a local share image', () => {
  assert.ok(read('public/sitemap.xml').includes(`<loc>https://lupine.science${path}</loc>`));
  assert.equal(document.querySelector('link[rel=canonical]').href, 'https://lupine.science' + path);
  assert.equal(document.querySelector('meta[property="og:image"]').content, 'https://lupine.science/assets/copper/cover.jpg');
});
