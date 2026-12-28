import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { elasticAsset, renderElastic } from '../scripts/lib/elastic.mjs';
import { escapeHtml } from '../scripts/lib/discovery.mjs';

const read = file => readFileSync(new URL('../' + file, import.meta.url), 'utf8');
const { elasticStudy: study, tested } = JSON.parse(read('data/company.json'));
const html = read('public/results/index.html');
const doc = new JSDOM(html).window.document;
const source = 'https://github.com/alexwelcing/lupine-mlip-benchmark/blob/89cd18848c026e67764216806d449a6909a5f94e/results/mlip_elastic_benchmark_results.json';

test('the three elastic comparisons agree with the archived means and preserve their individual source rows', () => {
  assert.equal(study.record, source);
  assert.equal(study.sha256, '3a3febabb0cc457685e736f9d35f779d9dd934a6461bae8a28dc5851eb454157');
  assert.deepEqual(study.mean, { unit: 14.5466, supercell: 14.6101, corrected: 63.3952 });
  assert.deepEqual(study.seconds, { unit: 48.32, supercell: 186.32 });
  const rows = [...doc.querySelectorAll('#elastic-record tbody tr')];
  assert.equal(rows.length, 17);
  assert.equal(study.metals.map(m => m.symbol).join(' '), 'Ag Al Au Ca Cr Cu Fe Mo Nb Ni Pd Pt Sr Ta V W');
  for (const [i, key] of ['unit', 'supercell', 'corrected'].entries()) {
    const mean = study.metals.reduce((sum, m) => sum + m[key], 0) / 16;
    assert.equal(mean.toFixed(4), study.mean[key].toFixed(4));
    assert.equal(rows[0].cells[i + 1].querySelector('a').textContent, mean.toFixed(2));
    for (const [index, metal] of study.metals.entries()) {
      const line = [77, 397, 237][i] + 10 * index;
      const row = rows[index + 1];
      assert.equal(row.cells[0].textContent, metal.name);
      const link = row.cells[i + 1].querySelector('a');
      assert.equal(link.textContent, metal[key].toFixed(2));
      assert.equal(link.href, source + '#L' + line + '-L' + (line + 7));
    }
  }
  const nickel = study.metals.find(m => m.symbol === 'Ni');
  const iron = study.metals.find(m => m.symbol === 'Fe');
  assert.ok(nickel.supercell > nickel.unit && iron.supercell < iron.unit);
});

test('the unenhanced page has real numbers, independent correction context and a path to every result', () => {
  assert.ok(html.includes(renderElastic(study, escapeHtml)));
  assert.ok(doc.querySelector('.cell-picker').hidden);
  assert.deepEqual([...doc.querySelectorAll('.cell-values dd')].map(el => el.textContent), ['14.55', '14.61']);
  assert.equal(doc.querySelectorAll('#elastic-record td a').length, 51);
  const prose = doc.querySelector('.elastic').textContent;
  for (const qualifier of ['16 cubic metals', '0 K calculation', 'PW91-GGA fallback', 'cache-warm', 'separate correction failed', '63.40']) {
    assert.ok(prose.includes(qualifier), qualifier);
  }
  assert.ok(doc.querySelector('.results-intro a[href="#tested"]'));
  for (const row of tested) assert.equal(doc.getElementById(row.id).querySelector('a').getAttribute('href'), row.href);
  for (const slug of ['silver', 'platinum', 'correction']) {
    assert.ok(doc.querySelector('a[href="/studies/copper-110/#' + slug + '"]'));
  }
  assert.ok(read('public/articles/tms-2027-measuring-what-we-can-trust/index.html').includes('href="/results/#cell-size"'));
  assert.ok(doc.getElementById('cell-size'));
  for (const file of ['results.css', 'compare.js', 'cells.svg']) assert.ok(html.includes(elasticAsset(file)));
});

test('incomplete, duplicate or invalid metal records stop publication', () => {
  const render = metals => renderElastic({ ...study, metals }, escapeHtml);
  assert.throws(() => render(study.metals.slice(1)), /16 distinct/);
  assert.throws(() => render([...study.metals.slice(1), study.metals[1]]), /16 distinct/);
  assert.throws(() => render(study.metals.map(m => ({ ...m, corrected: null }))), /invalid elastic error/);
});
