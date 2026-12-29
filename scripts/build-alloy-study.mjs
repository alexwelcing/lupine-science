// Assemble the retrospective study entirely from the pinned public records.
// All models and both references are readable with scripting disabled.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { renderSiteFooter } from './lib/brand-header.mjs';
import {
  origin, edition, study, records, asset, alloys, refs, models, featured,
  number, signed, summary, series, renderAlloyPlate, motifs
} from './lib/alloy.mjs';

const kit = origin + 'tree/' + edition + '/replication/alloy-lattice';
const files = origin + 'blob/' + edition + '/replication/alloy-lattice/';
const line = (file, n) => files + file + '#L' + n;
const title = 'Does adding elements make an alloy harder to predict?';
const description = 'Compare how four archived models predict the size of a repeating cell in three alloys. Two density functional theory references give different answers.';
const page = new URL('../public/studies/alloy-lattice/index.html', import.meta.url);
const copperStudy = readFileSync(new URL('../public/studies/copper-110/index.html', import.meta.url), 'utf8');
const mast = copperStudy.match(/<header class="mast">[\s\S]*?<\/header>/)[0];
const pointLines = readFileSync(new URL('../public' + records + 'points.csv', import.meta.url), 'utf8').split('\n');
const linkPoint = row => {
  const start = [row.reference, row.model, row.alloy, ''].join(',');
  const index = pointLines.findIndex(s => s.startsWith(start));
  if (index < 1) throw new Error('Source point missing');
  return line('points.csv', index + 1);
};
const all = Object.keys(models);
const range = (row, format = number) => format(row.low_mA) + ' to ' + format(row.high_mA);
const names = ids => ids.map(id => models[id]).join(', ');
const totals = refs.map(ref => summary[ref].both_steps_increase.length);
const onBoth = summary.increase_against_both_DFT.length;
const mpa = refs.map(ref => series(featured, ref));

// Fixed scale for every chart. The point label is clear of the whisker
// even at the extremes, with space above the top tick for the upper label.
function chart(model, ref) {
  const { values, changes } = series(model, ref);
  const y = mA => number(202 - Number(mA) * 3.4, 2);
  const x = [86, 222, 358];
  const desc = values.map(v => v.alloy + ' ' + number(v.gap_mA) + ' mÅ').join(', ');
  const plot = values.map((v, i) => {
    if (v.low_mA < 0 || v.high_mA > 50) throw new Error('Point outside common scale');
    const top = y(v.high_mA);
    const bottom = y(v.low_mA);
    return `            <g transform="translate(${x[i]} 0)">
              <path class="whisker" d="M-7 ${top}h14M0 ${top}V${bottom}M-7 ${bottom}h14"/>
              <circle cy="${y(v.gap_mA)}" r="5"/>
              <text y="${Number(top) - 12}">${number(v.gap_mA, 1)}</text>
              <text class="formula" y="232">${v.alloy}</text>
            </g>`;
  }).join('\n');
  return `        <figure class="trace ${ref.toLowerCase()}">
          <figcaption>${ref} <span>Absolute gap · mÅ</span></figcaption>
          <svg viewBox="0 0 430 246" role="img" aria-label="${models[model]} against ${ref}. ${desc}.">
            <g class="axis">
              <path d="M43 32H410M43 117H410M43 202H410"/>
              <text x="16" y="38">50</text><text x="16" y="123">25</text><text x="16" y="208">0</text>
            </g>
            <polyline points="${values.map((v, i) => x[i] + ',' + y(v.gap_mA)).join(' ')}"/>
${plot}
          </svg>
          <div class="steps">${changes.map(row => `<div><span>${row.earlier} → ${row.later}</span><strong>${signed(row.change_mA)} mÅ</strong></div>`).join('')}</div>
        </figure>`;
}

