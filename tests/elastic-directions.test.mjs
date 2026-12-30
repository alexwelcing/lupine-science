import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { resultsAsOf } from '../scripts/lib/discovery.mjs';
import { renderDirections } from '../scripts/lib/elastic-directions.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const doc = name => new JSDOM(read('public/' + name + '/index.html')).window.document;
const hash = text => createHash('sha256').update(text).digest('hex');
const record = JSON.parse(read('data/elastic-directions.json'));
const research = doc('research');
const figure = research.getElementById('elastic-directions');
const pin = 'https://github.com/alexwelcing/lupine-rhizo/blob/067609a577c7006252486d2a8ac24d178a835b8e/';
const reader = 'hyp-cross-mlip-orthogonal-errors';

test('the corrected three-metal comparison uses the original vectors and article, separate from TensorNet', () => {
  // Fingerprint of the three transcribed records, including the full-precision
  // MACE/CHGNet vectors, independently checked against both strain-energy files.
  assert.equal(hash(JSON.stringify(record.rows)), 'f1f440249d451f2dc37de0153fc7bdcf09571236ef653030dea7c86c0ecd141c');
  assert.equal(record.archive, pin + 'archive/2026-07-01/mlip_immi/cross_mlip_alignment_ingest.json');
  assert.equal(record.sha256, '8b587008da8d66696fb55dd3a317debe9f02e1b6448ca1cdf64190ddd10656f0');
  assert.ok(read('public/research/index.html').includes(renderDirections(record)));
  assert.ok(research.querySelector('link[href="/assets/elastic/directions.css?v=' +
    hash(read('public/assets/elastic/directions.css')).slice(0, 16) + '"]'));
  assert.match(figure.textContent, /MACE-MP-0 small and CHGNet/);
  assert.match(figure.textContent, /no cutoff/);
  assert.match(figure.textContent, /cannot tell us whether combining the models would help/);
  assert.match(figure.textContent, /TensorNet cell-size study is a separate comparison/);
  assert.equal(figure.querySelectorAll('details').length, 3);
  assert.ok(figure.querySelector('a[href="https://library.lupine.science/#/read/' + reader + '"]'));
  assert.ok(figure.querySelector('noscript a[href="https://library.lupine.science/data/' + reader + '.json"]'));
  assert.ok(figure.querySelector('a[href="' + record.article + '"]'));
  assert.ok(figure.querySelector('a[href="' + record.replay + '"]'));
});

test('each mark encodes the angle within its own pair and the tables preserve signs, axes and source lines', () => {
  const signs = ['+0.998584', '−0.397801', '+0.782522'];
  for (const [i, { symbol, mace, chgnet, cosine, lines }] of record.rows.entries()) {
    const pair = figure.querySelector('details.pair-' + symbol);
    assert.equal(pair.querySelector('summary strong').textContent, signs[i]);
    assert.equal(pair.querySelector('a.direction-reader').href, record.archive + '#' + lines);
    const fallback = pair.querySelector('noscript a');
    assert.equal(fallback.href, record.archive.replace('github.com', 'raw.githubusercontent.com').replace('/blob/', '/') +
      '#:~:text=' + (symbol === 'Nb' ? '%2D0.39780111194874646' : cosine));
    assert.ok(fallback.textContent.includes(lines.slice(1).replace('-L', '–')));
    assert.deepEqual([...pair.querySelectorAll('tbody th')].map(th => th.textContent), ['C₁₁', 'C₁₂', 'C₄₄']);
    for (const [name, vector] of [['MACE', mace], ['CHGNet', chgnet]]) {
      const cells = [...pair.querySelectorAll('td[data-model="' + name + '"]')];
      assert.deepEqual(cells.map(td => Number(td.textContent.replace('−', '-'))), vector.map(n => Number(n.toFixed(4))));
    }
    const [a, b] = [mace, chgnet].map(v => v.map(x => x / Math.hypot(...v)));
    const normalized = a.reduce((sum, x, j) => sum + x * b[j], 0);
    assert.ok(Math.abs(normalized - cosine) < 1e-12);
    const line = figure.querySelector('.ray-' + symbol + ' line');
    const mark = line.nextElementSibling;
    const x = Number(mark.getAttribute('cx')) - Number(line.getAttribute('x1'));
    const y = Number(line.getAttribute('y1')) - Number(mark.getAttribute('cy'));
    assert.equal(line.getAttribute('x2'), mark.getAttribute('cx'));
    assert.equal(line.getAttribute('y2'), mark.getAttribute('cy'));
    assert.ok(y > 0 && Math.abs(Math.atan2(y, x) - Math.acos(normalized)) < 0.00001);
  }
});

