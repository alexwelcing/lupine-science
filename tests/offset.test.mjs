import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';
import * as geometry from '../public/offset/geometry.js';

const file = name => new URL('../' + name, import.meta.url);
const read = name => readFileSync(file(name), 'utf8');
const figure = JSON.parse(read('data/figure-4.json'));
const html = read('public/index.html');
const {document} = new JSDOM(html).window;
const signed = number => (number < 0 ? '−' : '+') + Math.abs(number).toFixed(5);
const models = { chgnet:'CHGNet', 'mace-mp-medium':'MACE-MP-0 medium' };
const elements = { Ag:'Silver', Al:'Aluminium', Au:'Gold', Ca:'Calcium', Cu:'Copper', Ni:'Nickel', Pd:'Palladium', Pt:'Platinum', Sr:'Strontium' };
const metals = [...new Set(figure.cells.map(row => row[1]))];
const pair = (model, metal) => figure.cells.find(([id, symbol]) => id === model && symbol === metal);

test('offset entry reproduces from the checked-in Figure 4 projection', () => {
  execFileSync(process.execPath, [file('scripts/build-marketing.mjs').pathname, '--check']);
  assert.equal(figure.source, 'https://github.com/alexwelcing/lupine-rhizo/blob/fea2af7c89a5ea77d8c067414ae96be1f3949e47/paper/figures/envfield/figures_manifest.json');
  assert.equal(figure.blob, 'd87f4a67f9a9537403b85535d57d8293dc1a1144');
  assert.equal(figure.path, 'artifacts[figure=fig4_environment_field].stats.per_cell');
  assert.ok(document.querySelector('#study a[href="' + figure.source + '"]'));
  assert.deepEqual(figure.columns, ['model', 'material', 'predicted_gamma110_error_j_m2', 'actual_gamma110_error_j_m2']);
  const names = ['chgnet', 'mace-mp-small', 'mace-mp-medium', 'mace-mpa-0-medium'];
  const rows = Array.from(document.querySelectorAll('#values tbody tr'));
  assert.equal(rows.length, 9);
  assert.deepEqual(metals, Object.keys(elements));
  assert.equal(figure.cells.length, 36);
  const pairs = [];
  for (const row of rows) {
    assert.equal(row.cells.length, 5);
    names.forEach((model, i) => {
      const cell = row.cells[i + 1];
      const {series, forecast, error} = cell.dataset;
      assert.equal(series, model);
      pairs.push([model, row.cells[0].textContent, Number(forecast), Number(error),
        cell.querySelector('span').textContent, cell.querySelector('b').textContent]);
    });
  }
  assert.deepEqual(pairs.sort(), figure.cells.map(([model,metal,f,e]) => [model, metal, f, e, signed(f), signed(e)]).sort());
});

function near(actual, expected) {
  assert.ok(Math.abs(actual - expected) < 1e-9, `${actual} should be near ${expected}`);
}

// Recover the physical units from the projected SVG, independently of the
// renderer. A reversed sign, transposed column or early rounding must fail.
function checkSection({rx, ry, cy}, value, tilt) {
  const angle = tilt * Math.PI / 180;
  const height = -cy / Math.cos(angle);
  near(height * 0.60 / 460, value);
  near(Math.hypot(rx, height), 460);
  near(ry, Math.abs(rx * Math.sin(angle)));
  assert.ok(rx >= 0 && ry >= 0);
}

