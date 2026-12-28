// Shared by both build paths. Figure 4 rows store the forecast first,
// then the model-minus-reference error, in J/m².
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { escapeHtml, renderFoundRegion, renderNextRegion, organizationGraph, jsonLdScript, injectBetween } from './discovery.mjs';
import { renderMarketingHeader, renderSiteFooter } from './brand-header.mjs';

const {source, cells} = JSON.parse(readFileSync(new URL('../../data/figure-4.json', import.meta.url), 'utf8'));
const names = {
  'chgnet': 'CHGNet',
  'mace-mp-small': 'MACE-MP-0 small',
  'mace-mp-medium': 'MACE-MP-0 medium',
  'mace-mpa-0-medium': 'MACE-MPA-0',
};
const metals = [...new Set(cells.map(row => row[1]))];
function pair(model, metal) {
  const rows = cells.filter(row => row[0] === model && row[1] === metal);
  if (rows.length !== 1 || !rows[0].slice(2).every(Number.isFinite)) throw Error('Invalid Figure 4 pair');
  const [, , forecast, observed] = rows[0];
  return { forecast, observed };
}
const signed = n => (n < 0 ? '−' : '+') + Math.abs(n).toFixed(5);
const elements = { Ag:'Silver', Al:'Aluminium', Au:'Gold', Ca:'Calcium', Cu:'Copper', Ni:'Nickel', Pd:'Palladium', Pt:'Platinum', Sr:'Strontium' };
const selected = ['chgnet', 'mace-mp-medium'];
// The right tip of a diameter covers ±0.60 J/m² in a semicircle.
// Positive errors turn counterclockwise in the SVG's downward y axis.
const angle = n => -150 * n;
function sphere(id, ink) {
  const {forecast, observed} = pair(id, 'Cu');
  const orbits = metals.map(metal => {
    const {observed, forecast} = pair(id, metal);
    if (!elements[metal] || Math.max(Math.abs(observed), Math.abs(forecast)) > .6) {
      throw Error('Figure 4 row outside the sphere scale');
    }
    return `<ellipse data-metal="${metal}" rx="444" ry="138" transform="rotate(${angle(observed)})"/>`;
  });
  return `<figure class="disc ${ink}" data-model="${id}">
          <button class="glass" type="button" aria-haspopup="dialog" aria-controls="guide" aria-label="Read the ${names[id]} comparison" disabled>
            <img src="/offset/${ink}.webp" alt="" width="800" height="800" style="transform:rotate(${angle(observed)}deg)" draggable="false">
            <canvas width="800" height="800" aria-hidden="true"></canvas>
            <svg viewBox="-500 -500 1000 1000" fill="none" aria-hidden="true">
              <g class="tracks">${orbits.join('')}</g>
              <path class="ticks" pathLength="120" d="M0 -465A465 465 0 0 1 0 465"/>
              <path class="ticks major" pathLength="12" d="M0 -472A472 472 0 0 1 0 472"/>
              <path class="horizon" d="M-463 0H472"/>
              <g class="axis" transform="rotate(${angle(observed)})">
                <path d="M-444 0H466"/>
                <circle cx="466" r="12"/>
              </g>
              <g class="estimate" transform="rotate(${angle(forecast)})">
                <path d="M0 0H466" stroke-dasharray="12 10"/>
                <path d="M466 -14L480 0L466 14L452 0Z" fill="var(--ink)"/>
              </g>
              <circle r="7" fill="#fff"/>
            </svg>
          </button>
          <figcaption>
            <h2>${names[id]}</h2>
            <span class="number"><span class="sr">Model error </span><span class="value">${signed(observed)}</span> <small>J/m²</small></span>
            <span class="forecast">Forecast <b>${signed(forecast)}</b> J/m²</span>
          </figcaption>
        </figure>`;
}

if (metals.length !== 9 || cells.length !== 36) throw Error('Unexpected Figure 4 scope');
const ledger = metals.map(metal => `<tr>
                <th scope="row">${escapeHtml(metal)}</th>
                ${Object.keys(names).map(id => {
                  const {forecast, observed} = pair(id,metal);
                  return `<td data-series="${id}" data-forecast="${forecast}" data-error="${observed}" data-name="${names[id]}"><span>${signed(forecast)}</span> <b>${signed(observed)}</b></td>`;
                }).join('\n                ')}
              </tr>`).join('\n              ');
const examples = selected.map(id => {
  const {forecast,observed} = pair(id,'Cu');
  return `<p><strong>${names[id]}</strong> ${signed(observed)} − (${signed(forecast)}) = ${signed(observed - forecast)} J/m²</p>`;
}).join('\n          ');

