// One authority for the cover, the visual essay and the full 36-pair study.
// Each pair holds the forecast, then the signed model-minus-DFT error in J/m².
import { section, coreRadius, homeTilt, signed } from '../../public/offset/geometry.js';
import { readFileSync, writeFileSync } from 'node:fs';
import { assetVersion } from './asset-version.mjs';

const local = path => new URL('../../public' + path, import.meta.url);
const version = path => path + '?v=' + assetVersion(local(path));
const sizes = '(max-width: 812px) min(97vw, max(150px, 50svh - 190px)), 40vw';
const candidates = ink => `/offset/${ink}-compact.avif 432w, /offset/${ink}.avif 640w`;
const labels = ['CHGNet', 'MACE-MP-0 medium'];

function comparison(metals, elements) {
  const records = Object.fromEntries(Object.entries(metals).map(([symbol, row]) =>
    [symbol, Object.fromEntries(labels.map(model => [model, row[model]]))]));
  if (Object.keys(records).length !== 9) throw Error('Unexpected metal count');
  const icon = d => `<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round"><path d="${d}"/></svg>`;
  const cameraButton = (id, label, path) => `<button id="${id}" aria-label="${label}" title="${label}">${icon(path)}</button>`;
  function latitude(className, value) {
    const {rx, ry, cy} = section(value, homeTilt);
    return `<ellipse class="${className}" cy="${cy}" rx="${rx}" ry="${ry}"/>`;
  }

  function notes(id, error, forecast) {
    const first = id === labels[0];
    return `<div class="notes" hidden>
              <div data-text="values">
                <p class="note-name">Forecast residual</p>
                <p class="residual">${signed(error-forecast)} <small>J/m²</small></p>
                <p>${first
                  ? 'Residual = model error − forecast. It measures how far the forecast missed.'
                  : 'The forecast predicts the model’s error against DFT-PBE. A positive error means the model estimated too high.'}</p>
              </div>
              <div data-text="shape" hidden>${first
                ? '<p class="note-name">Two cuts</p><p>Read ring centers along the ± axis. The dotted equator is zero and the poles mark ±0.60 J/m².</p>'
                : '<p class="note-name">One core</p><p>At 1×, core area divided by disk area equals the absolute residual divided by 0.35 J/m². Light traces the gap.</p>'}
              </div>
              <div data-text="study" hidden>${first
                ? '<p class="note-name">Surface energy</p><p>Splitting a crystal takes energy. The cost per unit of new area is its surface energy. We forecast each model’s difference from an approximate DFT-PBE calculation.</p>'
                : '<p class="note-name">The forecast</p><p>We used three signed errors against DFT-PBE, for the (100) and (111) faces and for creating a vacancy. We withheld the (110) error.</p>'}
              </div>
              <div data-text="limits" hidden>${first
                ? '<p class="note-name">Nine metals</p><p>The forecast correlation was significant for three of four models. MACE-MP-0 medium was the exception.</p><a href="/studies/copper-110/#sources">Sources →</a>'
                : '<p class="note-name">A separate test</p><p>The energy-only correction was tested with CHGNet on copper and nickel only. No tested correction is ready to deploy.</p><a href="/studies/copper-110/#correction">Correction test →</a>'}
              </div>
            </div>`;
  }
  function sphere(id, ink) {
    const [forecast, observed] = metals.Cu[id];
    for (const metal of Object.keys(metals)) {
      const [forecast, observed] = metals[metal][id];
      if (!elements[metal]) throw Error('Unknown Figure 4 metal');
      section(observed, homeTilt);
      section(forecast, homeTilt);
      coreRadius(observed, forecast);
    }
    return `<figure class="disc ${ink}" data-model="${id}">
            <div class="optic">
              <button class="glass" type="button" aria-label="Explore ${id}" disabled>
                <span class="lens">
                  <picture>
                    <source type="image/avif" srcset="${candidates(ink)}" sizes="${sizes}">
                    <img src="/offset/${ink}.avif" fetchpriority="high" alt="" width="640" height="640" draggable="false">
                  </picture>
                  <svg viewBox="-500 -500 1000 1000" class="geometry" aria-hidden="true">
                    <defs>
                      <radialGradient id="${ink}-core">
                        <stop stop-color="currentColor" stop-opacity=".54"/>
                        <stop offset=".64" stop-color="currentColor" stop-opacity=".24"/>
                        <stop offset=".93" stop-color="currentColor" stop-opacity=".52"/>
                        <stop offset="1" stop-color="currentColor" stop-opacity=".88"/>
                      </radialGradient>
                    </defs>
                    <circle class="core" fill="url(#${ink}-core)" r="${coreRadius(observed,forecast)}"/>
                    <g class="profile" style="display:none">
                      <line class="edge-horizon"/><line class="edge-axis"/><line class="edge-estimate"/>
                    </g>
                    <path class="zone"/>
                    <g class="halo">${[42,24,12,6].map(w => `<ellipse stroke-width="${w}" opacity="${1.6/w}"/>`).join('')}</g>
                    ${latitude('horizon', 0)}
                    ${latitude('axis', observed)}
                    ${latitude('estimate', forecast)}
                  </svg>
                  <template><canvas width="720" height="0" aria-hidden="true"></canvas></template>
                </span>
                <span class="poles" aria-hidden="true"><b>+</b><b>−</b></span>
              </button>
              <template>${notes(id,observed,forecast)}</template>
            </div>
            <figcaption>
              <h2>${id}</h2>
              <span class="number"><span class="sr">Model error </span><span class="value">${signed(observed)}</span> <small>J/m²</small></span>
              <span class="forecast">Forecast <b>${signed(forecast)}</b> J/m²</span>
            </figcaption>
          </figure>`;
  }

  return `
    <div class="room" id="comparison">
      <header>
        <a class="wordmark" href="/"><img src="/lupine-science-mark.svg" alt="" width="44" height="44">Lupine Science</a>
        <nav aria-label="Lupine Science">
          <a href="/research/">Research</a>
          <a href="#alloys">Alloys</a>
          <a href="/contact/">Contact <span aria-hidden="true">→</span></a>
        </nav>
      </header>
      <div id="opening">
        <h1 id="hero-title">One cut. <em>Two models.</em></h1>
        <p>Can we predict an atomic simulation’s error?</p>
      </div>
      <div id="mount">
        <section id="instrument" aria-label="Compare (110) surface-energy errors">
          <div class="rail">
            <div class="chooser">
              <button id="prev" aria-label="Previous metal" hidden>${icon('M15 5L8 12 15 19')}</button>
              <span class="metal" data-records='${JSON.stringify(records)}' data-elements='${JSON.stringify(elements)}'><em id="symbol">Cu</em><span id="element-name">Copper</span></span>
              <button id="next" aria-label="Next metal" hidden>${icon('M9 5L16 12 9 19')}</button>
            </div>
            <template>
            <div id="camera" role="group" aria-label="Explore both spheres" hidden>
              ${cameraButton('turn-left','Turn left','M19 16A8 8 0 1 0 5 8M5 3V8H10')}
              ${cameraButton('turn-right','Turn right','M5 16A8 8 0 1 1 19 8M19 3V8H14')}
              <span class="divider"></span>
              ${cameraButton('tilt-right','Tilt up','M4 15Q12 21 20 15M8 9L12 5 16 9M12 5V14')}
              ${cameraButton('tilt-left','Tilt down','M4 9Q12 3 20 9M8 15L12 19 16 15M12 19V10')}
              <span class="divider"></span>
              ${cameraButton('zoom-out','Zoom out','M5 12H19')}
              <span id="zoom">1×</span>
              ${cameraButton('zoom-in','Zoom in','M5 12H19M12 5V19')}
              <span class="divider"></span>
              <button id="reset" aria-label="Reset view">Reset</button>
            </div>
            <div id="guide" role="group" aria-label="Explain this comparison" hidden>
              ${['Values','Shape','Study','Limits'].map(t=>`<button data-topic="${t.toLowerCase()}" aria-pressed="false">${t}</button>`).join('')}
            </div>
            <div class="tools">
              <button id="explain" aria-controls="guide" aria-expanded="false" hidden>Read</button>
              <button id="motion" aria-controls="film" hidden aria-label="Pause motion">
                <svg width="18" height="18" viewBox="0 0 20 20" aria-hidden="true"><path class="play" d="M5 3L17 10 5 17Z"/><path class="pause" d="M5 3H8V17H5ZM12 3H15V17H12Z"/></svg>
              </button>
              <button id="expand" aria-controls="film" hidden>
                <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
                  <path class="enter" d="M1 6V1H6 M12 1H17V6 M17 12V17H12 M6 17H1V12"/>
                  <path class="exit" d="M1 6H6V1 M12 1V6H17 M17 12H12V17 M6 17V12H1"/>
                </svg><span>Full view</span>
              </button>
            </div>
            </template>
            <a class="static" href="/copper/">Follow one atom →</a>
          </div>
          <div class="pair" id="film" role="group" aria-label="Copper (110) · Figure 4b" aria-describedby="reference illustration">
            ${sphere(labels[0],'ember')}
            ${sphere(labels[1],'iris')}
          </div>
          <div class="definition">
            <p class="camera-state" hidden></p>
            <p class="hint" hidden>Drag to turn <span>·</span> Tap to read</p>
            <p class="purpose" hidden><a href="/copper/">Follow one atom →</a></p>
            <p id="illustration"><span class="facet">(110) surface energy</span> <span class="solid">Model error</span> <span class="dashed">Forecast</span> <span class="dot">Size of miss</span></p>
            <p id="reference">Illustration. Error = model − DFT-PBE estimate. <a id="study-data" href="/studies/copper-110/#copper">Study data →</a></p>
          </div>
          <template><p id="directions" class="sr">Activate to read or close. Left and right arrows turn the pole axis. Up and down tilt it. Plus and minus zoom, Home resets the view. The spheres are symmetric around their own axes.</p></template>
          <span id="status" class="sr" role="status" aria-atomic="true"></span>
        </section>
      </div>
    </div>
  `;
}