test('cross-sections retain signed heights under tilt and core area encodes absolute residual', () => {
  for (const id of Object.keys(models)) {
    for (const metal of metals) {
      const [, , forecast, error] = pair(id, metal);
      for (const tilt of [-60, 0, 18, 55]) {
        checkSection(geometry.section(error, tilt), error, tilt);
        checkSection(geometry.section(forecast, tilt), forecast, tilt);
      }
      const core = geometry.coreRadius(error, forecast);
      near((core / 460) ** 2 * 0.35, Math.abs(error - forecast));
      assert.equal(core, geometry.coreRadius(forecast, error));
    }
  }
  checkSection(geometry.section(0.60, 0), 0.60, 0);
  checkSection(geometry.section(-0.60, 0), -0.60, 0);
  assert.equal(geometry.coreRadius(0, 0), 0);
  assert.equal(geometry.coreRadius(0, 0.35), 460);
  for (const value of [NaN, -0.61, 0.61]) assert.throws(() => geometry.section(value, 18), RangeError);
  for (const tilt of [NaN, -90, 90]) assert.throws(() => geometry.section(0, tilt), RangeError);
  for (const value of [NaN, -0.36, 0.36]) assert.throws(() => geometry.coreRadius(0, value), RangeError);
});

function attribute(node, name) {
  const value = node.getAttribute(name);
  assert.ok(value?.trim(), `Missing ${name} on ${node.outerHTML}`);
  return Number(value);
}

function checkSpheres(page, metal, announced = false, tilt = 18) {
  assert.equal(page.querySelector('#symbol').textContent, metal);
  const name = elements[metal];
  assert.equal(page.querySelector('#element-name').textContent, name);
  assert.ok(page.querySelector('#film').getAttribute('aria-label').includes(name + ' (110)'));
  const status = page.querySelector('#status').textContent;
  if (announced) assert.ok(status.includes(name + ' (110)'));
  for (const [id, label] of Object.entries(models)) {
    const [, , forecast, error] = pair(id, metal);
    const sphere = page.querySelector('[data-model="' + id + '"]');
    assert.equal(sphere.querySelector('h2').textContent, label);
    for (const [className, value] of [['horizon', 0], ['axis', error], ['estimate', forecast]]) {
      const section = sphere.querySelector('ellipse.' + className);
      checkSection({
        rx:attribute(section, 'rx'), ry:attribute(section, 'ry'), cy:attribute(section, 'cy'),
      }, value, tilt);
    }
    const core = attribute(sphere.querySelector('circle.core'), 'r');
    assert.ok(core >= 0 && core <= 460);
    near((core / 460) ** 2 * 0.35, Math.abs(error - forecast));
    assert.ok(sphere.querySelector('.number').textContent.includes(signed(error) + ' J/m²'));
    assert.ok(sphere.querySelector('.forecast').textContent.includes(signed(forecast) + ' J/m²'));
    assert.equal(sphere.querySelector('.notes .residual').textContent.trim(), signed(error - forecast) + ' J/m²');
    if (announced) {
      const text = 'Error ' + signed(error) + ' · Forecast ' + signed(forecast) + ' · Residual ' + signed(error - forecast) + ' J/m²';
      assert.ok(status.includes(label + '. ' + text));
    }
  }
}

test('the no-script Copper pair includes both projections and signed residuals', () => {
  checkSpheres(document, 'Cu');
  assert.equal(document.querySelectorAll('#film [data-model]').length, 2);
  for (const id of Object.keys(models)) {
    const sphere = document.querySelector('[data-model="' + id + '"]');
    assert.equal(sphere.querySelector('.glass').disabled, true);
    assert.equal(sphere.querySelector('.notes').hidden, true);
  }
});

