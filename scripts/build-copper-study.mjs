// Publish the original pairs in HTML so all 36 comparisons survive without JS.
// One scale across all metals. Negative signed errors are underestimates.
import { readFileSync, writeFileSync } from 'node:fs';

const { metals } = JSON.parse(readFileSync(new URL('../data/copper-study.json', import.meta.url)));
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
const models = ['CHGNet', 'MACE-MP-0 small', 'MACE-MP-0 medium', 'MACE-MPA-0'];
const points = [];
const inputs = [];
const panels = [];
for (const [symbol, name] of Object.entries(names)) {
  inputs.push(`              <label><input type="radio" name="metal" value="${symbol}" aria-label="${symbol} ${name}"${symbol === 'Cu' ? ' checked' : ''}><span>${symbol}<small>${name}</small></span></label>`);
  const rows = models.map(model => {
    const [forecast, measured] = metals[symbol][model];
    const x = (178 + forecast * 200).toFixed(2);
    const y = (260 - measured * 200).toFixed(2);
    points.push(`              <circle data-symbol="${symbol}" cx="${x}" cy="${y}" r="4"/>`);
    return `
              <tr>
                <th scope="row">${model}</th>
                <td>${display(forecast)}</td>
                <td>${display(measured)}</td>
              </tr>`;
  }).join('');
  panels.push(`          <table data-metal="${symbol}">
            <caption>${name} (110) <span>Signed error · J/m²</span></caption>
            <thead>
              <tr>
                <th scope="col">Model</th>
                <th scope="col">Forecast</th>
                <th scope="col">Measured</th>
              </tr>
            </thead>
            <tbody>${rows}
            </tbody>
          </table>`);
}
const html = `          <fieldset hidden>
            <legend>Select a metal</legend>
            <div class="selector">
${inputs.join('\n')}
            </div>
          </fieldset>
          <figure class="scatter">
            <svg viewBox="0 0 448 445" role="img" aria-label="Measured error versus forecast for all 36 cases. Dots cluster near the diagonal with exceptions including platinum and nickel.">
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
              <text x="70" y="44">Measured · J/m²</text>
${points.join('\n')}
            </svg>
            <figcaption>Each dot is one model on one metal. The diagonal marks a perfect forecast. <span hidden>Four highlighted dots show the selected metal.</span></figcaption>
          </figure>
          <div class="readout">
            <div class="sr-only" role="status"></div>
${panels.join('\n')}
          </div>`;
const marker = /<!-- copper:table -->[\s\S]*?<!-- \/copper:table -->/;
const source = readFileSync(file, 'utf8');
if (!marker.test(source)) throw new Error('Copper table placeholder missing');
writeFileSync(file, source.replace(marker, `<!-- copper:table -->\n${html}\n          <!-- /copper:table -->`));
