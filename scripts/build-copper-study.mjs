// Publish the original pairs in HTML so all 36 comparisons survive without JS.
// One scale across all metals. Negative signed errors are underestimates.
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import { publishInstruments } from './lib/immersive.mjs';
import { assetVersion } from './lib/asset-version.mjs';

const { metals, source: record } = JSON.parse(readFileSync(new URL('../data/copper-study.json', import.meta.url)));
const file = new URL('../public/studies/copper-110/index.html', import.meta.url);
const names = {
  Cu: 'Copper', Ag: 'Silver', Al: 'Aluminium', Au: 'Gold', Ca: 'Calcium',
  Ni: 'Nickel', Pd: 'Palladium', Pt: 'Platinum', Sr: 'Strontium'
};
function display(value) {
  if (!Number.isFinite(value) || value < -0.6 || value > 1.2) throw new RangeError('Point outside plot');
  return (value < 0 ? '−' : '+') + Math.abs(value).toFixed(3);
}
// Equal scales, from −0.6 to +1.2 in both directions, 200px per J/m².
const modelIds = {
  CHGNet: 'chgnet', 'MACE-MP-0 small': 'mace-mp-small',
  'MACE-MP-0 medium': 'mace-mp-medium', 'MACE-MPA-0': 'mace-mpa-0-medium'
};
const models = Object.keys(modelIds);
const points = [];
const inputs = [];
const panels = [];
// Each row in the pinned JSON spans six lines, ordered by model, then symbol.
const symbols = Object.keys(names).sort();
function recordFor(symbol, model) {
  const start = 14 + 6 * (models.indexOf(model) * symbols.length + symbols.indexOf(symbol));
  return { href: record + '#L' + start + '-L' + (start + 5), lines: start + '–' + (start + 5) };
}
const missScale = 0.4; // Same upper bound in J/m² for every metal.
const deviations = [];
for (const [symbol, name] of Object.entries(names)) {
  const slug = name.toLowerCase();
  const pairs = Object.entries(metals[symbol]);
  const flips = pairs.filter(([, [x, y]]) => Math.sign(x) !== Math.sign(y)).length;
  const direction = [
    'All four forecasts got the direction right.',
    'One forecast landed on the wrong side of zero.',
    'Two forecasts landed on the wrong side of zero.',
    'Three forecasts landed on the wrong side of zero.',
    'All four forecasts landed on the wrong side of zero.'
  ][flips];
  const [largestModel, gap] = pairs.map(([key, [x, y]]) => [key, Math.abs(y - x)])
    .sort((a, b) => b[1] - a[1])[0];
  inputs.push(`              <label><input type="radio" name="metal" value="${symbol}" aria-label="${symbol} ${name}"${symbol === 'Cu' ? ' checked' : ''}><span>${symbol}<small>${name}</small></span></label>`);
  const values = [];
  const rows = models.map(model => {
    const [forecast, computed] = metals[symbol][model];
    const miss = Math.abs(computed - forecast);
    if (miss > missScale) throw new RangeError('Miss outside comparison scale');
    const { href, lines } = recordFor(symbol, model);
    const x = (178 + forecast * 200).toFixed(2);
    const y = (260 - computed * 200).toFixed(2);
    deviations.push(`                <line data-symbol="${symbol}" x1="${x}" x2="${x}" y1="${(260 - forecast * 200).toFixed(2)}" y2="${y}"/>`);
    points.push(`              <circle data-symbol="${symbol}" cx="${x}" cy="${y}" r="4"/>`);
    values.push(`                <div>
                  <dt>${modelIds[model]} · lines ${lines}</dt>
                  <dd>Forecast <data value="${forecast}">${forecast}</data></dd>
                  <dd>Computed <data value="${computed}">${computed}</data></dd>
                </div>`);
    return `
              <tr>
                <th scope="row"><a href="${href}" data-lines="${lines}" aria-label="${model}, ${name} source lines ${lines}">${model}</a></th>
                <td data-label="Forecast">${display(forecast)}</td>
                <td data-label="Computed">${display(computed)}</td>
                <td data-label="Miss"><span class="miss" style="--gap:${(miss / missScale * 100).toFixed(3)}%">${miss.toFixed(3)}</span></td>
              </tr>`;
  }).join('');
  panels.push(`          <div class="case" id="${slug}" tabindex="-1">
            <div class="case-title">
              <h3>${name} (110)</h3>
              <a class="permalink" href="#${slug}" aria-label="Link to the ${slug} comparison">Permalink</a>
            </div>
            <p class="case-note">${direction} The largest miss was <a title="See the values in the published record" href="${recordFor(symbol, largestModel).href}">${gap.toFixed(3)} J/m² for <span>${largestModel}</span></a>.</p>
            <table data-metal="${symbol}">
            <caption><span class="sr-only">${name} (110) · </span>Signed error · Model − DFT · J/m²</caption>
            <thead>
              <tr>
                <th scope="col">Model</th>
                <th scope="col">Forecast</th>
                <th scope="col">Computed</th>
                <th scope="col">Miss</th>
              </tr>
            </thead>
            <tbody>${rows}
            </tbody>
            </table>
            <p class="miss-key">Miss is the absolute gap before rounding. The bars share a 0–${missScale.toFixed(3)} J/m² scale.</p>
            <details class="precision">
              <summary>Full precision and sources</summary>
              <p>Each model links to its archived row. These are errors against a DFT calculation in J/m². Subtract the forecast from the computed error, then take the absolute value. Rounding first can change the last digit.</p>
              <dl>
${values.join('\n')}
              </dl>
            </details>
          </div>`);
}
const html = `          <fieldset hidden>
            <legend>Select a metal</legend>
            <div class="selector">
${inputs.join('\n')}
            </div>
          </fieldset>
          <figure class="scatter">
            <svg viewBox="0 -16 448 461" role="img" aria-label="Computed model minus DFT error versus forecast for all 36 cases. Dots cluster near the diagonal with exceptions including platinum and nickel.">
              <path class="grid" d="M58 20H418V380H58Z M58 140H418 M298 20V380"/>
              <path class="axes" d="M58 260H418 M178 20V380"/>
              <path class="diagonal" d="M58 380L418 20"/>
              <g text-anchor="middle">
                <text x="58" y="403">−0.6</text><text x="178" y="403">0</text><text x="298" y="403">+0.6</text><text x="418" y="403">+1.2</text>
                <text x="238" y="435">Forecast · J/m²</text>
              </g>
              <g text-anchor="end">
                <text x="49" y="385">−0.6</text><text x="49" y="265">0</text><text x="49" y="145">+0.6</text><text x="49" y="25">+1.2</text>
              </g>
              <text x="58" y="4">Computed · J/m²</text>
              <g class="deviations">
${deviations.join('\n')}
              </g>
${points.join('\n')}
            </svg>
            <figcaption>Each dot pairs one model with one metal. The diagonal marks a perfect forecast. <span hidden>The lines from the four highlighted dots to the diagonal show how far each forecast missed.</span></figcaption>
          </figure>
          <div class="readout">
            <div class="sr-only" role="status" aria-atomic="true"></div>
${panels.join('\n')}
          </div>`;
