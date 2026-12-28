import { assetVersion } from './asset-version.mjs';

export function elasticAsset(name) {
  const path = '/assets/elastic/' + name;
  return path + '?v=' + assetVersion(new URL('../../public' + path, import.meta.url));
}

// Bind each cell to the corresponding record in the frozen aggregate. The
// original file has 16 entries per arm and ten lines per element. Keep these
// offsets with the pin and verify them if the release ever changes.
const arms = [
  { key: 'unit', title: '1×1×1', mean: [13, 22], first: 77 },
  { key: 'supercell', title: '3×3×3', mean: [35, 44], first: 397 },
  { key: 'corrected', title: 'Corrected 1×1×1', mean: [23, 34], first: 237 }
];

// Both the article guide and Results must open the same lines for a value.
export function elasticSource(study, row, key) {
  const arm = arms.find(a => a.key === key);
  const index = study.metals.indexOf(row);
  if (!arm || (row !== study.mean && index < 0)) throw new Error('Unknown elastic comparison');
  const line = arm.first + index * 10;
  const [start, end] = row === study.mean ? arm.mean : [line, line + 7];
  return `${study.record}#L${start}-L${end}`;
}

// Use the two archived C44 values in hundredths of a GPa. Keep the signed
// change distinct from the mean absolute error across three components.
function shearShift(row) {
  if (![row.c44?.unit, row.c44?.supercell].every(Number.isFinite)) {
    throw new Error('Missing or invalid elastic error');
  }
  const unit = Math.round(row.c44.unit * 100);
  const large = Math.round(row.c44.supercell * 100);
  const change = large - unit;
  const sign = change < 0 ? '−' : change > 0 ? '+' : '';
  return { change, label: sign + (Math.abs(change) / 100).toFixed(2) };
}

export function renderShearGuide(study, escape) {
  const links = ['Ni', 'Fe'].map(symbol => {
    const row = study.metals.find(m => m.symbol === symbol);
    const { change, label } = shearShift(row);
    // Both strips use the same linear scale, −0.40 to +0.40 GPa.
    if (Math.abs(change) > 40) throw new RangeError('Change outside the shear scale');
    const end = 200 + 5 * change;
    const direction = change < 0 ? 'decreases' : change > 0 ? 'increases' : 'is unchanged';
    return `        <a href="/results/#${escape(row.fragment)}" aria-label="${escape(row.name)} ${label} GPa. Predicted C₄₄ ${direction} in the larger cell. Inspect both calculations.">
          <span>${escape(row.name)}</span>
          <svg viewBox="0 0 400 48" preserveAspectRatio="none" aria-hidden="true">
            <path class="ticks" d="M0 24H400 M1 15V33 M50 19V29 M100 15V33 M150 19V29 M250 19V29 M300 15V33 M350 19V29 M399 15V33"/>
            <path class="change" d="M200 24H${end} M${end} 11V37"/>
            <path class="zero" d="M200 0V48"/>
          </svg>
          <strong>${label} <span>GPa</span></strong>
          <span aria-hidden="true">→</span>
        </a>`;
  });
  return `  <section class="beneath shear-guide" aria-labelledby="shear-title">
    <div>
      <p class="folio">Elasticity · 1 cell to 27</p>
      <h2 id="shear-title">Could you measure <em>the difference?</em></h2>
      <p>In one TensorNet/PBE run, enlarging the cell shifted the predicted shear stiffness in opposite directions. Open a metal to see both calculations.</p>
    </div>
    <div class="shear-links">
      <p>Change in predicted C₄₄ <span>3×3×3 minus 1×1×1</span></p>
${links.join('\n')}
      <div aria-hidden="true"><span>−0.40</span><span>0</span><span>+0.40</span></div>
    </div>
  </section>`;
}