export function renderHome(company, asOf) {
  const {tested, featuredStudy} = company;
  const study = tested.find(row => row.id === 'fcc-110-blind');
  const schema = jsonLdScript(organizationGraph(company, { asOf }));
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Lupine Science — errors in atomic simulations</title>
  <meta name="description" content="${escapeHtml(company.oneLiner)}">
  <meta name="robots" content="index,follow">
  <meta property="og:title" content="Lupine Science — errors in atomic simulations">
  <meta property="og:description" content="${escapeHtml(company.oneLiner)}">
  <meta property="og:type" content="website">
  <meta property="og:url" content="https://lupine.science/">
  <meta property="og:image" content="https://lupine.science/og-lupine-science.jpg">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="Lupine Science — errors in atomic simulations">
  <meta name="twitter:description" content="${escapeHtml(company.oneLiner)}">
  <meta name="twitter:image" content="https://lupine.science/og-lupine-science.jpg">
  <meta name="theme-color" content="#08090d">
  <link rel="canonical" href="https://lupine.science/">
  <!-- discovery:jsonld -->${schema}<!-- /discovery:jsonld -->
  <link rel="alternate" type="application/atom+xml" title="Lupine Science" href="/feed.xml">
  <link rel="icon" type="image/svg+xml" href="/lupine-science-mark.svg">
  <link rel="icon" type="image/png" href="/lupine-science-icon.png">
  <link rel="apple-touch-icon" href="/lupine-science-icon.png">

  <link rel="preload" href="/fonts/newsreader-var.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="preload" href="/fonts/newsreader-italic-var.woff2" as="font" type="font/woff2" crossorigin>

  <link rel="preload" href="/fonts/plex-mono-400.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="/offset/offset.css">
  <script type="module" src="/offset/offset.js"></script>
</head>
<body>
  <a class="skip" href="#study">Skip to evidence and limits</a>
  <main id="content">
    <div class="room" id="comparison">
      <header>
        <a class="wordmark" href="/about/"><img src="/lupine-science-mark.svg" alt="" width="44" height="44">Lupine Science</a>
        <nav aria-label="Lupine Science">
          <a href="#company">Company</a>
          <a href="#study">Evidence</a>
          <a href="/contact/">Contact <span aria-hidden="true">→</span></a>
        </nav>
      </header>
      <div id="opening">
        <h1 id="hero-title">One cut. <em>Two models.</em></h1>
        <p>Can we predict an atomic simulation’s error?</p>
      </div>
      <div id="mount">
        <section id="instrument" aria-label="Compare (110) surface-energy errors">
          <div class="tools">
            <button id="motion" aria-controls="film" hidden aria-label="Pause motion">
              <svg width="18" height="18" viewBox="0 0 20 20" aria-hidden="true"><path class="play" d="M5 3L17 10 5 17Z"/><path class="pause" d="M5 3H8V17H5ZM12 3H15V17H12Z"/></svg>
            </button>
            <button id="expand" aria-haspopup="dialog" aria-controls="immersive" hidden>
              <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
                <path class="enter" d="M1 6V1H6 M12 1H17V6 M17 12V17H12 M6 17H1V12"/>
                <path class="exit" d="M1 6H6V1 M12 1V6H17 M17 12H12V17 M6 17V12H1"/>
              </svg><span>Full view</span>
            </button>
          </div>
          <div class="pair" id="film" role="group" aria-label="Copper (110) · Figure 4b" aria-describedby="reference illustration">
            ${sphere(selected[0],'ember')}
            <div class="selector">
              <div class="chooser">
                <button id="prev" aria-label="Previous metal" hidden>‹</button>
                <label class="element">
                  <span id="symbol" aria-hidden="true">Cu</span>
                  <span id="element-name">Copper</span>
                  <select id="metal" aria-label="Choose a metal" hidden>
                    ${metals.map(m => `<option value="${m}"${m === 'Cu' ? ' selected' : ''}>${elements[m]}</option>`).join('')}
                  </select>
                </label>
                <button id="next" aria-label="Next metal" hidden>›</button>
              </div>
              <span class="facet">(110) surface energy</span>
              <button id="explain" aria-controls="guide" aria-haspopup="dialog" hidden><span class="long">How to read</span><span class="short">Guide</span><span class="plus" aria-hidden="true">+</span></button>
              <a class="static" href="#arithmetic">Compare errors ↓</a>
            </div>
            ${sphere(selected[1],'iris')}
          </div>
          <div class="definition">
            <p id="illustration">Conceptual spheres <span class="solid">Model error</span> <span class="dashed">Forecast</span></p>
            <p id="reference">Error = model − approximate DFT-PBE reference. Calculations, not physical measurements.</p>
          </div>
          <span id="status" class="sr" role="status" aria-atomic="true"></span>
        </section>
      </div>
      <dialog id="immersive" aria-label="Full view of the two models"></dialog>
      <dialog id="guide" aria-labelledby="guide-title" hidden>
        <div class="guide-bar">
          <span>Figure 4b · <span id="chosen">Copper</span> (110)</span>
          <button id="close" aria-label="Close explanation" autofocus>×</button>
        </div>
        <h2 id="guide-title">Reading the spheres</h2>
        <p class="purpose">Lupine Science studies why errors arise in atomic simulations and whether patterns carry across materials.</p>
        <p>Splitting a crystal takes energy. The cost per unit of new area is its surface energy. We forecast how far two models would differ from an approximate reference calculation (DFT-PBE). Neither is a physical measurement.</p>
        <p><strong>Read the right edge.</strong> The bright line shows model error, the dashed line its forecast. Up is positive, down is negative. Horizontal is zero. Each long tick is 0.10 J/m².</p>
        <div id="readouts">${selected.map(id => `
          <div data-reading="${id}"><h3>${names[id]}</h3><p></p></div>`).join('')}
        </div>
        <p id="scope">Residual = model error − forecast. It measures how far the forecast missed. No corrected simulation runs here.</p>
        <h3>Where the forecast comes from</h3>
        <p>We used three signed errors against DFT-PBE, for the (100) and (111) faces and for creating a vacancy. We withheld the (110) error. Across nine metals the result was significant for three of four models. MACE-MP-0 medium was the exception.</p>
        <p>The nine thin orbits tilt with each metal’s error. The moving lights are illustrative, not atomic trajectories.</p>
        <p>The <a href="#experiment">separate correction experiment</a> tested CHGNet on copper and nickel only. No tested correction is ready to deploy.</p>
        <a class="more" href="#study">Study, limits and sources ↓</a>
      </dialog>
    </div>

    <article id="study" tabindex="-1">
      <div class="paper" id="found">
        <nav class="folio" aria-label="Study record">
          <span>Study record · Figure 4</span>
          <a href="#comparison">Back to the models ↑</a>
        </nav>
        <h2 id="found-title">Can three errors<br>predict <em>a fourth?</em></h2>
        <div class="columns">
          <div id="prediction">
            <h3 id="questions-title">The test</h3>
            <p id="surface">We withheld the (110) surface-energy error. We used three signed errors against DFT-PBE calculations — surface energies on faces (100) and (111), and vacancy formation energy (creating an empty lattice site).</p>
            <a class="more" href="/research/#fcc-110-blind">Method and uncertainty →</a>
          </div>
          <div id="evidence">
            <h3>What held</h3>
            <p>Nine face-centered cubic metals × four models. Pooled correlation r = 0.906 (metal-clustered 95% CI 0.82–0.96, permutation null near 0.44, significant for three of the four models).</p>
            <p>MACE-MP-0 medium was the exception (r = 0.47, p = 0.10, n = 9). Generalization remains open.</p>
            <a class="more" href="${study.href}">Read the study →</a>
          </div>
        </div>
        <details id="inside">
          <summary>From neighbors to a forecast</summary>
          <p>Creating a new surface costs energy. The cost per unit of new area is <strong>surface energy</strong>. A copper atom inside an ideal crystal has twelve nearest neighbors. Change the direction of the cut and a different set of neighbors disappears. The labels (100), (111) and (110) identify those faces.</p>
          <p>For each model and metal we fitted a cubic function of neighbor count to the three errors. The surface atoms on faces (100) and (111) have eight and nine neighbors. An atom beside a vacancy has eleven. We set the field to zero at twelve by convention, without assuming the model is exact in bulk.</p>
          <p>We extrapolated to seven neighbors for (110). The metal and model were known. The correlation compares these forecasts with errors against approximate reference calculations. It cannot establish what a laboratory would measure.</p>
          <p>How much of the pattern could come from pooling models with different error scales? Shuffling metals within each model left a pooled correlation centered near 0.44. That is the permutation null.</p>
          <a class="more" href="/copper/">Follow one atom in the illustrated study →</a>
          <a class="more" href="/articles/the-order-is-right-the-size-is-wrong/">The separate ranking study with published reference values →</a>
        </details>
        <details id="values">
          <summary id="plot-title">Inspect all 36 comparisons</summary>
          <p id="plot-description">Figure 4b · (110) surface energy. Each pair gives the forecast first and the <strong>model minus DFT-PBE calculation</strong> second, in J/m². Values rounded to five decimals.</p>
          <table>
            <caption class="sr">Signed (110) errors in joules per square meter. Forecast, then model minus reference.</caption>
            <thead><tr><th scope="col">Metal</th>${Object.values(names).map(name=>`<th scope="col">${name}</th>`).join('')}</tr></thead>
            <tbody>
              ${ledger}
            </tbody>
          </table>
        </details>
        <details id="reading">
          <summary>Compare the two copper forecasts</summary>
          <section class="interpret" id="arithmetic">
          <h2>Different errors. <em>Similar misses.</em></h2>
          <p>Both copper forecasts have the right sign. For CHGNet the forecast understates the shortfall. For MACE-MP-0 medium it overstates the excess. The two forecasts miss by almost the same amount.</p>
          <div class="equations">
            <h3>Forecast residual · model error − forecast</h3>
            <p>Model error = model − approximate DFT-PBE reference. Neither is a physical measurement.</p>
            ${examples}
          </div>
          <p>These residuals use unrounded Figure 4b values. They describe the accuracy of the forecasts, not the outcome of a correction experiment.</p>
          <a class="more" href="#comparison">Back to the comparison ↑</a>
          </section>
        </details>
        <div class="sources">
          <a href="/copper/#evidence">Interactive plot →</a>
          <a href="${featuredStudy.image}">Original figure →</a>
          <a href="${source}">Source values →</a>
          <span>Not yet peer-reviewed or independently reproduced</span>
        </div>

        <div class="columns" id="experiment">
          <div id="limits">
            <h3>The separate correction experiment</h3>
            <p id="correction-scope">CHGNet’s energy-only correction reduced (110) surface-energy error on nickel (9.7% to 1.5%) and copper (28.0% to 13.7%). Force error against a proxy model on 20 nickel (110) slabs stayed unchanged. No tested correction is ready to deploy.</p>
            <a class="more" href="/results/#chgnet-energy-correction">Correction record →</a>
          </div>
          <div>
            <h3>A failed transfer</h3>
            <p>Transferring a correction from elemental metals to two alloys worsened median bulk-modulus error from 9.1% to 16.9%.</p>
            <a class="more" href="/results/#alloy-correction">Failed transfer →</a>
            <a class="more" href="/results/#ambiguity-triage-547">547 held-out cases · failed triage →</a>
          </div>
        </div>
        <nav class="sources" aria-label="Sources of error">
          <a href="/results/#reference-tests">Reference choices</a>
          <a href="/results/#error-patterns">Model errors</a>
          <a href="/research/#execution">Numerical precision</a>
          <a href="/results/">All results and failures →</a>
        </nav>
      </div>
    </article>
    <section id="company" tabindex="-1">
      <div id="work">
        <h2 id="work-title">Which error<br>would you <em>test?</em></h2>
        <a class="meet" href="/contact/#research">Discuss a calculation with Alex Welcing →</a>
        <nav aria-label="Research conversations">
          <a href="/research/">Model builders · Explore the studies</a>
          <a href="/software/">Simulation teams · Inspect a trajectory</a>
        </nav>
      </div>
      <div>
        <p id="ai-method-title">We’re founder-led and almost entirely AI-operated. Alex Welcing directs research and answers for public claims. We believe structuring research for AI can accelerate it. We have no comparative benchmark.</p>
        <a class="meet" href="/approach/#ai-assisted-work">How we organize research for AI →</a>
        <nav aria-label="Company and research">
          <a href="/about/">About</a><a href="/approach/">Approach</a><a href="/about/#2027">2027 outlook</a><a href="/corrections/">Corrections</a>
        </nav>
      </div>
      <!-- discovery:next -->${renderNextRegion(company, { asOf })}<!-- /discovery:next -->
    </section>
  </main>
  <div id="knowledge-title">
  <!-- discovery:footer -->
  ${renderSiteFooter(company)}
  <!-- /discovery:footer -->
  </div>
</body>
</html>
`;
}

// Keep the old illustrated study and its proof links current, while the
// canonical root and noindex review URL share a single rendering.
export function frontPages(publicRoot, company, asOf) {
  const pages = new Map();
  const home = path.join(publicRoot, 'index.html');
  if (!existsSync(home)) return pages; // article-only fixtures
  const landing = renderHome(company, asOf);
  pages.set(home, landing);
  const preview = path.join(publicRoot, 'offset', 'index.html');
  if (existsSync(preview)) pages.set(preview, landing.replace('content="index,follow"', 'content="noindex,follow"'));
  const story = path.join(publicRoot, 'copper', 'index.html');
  if (existsSync(story)) {
    let html = readFileSync(story, 'utf8');
    html = injectBetween(html, 'jsonld', jsonLdScript(organizationGraph(company, { asOf })));
    html = injectBetween(html, 'index', renderMarketingHeader({ ariaCurrentPath: '/' }));
    html = injectBetween(html, 'found', renderFoundRegion(company));
    html = injectBetween(html, 'next', renderNextRegion(company, { asOf }));
    html = injectBetween(html, 'footer', `\n  ${renderSiteFooter(company)}\n  `);
    pages.set(story, html);
  }
  return pages;
}