function ledger(model, ref) {
  const { values, changes } = series(model, ref);
  return `        <section aria-label="${models[model]} ${ref} inputs">
          <h4>${ref}</h4>
          <table>
            <caption>Cell edge in Å · absolute gap in mÅ</caption>
            <thead><tr><th scope="col">Alloy</th><th scope="col">Model</th><th scope="col">Mean</th><th scope="col">Gap</th></tr></thead>
            <tbody>
${values.map(v => `              <tr><th scope="row"><a href="${linkPoint(v)}" aria-label="${v.alloy}, ${ref} source for ${models[model]}">${v.alloy}</a></th><td data-field="Model">${number(v.prediction_A, 6)}</td><td data-field="Mean">${number(v.reference_A)}</td><td data-field="Gap">${number(v.gap_mA)}</td></tr>`).join('\n')}
            </tbody>
          </table>
          <p>Reference sensitivity · mÅ</p>
          <dl>
${values.map(v => `            <div><dt>${v.alloy}</dt><dd>${range(v)}</dd></div>`).join('\n')}
${changes.map(c => `            <div><dt>${c.earlier} → ${c.later}</dt><dd>${range(c, signed)}</dd></div>`).join('\n')}
          </dl>
        </section>`;
}

function modelPanel(id) {
  const rising = refs.filter(ref => summary[ref].both_steps_increase.includes(id));
  return `    <section id="${id}" class="model-pair" aria-labelledby="${id}-label" tabindex="-1">
      <div class="model-heading">
        <h3 id="${id}-label"><a href="#${id}" aria-label="Permanent link to ${models[id]}">${models[id]}</a></h3>
        <p>Two increases against ${rising.join(' and ')} only</p>
      </div>
      <div class="pair">
${refs.map(ref => chart(id, ref)).join('\n')}
      </div>
      <details>
        <summary>Inputs and sensitivity ranges<span class="sr-only"> for ${models[id]}</span></summary>
        <div class="pair data-pair">
${refs.map(ref => ledger(id, ref)).join('\n')}
        </div>
        <p>Use the alloy links to inspect the original rows. Rounding affects the displayed differences. <a href="#methods">How we varied the references</a></p>
      </details>
    </section>`;
}

