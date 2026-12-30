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

test('the printable cutaway uses embedded geometry independent of the lazy screen image', () => {
  const image = document.querySelector('#inputs figure img');
  const plate = document.querySelector('#inputs figure svg.print-facet[role="img"]');
  assert.equal(image.getAttribute('loading'), 'lazy');
  assert.equal(plate.getAttribute('display'), 'none');
  assert.equal(plate.getAttribute('aria-label'), image.alt);
  assert.equal(plate.querySelector('text').textContent, 'Cu (110)');
  assert.equal(plate.querySelectorAll('use[href="#cu-plane"]').length, 4);
  assert.equal(plate.querySelectorAll('image, foreignObject, script').length, 0);
  for (const use of plate.querySelectorAll('use')) {
    const id = use.getAttribute('href');
    assert.match(id, /^#cu-[a-z]+$/);
    assert.ok(plate.querySelector('defs ' + id));
  }
});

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
        [x, y, Math.abs(y - x)].map(v => Number(v.toFixed(3))));
    });
  }
});

test('each model leads to its own source row and exposes the archived precision without scripts', () => {
  // First line for each ordered block in part1_blind_gamma110.cells at the pinned revision.
  const firstLines = { Ag: 14, Al: 20, Au: 26, Ca: 32, Cu: 38, Ni: 44, Pd: 50, Pt: 56, Sr: 62 };
  const models = [
    ['CHGNet', 'chgnet'], ['MACE-MP-0 small', 'mace-mp-small'],
    ['MACE-MP-0 medium', 'mace-mp-medium'], ['MACE-MPA-0', 'mace-mpa-0-medium']
  ];
  const seen = new Set();
  const [repo, revision, file] = text('.record small').split(' · ');
  assert.ok(revision.length >= 7 && source.startsWith('https://github.com/' + repo + '/blob/' + revision));
  assert.ok(source.endsWith('/' + file));
  for (const [symbol, start] of Object.entries(firstLines)) {
    const table = document.querySelector('table[data-metal="' + symbol + '"]');
    const records = table.closest('.case').querySelectorAll('details.precision dl > div');
    assert.equal(records.length, 4);
    assert.deepEqual([...table.tHead.rows[0].cells].map(th => th.textContent),
      ['Model', 'Forecast', 'Computed', 'Miss']);
    for (const [i, [model, id]] of models.entries()) {
      const line = start + i * 54;
      const row = table.tBodies[0].rows[i];
      const link = row.querySelector('th[scope="row"] a');
      assert.equal(link.textContent, model);
      assert.equal(link.href, source + '#L' + line + '-L' + (line + 5));
      assert.equal(link.dataset.lines, line + '–' + (line + 5));
      assert.equal(link.dataset.lines, line + '–' + (line + 5));
      assert.ok(link.getAttribute('aria-label').startsWith(model + ', '));
      seen.add(link.href);
      assert.equal(records[i].querySelector('dt').textContent, id + ' · lines ' + line + '–' + (line + 5));
      const values = [...records[i].querySelectorAll('data')];
      assert.deepEqual(values.map(node => node.textContent), metals[symbol][model].map(String));
      assert.deepEqual(values.map(node => Number(node.value)), metals[symbol][model]);
      assert.deepEqual([...row.querySelectorAll('td')].map(cell => cell.dataset.label),
        ['Forecast', 'Computed', 'Miss']);
    }
  }
  assert.equal(seen.size, 36);
});

