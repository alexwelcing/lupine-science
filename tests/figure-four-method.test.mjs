import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { JSDOM } from 'jsdom';

const read = f => readFileSync(new URL('../' + f, import.meta.url), 'utf8');
const path = '/articles/a-smooth-environment-resolved-error-field/';
const doc = new JSDOM(read('public' + path + 'index.html')).window.document;
const log = new JSDOM(read('public/corrections/index.html')).window.document;
const pin = 'https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/';
const forecast = 'paper/figures/envfield/common.py#L354-L394';
const calculator = 'python/lupine_distill/statics/envfield.py#L1-L12';
const link = (el, file) => el.querySelector('a[href="' + pin + file + '"]');

test('the Figure 4 surface forecast uses the line and adds the vacancy-derived layer', () => {
  const summary = link(doc, forecast).closest('li');
  assert.match(summary.textContent, /straight line.*seven neighbors.*eleven-neighbor.*vacancy/);
  assert.doesNotMatch(summary.textContent, /cubic/);
  const data = link(doc, 'data/y_matrix_runs/analysis/statistical_hardening.json#L12-L237').closest('p');
  const equation = data.previousElementSibling.textContent;
  assert.ok(equation.includes('Δε(c)'));
  assert.ok(equation.includes('Δε(7) = 2Δε(8) − Δε(9)'));
  assert.match(equation, /vacancy formation error by twelve gives Δε\(11\)/);
  assert.match(data.textContent, /added Δε\(7\) and Δε\(11\).*surface area.*model minus DFT/);
  assert.match(data.textContent, /36 forecast and error pairs.*0\.906.*0\.44.*Three of the four models/);
  assert.doesNotMatch(doc.body.textContent, /Δε©|fit a per-\(model, material\) cubic field/);
});

test('the signed 36-pair record reproduces the displayed correlation and median residuals', () => {
  const { metals } = JSON.parse(read('data/copper-study.json'));
  const pairs = Object.values(metals).flatMap(metal => Object.values(metal));
  assert.equal(pairs.length, 36);
  const sum = fn => pairs.reduce((s, [x, y]) => s + fn(x, y), 0);
  const mx = sum(x => x) / pairs.length, my = sum((x, y) => y) / pairs.length;
  const r = sum((x, y) => (x - mx) * (y - my)) /
    Math.sqrt(sum(x => (x - mx) ** 2) * sum((x, y) => (y - my) ** 2));
  assert.ok(Math.abs(r - .9064101487476575) < 1e-14);
  const ordered = fn => pairs.map(([x, y]) => Math.abs(fn(x, y))).sort((a, b) => a - b);
  const median = list => ((list[17] + list[18]) / 2).toFixed(3);
  const result = link(doc, forecast).closest('li').nextElementSibling.textContent;
  assert.ok(result.includes('r = ' + r.toFixed(3)));
  for (const errors of [ordered((x, y) => y - x), ordered((x, y) => y)]) {
    assert.ok(result.includes(median(errors) + ' J/m²'));
  }
});

test('the cubic is attached to the two-metal CHGNet run and the correction is documented both ways', () => {
  const run = link(doc, 'data/y_matrix_runs/envfield_experiment/report.json#L4-L87').closest('li');
  assert.match(run.textContent, /Figure 5.*separate CHGNet run.*cubic.*9\.7 % to 1\.5 % for nickel.*28\.0 % to 13\.7 % for copper/);
  const method = link(doc, calculator).closest('p');
  assert.match(method.textContent, /cubic through four points.*8, 9, 11 and 12 neighbors.*zero error at 12/);
  assert.ok(link(method, 'archive/2026-07-01/python/scripts/envfield_experiment.py#L78-L116'));
  const id = 'figure-4-forecast';
  assert.ok(doc.querySelector('a[href="/corrections/#' + id + '"]'));
  const entry = log.getElementById(id).nextElementSibling;
  assert.ok(entry.querySelector('a[href="' + path + '"]'));
  assert.ok(link(entry, forecast));
  assert.ok(link(entry, calculator));
  assert.match(entry.textContent, /plotted values are unchanged/);
  assert.ok(entry.querySelector('time[datetime="2026-12-29"]'));
  assert.ok(doc.querySelector('time[datetime="2026-07-02"]'));
  assert.ok(doc.querySelector('time[datetime="2026-12-29"]'));
});
