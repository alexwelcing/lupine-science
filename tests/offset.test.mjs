import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';

const file = name => new URL('../' + name, import.meta.url);
const read = name => readFileSync(file(name), 'utf8');
const figure = JSON.parse(read('data/figure-4.json'));
const html = read('public/index.html');
const {document} = new JSDOM(html).window;
const signed = number => (number < 0 ? '−' : '+') + Math.abs(number).toFixed(5);
const models = { chgnet:'CHGNet', 'mace-mp-medium':'MACE-MP-0 medium' };
const metals = [...new Set(figure.cells.map(row => row[1]))];
const pair = (model, metal) => figure.cells.find(([id, symbol]) => id === model && symbol === metal);
const tilt = error => 'rotate(' + -150 * error + ')';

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
  assert.equal(metals.length, 9);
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

function checkSpheres(page, metal, announced = false) {
  assert.equal(page.querySelector('#metal').value, metal);
  assert.equal(page.querySelector('#symbol').textContent, metal);
  const name = page.querySelector('#metal').selectedOptions[0].textContent;
  assert.equal(page.querySelector('#element-name').textContent, name);
  assert.equal(page.querySelector('#chosen').textContent, name);
  assert.ok(page.querySelector('#film').getAttribute('aria-label').includes(name + ' (110)'));
  const status = page.querySelector('#status').textContent;
  if (announced) assert.ok(status.includes(name + ' (110)'));
  for (const [id, label] of Object.entries(models)) {
    const [, , forecast, error] = pair(id, metal);
    const sphere = page.querySelector('[data-model="' + id + '"]');
    assert.equal(sphere.querySelector('h2').textContent, label);
    assert.equal(sphere.querySelector('.axis').getAttribute('transform'), tilt(error));
    assert.equal(sphere.querySelector('.estimate').getAttribute('transform'), tilt(forecast));
    assert.equal(sphere.querySelector('img').style.transform, 'rotate(' + -150 * error + 'deg)');
    assert.ok(sphere.querySelector('.number').textContent.includes(signed(error) + ' J/m²'));
    assert.ok(sphere.querySelector('.forecast').textContent.includes(signed(forecast) + ' J/m²'));
    if (announced) {
      const text = 'Error ' + signed(error) + ' · Forecast ' + signed(forecast) + ' · Residual ' + signed(error - forecast) + ' J/m²';
      const reading = page.querySelector('[data-reading="' + id + '"]');
      assert.equal(reading.querySelector('h3').textContent, label);
      assert.equal(reading.querySelector('p').textContent, text);
      assert.ok(status.includes(label + '. ' + text));
    }
  }
}

test('static copper dials and all eighteen tracks use the full-precision signed errors', () => {
  checkSpheres(document, 'Cu');
  assert.equal(document.querySelectorAll('#film [data-model]').length, 2);
  for (const id of Object.keys(models)) {
    const sphere = document.querySelector('[data-model="' + id + '"]');
    assert.equal(sphere.querySelector('.glass').disabled, true);
    assert.equal(sphere.querySelectorAll('.tracks ellipse').length, 9);
    for (const metal of metals) {
      const ring = sphere.querySelector('.tracks ellipse[data-metal="' + metal + '"]');
      assert.equal(ring.getAttribute('transform'), tilt(pair(id, metal)[3]));
      assert.equal(ring.getAttribute('rx'), '444');
      assert.equal(ring.getAttribute('ry'), '138');
    }
  }
});

test('the static path keeps the copper residuals, evidence, company and contact available', () => {
  const links = Array.from(document.querySelectorAll('header a, a.static'), a => a.getAttribute('href'));
  for (const target of ['#company', '#study', '/contact/', '#arithmetic']) assert.ok(links.includes(target));
  assert.ok(document.querySelector('#company a[href="/approach/#ai-assisted-work"]'));
  assert.equal(document.querySelector('a.static').hidden, false);
  for (const id of ['prev', 'metal', 'next', 'motion', 'explain', 'expand']) {
    assert.equal(document.getElementById(id).hidden, true);
  }
  assert.equal(document.querySelector('#instrument input[type="range"], #subtract'), null);
  assert.match(document.querySelector('#reference').textContent, /model − approximate DFT-PBE reference/i);
  assert.match(document.querySelector('#illustration').textContent, /spheres.*model error.*forecast/i);
  assert.match(document.querySelector('#scope').textContent, /model error − forecast.*no corrected simulation/i);
  assert.ok(document.querySelector('#guide a[href="#experiment"]'));
  assert.ok(document.querySelector('#guide a[href="#study"]'));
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

test('without canvas each metal updates both dials, guide and spoken residuals, including wraparound', t => {
  const { window } = new JSDOM(html, {runScripts:'outside-only'});
  t.after(() => window.close());
  const page = window.document;
  window.matchMedia = () => ({matches:true});
  window.HTMLCanvasElement.prototype.getContext = () => null;
  window.eval(read('public/offset/offset.js'));
  const picker = page.querySelector('#metal');
  assert.deepEqual(Array.from(picker.options, option => option.value), metals);
  assert.equal(page.querySelector('#motion').hidden, true);
  for (const id of ['prev', 'metal', 'next']) assert.equal(page.getElementById(id).hidden, false);
  checkSpheres(page, 'Cu');
  for (const metal of metals) {
    picker.value = metal;
    picker.dispatchEvent(new window.Event('change'));
    checkSpheres(page, metal, true);
  }
  page.querySelector('#next').click();
  checkSpheres(page, metals[0], true);
  page.querySelector('#prev').click();
  checkSpheres(page, metals.at(-1), true);
});