test('the static path keeps the copper residuals, evidence, company and contact available', () => {
  const links = Array.from(document.querySelectorAll('header a, a.static'), a => a.getAttribute('href'));
  for (const target of ['#company', '#study', '/contact/', '#arithmetic']) assert.ok(links.includes(target));
  assert.ok(document.querySelector('#company a[href="/approach/#ai-assisted-work"]'));
  assert.equal(document.querySelector('a.static').hidden, false);
  for (const id of ['prev', 'next', 'motion', 'explain', 'expand', 'guide', 'camera']) {
    assert.equal(document.getElementById(id).hidden, true);
  }
  assert.equal(document.querySelector('#instrument input[type="range"], #subtract'), null);
  assert.match(document.querySelector('#reference').textContent, /model − approximate DFT-PBE reference/i);
  assert.match(document.querySelector('#reference').textContent, /conceptual spheres.*not physical measurements/i);
  assert.match(document.querySelector('#illustration').textContent, /model error.*forecast.*miss/i);
  assert.match(document.querySelector('#scope').textContent, /model error − forecast/i);
  assert.match(document.querySelector('#film').textContent, /no corrected simulation/i);
  assert.ok(document.querySelector('.notes a[href="#experiment"]'));
  assert.ok(document.querySelector('.notes a[href="#study"]'));
  assert.ok(document.querySelector('#status[role="status"][aria-atomic="true"]'));
  const equations = document.querySelector('.equations').textContent;
  assert.match(equations, /residual.*model error − forecast/i);
  assert.match(equations, /neither.*physical measurement/i);
  assert.match(equations, /CHGNet −0.43645 − \(−0.39544\) = −0.04101 J\/m²/);
  assert.match(equations, /MACE-MP-0 medium \+0.00602 − \(\+0.04787\) = −0.04185 J\/m²/);
  const study = document.querySelector('#study').textContent;
  for (const phrase of ['three signed errors', '(100) and (111)', 'vacancy formation', 'withheld the (110)',
    '0.906', '0.82–0.96', '0.44', 'three of the four models', 'p = 0.10', 'proxy model', '9.1% to 16.9%']) {
    assert.ok(study.includes(phrase), phrase);
  }
  assert.match(study, /MACE-MP-0 medium.*0\.47.*0\.10.*n = 9/);
  assert.match(study, /not (?:yet )?peer-reviewed.*independently reproduced/i);
  assert.match(document.querySelector('#correction-scope').textContent,
    /CHGNet.*energy-only.*9\.7%.*1\.5%.*28\.0%.*13\.7%.*proxy.*20.*unchanged.*No tested correction/);
  for (const href of ['/copper/#evidence', '/articles/a-smooth-environment-resolved-error-field/', '/articles/a-smooth-environment-resolved-error-field/fig4.png']) {
    assert.ok(document.querySelector('#study a[href="' + href + '"]'));
  }
  for (const anchor of ['chgnet-energy-correction','alloy-correction','ambiguity-triage-547']) {
    assert.ok(document.querySelector('#experiment a[href="/results/#' + anchor + '"]'));
  }
});

test('without canvas all 18 pairs update the cuts, core and spoken readouts, including wraparound', t => {
  const { window } = new JSDOM(html, {runScripts:'outside-only', pretendToBeVisual:true});
  t.after(() => window.close());
  const page = window.document;
  window.matchMedia = () => ({matches:true, addEventListener() {}});
  window.HTMLCanvasElement.prototype.getContext = () => null;
  // jsdom's outside-only eval does not load ES modules. Bind the real
  // geometry module to the browser script's named imports in this fixture.
  window.geometry = geometry;
  const script = read('public/offset/offset.js').replace(
    /import\s+(\{[^}]+\})\s+from\s+['"]\.\/geometry\.js['"];?/, 'const $1 = window.geometry;');
  window.eval(script);
  const click = id => page.getElementById(id).click();
  assert.equal(page.querySelector('#motion').hidden, true);
  for (const id of ['prev', 'next', 'camera']) assert.equal(page.getElementById(id).hidden, false);
  checkSpheres(page, 'Cu');
  for (let i = 1; i <= metals.length; i++) {
    click('next');
    const metal = metals[(metals.indexOf('Cu') + i) % metals.length];
    checkSpheres(page, metal, true);
    click('tilt-right');
    const tilt = Number(page.querySelector('#instrument').dataset.tilt);
    assert.ok(tilt > 18);
    checkSpheres(page, metal, false, tilt);
    click('reset');
    checkSpheres(page, metal);
  }
  for (let i = 0; i <= metals.indexOf('Cu'); i++) click('prev');
  checkSpheres(page, metals.at(-1), true);
});