test('the comparison stops on missing, duplicated, zero-length or inconsistent archived inputs', () => {
  for (const mutate of [
    rows => rows.pop(), rows => { rows[0] = rows[1]; }, rows => rows[1].mace.pop(),
    rows => rows[0].chgnet.fill(0), rows => { rows[2].mace[1] = null; },
    rows => { rows[1].cosine *= -1; }, rows => { rows[2].cosine = 1.01; }
  ]) {
    const bad = structuredClone(record);
    mutate(bad.rows);
    assert.throws(() => renderDirections(bad), /Expected Ag|Incomplete elastic|Inconsistent archived/);
  }
});

test('the log, Results and Research link the dated withdrawal without changing the benchmark verdicts', () => {
  const log = doc('corrections');
  const results = doc('results');
  const entry = log.getElementById('elastic-directions').nextElementSibling;
  assert.deepEqual([...entry.querySelectorAll('dt')].map(el => el.textContent), ['Was', 'Now', 'Why', 'Retired']);
  assert.equal(entry.querySelector('time').dateTime, '2026-12-29');
  assert.equal(entry.querySelector('a').href, pin + 'docs/conjectures/cross-mlip-orthogonal-errors.md');
  assert.match(entry.querySelector('dd').textContent, /MACE-MP-0 and CHGNet/);
  assert.ok(entry.querySelector('a[href="' + record.article + '"]'));
  for (const value of figure.querySelectorAll('summary strong')) assert.ok(entry.textContent.includes(value.textContent));
  for (const el of [entry, results]) assert.ok(el.querySelector('a[href="/research/#elastic-directions"]'));
  for (const el of [figure, results]) assert.ok(el.querySelector('a[href="/corrections/#elastic-directions"]'));
  assert.ok(log.querySelector('#shared-directions + dl').textContent.includes('classical'));
  assert.ok(log.getElementById('figure-4-forecast'));
  assert.ok(!results.querySelector('.tested-table a[href*="elastic-directions"]'));
});

test('Results respects an update after the newest article and advances with the next article', () => {
  const dated = { resultsUpdated: '2026-12-30' };
  assert.equal(resultsAsOf(dated, '2026-12-29'), '2026-12-30');
  assert.equal(resultsAsOf(dated, '2026-12-31'), '2026-12-31');
  assert.equal(resultsAsOf({}, '2026-12-29'), '2026-12-29');
});

test('page dates, JSON-LD and sitemap reflect the update separately from the withdrawal', () => {
  const company = JSON.parse(read('data/company.json'));
  const corrections = JSON.parse(read('data/corrections.json'));
  const sitemap = new JSDOM(read('public/sitemap.xml'), { contentType: 'text/xml' }).window.document;
  for (const [slug, selector] of [['results', '.record-date time'], ['corrections', '.article-kicker time']]) {
    const page = doc(slug);
    const date = page.querySelector(selector).dateTime;
    const schema = JSON.parse(page.querySelector('script[type="application/ld+json"]').textContent);
    const loc = [...sitemap.querySelectorAll('loc')].find(l => l.textContent === schema.url);
    assert.equal(schema.url, 'https://lupine.science/' + slug + '/');
    assert.equal(schema.dateModified, date);
    assert.equal(loc.nextElementSibling.textContent, date);
    assert.ok(date >= '2026-12-30');
    if (slug === 'results') assert.ok(date >= company.resultsUpdated);
    else assert.equal(date, corrections.updated);
  }
  assert.equal(figure.querySelector('time').dateTime, '2026-12-29');
});
