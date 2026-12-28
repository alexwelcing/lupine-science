import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { elasticAsset, renderElastic, renderShearGuide } from '../scripts/lib/elastic.mjs';
import { escapeHtml, inlineMarkup } from '../scripts/lib/discovery.mjs';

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
  assert.ok(html.includes(renderElastic(study, escapeHtml, inlineMarkup)));
  assert.ok(doc.querySelector('.cell-picker').hidden);
  assert.deepEqual([...doc.querySelectorAll('.cell-sheet:last-child dd')].map(el => el.textContent), ['14.55', '14.61']);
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
  const render = metals => renderElastic({ ...study, metals }, escapeHtml, inlineMarkup);
  assert.throws(() => render(study.metals.slice(1)), /16 distinct/);
  assert.throws(() => render([...study.metals.slice(1), study.metals[1]]), /16 distinct/);
  assert.throws(() => render(study.metals.map(m => ({ ...m, corrected: null }))), /invalid elastic error/);
  const replace = changes => render([{ ...study.metals[0], ...changes }, ...study.metals.slice(1)]);
  assert.throws(() => replace({ c44: { unit: 1 } }), /invalid elastic error/);
  for (const fragment of [undefined, 'bad id', 'elastic-record', study.metals[1].fragment]) {
    assert.throws(() => replace({ fragment }), /stable fragment/);
  }
});

test('each shared comparison names its reference and links errors and C44 predictions to the same pinned records', () => {
  const slugs = 'silver aluminium gold calcium chromium copper iron molybdenum niobium nickel palladium platinum strontium tantalum vanadium tungsten'.split(' ');
  const c44 = [
    [50.44, 50.4], [35.61, 35.62], [38.73, 38.7], [15.8, 15.77], [91.83, 91.86], [71.59, 71.6],
    [95.3, 95.41], [110.31, 110.18], [16.96, 16.98], [130.27, 129.95], [76.6, 76.46], [77.6, 77.51],
    [11.93, 11.92], [47.69, 47.68], [15.2, 15.23], [145.12, 145.02]
  ];
  assert.equal(doc.querySelectorAll('.cell-sheet').length, 17);
  for (const [i, metal] of study.metals.entries()) {
    const hash = '#elastic-' + slugs[i];
    const sheets = doc.querySelectorAll(hash);
    assert.equal(sheets.length, 1);
    const sheet = sheets[0];
    assert.equal(sheet.querySelector('h3').textContent, metal.name);
    assert.equal(sheet.querySelector('.cell-link').hash, hash);
    assert.equal(doc.querySelectorAll('.cell-record tbody th a')[i + 1].hash, hash);
    assert.match(sheet.querySelector('.cell-reference').textContent, /TensorNet\/PBE · 0 K reference/);
    assert.equal(sheet.textContent.includes('PW91-GGA fallback'), metal.symbol === 'Au');
    for (const [j, key] of ['unit', 'supercell'].entries()) {
      const error = sheet.querySelectorAll('dd a')[j];
      const prediction = sheet.querySelectorAll('.shear a')[j];
      const first = [77, 397][j] + 10 * i;
      assert.equal(error.href, source + '#L' + first + '-L' + (first + 7));
      assert.equal(prediction.href, error.href);
      assert.equal(error.textContent, metal[key].toFixed(2));
      assert.equal(prediction.textContent, c44[i][j].toFixed(2));
      assert.match(prediction.getAttribute('aria-label'), /predicted C₄₄/);
    }
  }
});

test('the conference reading guide links directly to both directions and the full panel', () => {
  const article = new JSDOM(read('public/articles/tms-2027-measuring-what-we-can-trust/index.html'), { url: 'https://lupine.science/' }).window.document;
  const links = [...article.querySelectorAll('.conference-cells a')];
  assert.deepEqual(links.map(a => a.getAttribute('href')), ['/results/#elastic-nickel', '/results/#elastic-iron', '/results/#cell-size']);
  for (const link of links) {
    const sheet = doc.querySelector(link.hash === '#cell-size' ? '.cell-sheet:last-child' : link.hash);
    assert.equal(link.querySelector('span').textContent, [...sheet.querySelectorAll('dd')].map(n => n.textContent).join(' → '));
  }
});

test('both cover scales use the same zero and the signed change in predicted shear stiffness', () => {
  const front = new JSDOM(read('public/index.html')).window.document;
  const rows = [...front.querySelectorAll('.shear-links a')];
  assert.equal(rows.length, 2);
  for (const [i, [name, label, end]] of [['nickel', '−0.32', 40], ['iron', '+0.11', 255]].entries()) {
    const link = rows[i];
    assert.equal(link.getAttribute('href'), '/results/#elastic-' + name);
    assert.equal(link.querySelector('strong').textContent, label + ' GPa');
    assert.equal(link.querySelector('.change').getAttribute('d'), `M200 24H${end} M${end} 11V37`);
    assert.equal(link.querySelector('svg').getAttribute('aria-hidden'), 'true');
    assert.equal(link.querySelector('.zero').getAttribute('d'), 'M200 0V48');
  }
  const outside = study.metals.map(row => row.symbol === 'Fe' ? { ...row, c44: { unit: 1, supercell: 2 } } : row);
  assert.throws(() => renderShearGuide({ ...study, metals: outside }, escapeHtml), /outside the shear scale/);
});

test('every sheet links to the matching Lupi catalog and distinguishes demos from this run', () => {
  const catalog = 'https://lupi.live/library/potentials/';
  for (const row of study.metals) {
    const sheet = doc.getElementById(row.fragment);
    const [one, many] = [...sheet.querySelectorAll('.shear a')].map(a => Number(a.textContent));
    const delta = many - one;
    const sign = delta < 0 ? '−' : delta > 0 ? '+' : '';
    assert.equal(sheet.querySelector('.cell-shift strong').textContent, sign + Math.abs(delta).toFixed(2) + ' GPa');
    const utility = sheet.querySelector('.cell-lupi');
    assert.equal(utility.querySelector('a').href, catalog + (row.symbol === 'Sr' ? '' : '?elements=' + row.symbol));
    assert.equal(utility.textContent.includes('No strontium entry'), row.symbol === 'Sr');
    assert.match(utility.textContent, /separate from this TensorNet run/);
  }
  assert.equal(doc.querySelector('.cell-sheet:last-child .cell-lupi a').href, catalog);
  assert.ok(doc.querySelector('.cell-interpretation').textContent.includes('archived aggregate timing'));
  assert.match(doc.getElementById('elastic-record').textContent, /only calcium and copper/);
  assert.match(doc.querySelector('.result-bridges').textContent, /uncertainty/);
});
