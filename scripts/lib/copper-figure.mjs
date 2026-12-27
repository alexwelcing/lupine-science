// A direct replot of Figure 4b. Both axes carry signed differences in J/m².
// No inference from coordinates in the animation and no re-fitting here.
import { readFileSync } from 'node:fs';

const data = JSON.parse(readFileSync(new URL('../../data/figure-4.json', import.meta.url), 'utf8'));
const models = new Map([
  ['chgnet', 'CHGNet'],
  ['mace-mp-small', 'MACE-MP-0 small'],
  ['mace-mp-medium', 'MACE-MP-0 medium'],
  ['mace-mpa-0-medium', 'MACE-MPA-0'],
]);

export function renderCopperFigure(image) {
  // Equal scales and equal domains keep the y=x line at 45 degrees.
  const x = n => (58 + (n + .6) * 220).toFixed(3);
  const y = n => (424 - (n + .6) * 220).toFixed(3);
  const ticks = [-.5, 0, .5, 1].map(value => `
        <path class="${value ? 'grid-line' : 'zero-line'}" d="M58 ${y(value)}H454 M${x(value)} 28V424"/>
        <text x="${x(value)}" y="449" text-anchor="middle">${value}</text>
        <text x="46" y="${Number(y(value)) + 5}" text-anchor="end">${value}</text>`).join('');
  const points = data.cells.map(([model, metal, prediction, observed]) => {
    if (!models.has(model) || !/^[A-Z][a-z]?$/.test(metal)) throw Error('Unknown Figure 4 series');
    return `        <circle class="observation" data-label="${metal} · ${models.get(model)}" data-prediction="${prediction}" data-observed="${observed}" cx="${x(prediction)}" cy="${y(observed)}" r="5"/>`;
  }).join('\n');
  return `<figure class="scatter" aria-labelledby="plot-title">
      <figcaption id="plot-title">Study data <span>Figure 4b · (110) · J/m²</span></figcaption>
      <svg viewBox="0 0 480 490" role="img" aria-labelledby="plot-title" aria-describedby="plot-description">${ticks}
        <path d="M58 424L454 28" class="equality"/>
        <text x="58" y="15">Model minus reference ↑</text>
        <text x="256" y="481" text-anchor="middle">Predicted error →</text>
${points}
        <circle id="selection" r="12" visibility="hidden"/>
      </svg>
      <div class="inspection" hidden>
        <button type="button" aria-label="Previous data point" data-delta="-1">←</button>
        <output id="reading" aria-live="polite"></output>
        <button type="button" aria-label="Next data point" data-delta="1">→</button>
      </div>
      <p class="plot-source"><a href="${image}">Original figure →</a> · <a href="${data.source}">Source values →</a></p>
    </figure>`;
}