function catalogLink(row, escape) {
  // The public catalog has no Sr entries in this edition. Offer the whole
  // collection there and on the panel overview, without an empty filter.
  const filtered = row.symbol && row.symbol !== 'Sr';
  const label = filtered ? escape(row.name.toLowerCase()) : 'all';
  const query = filtered ? '?elements=' + encodeURIComponent(row.symbol) : '';
  return `                <div class="cell-lupi">
                  <a href="https://lupi.live/library/potentials/${query}">Explore ${label} potentials in Lupi <span aria-hidden="true">→</span></a>
                  <p>${row.symbol === 'Sr' ? 'No strontium entry in this catalog. ' : ''}Free, no account needed. Lupi’s 3D demos use other potentials from the NIST catalog, separate from this TensorNet run.<noscript> The viewer requires JavaScript.</noscript></p>
                </div>`;
}


export function renderElastic(study, escape, inlineMarkup) {
  const { record, mean, metals } = study;
  const raw = record.replace('mlip_elastic_benchmark_results.json', 'raw');
  if (metals.length !== 16 || new Set(metals.map(m => m.symbol)).size !== metals.length) {
    throw new Error('Expected the 16 distinct metals in the archived run');
  }
  if (metals.some(row => !/^[A-Z][a-z]?$/.test(row.symbol))) throw new Error('Invalid element symbol');
  const ids = new Set(metals.map(m => m.fragment));
  if (ids.size !== metals.length || ids.has('elastic-record') || metals.some(m => !/^elastic-[a-z]+$/.test(m.fragment))) {
    throw new Error('Each metal must have a distinct, stable fragment');
  }
  const value = (row, arm, shear = false) => {
    const n = shear ? row.c44?.[arm.key] : row[arm.key];
    if (!Number.isFinite(n) || n < 0) throw new Error('Missing or invalid elastic error');
    const name = row === mean ? 'Panel mean' : row.name;
    const quantity = shear ? 'predicted C₄₄' : 'mean absolute error';
    return `<a href="${escape(elasticSource(study, row, arm.key))}" aria-label="${escape(name)}, ${arm.title}, ${quantity} ${n.toFixed(2)} GPa. View source">${n.toFixed(2)}</a>`;
  };
  const rows = [mean, ...metals].map(row => {
    const label = row === mean ? 'All 16 metals' : row.name;
    const cells = arms.map(arm => `<td><span aria-hidden="true">${arm.title}</span>${value(row, arm)}</td>`).join('');
    return `            <tr><th scope="row"><a href="#${row.fragment || 'cell-size'}">${escape(label)}</a></th>${cells}</tr>`;
  }).join('\n');
  // Every deep link works as native HTML. With scripts disabled :target
  // reveals the requested sheet in place of the panel mean.
  const sheets = [...metals, mean].map(row => {
    const name = row === mean ? 'All 16 metals' : row.name;
    const id = row.fragment || 'cell-size';
    const reference = row.symbol === 'Au' ? 'PW91-GGA fallback' : row === mean ? 'PBE, gold uses PW91-GGA' : 'PBE';
    const errors = arms.slice(0, 2).map(arm =>
      `                  <div><dt>${arm.title}</dt><dd>${value(row, arm)}</dd></div>`).join('\n');
    const shear = row === mean ? '' : `
                <div class="shear">
                  <p>Predicted shear stiffness C₄₄ (GPa)</p>
                  <div>${value(row, arms[0], true)}${value(row, arms[1], true)}</div>
                  <p class="cell-shift">Change from 1 to 27 cells <strong>${shearShift(row).label} GPa</strong></p>
                </div>`;
    return `              <div class="cell-sheet"${row.fragment ? ` id="${id}"` : ''} tabindex="-1">
                <div class="cell-heading">
                  <h3>${escape(name)}</h3>
                  <a class="cell-link" href="#${id}" aria-label="Permalink to ${escape(name)} comparison">Permalink</a>
                </div>
                <p class="cell-reference">TensorNet/PBE · 0 K reference (${reference})</p>
                <p class="cell-label">Mean absolute error (GPa)</p>
                <dl>
${errors}
                </dl>${shear}
${catalogLink(row, escape)}
              </div>`;
  }).join('\n');
  return `      <section class="elastic" aria-labelledby="cell-question" id="cell-size">
        <div class="cell-lead">
          <p class="rubric">Elastic constants · 16 cubic metals</p>
          <h2 id="cell-question">${escape(study.question)} <em>${escape(study.emphasis)}</em></h2>
          <p>${escape(study.intro)}</p>
        </div>
        <div class="cell-plate">
          <div class="cell-picker" hidden>
            <label for="metal-choice">Compare</label>
            <select id="metal-choice"></select>
            <button type="button" aria-label="Previous comparison" data-step="-1">←</button>
            <button type="button" aria-label="Next comparison" data-step="1">→</button>
          </div>
          <img src="${elasticAsset('cells.svg')}" width="600" height="322" alt="A single copper-colored cell and its position in a block of three cells along each axis. Lines mark cell boundaries." fetchpriority="high">
          <div class="cell-values">
${sheets}
          </div>
          <p class="cell-status" role="status" aria-atomic="true"></p>
        </div>
        <div class="cell-interpretation">
          <p>${inlineMarkup(study.scope)}</p>
          <p class="cell-method"><a href="#lab-question">What does the error measure?</a> We average the absolute differences in C₁₁, C₁₂ and C₄₄. Each number links to the archived calculation.</p>
          <p>The archived aggregate timing for all 16 metals was <a href="${escape(record)}#L13-L22">${study.seconds.unit.toFixed(2)} s</a> for the small cells and <a href="${escape(record)}#L35-L44">${study.seconds.supercell.toFixed(2)} s</a> for the larger ones. These <a href="${escape(record)}#L880">cache-warm, single-relaxation</a> totals come from one run. The host and code revision are unknown.</p>
          <p><strong>A separate correction failed.</strong> For each metal we fitted a global correction on the other 15. The panel’s mean error for the small cell rose from ${mean.unit.toFixed(2)} to ${value(mean, arms[2])}&nbsp;GPa.</p>
          <a class="cell-paper" href="/articles/the-small-cell-held-mlip-elastic-benchmark/">Read the benchmark <span aria-hidden="true">→</span></a>
        </div>
      </section>
      <details class="cell-record" id="elastic-record">
        <summary>Inspect all 16 metals and sources</summary>
        <p>Choose a metal to share its comparison. Each value links to the archived calculation. We averaged the absolute errors in C₁₁, C₁₂ and C₄₄ for each metal. The last column applies a leave-one-element-out correction to the small cell. The uncorrected columns isolate the change in cell size.</p>
        <div class="cell-data">
          <table>
          <caption>Mean absolute error in gigapascals (GPa)</caption>
          <thead><tr><th scope="col">Metal</th><th scope="col">1×1×1</th><th scope="col">3×3×3</th><th scope="col">Corrected 1×1×1</th></tr></thead>
          <tbody>
${rows}
          </tbody>
          </table>
        </div>
        <p>One recorded run against the 0 K PBE target with a PW91-GGA fallback for gold. The archive lacks the original host and code revision. Its <a href="${escape(raw.replace('/blob/', '/tree/'))}">raw files</a> cover only calcium and copper. For the larger copper cell the <a href="${escape(raw)}/Cu_TensorNet_PBE_3x3x3.json#L64">raw time</a> differs from the <a href="${escape(record)}#L447-L454">aggregate entry</a>. We show the archived panel totals. <a href="${escape(record)}#L1-L11">Run record</a> · <a href="${escape(record)}#L877-L884">Caveats</a> · <a href="${escape(record.replace('/results/mlip_elastic_benchmark_results.json', '/MANIFEST.sha256'))}#L7">File checksum</a></p>
      </details>`;
}
