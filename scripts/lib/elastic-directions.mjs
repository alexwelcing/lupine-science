// Display only the three MACE/CHGNet pairs named in the published withdrawal.
// Read the original full-precision vectors, never the rounded numbers in the article.
import { escapeHtml } from './discovery.mjs';

const signed = (value, places) => (value < 0 ? '−' : '+') + Math.abs(value).toFixed(places);

function checkPair({ symbol, mace, chgnet, cosine }) {
  for (const v of [mace, chgnet]) {
    if (v.length !== 3 || !v.every(Number.isFinite)) throw new Error('Incomplete elastic vector for ' + symbol);
  }
  const dot = mace.reduce((sum, x, i) => sum + x * chgnet[i], 0);
  const computed = dot / (Math.hypot(...mace) * Math.hypot(...chgnet));
  if (!Number.isFinite(computed) || !Number.isFinite(cosine) || Math.abs(cosine) > 1 || Math.abs(computed - cosine) > 1e-12) {
    throw new Error('Inconsistent archived cosine for ' + symbol);
  }
}

// Each ray is the angle within one model pair, measured from the right.
// The angle between two different rays has no physical meaning.
function ray({ cosine, symbol }) {
  const x = (170 + 119 * cosine).toFixed(3);
  const y = (156 - 119 * Math.sqrt(1 - cosine * cosine)).toFixed(3);
  const dx = cosine < 0 ? -20 : 20;
  return `<g class="ray-${symbol}">
            <line x1="170" y1="156" x2="${x}" y2="${y}"/>
            <circle cx="${x}" cy="${y}" r="5"/>
            <text x="${x}" y="${y}" dx="${dx}" dy="-8">${symbol}</text>
          </g>`;
}

function pair(row, archive) {
  const { symbol, name, cosine, mace, chgnet, lines } = row;
  // GitHub renders only the start of longer files when scripting is off.
  const raw = archive.replace('https://github.com/', 'https://raw.githubusercontent.com/').replace('/blob/', '/');
  // A literal minus is a delimiter in the browser's text-fragment syntax.
  const target = String(cosine).replace('-', '%2D');
  const range = lines.slice(1).replace('-L', '–');
  const cells = [0, 1, 2].map((i) =>
    `<tr><th scope="row">${['C₁₁', 'C₁₂', 'C₄₄'][i]}</th><td data-model="MACE">${signed(mace[i], 4)}</td><td data-model="CHGNet">${signed(chgnet[i], 4)}</td></tr>`);
  return `<details class="pair-${symbol}">
          <summary><span>${escapeHtml(name)} (${symbol})</span> <strong>${signed(cosine, 6)}</strong></summary>
          <table>
            <caption>Relative errors for ${escapeHtml(name.toLowerCase())}, rounded</caption>
            <thead><tr><th scope="col">Constant</th><th scope="col">MACE</th><th scope="col">CHGNet</th></tr></thead>
            <tbody>${cells.join('')}</tbody>
          </table>
          <a class="direction-reader" href="${escapeHtml(archive)}#${escapeHtml(lines)}">Full ${symbol} vectors and signed cosine →</a>
          <noscript><a href="${escapeHtml(raw)}#:~:text=${target}">${symbol} source JSON · lines ${escapeHtml(range)} →</a></noscript>
        </details>`;
}

export function renderDirections({ rows, archive, article, replay }) {
  if (rows.map(row => row.symbol).join(' ') !== 'Ag Nb Pd') throw new Error('Expected Ag, Nb and Pd in the correction');
  rows.forEach(checkPair);
  return `
    <section class="directions" id="elastic-directions" aria-labelledby="direction-question">
      <div class="direction-story">
        <p class="page-label">Self-corrected · <time datetime="2026-12-29">29 December 2026</time></p>
        <h2 id="direction-question">Did the errors point at <em>right angles?</em></h2>
        <p>We said they did for three metals. We rechecked the archived stiffness errors of MACE-MP-0 small and CHGNet. On silver, the errors pointed almost exactly the same way.</p>
      </div>
      <figure aria-labelledby="direction-caption">
        <svg viewBox="0 0 340 192" aria-hidden="true" focusable="false">
          <g class="degree-grid">
            <path d="M51 156a119 119 0 0 1 238 0M87 156a83 83 0 0 1 166 0M126 156a44 44 0 0 1 88 0"/>
            <path d="M51 156H289M170 156V32" stroke-dasharray="3 4"/>
            <path d="M170 156H289"/>
          </g>
          <g class="arc-keys">
            <text x="51" y="180">−1</text>
            <text x="170" y="21">0</text>
            <text x="289" y="180">+1</text>
          </g>
          ${rows.map(ray).join('\n          ')}
          <circle cx="170" cy="156" r="3"/>
        </svg>
        <figcaption id="direction-caption">Read each angle from the right. The signed cosine runs from +1 (same direction) through 0 (perpendicular) to −1 (opposite). Open a metal for the errors.</figcaption>
        ${rows.map(row => pair(row, archive)).join('\n        ')}
      </figure>
      <div class="direction-scope">
        <p>Each line compares the models on one metal, using relative errors in three elastic constants. A negative cosine, as on niobium, means an angle wider than a right angle.</p>
        <p>We set no cutoff for “nearly zero”. This replay cannot tell us whether combining the models would help.</p>
        <p class="direction-links"><a href="/corrections/#elastic-directions">What we withdrew →</a> <a class="direction-reader" href="https://library.lupine.science/#/read/hyp-cross-mlip-orthogonal-errors">Corrected Library article →</a>
          <noscript><a href="https://library.lupine.science/data/hyp-cross-mlip-orthogonal-errors.json">Library record (JSON) →</a></noscript>
        </p>
      </div>
      <div class="direction-method">
        <h3>How to check the angle</h3>
        <div>
          <p>For each model, subtract the archived reference from each prediction and divide by that reference. Keep C₁₁, C₁₂ and C₄₄ in order. Divide the dot product of the two error vectors by the product of their lengths. Use the full values in the linked rows.</p>
          <p>The two files use matching reference values in GPa. This checks arithmetic on existing strain-energy calculations. The <a href="/results/#small-cell-elastic">TensorNet cell-size study</a> is a separate comparison.</p>
          <p class="direction-links"><a href="${escapeHtml(article)}">Dated correction →</a> <a href="${escapeHtml(replay)}">Sources and limitations →</a></p>
        </div>
      </div>
    </section>
    `;
}
