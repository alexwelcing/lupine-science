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

test('offset entry reproduces from the checked-in Figure 4 projection', () => {
  execFileSync(process.execPath, [file('scripts/build-marketing.mjs').pathname, '--check']);
  assert.equal(document.querySelector('a[href^="https://github.com/"]').href, figure.source);
  assert.deepEqual(figure.columns.slice(-2), ['predicted_gamma110_error_j_m2', 'actual_gamma110_error_j_m2']);
  const names = ['chgnet', 'mace-mp-small', 'mace-mp-medium', 'mace-mpa-0-medium'];
  const rows = Array.from(document.querySelectorAll('#values tbody tr'));
  assert.equal(rows.length, 9);
  const pairs = [];
  for (const row of rows) {
    assert.equal(row.cells.length, 5);
    names.forEach((model, i) => {
      const cell = row.cells[i + 1];
      pairs.push([model, row.cells[0].textContent, cell.querySelector('span').textContent, cell.querySelector('b').textContent]);
    });
  }
  assert.deepEqual(pairs.sort(), figure.cells.map(([model,metal,f,e]) => [model, metal, signed(f), signed(e)]).sort());
});

test('the static path gives both copper subtractions, evidence, company and contact up front', () => {
  const links = Array.from(document.querySelectorAll('header a, a.static'), a => a.getAttribute('href'));
  for (const target of ['#company', '#study', '/contact/', '#arithmetic']) assert.ok(links.includes(target));
  assert.ok(document.querySelector('#company a[href="/approach/#ai-assisted-work"]'));
  assert.equal(document.querySelector('a.static').hidden, false);
  assert.equal(document.querySelector('.action').hidden, true);
  assert.match(document.querySelector('#reference').textContent, /model − approximate DFT-PBE reference.*Neither is a physical measurement/);
  assert.match(document.querySelector('#illustration').textContent, /Conceptual discs/);
  const equations = document.querySelector('.equations').textContent;
  assert.match(equations, /Hypothetical arithmetic/);
  assert.match(equations, /CHGNet −0.43645 − \(−0.39544\) = −0.04101 J\/m²/);
  assert.match(equations, /MACE-MP-0 medium \+0.00602 − \(\+0.04787\) = −0.04185 J\/m²/);
  const study = document.querySelector('#study').textContent;
  for (const phrase of ['three signed errors', '(100) and (111)', 'vacancy formation', 'withheld the (110)',
    '0.906', '0.82–0.96', '0.44', 'three of the four models', 'p = 0.10', 'proxy model', '9.1% to 16.9%']) {
    assert.ok(study.includes(phrase), phrase);
  }
  for (const anchor of ['chgnet-energy-correction','alloy-correction','ambiguity-triage-547']) {
    assert.ok(document.querySelector('#experiment a[href="/results/#' + anchor + '"]'));
  }
});

test('all slider positions use the unrounded Cu values and disclose hypothetical subtraction even without canvas', () => {
  const { window } = new JSDOM(html, {runScripts:'outside-only'});
  const page = window.document;
  window.matchMedia = () => ({matches:true});
  window.HTMLCanvasElement.prototype.getContext = () => null;
  window.eval(read('public/offset/offset.js'));
  const range = page.querySelector('#scale');
  const records = ['chgnet','mace-mp-medium'].map(id => figure.cells.find(row => row[0] === id && row[1] === 'Cu'));
  assert.equal(page.querySelector('#motion').hidden, true);
  assert.equal(page.querySelector('.action').hidden, false);
  assert.match(page.querySelector('#scope').textContent, /Hypothetical arithmetic/);
  for (let i = 0; i <= 100; i++) {
    range.value = i;
    range.dispatchEvent(new window.Event('input'));
    const spoken = range.getAttribute('aria-valuetext');
    assert.ok(spoken.includes('Hypothetical subtraction, ' + i + ' percent'));
    if (i > 0 && i < 100) assert.match(page.querySelector('#key').textContent, /Hypothetical/);
    for (const [id, , forecast, error] of records) {
      const disc = page.querySelector('[data-model="' + id + '"]');
      const gap = error - i / 100 * forecast;
      assert.equal(disc.querySelector('.value').textContent, signed(gap));
      assert.ok(spoken.includes(signed(gap)));
      assert.ok(Math.abs(parseFloat(disc.style.getPropertyValue('--offset')) / 100 - gap) < 1e-12);
    }
  }
  page.querySelector('#subtract').click();
  assert.equal(range.value, '0');
  window.close();
});
