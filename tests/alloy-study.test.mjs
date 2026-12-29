import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const read = file => readFileSync(new URL('../public/' + file, import.meta.url), 'utf8');
const kit = 'data/alloy-lattice-v1/';
const study = 'studies/alloy-lattice/';
const page = new JSDOM(read(study + 'index.html')).window.document;
const home = new JSDOM(read('index.html')).window.document;
const lines = read(kit + 'points.csv').trim().split('\n');
const frozen = '7bb1684d64dd654eb5e7996e0189f956217203ab';
const models = Object.keys(JSON.parse(read(kit + 'summary.json')).calculator_versions);
const refs = ['VASP', 'OpenMX'];
const alloys = ['CoNi', 'CrCoNi', 'CrFeCoNi'];
const sign = d => (d < 0 ? '−' : '+') + Math.abs(d).toFixed(3) + ' mÅ';

test('alloy study links the unmodified records from the cited Rhizo edition', () => {
  const digests = {
    'points.csv': '323f35686f700af4e064d1457dfa0944cb31366edda3f82e9ac5b894c7ebea0c',
    'steps.csv': '8b793d4a63ccecfb0dfc481cd3bf7a0af0de71dae29c2524e456748bbb13ae8a',
    'references.json': '02080b909d8cc2aed7ddc0bfe6350b630e724c9932d8c362ff34f4358226c9ad',
    'motifs.csv': '9d788e3d6c338440eef7ea640f36ddadbff6d162461cef2e20a70b9e8012d2a0',
    'summary.json': '6b9aef5668513330b17b01e5535f711dd40a308b75caa85a823ea31e015617ff',
    'comparison.svg': 'bc75465000fb1bc4ee109b2490805e6e021c30361e859113522b7fa9c52d75a6'
  };
  for (const [file, hash] of Object.entries(digests)) {
    assert.equal(createHash('sha256').update(read(kit + file)).digest('hex'), hash);
    assert.ok(page.querySelector('#sources a[href="/' + kit + file + '"]'));
  }
  assert.ok(read(kit + 'CREDITS.txt').includes(frozen));
  assert.ok(home.querySelector('#alloys a[href="/' + study + '"]'));
  assert.ok(read('sitemap.xml').includes('https://lupine.science/' + study));
  assert.ok(read('llms.txt').includes('https://lupine.science/' + study));
  for (const doc of [home, page]) {
    for (const asset of doc.querySelectorAll('[href^="/assets/alloy/"], [src^="/assets/alloy/"]')) {
      const [file, version] = (asset.src || asset.href).slice(1).split('?v=');
      assert.equal(version, createHash('sha256').update(read(file)).digest('hex').slice(0, 16));
    }
  }
});

test('both paths to the offline checks retain the original pinned replay', () => {
  const research = new JSDOM(read('research/index.html')).window.document;
  for (const section of [page.querySelector('#sources'), research.querySelector('#alloys')]) {
    assert.ok(section.querySelector('a[href="https://library.lupine.science/evidence/#fcc-alloy-01"]'));
    assert.ok(section.querySelector(`a[href="https://github.com/alexwelcing/lupine-rhizo/tree/${frozen}/replication/alloy-lattice"]`));
  }
});

