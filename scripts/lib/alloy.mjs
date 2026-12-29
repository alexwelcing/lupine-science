import { readFileSync } from 'node:fs';
import { assetVersion } from './asset-version.mjs';

export const edition = '7bb1684d64dd654eb5e7996e0189f956217203ab';
export const origin = 'https://github.com/alexwelcing/lupine-rhizo/';
export const study = '/studies/alloy-lattice/';
export const records = '/data/alloy-lattice-v1/';
export const refs = ['VASP', 'OpenMX'];
export const alloys = ['CoNi', 'CrCoNi', 'CrFeCoNi'];
export const models = {
  'mace-mpa-0-medium': 'MACE-MPA-0 medium',
  'chgnet': 'CHGNet',
  'mace-mp-small': 'MACE-MP small',
  'mace-mp-medium': 'MACE-MP medium'
};
export const featured = 'mace-mpa-0-medium';
const local = path => new URL('../../public' + path, import.meta.url);
export const asset = path => path + '?v=' + assetVersion(local(path));
const read = name => readFileSync(local(records + name), 'utf8');
export const summary = JSON.parse(read('summary.json'));

// These frozen CSVs contain only simple identifiers and numeric fields.
// Reject schema drift instead of parsing quoted fields as numbers.
function rows(file) {
  const [title, ...lines] = read(file).trim().split(/\r?\n/);
  const fields = title.split(',');
  return lines.map(line => {
    const values = line.split(',');
    if (values.length !== fields.length || line.includes('"')) throw new Error('Unexpected columns in ' + file);
    return Object.fromEntries(fields.map((f, i) => [f, values[i]]));
  });
}
const points = rows('points.csv');
const steps = rows('steps.csv');
export const motifs = rows('motifs.csv');
function one(list, match) {
  const result = list.filter(row => Object.keys(match).every(k => row[k] === match[k]));
  if (result.length !== 1) throw new Error('Expected one record for ' + JSON.stringify(match));
  return result[0];
}
export function series(model, reference) {
  const values = alloys.map(alloy => one(points, { reference, model, alloy }));
  const changes = alloys.slice(1).map((later, i) => one(steps, { reference, model, earlier: alloys[i], later }));
  return { values, changes };
}
export function number(value, digits = 3) {
  if (!Number.isFinite(Number(value))) throw new Error('Missing alloy value');
  return Number(value).toFixed(digits);
}
export const signed = value => (value < 0 ? '−' : '+') + number(Math.abs(value));

function choices(initial) {
  return `<div class="alloy-choices">
          ${refs.map(ref => `<label><input type="radio" name="alloy-reference" value="${ref}"${ref === initial ? ' checked' : ''}>${ref}</label>`).join('\n          ')}
        </div>`;
}

export function renderAlloyPlate(initial = 'VASP') {
  const readings = refs.map(ref => {
    const { values, changes } = series(featured, ref);
    const label = values.map(row => row.alloy + ' ' + number(row.gap_mA) + ' mÅ').join(', ');
    const gaps = values.map(row => `<span data-alloy="${row.alloy}">${number(row.gap_mA)}</span>`).join('');
    return `          <div class="gap-reading ${ref.toLowerCase()}">
            <div class="gap-values" role="img" aria-label="${ref} absolute gaps. ${label}.">${gaps}</div>
            <p class="gap-delta">CrCoNi → CrFeCoNi <strong>${signed(changes[1].change_mA)} mÅ</strong></p>
          </div>`;
  });
  return `    <figure class="alloy-plate">
      <figcaption>${models[featured]} <span>Absolute lattice gap · mÅ</span></figcaption>
      <fieldset>
        <legend>DFT reference</legend>
        ${choices(initial)}
        <img src="${asset('/assets/alloy/series.svg')}" loading="lazy" fetchpriority="low" width="900" height="272" alt="Illustrated companion cells, each with 108 ideal sites. These show composition, not the relaxed model geometries.">
        <div class="gap-labels">${alloys.map(name => `<span>${name}</span>`).join('')}</div>
        <div class="gap-output" aria-live="polite" aria-atomic="true">
${readings.join('\n')}
        </div>
      </fieldset>
    </figure>`;
}

export function renderAlloyGuide() {
  const compare = 'Compare models';
  const counts = refs.map(ref => summary[ref].both_steps_increase.length);
  return `  <section class="beneath alloy-lead" id="alloys" aria-labelledby="alloy-title">
    <div class="alloy-intro">
      <p class="folio">Alloys</p>
      <h2 id="alloy-title">More elements, <em>larger gaps?</em></h2>
      <p>Across three alloys, lattice gaps grew at both steps for ${counts[0]} of 4 models against VASP, ${counts[1]} against OpenMX. None did both. Chemistry and cells differ.</p>
      <a class="alloy-link" href="${study}">${compare}</a>
      <a class="alloy-link" href="${study}#sources">Sources</a>
      <noscript>
        <a class="alloy-link" href="${study}openmx/">${compare}</a>
        <a class="alloy-link" href="${study}openmx/#sources">Sources</a>
      </noscript>
      <a class="alloy-check" href="https://library.lupine.science/evidence/#fcc-alloy-01" aria-label="Verify counts in the Lupine Library">Verify counts</a>
    </div>
${renderAlloyPlate()}
  </section>`;
}
