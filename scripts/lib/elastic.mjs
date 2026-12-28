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

export function renderElastic(study, escape, inlineMarkup) {
  const { record, mean, metals } = study;
  if (metals.length !== 16 || new Set(metals.map(m => m.symbol)).size !== metals.length) {
    throw new Error('Expected the 16 distinct metals in the archived run');
  }
  const ids = new Set(metals.map(m => m.fragment));
  if (ids.size !== metals.length || ids.has('elastic-record') || metals.some(m => !/^elastic-[a-z]+$/.test(m.fragment))) {
    throw new Error('Each metal must have a distinct, stable fragment');
  }
  const value = (row, arm, index, shear = false) => {
    const n = shear ? row.c44?.[arm.key] : row[arm.key];
    if (!Number.isFinite(n) || n < 0) throw new Error('Missing or invalid elastic error');
    const line = arm.first + index * 10;
    const [start, end] = row === mean ? arm.mean : [line, line + 7];
    const name = row === mean ? 'Panel mean' : row.name;
    const quantity = shear ? 'predicted C₄₄' : 'mean absolute error';
    return `<a href="${escape(record)}#L${start}-L${end}" aria-label="${escape(name)}, ${arm.title}, ${quantity} ${n.toFixed(2)} GPa. View source">${n.toFixed(2)}</a>`;
  };
  const rows = [mean, ...metals].map((row, index) => {
    const label = row === mean ? 'All 16 metals' : row.name;
    const cells = arms.map(arm => `<td><span aria-hidden="true">${arm.title}</span>${value(row, arm, index - 1)}</td>`).join('');
    return `            <tr><th scope="row"><a href="#${row.fragment || 'cell-size'}">${escape(label)}</a></th>${cells}</tr>`;
  }).join('\n');
  // Every deep link works as native HTML. With scripts disabled :target
  // reveals the requested sheet in place of the panel mean.
  const sheets = [...metals, mean].map((row, index) => {
    const name = row === mean ? 'All 16 metals' : row.name;
    const id = row.fragment || 'cell-size';
    const reference = row.symbol === 'Au' ? 'PW91-GGA fallback' : row === mean ? 'PBE, gold uses PW91-GGA' : 'PBE';
    const errors = arms.slice(0, 2).map(arm =>
      `                  <div><dt>${arm.title}</dt><dd>${value(row, arm, index)}</dd></div>`).join('\n');
    const shear = row === mean ? '' : `
                <div class="shear">
                  <p>Predicted shear stiffness C₄₄ (GPa)</p>
                  <div>${value(row, arms[0], index, true)}${value(row, arms[1], index, true)}</div>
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
          <p>Across the panel, the small cell took <a href="${escape(record)}#L13-L22">${study.seconds.unit.toFixed(2)} s</a> and the larger one <a href="${escape(record)}#L35-L44">${study.seconds.supercell.toFixed(2)} s</a>. These are <a href="${escape(record)}#L880">cache-warm, single-relaxation timings</a> from this run. The archive does not identify the host.</p>
          <p><strong>A separate correction failed.</strong> For each metal we fitted a global correction on the other 15. The panel’s mean error for the small cell rose from ${mean.unit.toFixed(2)} to ${value(mean, arms[2], 0)}&nbsp;GPa.</p>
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
        <p>One recorded run against the 0 K PBE target with a PW91-GGA fallback for gold. The archive lacks the original host and code revision. <a href="${escape(record)}#L1-L11">Run record</a> · <a href="${escape(record)}#L877-L884">Caveats</a> · <a href="${escape(record.replace('/results/mlip_elastic_benchmark_results.json', '/MANIFEST.sha256'))}#L7">File checksum</a></p>
      </details>`;
}