const marker = /<!-- copper:table -->[\s\S]*?<!-- \/copper:table -->/;
const source = readFileSync(file, 'utf8');
if (!marker.test(source)) throw new Error('Copper table placeholder missing');
// During propagation an edge served the prior stylesheet under a new query.
// Keep the old URL usable, but give each new reader a distinct file path too.
const studyCSS = new URL('../public/assets/copper/study.css', import.meta.url);
const version = assetVersion(studyCSS);
const stylesheet = '/assets/copper/study-' + version + '.css';
copyFileSync(studyCSS, new URL('../public' + stylesheet, import.meta.url));

function stampAssets(markup) {
  return markup.replace(/(\/assets\/copper\/[a-z0-9-]+\.(?:css|js|avif))(?:\?v=[a-f0-9]+)?/g, (_, path) => {
    if (/^\/assets\/copper\/study(?:-[a-f0-9]{16})?\.css$/.test(path)) return stylesheet + '?v=' + version;
    return path + '?v=' + assetVersion(new URL('../public' + path, import.meta.url));
  });
}
const result = source.replace(marker, `<!-- copper:table -->\n${html}\n          <!-- /copper:table -->`);
writeFileSync(file, stampAssets(result));
const home = new URL('../public/index.html', import.meta.url);
writeFileSync(home, stampAssets(readFileSync(home, 'utf8')));
publishInstruments(metals, names, models, record);
