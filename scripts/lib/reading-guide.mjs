import { elasticSource } from './elastic.mjs';

// A schematic of shear, not a unit cell, atomic configuration or result.
// Keep the planes parallel. Only the two upper layers change position.
function shearFigure() {
  const rows = [0, 1, 2, 3].map(i =>
    `<g transform="translate(${i * 32} ${-i * 17})">${[0, 1, 2, 3, 4].map(j => `<circle cx="${j * 67}" r="12"/>`).join('')}</g>`
  ).reverse().join('');
  return `<figure class="shear-demo">
        <div class="plane-view" role="group" aria-label="Show the layers at rest or under shear" aria-describedby="plane-note">
          <span>Schematic</span>
          <input id="at-rest" type="radio" name="planes">
          <label for="at-rest">At rest</label>
          <input id="in-shear" type="radio" name="planes" checked>
          <label for="in-shear">In shear</label>
          <svg viewBox="0 0 600 282" fill="none" aria-hidden="true">
            <defs>
              <radialGradient id="steel" cx=".3" cy=".2" r=".86">
                <stop stop-color="#edf8ff"/><stop offset=".29" stop-color="#96bdec"/><stop offset=".81" stop-color="#2f5582"/><stop offset="1" stop-color="#192940"/>
              </radialGradient>
              <radialGradient id="amber" cx=".3" cy=".2" r=".86">
                <stop stop-color="#fff7db"/><stop offset=".32" stop-color="#ffbe87"/><stop offset=".74" stop-color="#c25927"/><stop offset="1" stop-color="#682710"/>
              </radialGradient>
              <pattern id="points" width="20" height="20" patternUnits="userSpaceOnUse"><circle cx="10" cy="10" r=".8" fill="#91afd2"/></pattern>
              <g id="plane">
                <path d="M-29 11H280L393 -62H84Z" fill="#13243c" fill-opacity=".45" stroke="none"/>
                <path d="M0 0H268L364 -51H96Z M32 -17H300M64 -34H332M67 0L163 -51M134 0L230 -51M201 0L297 -51" stroke="currentColor" opacity=".7" stroke-width="1.5"/>
                ${rows}
              </g>
            </defs>
            <path d="M0 0H600V282H0Z" fill="url(#points)" opacity=".45"/>
            <g transform="translate(72 252)">
              <path d="M0 10V-181M268 10V-181M96 -51V-231M364 -51V-231" stroke="#b6c9df" stroke-width="1.5" stroke-dasharray="4 5"/>
              <use href="#plane" class="base-plane" fill="url(#steel)" color="#8eaccd"/>
              <g transform="translate(0 -74)"><use href="#plane" class="mid-plane" fill="url(#steel)" color="#bcdfff"/></g>
              <g transform="translate(0 -148)"><use href="#plane" class="top-plane" fill="url(#amber)" color="#ffcea7"/></g>
              <path class="displacement" d="M96 -230H186M174 -240L186 -230L174 -220" stroke="#ffcea7" stroke-width="4"/>
            </g>
          </svg>
        </div>
        <figcaption id="plane-note">In shear, parallel layers shift relative to one another. The drawing exaggerates the shift.</figcaption>
      </figure>`;
}