function replaceRegion(page, label, content) {
  const start = `<!-- ${label} -->`;
  const end = `<!-- /${label} -->`;
  if (!page.includes(start) || !page.includes(end)) throw Error('Missing ' + label);
  return page.slice(0, page.indexOf(start)) + start + content + page.slice(page.indexOf(end));
}

export function publishInstruments(metals, elements, models, record) {
  // Stamp imports before their parents. Asset URLs survive a cached prior deployment.
  for (const [script, module] of [['/offset/offset.js', '/offset/geometry.js'], ['/marketing-motion.js', '/crystal.mjs']]) {
    const file = local(script);
    writeFileSync(file, readFileSync(file, 'utf8').replace(/from '[^']+';/, `from '${version(module)}';`));
  }
  const points = models.flatMap(model => Object.keys(metals).map(symbol => {
    const [forecast, error] = metals[symbol][model];
    const x = (190 + 220 * forecast).toFixed(3), y = (292 - 220 * error).toFixed(3);
    if (x < 58 || x > 454 || y < 28 || y > 424) throw Error('Point outside the visual essay');
    return `        <circle class="observation" data-label="${symbol} · ${model}" data-prediction="${forecast}" data-observed="${error}" cx="${x}" cy="${y}" r="5"/>`;
  }));
  for (const page of ['', 'copper/', 'approach/', 'research/', 'software/', 'contact/']) {
    const file = local('/' + page + 'index.html');
    let text = readFileSync(file, 'utf8');
    if (!page) {
      const hints = ['ember', 'iris'].map(ink =>
        `  <link rel="preload" as="image" imagesrcset="${candidates(ink)}" imagesizes="${sizes}" fetchpriority="high">`);
      text = replaceRegion(text, 'comparison:hints', '\n' + hints.join('\n') + '\n  ');
      text = replaceRegion(text, 'comparison:stage', comparison(metals, elements));
    } else if (page === 'copper/') {
      text = replaceRegion(text, 'comparison:points', '\n' + points.join('\n') + '\n        ');
      text = replaceRegion(text, 'comparison:source', `<a href="${record}">Source data →</a>`);
    }
    text = text.replace(/(\/(?:assets\/copper\/edition\.js|offset\/[a-z-]+\.(?:css|avif|js)|marketing\.css|marketing-motion\.js|articles\/styles\.css|cut\.css|crystal\.mjs|media\/[a-z-]+\.(?:svg|webp|mp4)))(?:\?v=[a-f0-9]+)?/g, (_, path) => version(path));
    writeFileSync(file, text);
  }
}