test('absolute misses use the unrounded pairs on one scale, including when the last digit changes', () => {
  let affected = 0;
  for (const table of document.querySelectorAll('table[data-metal]')) {
    for (const row of table.tBodies[0].rows) {
      const [forecast, computed] = metals[table.dataset.metal][row.cells[0].textContent];
      const gap = Math.abs(forecast - computed);
      const mark = row.querySelector('.miss');
      assert.equal(mark.textContent, gap.toFixed(3));
      assert.ok(gap <= 0.4);
      assert.ok(Math.abs(parseFloat(mark.style.getPropertyValue('--gap')) / 100 * 0.4 - gap) < 0.0000021);
      if (Math.abs(Number(forecast.toFixed(3)) - Number(computed.toFixed(3))).toFixed(3) !== mark.textContent) affected++;
    }
  }
  assert.equal(affected, 9);
  assert.equal(text('#silver tbody tr:nth-child(2) .miss'), '0.081');
  assert.equal(text('#platinum tbody tr:nth-child(2) .miss'), '0.397');
  assert.doesNotMatch(text('.study article'), /measured error|\bMeasured\b|three measurements/);
  assert.match(text('.credit'), /No lab measurement/);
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

test('permalinks lead to complete cases with signed gaps and exact source lines', () => {
  const lines = {
    copper: 146, silver: 68, aluminium: 182, gold: 80, calcium: 140,
    nickel: 98, palladium: 158, platinum: 110, strontium: 170
  };
  const seen = new Set();
  for (const [slug, start] of Object.entries(lines)) {
    const panel = document.getElementById(slug);
    assert.ok(panel && !panel.hidden);
    assert.equal(panel.querySelector('.permalink').getAttribute('href'), '#' + slug);
    assert.match(panel.querySelector('caption').textContent, /Model − DFT · J\/m²/);
    const sym = panel.querySelector('table').dataset.metal;
    seen.add(sym);
    const pairs = Object.entries(metals[sym]);
    const max = Math.max(...pairs.map(([, [x, y]]) => Math.abs(x - y)));
    const largest = pairs.find(([, [x, y]]) => Math.abs(x - y) === max)[0];
    const note = panel.querySelector('.case-note');
    const count = pairs.filter(([, [x, y]]) => x * y < 0).length;
    assert.ok(note.textContent.startsWith(['All four', 'One forecast', 'Two forecasts'][count]));
    const sourceLink = note.querySelector('a');
    assert.equal(sourceLink.textContent, max.toFixed(3) + ' J/m² for ' + largest);
    assert.equal(sourceLink.href, source + '#L' + start + '-L' + (start + 5));
    const guides = document.querySelectorAll(`line[data-symbol="${sym}"]`);
    assert.equal(guides.length, 4);
    for (const [i, line] of guides.entries()) {
      const [x, y] = pairs[i][1];
      const values = ['x1', 'x2', 'y1', 'y2'].map(k => line.getAttribute(k));
      assert.deepEqual(values, [178 + x * 200, 178 + x * 200, 260 - x * 200, 260 - y * 200].map(v => v.toFixed(2)));
    }
  }
  assert.equal(seen.size, 9);
});

test('both entry points reach the two contrasting examples and the distinct correction', () => {
  for (const page of ['results', 'articles/a-smooth-environment-resolved-error-field']) {
    const { document: entry } = new JSDOM(read('public/' + page + '/index.html')).window;
    for (const id of ['silver', 'platinum', 'correction']) {
      assert.ok(entry.querySelector(`a[href="${path}#${id}"]`));
      assert.ok(document.getElementById(id));
    }
  }
});

test('return visits load the matching study styles and behavior, even with a warm cache', () => {
  // An edge can cache the previous file even under a fresh query string.
  const css = read('public/assets/copper/study.css');
  const version = createHash('sha256').update(css).digest('hex').slice(0, 16);
  const key = '/assets/copper/study-' + version + '.css';
  const sheets = [...document.querySelectorAll('link[rel=stylesheet]')].map(link => link.getAttribute('href'));
  assert.deepEqual(sheets.filter(href => href.startsWith('/assets/copper/study')), [key + '?v=' + version]);
  assert.equal(read('public' + key), css);
  const assets = document.querySelectorAll('script[src], link[rel=stylesheet]');
  assert.ok(assets.length >= 4);
  for (const asset of assets) {
    const url = new URL(asset.getAttribute('src') || asset.getAttribute('href'), 'https://lupine.science');
    const hash = createHash('sha256').update(read('public' + url.pathname)).digest('hex').slice(0, 16);
    assert.equal(url.searchParams.get('v'), hash, url.pathname);
  }
});