test('all model pairs plot the same units, scale, whiskers, deltas and inspectable source rows', () => {
  const reference = JSON.parse(read(kit + 'references.json')).shiihara.rows;
  const rising = [[], []];
  assert.equal(page.querySelectorAll('.model-pair').length, 4);
  assert.equal(page.querySelectorAll('.trace').length, 8);
  for (const model of models) {
    const panel = page.getElementById(model);
    for (const [i, ref] of refs.entries()) {
      const chart = panel.querySelector('.trace.' + ref.toLowerCase());
      const rows = panel.querySelectorAll('tbody')[i].rows;
      const gaps = alloys.map((alloy, a) => {
        const idx = lines.findIndex(line => line.startsWith([ref, model, alloy, ''].join(',')));
        assert.ok(idx > 0);
        const [, , , prediction, mean, , , gap, low, high] = lines[idx].split(',').map(Number);
        const external = reference[alloy];
        const radius = Math.sqrt(external[i * 2 + 1]) * 1000 + .5;
        assert.equal(mean, external[i * 2]);
        assert.ok(Math.abs(Math.abs(prediction - mean) * 1000 - gap) < 1e-6);
        assert.ok(Math.abs(low - Math.max(0, gap - radius)) < 1e-8);
        assert.ok(Math.abs(high - gap - radius) < 1e-8);
        const y = value => (202 - value * 3.4).toFixed(2);
        const point = chart.querySelectorAll('circle')[a];
        assert.equal(point.getAttribute('cy'), y(gap));
        assert.equal(point.nextElementSibling.textContent, gap.toFixed(1));
        assert.equal(point.previousElementSibling.getAttribute('d'), 'M-7 ' + y(high) + 'h14M0 ' + y(high) + 'V' + y(low) + 'M-7 ' + y(low) + 'h14');
        assert.deepEqual([...rows[a].cells].map(td => td.textContent), [alloy, prediction.toFixed(6), mean.toFixed(3), gap.toFixed(3)]);
        assert.equal(rows[a].querySelector('a').href, 'https://github.com/alexwelcing/lupine-rhizo/blob/' + frozen + '/replication/alloy-lattice/points.csv#L' + (idx + 1));
        return gap;
      });
      const steps = [gaps[1] - gaps[0], gaps[2] - gaps[1]];
      if (steps.every(n => n > 0)) rising[i].push(model);
      assert.deepEqual([...chart.querySelectorAll('.steps strong')].map(el => el.textContent), steps.map(sign));
      if (model === 'mace-mpa-0-medium') {
        for (const doc of [home, page]) {
          const output = doc.querySelector('.gap-reading.' + ref.toLowerCase());
          assert.equal(output.querySelector('strong').textContent, sign(steps[1]));
          assert.deepEqual([...output.querySelectorAll('span')].map(el => el.textContent), gaps.map(g => g.toFixed(3)));
        }
      }
    }
  }
  assert.deepEqual(rising, [['mace-mpa-0-medium'], ['chgnet', 'mace-mp-small', 'mace-mp-medium']]);
  assert.deepEqual([...page.querySelectorAll('.counts strong')].map(el => el.textContent), ['1/4', '3/4', '0/4']);
});

test('the companion illustration separates composition and local order from predictions', () => {
  for (const [name, species] of [['series', [2, 3, 4]], ['order', [2, 2]]]) {
    const svg = new JSDOM(read('assets/alloy/' + name + '.svg'), { contentType: 'image/svg+xml' }).window.document;
    const cells = svg.querySelectorAll('g');
    assert.equal(cells.length, species.length);
    for (const [i, group] of cells.entries()) {
      const atoms = [...group.querySelectorAll('circle')].map(el => el.getAttribute('fill'));
      assert.equal(atoms.length, 108);
      assert.equal(new Set(atoms).size, species[i]);
      for (const atom of new Set(atoms)) assert.equal(atoms.filter(a => a === atom).length, 108 / species[i]);
    }
  }
  const order = page.querySelector('#order').textContent;
  for (const text of ['13 patterns', '2 patterns', '332/648', '432/648', 'no model or DFT prediction']) assert.ok(order.includes(text));
  const methods = page.querySelector('#methods').textContent;
  for (const text of ['108-site', '60-site', 'assumed equal fractions', 'confidence intervals', 'XRD separate from DFT', 'no experimental validation']) {
    assert.ok(methods.includes(text), text);
  }
});

test('both study entries offer matched geometry beside the illustration, separate from the replay', () => {
  for (const doc of [page, new JSDOM(read(study + 'openmx/index.html')).window.document]) {
    assert.ok(doc.querySelector('.alloy-intro nav a[href="#order"]'));
    const order = doc.getElementById('order');
    assert.ok(order.querySelector('a[href="/' + kit + 'motifs.csv"]'));
    assert.match(order.textContent, /108 ideal sites/);
    assert.match(order.textContent, /cannot establish the original coordinates or force errors/);
    const viewer = order.querySelector('figcaption > a');
    assert.equal(viewer.href, 'https://lupi.live/?sample=fcc-alloy-01');
    assert.match(viewer.textContent, /Inspect both cells in Lupi/);
    assert.deepEqual([...order.querySelectorAll('figcaption noscript a')].map(link => link.href),
      ['random', 'layered'].map(name => 'https://lupi.live/gallery/research/fcc-alloy-01/fcc_alloy_01_' + name + '.xyz'));
    assert.equal(doc.querySelectorAll(':is(#models, #sources) a[href^="https://lupi.live/"]').length, 0);
  }
});

test('the static OpenMX entry differs only in its native default and indexing policy', () => {
  const route = '/' + study + 'openmx/';
  const alternate = read(study + 'openmx/index.html');
  assert.ok(home.querySelector(`noscript a[href="${route}"]`));
  assert.ok(home.querySelector(`noscript a[href="${route}#sources"]`));
  assert.ok(!read('sitemap.xml').includes(route));
  assert.equal(alternate.replace('  <meta name="robots" content="noindex,follow">\n', '')
    .replace('value="VASP">', 'value="VASP" checked>')
    .replace('value="OpenMX" checked>', 'value="OpenMX">'), read(study + 'index.html'));
});
