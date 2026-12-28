import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { elasticSource } from '../scripts/lib/elastic.mjs';

const file = path => readFileSync(new URL('../' + path, import.meta.url));
const text = path => file(path).toString('utf8');
const html = text('public/articles/index.html');
const doc = new JSDOM(html).window.document;
const { elasticStudy: study } = JSON.parse(text('data/company.json'));
const copper = JSON.parse(text('data/copper-study.json'));
const hrefs = selector => [...doc.querySelectorAll(selector)].map(a => a.getAttribute('href'));

test('the field guide links each shear prediction to the same pinned calculation as Results', () => {
  const results = new JSDOM(text('public/results/index.html')).window.document;
  const values = [...doc.querySelectorAll('#field-guide + p a')];
  const original = [...results.querySelectorAll('#elastic-nickel .shear a')];
  assert.equal(values.length, 2);
  for (const [i, value] of values.entries()) {
    assert.equal(value.textContent, original[i].textContent + '\u00a0GPa');
    assert.equal(value.href, original[i].href);
    assert.match(value.href, [/#L167-L174$/, /#L487-L494$/][i]);
  }
  assert.throws(() => elasticSource(study, {}, 'unit'), /Unknown elastic/);
  assert.throws(() => elasticSource(study, study.mean, 'other'), /Unknown elastic/);
  assert.ok(doc.getElementById('measurement').textContent.includes('uncertainty and repeatability'));
  assert.deepEqual(hrefs('.guide-links a'), ['/results/#elastic-nickel', '/articles/tms-2027-measuring-what-we-can-trust/#cell-guide']);
});

test('the shear illustration and the index have native controls and addressable sections', () => {
  const states = [...doc.querySelectorAll('.plane-view input[type="radio"]')];
  assert.deepEqual(states.map(el => [el.name, el.labels[0].textContent, el.checked]), [
    ['planes', 'At rest', false], ['planes', 'In shear', true],
  ]);
  assert.match(doc.getElementById('plane-note').textContent, /exaggerates/);
  assert.equal(doc.querySelectorAll('.plane-view svg use').length, 3);
  for (const hash of hrefs('.index-head nav a')) assert.ok(doc.getElementById(hash.slice(1)));
  const style = file('public/assets/articles.css');
  const key = createHash('sha256').update(style).digest('hex').slice(0, 16);
  assert.ok(html.includes('/assets/articles.css?v=' + key));
  for (const rule of ['@media print', 'prefers-reduced-motion: no-preference', 'forced-colors: active']) {
    assert.ok(style.toString().includes(rule));
  }
});

test('website release notes connect the public records, software and separate studies', () => {
  const notes = doc.getElementById('release-notes');
  const records = doc.getElementById('records');
  const sources = hrefs('#records a');
  assert.ok(sources.includes(study.record) && sources.includes(copper.source));
  assert.ok(sources.includes(study.record.replace('results/mlip_elastic_benchmark_results.json', 'MANIFEST.sha256')));
  assert.match(notes.textContent, /other potentials from the NIST catalog/);
  assert.match(notes.textContent, /No Lupine paper has been peer-reviewed or accepted yet/);
  assert.match(records.textContent, /Host and code revision unknown/);
  assert.match(records.textContent, /pilot failed its original accuracy test/);
  assert.match(records.textContent, /no measured cost savings/);
  for (const id of ['silver', 'platinum', 'correction']) assert.ok(hrefs('#surfaces a').includes('/studies/copper-110/#' + id));
  assert.ok(hrefs('#lupi a').includes('https://lupi.live/library/potentials/?elements=Ni'));
  const projected = '/data/savings-stack-v1/z1-union-anchor-economics.json';
  assert.ok(sources.includes(projected) && sources.includes(projected + '.sha256'));
  const digest = createHash('sha256').update(file('public' + projected)).digest('hex');
  assert.equal(text('public' + projected + '.sha256').split(' ')[0], digest);
  for (const id of ['release-notes', 'records']) {
    assert.ok(text('public/llms.txt').includes('https://lupine.science/articles/#' + id));
  }
});