export function readingGuide({ study, forecast, conference, escape }) {
  const comparison = symbol => '/results/#' + escape(study.metals.find(row => row.symbol === symbol).fragment);
  const nickel = study.metals.find(row => row.symbol === 'Ni');
  const prediction = (key, cells) => {
    const value = nickel.c44[key].toFixed(2);
    return `<a href="${escape(elasticSource(study, nickel, key))}" aria-label="${value} GPa, nickel in ${cells}. View calculation">${value}&nbsp;GPa</a>`;
  };
  const manifest = study.record.replace('results/mlip_elastic_benchmark_results.json', 'MANIFEST.sha256');
  return `    <div class="index-head">
      <h1>Articles <em>&amp; releases</em></h1>
      <nav aria-label="On this page">
        <a href="#release-notes">Release notes <span aria-hidden="true">↓</span></a>
        <a href="#records">Sources <span aria-hidden="true">↓</span></a>
        <a href="#results-title">All articles <span aria-hidden="true">↓</span></a>
      </nav>
    </div>
    <section class="reading-guide" aria-labelledby="field-guide" id="measurement">
      <div>
        <p class="folio">TMS2027 · Field guide</p>
        <h2 id="field-guide">How stiff is nickel <em>in shear?</em></h2>
        <p>In one TensorNet/PBE run, nickel’s predicted shear stiffness (C₄₄) was ${prediction('unit', 'one cell')} in one cell and ${prediction('supercell', '27 cells')} in 27 cells. Could a lab tell them apart? Match structure and temperature, then check uncertainty and repeatability.</p>
        <div class="guide-links">
          <a href="${comparison('Ni')}">Compare nickel <span aria-hidden="true">→</span></a>
          <a href="/articles/${conference}/#cell-guide">TMS2027 guide <span aria-hidden="true">→</span></a>
        </div>
      </div>
      ${shearFigure()}
    </section>
    <section class="release-log" id="release-notes" aria-labelledby="notes-title">
      <div class="issue-line">
        <h2 id="notes-title">Website release notes</h2>
        <time datetime="2026-12-28">28 December 2026</time>
      </div>
      <p class="review-line">No Lupine paper has been peer-reviewed or accepted yet. See <a href="/results/">all results</a> and the <a href="/corrections/">corrections log</a>.</p>
      <div class="updates">
        <section id="elasticity">
          <p class="folio">01 &nbsp; Elasticity</p>
          <h3>Share a comparison</h3>
          <p>Each metal now has a permanent link. Compare <a href="${comparison('Ni')}">nickel</a> with <a href="${comparison('Fe')}">iron</a> in one TensorNet/PBE run. Select a value to see its source. The error uses a 0 K calculation as the reference.</p>
          <a href="/results/#elastic-record">All metals and the failed correction <span aria-hidden="true">→</span></a>
        </section>
        <section id="surfaces">
          <p class="folio">02 &nbsp; Surface energy</p>
          <h3>Check the forecast</h3>
          <p>Open <a href="/studies/copper-110/#silver">silver</a> or <a href="/studies/copper-110/#platinum">platinum</a> in the copper study. Compare the forecast with the model’s error against a density functional theory (DFT) calculation for the (110) face. The <a href="/studies/copper-110/#correction">correction test</a> is separate.</p>
          <a href="/studies/copper-110/">Explore the copper study <span aria-hidden="true">→</span></a>
        </section>
        <section id="lupi">
          <p class="folio">03 &nbsp; Lupi viewer</p>
          <h3>Inspect a structure</h3>
          <p>From the comparison, open <a href="https://lupi.live/library/">Lupi’s free library</a>. Rotate a structure or step through a trajectory without an account. These demos use other potentials from the NIST catalog and require JavaScript.</p>
          <a href="https://lupi.live/library/potentials/?elements=Ni">Explore nickel in Lupi <span aria-hidden="true">→</span></a>
        </section>
      </div>
    </section>
    <section class="source-index" id="records" aria-labelledby="records-title">
      <h2 id="records-title">Public records</h2>
      <dl>
        <div>
          <dt><a href="/articles/the-small-cell-held-mlip-elastic-benchmark/">Elastic benchmark</a></dt>
          <dd>Archived aggregate timing from one run. Host and code revision unknown. The bundled raw files cover only calcium and copper.</dd>
          <dd><a href="${escape(study.record)}">Aggregate</a><a href="${escape(manifest)}">Checksums</a><a href="https://github.com/alexwelcing/lupine-mlip-benchmark/releases/tag/v1.0.0">v1.0.0</a></dd>
        </div>
        <div>
          <dt><a href="/articles/a-smooth-environment-resolved-error-field/">Surface forecasts</a></dt>
          <dd>Four models on nine metals. The record pairs each forecast with the calculated model-minus-DFT error.</dd>
          <dd><a href="${escape(forecast)}">Forecast data</a></dd>
        </div>
        <div>
          <dt><a href="/articles/shared-dft-anchors/">Shared DFT anchors</a></dt>
          <dd>The evaluation counts were projections, with no measured cost savings. The pilot failed its original accuracy test.</dd>
          <dd><a href="/proof-packs/shared-dft-anchors.proofpack.pdf">Evidence PDF</a><a href="/data/savings-stack-v1/z1-union-anchor-economics.json">JSON</a><a href="/data/savings-stack-v1/z1-union-anchor-economics.json.sha256">SHA-256</a></dd>
        </div>
        <div>
          <dt><a href="https://lupi.live/">Lupi in the browser</a></dt>
          <dd>Choose “Open a file” for a LAMMPS dump or XYZ file. You can browse examples without an account. Saving a view link requires sign-in.</dd>
          <dd><a href="https://lupi.live/library/gallery/">Gallery</a><a href="/articles/why-lupi/">Why Lupi?</a></dd>
        </div>
        <div>
          <dt><a href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/">Lupine Desktop</a></dt>
          <dd>The desktop application and command-line tools are a separate release from the Lupi browser viewer.</dd>
          <dd><a href="https://github.com/alexwelcing/lupine-rhizo/releases/tag/desktop-v1.0.0">Desktop v1.0.0</a></dd>
        </div>
      </dl>
      <p class="paper-link">Lupine Science · lupine.science/articles/#records</p>
    </section>`;
}