const binary = motifs.filter(row => row.alloy === 'CoNi');
// The alternate entry is the same article with one different radio default.
// It survives static hosting and keeps fragment navigation independent.
const article = initial => `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${title} — Lupine Science</title>
  <meta name="description" content="${description}">${initial === 'OpenMX' ? '\n  <meta name="robots" content="noindex,follow">' : ''}
  <link rel="canonical" href="https://lupine.science${study}">
  <meta property="og:title" content="${title} — Lupine Science">
  <meta property="og:type" content="article">
  <meta property="og:url" content="https://lupine.science${study}">
  <meta property="og:description" content="${description}">
  <meta property="og:image" content="https://lupine.science/og-lupine-science.jpg">
  <meta name="theme-color" content="#f9f7f0">
  <link rel="icon" type="image/svg+xml" href="/lupine-science-mark.svg">
  <link rel="stylesheet" href="${asset('/assets/copper/edition.css')}">
  <link rel="stylesheet" href="${asset('/assets/alloy/study.css')}">
  <script defer src="${asset('/assets/copper/edition.js')}"></script>
</head>
<body class="alloy-study">
  <a class="skip" href="#models">Skip to all four models</a>
  ${mast}
  <main>
  <article>
  <section class="alloy-lead" id="alloys" aria-labelledby="alloy-title">
    <div class="alloy-intro">
      <p class="folio">FCC-ALLOY-01 · 29 December 2026</p>
      <h1 id="alloy-title">Does adding elements make an alloy <em>harder to predict?</em></h1>
      <p>We checked one property in one alloy family. How close did each model come to the edge length of a repeating cube of atoms? Switch between two published calculations of that length.</p>
      <nav aria-label="Study sections">
        <a class="alloy-link" href="#models">Four models ↓</a>
        <a class="alloy-link" href="#order">CoNi cells ↓</a>
        <a class="alloy-link" href="#sources">Sources ↓</a>
      </nav>
    </div>
${renderAlloyPlate(initial)}
    <p class="plate-note">Companion structures on ideal sites, drawn at equal scale. Cobalt is blue, nickel silver, chromium orange and iron violet. The structures illustrate composition. The original relaxed positions are unknown.</p>
  </section>
  <section class="chapter bridge" id="reversal">
    <div>
      <p class="folio">A change of reference</p>
      <h2>Same predictions, <em>opposite trends.</em></h2>
      <p>VASP and OpenMX are two ways to calculate the lattice parameter using density functional theory (DFT). We take the absolute difference between a model prediction and each published mean. One milliångström (mÅ) is 0.001 Å.</p>
      <p>For CrCoNi and CrFeCoNi, OpenMX sits ${summary.OpenMX_minus_VASP_mA.CrCoNi} mÅ above VASP. Both MACE-MPA-0 medium predictions lie in between. From the third element to the fourth, the gap grows against VASP and shrinks against OpenMX.</p>
    </div>
    <div class="change-list">
      <p>CrCoNi → CrFeCoNi · MACE-MPA-0 medium</p>
${refs.map((ref, i) => `      <div><h3>${ref}</h3><strong>${signed(mpa[i].changes[1].change_mA)} mÅ</strong>
        <p>Gap · ${number(mpa[i].values[1].gap_mA)} → ${number(mpa[i].values[2].gap_mA)} mÅ</p>
        <p>Change range · ${range(mpa[i].changes[1], signed)} mÅ</p></div>`).join('\n')}
      <p>Both directions survive the reference sensitivity check. The exact symmetry depends on the rounded means. <a href="#methods">What the ranges cover</a></p>
    </div>
  </section>
  <section class="chapter" id="models" aria-labelledby="panel-title">
    <p class="folio">All four archived model labels</p>
    <h2 id="panel-title">Which gaps grow <em>at both steps?</em></h2>
    <div class="counts">
      <div><strong>${totals[0]}/4</strong> Against VASP</div>
      <div><strong>${totals[1]}/4</strong> Against OpenMX</div>
      <div><strong>${onBoth}/4</strong> Against both</div>
    </div>
    <p>At the published means, ${names(summary.VASP.both_steps_increase)} moves farther from VASP twice. The other three move farther from OpenMX twice. Only ${names(summary.OpenMX.both_positive_under_stress)} against OpenMX keeps two positive steps when we vary the means.</p>
    <p>Read each trace from CoNi to CrCoNi to CrFeCoNi. Lines connect distinct compositions. Whiskers show <a href="#methods">reference sensitivity</a>. Chemistry, fractions and cell sizes differ. Counting elements alone cannot explain these changes.</p>
    <nav class="model-menu" aria-label="Jump to a model">${all.map(id => `<a href="#${id}">${models[id]}</a>`).join('')}</nav>
${all.map(modelPanel).join('\n')}
    <p class="credit">Charts adapted by Lupine Science from <a href="https://doi.org/10.3389/fmats.2022.895626">Shiihara et al. (2022), Table 2</a> · <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>. <a href="${records}comparison.svg">Original panel</a> · <a href="${records}points.csv">Values (CSV)</a> · <a href="#sources">All sources</a></p>
  </section>
  <section class="chapter order" id="order">
    <div>
      <p class="folio">Geometry only · 50% cobalt, 50% nickel</p>
      <h2>Same recipe, <em>different neighbors.</em></h2>
      <p>Keep 54 cobalt and 54 nickel atoms on 108 ideal sites. A pattern records the central element and the counts of Co and Ni among its twelve nearest periodic neighbors.</p>
      <p>Layering gives more Co–Ni pairs but fewer patterns. These examples cannot establish the original coordinates or force errors. We have no model or DFT prediction for the layered cell.</p>
      <a class="alloy-link" href="${records}motifs.csv">Inspect the geometry counts (CSV) →</a>
    </div>
    <figure>
      <img src="${asset('/assets/alloy/order.svg')}" width="600" height="272" loading="lazy" alt="Blue cobalt and silver nickel sites scattered in one companion structure, then aligned in alternating planes.">
      <figcaption>
        ${binary.map((row, i) => `<div>${i ? 'Layered control' : 'Random fixture'}<strong>${row.motifs} patterns</strong><span>${row.unlike}/${row.bonds} unlike pairs</span></div>`).join('')}
        <a class="inspect-cells" href="https://lupi.live/?sample=fcc-alloy-01">Inspect both cells in Lupi <span aria-hidden="true">→</span></a>
        <noscript>
          <a href="https://lupi.live/gallery/research/fcc-alloy-01/fcc_alloy_01_random.xyz">Random XYZ</a>
          <a href="https://lupi.live/gallery/research/fcc-alloy-01/fcc_alloy_01_layered.xyz">Layered XYZ</a>
        </noscript>
      </figcaption>
    </figure>
  </section>
  <section class="chapter method" id="methods">
    <p class="folio">Methods and limits</p>
    <h2>What did we <em>actually compare?</em></h2>
    <div class="columns">
      <div><h3>One alloy family</h3>
      <p>CoNi, CrCoNi and CrFeCoNi are face-centered cubic solid solutions. Each model used one seeded 108-site cell per composition with equal fractions. The DFT means cover five 60-site special quasirandom structures per alloy per code. We matched formula labels. Table 2 omits exact fractions, so we assumed equal fractions on the DFT side.</p>
      <p>The models scanned volumes at fixed fractional coordinates after initial relaxation. The DFT calculations relaxed both cell size and atomic positions. These gaps cannot measure force or energy errors at identical positions, isolate the effect of adding an element, or establish simulation cost or stability.</p></div>
      <div><h3>How far can a mean move?</h3>
      <p>Vary each DFT mean by one reported structural standard deviation plus 0.0005 Å for rounding. Clip the lower absolute gap at zero. Subtract opposite bounds to find the range of each change. A rise requires a positive change. A tie fails.</p>
      <p>These sensitivity ranges are distinct from confidence intervals. They omit model sampling, covariance and systematic bias. The four model labels share training sources. The archive lacks exact weight hashes and cannot confirm matching magnetic states.</p></div>
      <div><h3>Experiment stays separate</h3>
      <p>Against room-temperature X-ray diffraction (XRD), all four point gaps first rise then fall. All four endpoint change ranges include zero. We kept XRD separate from DFT. Temperature, processing and composition differ. The nominal CrCoNi sample includes 0.95 at.% iron and CrFeCoNi includes 1.04 at.% manganese.</p>
      <p><a href="https://doi.org/10.1016/j.jallcom.2018.02.251">Laplanche et al. (2018), Tables 1–2</a> · CC BY 4.0. The comparison supplies no experimental validation.</p></div>
      <div><h3>Archived predictions</h3>
      <p>We froze the <a href="${origin}commit/${summary.freeze}">analysis plan</a> after the original studies and before calculating these contrasts. No new models or simulations ran. This AI-assisted retrospective analysis has no independent replication or peer review.</p>
      <p>The downloads also include a separate FeNi comparison and starting guesses. Only raw predictions from CHGNet 0.4.2 and three MACE labels (mace-torch 0.3.16) enter the counts above.</p></div>
    </div>
  </section>
  <section class="chapter sources" id="sources">
    <p class="folio">Inspect the evidence</p>
    <h2>From the table <em>to the source.</em></h2>
    <p>© 2026 Lupine Science · <a href="${kit}">FCC-ALLOY-01 replay</a>. We calculated the gaps, sensitivity ranges and charts using the archived model outputs and published table extracts. DFT means and variances © 2022 Y. Shiihara, Y. Itai, I. Lobzenko and T. Tsuru, <a href="https://www.frontiersin.org/journals/materials/articles/10.3389/fmats.2022.895626/full#T2">Frontiers in Materials 9, Table 2</a>, <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>.</p>
    <ul>
${Object.entries({'points.csv':'Predictions and gaps · CSV','steps.csv':'Changes and bounds · CSV','references.json':'Reference tables · JSON','summary.json':'Analysis summary · JSON','motifs.csv':'Local patterns · CSV','comparison.svg':'Published figure · SVG','CREDITS.txt':'Credits and licenses'}).map(([file, label]) => `      <li><a href="${records}${file}">${label}</a></li>`).join('\n')}
      <li><a href="${files}PROTOCOL.md">Frozen protocol</a></li>
      <li><a href="${files}FIGURE.md">Figure guide</a></li>
      <li><a href="${origin}blob/${summary.archive}/data/candidates/round1/report.json">Original model archive</a></li>
      <li><a href="https://library.lupine.science/evidence/#fcc-alloy-01">How to verify the counts offline</a></li>
    </ul>
    <p><a href="/#alloys">Back to the homepage</a> · <a href="/results/#alloy-correction">Separate bulk-modulus correction</a></p>
  </section>
  </article>
  </main>
  ${renderSiteFooter()}
</body>
</html>
`;
writeFileSync(page, article('VASP'));
mkdirSync(new URL('openmx/', page), { recursive: true });
writeFileSync(new URL('openmx/index.html', page), article('OpenMX'));
