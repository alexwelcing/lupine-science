// Pins the front door's information architecture: one page, one question.
//
//   /             what is this, and is it real?
//   /copper/      archived visual explanation, original evidence intact
//   /results/     what held and what did not?
//   /about/       who, how, contact
//   /corrections/ what did you retract?
//   /articles/    what can I read?   (tests/article-metadata.test.mjs)
//
// It checks the built pages (npm run build) against their sources in
// data/company.json and data/corrections.json, and the word budgets in
// docs/messaging-canon.md. Detail moves; evidence is never dropped: every
// failure and abstention in the data must reach /results/.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { fileURLToPath } from 'node:url';
import {
  loadCompany, loadCorrections, wordCount, rowWords, correctionWords, testedRows, escapeHtml, highlights,
  resultGroups, RESULT_ROW_WORD_BUDGET, CORRECTION_WORD_BUDGET, RESULTS_LEDE, LEAN_SCOPE,
} from '../scripts/lib/discovery.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PUBLIC = path.join(ROOT, 'public');
const read = (...parts) => fs.readFileSync(path.join(PUBLIC, ...parts), 'utf8');
const company = loadCompany(ROOT);
const corrections = loadCorrections(ROOT);

const home = read('index.html');
const homeDocument = new JSDOM(home).window.document;
const homeText = (selector) => homeDocument.querySelector(selector)?.textContent.replace(/\s+/g, ' ').trim() || '';
const copper = read('copper', 'index.html');
const results = read('results', 'index.html');
const about = read('about', 'index.html');
const correctionsPage = read('corrections', 'index.html');
const llms = read('llms.txt');
const sitemap = read('sitemap.xml');

// Count the initial visible scope; the browser tests separately exercise
// revealed controls. Closed disclosures keep their summaries in this budget.
function visibleWords(html) {
  const document = new JSDOM(html).window.document;
  document.querySelectorAll('head, script, style, noscript, template, header, nav, footer:not(#company), .skip, .sr, .sr-only, .visually-hidden, [hidden], [aria-hidden="true"]')
    .forEach((element) => element.remove());
  for (const details of document.querySelectorAll('details:not([open])')) {
    const summary = details.querySelector(':scope > summary');
    details.replaceChildren(...(summary ? [summary] : []));
  }
  const text = [];
  const walker = document.createTreeWalker(document.body, 4); // SHOW_TEXT
  while (walker.nextNode()) text.push(walker.currentNode.nodeValue);
  return wordCount(text.join(' '));
}

test('visible-word budgets count closed disclosure summaries and exclude hidden readouts', () => {
  assert.equal(visibleWords('<h1>One<br>cut. <em>Two models.</em></h1>'), 4);
  assert.equal(visibleWords('<main>Visible <details><summary>Two words</summary><p>Hidden disclosure words</p><details open><summary>Also hidden</summary>Nested body</details></details><p>Still visible</p></main>'), 5);
  assert.equal(visibleWords('<details open><summary>Two words</summary><p>Visible body</p></details>'), 4);
  assert.equal(visibleWords('<p>Visible <span aria-hidden="true">Hidden <b>nested</b></span></p><p class="sr">Screen reader</p><div hidden>Hidden control</div>'), 1);
});

const HOME_BUDGET = 350;
const ABOUT_BUDGET = 450;

test(`homepage stays within ${HOME_BUDGET} visible words`, () => {
  const words = visibleWords(home);
  assert.ok(words <= HOME_BUDGET, `homepage has ${words} visible words`);
});

test(`/copper/ stays within ${HOME_BUDGET} visible words`, () => {
  const words = visibleWords(copper);
  assert.ok(words <= HOME_BUDGET, `/copper/ has ${words} visible words`);
});

test(`/about/ stays within ${ABOUT_BUDGET} visible words`, () => {
  const words = visibleWords(about);
  assert.ok(words <= ABOUT_BUDGET, `/about/ has ${words} visible words`);
});

test(`every /results/ row stays within ${RESULT_ROW_WORD_BUDGET} words`, () => {
  for (const row of testedRows(company)) {
    assert.ok(rowWords(row) <= RESULT_ROW_WORD_BUDGET, `${row.id} has ${rowWords(row)} words`);
  }
});

test(`every corrections entry stays within ${CORRECTION_WORD_BUDGET} words`, () => {
  for (const entry of corrections.entries) {
    assert.ok(correctionWords(entry) <= CORRECTION_WORD_BUDGET, `${entry.id} has ${correctionWords(entry)} words`);
  }
});

test('the two-sphere homepage makes the company purpose and useful next actions explicit', () => {
  assert.equal([...home.matchAll(/<h1\b/g)].length, 1, 'one main headline');
  const headline = home.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)?.[1].replace(/<[^>]+>/g, ' ') || '';
  assert.match(headline, /One cut\.\s+Two models\./);
  assert.ok(wordCount(headline) >= 3 && wordCount(headline) <= 14);
  assert.match(homeText('#instrument .purpose'), /Lupine Science studies why errors arise in atomic simulations.*whether patterns carry across materials/i);
  assert.match(homeText('#opening'), /predict an atomic simulation’s error/);
  assert.match(homeText('.ember [data-text="study"]'), /Splitting a crystal takes energy.*cost per unit of new area.*surface energy.*forecast each model/);
  for (const field of ['name="description"', 'property="og:description"', 'name="twitter:description"']) {
    assert.ok(home.includes(`<meta ${field} content="${escapeHtml(company.oneLiner)}">`), field);
  }
  for (const [href, label] of [['/research/', 'Model builders'], ['/software/', 'Simulation teams']]) {
    assert.match(home, new RegExp(`href="${href}">${label}`));
  }
  for (const href of ['/approach/', '/approach/#ai-assisted-work', '/contact/#research', '/about/#2027']) {
    assert.ok(home.includes(`href="${href}"`), href);
  }
  assert.match(about, /id="2027"/);
  assert.match(home, /founder-led[\s\S]*?AI-operated/);
  assert.match(home, /We believe[\s\S]*?(?:no comparative benchmark|haven’t measured a comparative advantage|comparative advantage has not been measured)/);
  assert.doesNotMatch(headline, /workbench|trust.*prediction|built around AI/i);
});

test('the homepage distinguishes selected numerical examples from simulation and physical validation', () => {
  assert.match(homeDocument.querySelector('#film').getAttribute('aria-label'), /Copper \(110\) · Figure 4b/);
  assert.match(homeText('#illustration'), /\(110\) surface energy/);
  assert.match(homeText('#reference'), /Error = model − approximate DFT-PBE reference.*Calculations, not physical measurements/);
  assert.match(homeText('#illustration'), /Model error.*Forecast.*Size of miss/);
  assert.match(homeText('#reference'), /Conceptual spheres/);
  assert.match(homeText('.ember [data-text="shape"]'), /ring centers.*dotted equator is zero.*±0\.60 J\/m²/);
  assert.match(homeText('.iris [data-text="shape"]'), /1×.*core area.*disk area.*absolute residual.*0\.35 J\/m².*not atomic motion/);
  assert.match(homeText('#scope'), /Residual = model error − forecast/);
  assert.match(homeText('.iris [data-text="values"]'), /No corrected simulation runs here/);
  assert.match(homeText('#arithmetic'), /CHGNet.*understates the shortfall.*MACE-MP-0 medium.*overstates the excess/);
  assert.match(homeText('#arithmetic'), /unrounded Figure 4b values.*not the outcome of a correction experiment/);
  assert.match(home, /The separate correction experiment/);
  assert.match(home, /energy-only correction[\s\S]*?nickel \(9\.7% to 1\.5%\) and copper \(28\.0% to 13\.7%\)[\s\S]*?Force error against a proxy model on 20 nickel \(110\) slabs stayed unchanged/);
  assert.match(home, /No tested correction is ready to deploy/);
  assert.match(home, /correction(?:, transferred)? from elemental metals to two alloys,? worsened median bulk-modulus error from 9\.1% to 16\.9%/);
  for (const id of ['chgnet-energy-correction', 'alloy-correction', 'ambiguity-triage-547']) {
    assert.ok(home.includes(`href="/results/#${id}"`), id);
  }
});

test('the homepage retains full study scope and a source route behind the selected comparisons', () => {
  const row = testedRows(company).find((item) => item.id === 'fcc-110-blind');
  assert.match(home, /three signed errors[\s\S]*?DFT-PBE[\s\S]*?\(100\) and \(111\)[\s\S]*?vacancy formation/i);
  assert.match(home, /For each model and metal[\s\S]*?energy per atom[\s\S]*?zero at twelve(?: neighbors)? by convention[\s\S]*?line from nine and eight neighbors to seven[\s\S]*?eleven-neighbor contribution/);
  assert.match(home, /withheld the[\s\S]*?\(110\) surface-energy error[\s\S]*?seven neighbors[\s\S]*?metal and model were (?:already )?known/);
  assert.match(home, /Nine face-centered cubic metals (?:and|×) four models[\s\S]*?0\.906[\s\S]*?metal-clustered 95% (?:confidence interval|CI) 0\.82–0\.96[\s\S]*?Shuffling metals within (?:each )?models?[\s\S]*?0\.44/i);
  assert.match(home, /[Ss]ignificant for[\s\S]*?three of (?:the )?four models[\s\S]*?MACE-MP-0 medium[\s\S]*?0\.47, p = 0\.10, n = 9/);
  assert.match(home, /cannot establish what (?:an experiment|a laboratory) would measure/);
  assert.match(home, /Not (?:yet )?peer-reviewed or independently reproduced/);
  const statistics = homeText('#evidence p');
  assert.match(statistics, /Nine face-centered cubic metals × four models.*0\.906.*metal-clustered 95% CI 0\.82–0\.96.*(?:permutation null|baseline) near 0\.44.*significant for three of (?:the )?four models/, 'the headline statistic carries its panel, uncertainty and null in the same paragraph');
  assert.ok(home.includes(`href="/research/#${row.id}"`));
  assert.ok(home.includes(`href="${row.href}"`));
  assert.ok(home.includes(`href="${company.featuredStudy.image}"`));
  const data = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'figure-4.json'), 'utf8'));
  assert.ok(home.includes(`href="${data.source}"`), 'the original numerical source remains accessible');
});

test('the sphere comparison has a static path, native controls and opt-out motion', () => {
  assert.match(home, /<a class="static" href="#arithmetic">/);
  for (const id of ['expand','motion','prev','next','explain']) {
    assert.ok(homeDocument.querySelector('button#' + id + '[hidden]'), id);
  }
  assert.equal(homeDocument.querySelector('#comparison dialog, #comparison [aria-modal="true"]'), null);
  assert.deepEqual(Object.keys(JSON.parse(homeDocument.querySelector('.metal').dataset.elements)), ['Ag','Al','Au','Ca','Cu','Ni','Pd','Pt','Sr']);
  for (const topic of ['values','shape','study','limits']) {
    assert.ok(homeDocument.querySelector('#guide button[data-topic="' + topic + '"]'));
    assert.equal(homeDocument.querySelectorAll('.disc .notes [data-text="' + topic + '"]').length, 2);
  }
  for (const id of ['reset','turn-right','turn-left','tilt-right','tilt-left','zoom-in','zoom-out']) {
    assert.ok(homeDocument.querySelector('#camera button#' + id + '[aria-label]'));
  }
  assert.equal(homeDocument.querySelectorAll('input[type=range]').length, 0);
  assert.match(home, /id="status"[^>]*class="sr"[^>]*role="status"[^>]*aria-atomic="true"/);
  assert.equal(homeDocument.querySelectorAll('canvas[aria-hidden="true"]').length, 2);
  assert.equal(homeDocument.querySelectorAll('button.glass[aria-controls="guide"][aria-label]').length, 2);
  for (const asset of ['/offset/ember.webp', '/offset/iris.webp']) {
    assert.ok(home.includes(`src="${asset}"`));
    assert.ok(fs.statSync(path.join(PUBLIC, asset)).size > 0);
  }
  assert.deepEqual(home.match(/<script\b[^>]*\ssrc=[^>]*>/g), ['<script type="module" src="/offset/offset.js">']);
  const player = read('offset', 'offset.js');
  for (const hook of ['prefers-reduced-motion: reduce', 'saveData', 'visibilitychange', 'IntersectionObserver', 'scrollIntoView', 'setPointerCapture', 'ArrowUp', 'Home', 'Play motion', 'cancelAnimationFrame']) {
    assert.ok(player.includes(hook), hook);
  }
  assert.doesNotMatch(player, /requestFullscreen|webkitEnterFullscreen|showModal/);
  assert.doesNotMatch(home + player, /ribbon-gpu|navigator\.gpu|<video\b/);
});

test('both front doors preserve evidence, knowledge and historical fragment routes', () => {
  for (const [name, page] of [['homepage', home], ['/copper/', copper]]) {
    for (const href of ['https://library.lupine.science', 'https://lupi.live', '/articles/', '/corrections/', '/results/']) {
      assert.ok(page.includes(`href="${href}"`), `${name}: ${href}`);
    }
    for (const id of ['hero-title', 'work-title', 'found', 'found-title', 'knowledge-title']) {
      assert.equal(page.split(`id="${id}"`).length - 1, 1, `${name}: legacy fragment #${id}`);
    }
    assert.doesNotMatch(page, /Research connections|latest research|fully verified|all.*verified|complete.*verification/i);
  }
  for (const target of ['/results/#reference-tests', '/results/#error-patterns', '/research/#execution']) {
    assert.ok(home.includes(`href="${target}"`), `homepage: ${target}`);
  }
  const retiredControls = new Set(['error-film', 'film-caption', 'film-controls', 'film-description', 'film-scrub', 'film-status', 'film-toggle', 'forward', 'frame-name', 'previous', 'selection', 'site-index']);
  for (const [, id] of copper.matchAll(/\bid="([^"]+)"/g)) {
    assert.equal(copper.split(`id="${id}"`).length - 1, 1, `/copper/: unique #${id}`);
    if (!retiredControls.has(id)) {
      assert.equal(home.split(`id="${id}"`).length - 1, 1, `homepage: retained content fragment #${id}`);
    }
  }
  assert.match(copper, /<meta name="robots" content="noindex(?:,follow)?">/);
  assert.match(copper, /<link rel="canonical" href="https:\/\/lupine\.science\/copper\/">/);
  assert.match(home, /<link rel="canonical" href="https:\/\/lupine\.science\/">/);
  for (const marker of ['jsonld', 'found', 'next', 'footer']) {
    assert.ok(copper.includes(`<!-- discovery:${marker} -->`) && copper.includes(`<!-- /discovery:${marker} -->`), `/copper/ generated ${marker} region`);
  }
});

test('/copper/: homepage leads with simulation error, concrete audiences and research conversations', () => {
  assert.equal([...copper.matchAll(/<h1\b/g)].length, 1, 'one main headline');
  const headline = copper.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)?.[1].replace(/<[^>]+>/g, ' ') || '';
  assert.ok(wordCount(headline) >= 3 && wordCount(headline) <= 14, 'short, readable main headline');
  const opening = copper.slice(copper.indexOf('id="opening"'), copper.indexOf('id="inside"'));
  assert.match(opening, /Errors in atomic simulations[\s\S]*?<h1/);
  assert.match(headline, /cost\s+of\s+a cut/i);
  assert.match(opening, /copper crystal.*energy.*three errors measured against reference calculations.*predict.*simulation.*error.*new cut\?/i);
  assert.match(company.oneLiner, /three errors measured against reference calculations.*predict.*error/i);
  assert.match(opening, /href="#inside"/);
  assert.match(company.oneLiner, /errors in atomic simulations/);
  assert.match(copper, /href="\/research\/">Model builders/);
  assert.match(copper, /href="\/software\/">Simulation teams/);
  assert.ok(copper.indexOf('id="found"') < copper.indexOf('id="ai-method-title"'), 'research proof precedes the supporting operating method');
  for (const field of ['name="description"', 'property="og:description"', 'name="twitter:description"']) {
    assert.ok(copper.includes(`<meta ${field} content="${escapeHtml(company.oneLiner)}">`), field);
  }
  assert.match(copper, /href="\/approach\/"/);
  assert.match(copper, /href="\/contact\/#research"/);
  assert.match(copper, /founder-led/i);
  assert.match(copper, /href="\/about\/#2027"/);
  assert.match(about, /id="2027"/);
  assert.match(copper, /We believe .*no comparative benchmark/);
  assert.doesNotMatch(headline, /workbench|trust.*prediction|built around AI/i, 'retired positioning is not the company identity');
});

test('/copper/: the ranking example explains the property, basis for comparison and size of the miss', () => {
  const example = copper.slice(copper.indexOf('id="questions-title"'), copper.indexOf('<!-- discovery:found -->'));
  const ranking = testedRows(company).find((row) => row.id === 'surface-energy-rankings');
  assert.match(example, /cost per unit of new area is <strong>surface energy<\/strong>/);
  assert.match(example, /Four models nearly.*ranking of the tested metals.*published reference values.*tens of percent/);
  assert.ok(example.includes(`href="${ranking.href}"`), 'direct link to the ranking study');
});

test('/copper/: the featured study shows its scope and links directly to the full statistical record', () => {
  const feature = company.featuredStudy;
  assert.equal(feature.resultId, 'fcc-110-blind', 'the selected study has an existing evidence record');
  const row = testedRows(company).find((item) => item.id === feature.resultId);
  const found = copper.slice(copper.indexOf('<!-- discovery:found -->'), copper.indexOf('<!-- /discovery:found -->'));
  assert.match(found, /nine face-centered cubic metals.*three signed errors.*model estimate minus its reference calculation.*DFT-PBE.*approximations/i);
  assert.match(found, /surface energy errors on \(100\) and \(111\).*error in vacancy formation energy.*each metal and model.*extrapolated linearly to seven neighbors.*eleven-neighbor contribution.*withheld \(110\) surface-energy error/);
  assert.match(found, /36 pairs.*0\.906.*metal-clustered 95% confidence interval 0\.82–0\.96.*Shuffling metals within models.*0\.44.*significant for three of four models/);
  assert.ok(found.includes(`href="/research/#${row.id}"`), 'method and complete scope are one click away');
  const research = read('research', 'index.html');
  const target = research.split(`id="${row.id}">`)[1]?.split('</article>')[0] || '';
  assert.ok(target.includes(escapeHtml(row.scope)), 'all model, panel, null and uncertainty qualifiers travel with the number');
  // SVG circles have r="5". Only prose can assert a correlation.
  const coefficients = [...found.matchAll(/<p\b[^>]*>([\s\S]*?)<\/p>/g)]
    .map(match => match[1].replace(/<[^>]+>/g, ' '))
    .filter(text => /\br\s*=|\b0\.906\b/.test(text));
  assert.equal(coefficients.length, 1, 'exactly one statistical result in the narrative');
  assert.match(coefficients[0], /36 pairs.*0\.906.*metal-clustered 95% confidence interval 0\.82–0\.96.*0\.44.*three of four models/);
  assert.ok(found.includes(`href="${row.href}"`), 'the figure and summary lead to the original study');
  assert.ok(found.includes(`href="${feature.image}"`), 'direct link to the original figure');
  assert.equal(feature.image, '/articles/a-smooth-environment-resolved-error-field/fig4.png');
  assert.ok(fs.existsSync(path.join(PUBLIC, feature.image.slice(1))), 'published figure exists');
  assert.equal([...found.matchAll(/<figure\b/g)].length, 1, 'one source figure');
  assert.match(found, /Not yet peer-reviewed/i);
  assert.match(found, /Nickel.*9\.7% → 1\.5%[\s\S]*?Copper.*28\.0% → 13\.7%[\s\S]*?CHGNet’s \(110\) surface energy.*Force error.*proxy model on 20 Ni\(110\) slabs stayed unchanged/);
  assert.match(found, /href="\/results\/#chgnet-energy-correction"/);
  assert.match(found, /No tested correction is ready to deploy/i);
  assert.match(found, /href="\/results\/"/);
  assert.doesNotMatch(copper, /found-card|workbench-figure|Capability map/);
});

test('/copper/ preserves knowledge and evidence routes without promising Library freshness', () => {
  for (const href of ['https://library.lupine.science', '/articles/', '/corrections/', '/results/']) {
    assert.ok(copper.includes(`href="${href}"`), `${href} remains accessible`);
  }
  assert.doesNotMatch(copper, /Research connections|latest research|fully verified|all.*verified|complete.*verification/i);
  assert.doesNotMatch(copper, /ribbon-gpu|navigator\.gpu/);
  assert.equal([...copper.matchAll(/<canvas\b/g)].length, 1, 'only the labelled crystal illustration uses canvas');
  for (const target of ['/results/#reference-tests', '/results/#error-patterns', '/research/#execution']) {
    assert.ok(copper.includes('href="' + target + '"'), target);
  }
  assert.match(copper, /href="https:\/\/lupi\.live"/);
  for (const id of ['hero-title', 'work-title', 'found', 'found-title', 'knowledge-title']) {
    assert.equal(copper.split('id="' + id + '"').length - 1, 1, 'legacy fragment #' + id);
  }
  for (const gone of [/class="tested-table"/, /id="lean"/, /rail-ledger/, /Recent notes/, /scope-strip/]) {
    assert.doesNotMatch(copper, gone);
  }
});

test('the previous evidence selections still resolve, including the open and negative cases', () => {
  const selections = highlights(company);
  assert.deepEqual(selections.map((h) => h.status), ['Supported', 'Open', 'Failed']);
  for (const item of selections) {
    const [url, id] = item.href.split('#');
    const html = read(url, 'index.html');
    if (id) assert.ok(html.includes('id="' + id + '"'), item.href);
    assert.ok(item.text.split(/(?<=\.)\s+/).length <= 2);
  }
  assert.match(selections[1].text, /a ceiling|still open/);
  assert.match(selections[2].text, /547/);
  assert.match(selections[2].text, /none of three|0\s*(?:\/|of)\s*3/);
  assert.match(selections[2].title, /triage/i);
});

test('/copper/: the scroll film includes an equivalent still sequence and opt-in video export', () => {
  assert.match(copper, /<figure class="camera"[^>]*aria-describedby="film-description film-caption"/);
  assert.match(copper, /id="film-caption".*Conceptual illustration/);
  assert.match(copper, /id="film-description".*Orange marks cut faces.*central atom.*Lines show neighbors/);
  assert.match(copper, /<canvas[^>]*id="error-film"[^>]*aria-hidden="true"/);
  for (const name of ['split', 'bulk', 'surface']) {
    const asset = '/media/copper-' + name + '.webp';
    assert.ok(copper.includes('src="' + asset + '"'));
    assert.ok(fs.statSync(path.join(PUBLIC, asset)).size > 0);
  }
  assert.match(copper, /href="\/media\/copper-cut.mp4"/);
  assert.doesNotMatch(copper, /<(?:video|source)\b|\bsrc="[^"]*\.mp4/);
  assert.match(copper, /id="film-controls"[^>]*hidden/);
  assert.match(copper, /<button[^>]*id="film-toggle"[^>]*aria-label="Pause motion"[^>]*aria-controls="film"/);
  assert.match(copper, /<input id="film-scrub" type="range"[^>]*aria-label="Explore the visual essay"/);
  for (const label of ['Previous passage', 'Next passage', 'Previous data point', 'Next data point']) {
    assert.ok(copper.includes('aria-label="' + label + '"'), label);
  }
  assert.deepEqual(copper.match(/<script\b[^>]*\ssrc=[^>]*>/g), ['<script type="module" src="/marketing-motion.js">']);
  const player = read('marketing-motion.js');
  assert.match(player, /prefers-reduced-motion: reduce/);
  assert.match(player, /saveData/);
  assert.match(player, /visibilitychange/);
  assert.match(player, /IntersectionObserver/);
  assert.match(copper, /id="film-status"[^>]*role="status"/);
  assert.match(player, /aria-valuetext/);
  assert.match(player, /scrollPaddingTop/);
  assert.match(player, /scrollMarginTop/);
  assert.match(player, /Play motion/);
  assert.doesNotMatch(player, /navigator\.gpu|ribbon-gpu/);
});

test('the geometric cut preserves the exact nearest-neighbor shell independently of the plotted evidence', async () => {
  const { crystalSites } = await import('../public/crystal.mjs');
  const sites = crystalSites();
  const neighbors = sites.filter(p => p.shell);
  assert.equal(sites.filter(p => p.center).length, 1);
  assert.equal(neighbors.length, 12);
  assert.equal(new Set(neighbors.map(p => [p.x,p.y,p.z].join(','))).size, 12);
  assert.ok(neighbors.every(p => p.x**2 + p.y**2 + p.z**2 === 2));
  assert.equal(neighbors.filter(p => p.z <= 0).length, 8);
  assert.equal(neighbors.filter(p => p.z > 0).length, 4);
  assert.doesNotMatch(read('crystal.mjs'), /figure-4|gamma110|\.observation/);
});

test('/copper/: every mark reproduces the matching predicted and reference-relative error in Figure 4b', () => {
  const data = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'figure-4.json'), 'utf8'));
  assert.equal(data.blob, 'd87f4a67f9a9537403b85535d57d8293dc1a1144');
  assert.ok(copper.includes('href="' + data.source + '"'));
  assert.match(copper, /Study data.*Figure 4b.*J\/m²/);
  const labels = { chgnet:'CHGNet', 'mace-mp-small':'MACE-MP-0 small', 'mace-mp-medium':'MACE-MP-0 medium', 'mace-mpa-0-medium':'MACE-MPA-0' };
  const dots = [...copper.matchAll(/<circle class="observation" data-label="([^"]+)" data-prediction="([^"]+)" data-observed="([^"]+)" cx="([^"]+)" cy="([^"]+)"/g)];
  assert.equal(dots.length, 36);
  assert.equal(data.cells.length, 36);
  assert.equal(new Set(dots.map(d => d[1])).size, 36);
  for (const [i, [model, metal, predicted, observed]] of data.cells.entries()) {
    const [, label, p, o, x, y] = dots[i];
    assert.equal(label, metal + ' · ' + labels[model]);
    assert.equal(Number(p), predicted);
    assert.equal(Number(o), observed);
    assert.ok(Math.abs((x - 58) / 220 - .6 - predicted) < .000003);
    assert.ok(Math.abs((424 - y) / 220 - .6 - observed) < .000003);
  }
});

test('direction articles remain indexed as direction, and conference appearances are not papers', () => {
  const index = read('articles', 'index.html');
  assert.match(index, /<details id="direction">/);
  for (const file of fs.readdirSync(path.join(ROOT, 'articles')).filter((name) => name.endsWith('.md'))) {
    const source = fs.readFileSync(path.join(ROOT, 'articles', file), 'utf8');
    if (/^> \*\*Status:\*\*\s*Direction\s*$/m.test(source)) {
      assert.ok(index.includes(`href="/articles/${file.replace(/\.md$/, '')}/"`), `${file} remains indexed`);
    }
  }
  for (const page of [home, copper]) {
    assert.match(page, /<span class="next-k">Next<\/span> <a href="\/articles\/tms-2027-measuring-what-we-can-trust\/">TMS2027, Orlando, 14–18 March 2027 — poster<\/a>/);
    assert.match(page, /\(a conference presentation, not a paper\)/);
  }
});

test('/results/ carries every tested row, the cannot-claim list, the Lean scope and the ledgers', () => {
  assert.ok(results.includes(`<p class="lead">${RESULTS_LEDE}</p>`));
  for (const row of testedRows(company)) {
    const at = results.indexOf(`<tr id="${row.id}">`);
    assert.ok(at > 0, `${row.id} missing from /results/`);
    assert.equal(results.split(`<tr id="${row.id}">`).length - 1, 1, `${row.id} appears exactly once`);
    const tr = results.slice(at, results.indexOf('</tr>', at));
    assert.match(tr, new RegExp(`<span class="result result-[a-z-]+">${row.status}</span>`), row.id);
    assert.ok(tr.includes(escapeHtml(row.scope)), `${row.id} retains every scope qualifier`);
    assert.ok(tr.includes(escapeHtml(row.what)), `${row.id} retains its question`);
    assert.ok(tr.includes(`href="${escapeHtml(row.href)}"`), `${row.id} retains its evidence link`);
  }
  const statuses = new Set(testedRows(company).map((r) => r.status));
  for (const required of ['Supported', 'Open', 'Failed', 'Abstained']) assert.ok(statuses.has(required), `no ${required} row`);
  assert.match(results, /<h2 id="cannot">What we cannot claim<\/h2>/);
  for (const c of company.cannotClaim) assert.ok(results.includes(c.text), `cannot-claim item missing: ${c.text}`);
  assert.ok(results.includes(LEAN_SCOPE));
  assert.match(results, /26 of 36 \(27 of 36 at float64\)/);
  assert.match(results, /href="https:\/\/github\.com\/alexwelcing\/lupine-rhizo\/blob\/main\/docs\/conjectures\/ledger\.md"/);
  assert.match(results, /href="\/corrections\/"/);
  assert.match(results, /little or no advantage over a common-direction baseline/);
  // qualifiers moved off the homepage land here, not nowhere
  const alloy = results.slice(results.indexOf('<tr id="alloy-correction">'));
  assert.match(alloy.slice(0, alloy.indexOf('</tr>')), /Our supported results are mostly on elemental metals; the 21-material set includes B2-NiAl and L1₂-Ni₃Al\./);
});

test('/results/ organizes complete evidence under research questions', () => {
  const groups = resultGroups(company);
  assert.ok(groups.length >= 3 && groups.length <= 4, 'a focused set of research questions');
  assert.deepEqual(groups.flatMap((group) => group.rows.map((row) => row.id)).sort(), testedRows(company).map((row) => row.id).sort());
  for (const group of groups) {
    assert.ok(group.rows.length > 0, `${group.id} is not empty`);
    assert.ok(results.includes(`<a href="#${group.id}">${group.title}</a>`), `${group.id} is navigable`);
    const section = results.match(new RegExp(`<section class="result-question" aria-labelledby="${group.id}">([\\s\\S]*?)<\\/section>`))?.[1] || '';
    assert.ok(section.includes(`<h3 id="${group.id}">${group.title}</h3>`));
    for (const row of group.rows) assert.ok(section.includes(`<tr id="${row.id}">`), `${row.id} stays in its question`);
  }
  // These historical anchors are public evidence links, independent of how
  // the current canonical data is rearranged.
  for (const id of [
    'fcc-110-blind', 'chgnet-energy-correction', 'surface-energy-rankings', 'shared-direction-21',
    'elastic-ceiling-16', 'small-cell-elastic', 'global-elastic-correction', 'alloy-correction',
    'round-4-barriers', 'round-4-lattice-elastic', 'round-4-adsorption', 'round-4-magnetism',
    'projection-law-round-2', 'round-5-barrier-correction', 'sparse-dft-anchors', 'ambiguity-triage-547',
  ]) assert.ok(results.includes(`<tr id="${id}">`), `${id} historical anchor preserved`);
});

test('question grouping rejects omitted, duplicate and unknown evidence rows', () => {
  const missing = structuredClone(company);
  missing.resultGroups[0].rows.pop();
  assert.throws(() => resultGroups(missing), /has no question group/);
  const duplicate = structuredClone(company);
  duplicate.resultGroups[1].rows.push(duplicate.resultGroups[0].rows[0]);
  assert.throws(() => resultGroups(duplicate), /appears in more than one group/);
  const unknown = structuredClone(company);
  unknown.resultGroups[0].rows.push('unpublished-test');
  assert.throws(() => resultGroups(unknown), /names unknown row/);
});

test('/results/ separates software from physics and includes the newer negative triage', () => {
  const triage = testedRows(company).find((row) => row.id === 'ambiguity-triage-547');
  assert.equal(triage?.status, 'Failed');
  assert.match(triage.scope, /547 held-out cases/);
  assert.match(triage.scope, /none of three.*preregistered matched-budget controls.*95% cluster-bootstrap lower bound/);
  assert.ok(triage.href, 'negative result links its source');
  const section = results.match(/<section class="results-instrumentation"[\s\S]*?<\/section>/)?.[0] || '';
  assert.match(section, /Software · separate from research verdicts/);
  assert.match(section, /i-PI proxy routing is CI-tested with stock LAMMPS \(fix ipi\)/);
  assert.match(section, /CP2K, Quantum ESPRESSO and VASP\/ASE snippets are documented, not CI-tested/);
  assert.match(section, /does not establish model accuracy or a deployable correction/);
  assert.ok(section.includes(`href="${company.instrumentation.href}"`), 'release evidence retained');
});

test('/results/ dates source coverage from the cited research statement', () => {
  const provenance = company.resultProvenance;
  assert.ok(provenance, 'source coverage is explicit in canonical data');
  const direction = fs.readFileSync(path.join(ROOT, 'RESEARCH_DIRECTION.md'), 'utf8');
  const sourceUpdated = direction.match(/updated (\d{4}-\d{2}-\d{2})/)?.[1];
  assert.ok(sourceUpdated, 'research statement declares its update date');
  assert.equal(provenance.sourceUpdated, sourceUpdated, 'source coverage follows the actual cited document');
  assert.match(provenance.href, /\/blob\/[a-f\d]{40}\/RESEARCH_DIRECTION\.md/);
  assert.match(results, new RegExp(`Results · Sources through <time datetime="${sourceUpdated}">`));
  assert.ok(results.includes(`href="${provenance.href}"`), 'dated source is inspectable');
  assert.ok(results.includes(`href="${provenance.contextHref}"`), 'release context is inspectable');
  const structured = JSON.parse(results.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)?.[1] || '{}');
  assert.equal(structured.dateModified, undefined, 'article publication dates are not invented Results update dates');
  assert.equal(structured.datePublished, undefined, 'source coverage is not a new experiment publication');
  assert.ok(JSON.stringify(structured.citation).includes(provenance.href), 'JSON-LD cites the dated source');
});

test('the negative triage summary agrees with both cited source records', () => {
  const triage = testedRows(company).find((row) => row.id === 'ambiguity-triage-547');
  const direction = fs.readFileSync(path.join(ROOT, 'RESEARCH_DIRECTION.md'), 'utf8');
  const release = fs.readFileSync(path.join(ROOT, 'articles', 'lupine-1-0-proof-carrying-atomistic-observatory.md'), 'utf8');
  assert.match(triage.scope, /547 held-out cases/);
  for (const domain of ['electronic/spin branches', 'local elasticity', 'Li-ion migration']) {
    assert.ok(triage.scope.includes(domain), `triage scope keeps ${domain}`);
  }
  for (const [name, source] of [['research direction', direction], ['release note', release]]) {
    assert.match(source, /547/, `${name}: evaluation size`);
    assert.match(source, /0\s*(?:\/|of)\s*3/, `${name}: no policy promoted`);
    assert.match(source, /preregistered/i, `${name}: gates set in advance`);
    assert.match(source, /matched[ -](?:DFT reference )?budgets?|matched-budget/i, `${name}: comparison budget`);
    assert.match(source, /95% cluster-bootstrap lower bound/, `${name}: uncertainty criterion`);
  }
  const releaseDate = release.match(/^> \*\*Date:\*\*\s*(\d{4}-\d{2}-\d{2})/m)?.[1];
  assert.equal(releaseDate, '2026-12-18', 'the earlier release remains the original context, not a new experiment');
});

test('results remain reachable through Research, the footer, the sitemap and llms.txt', () => {
  for (const [name, page] of [['/about/', about], ['/results/', results], ['/corrections/', correctionsPage]]) {
    assert.match(page, /<nav class="site-nav" aria-label="Primary">[\s\S]*?<a href="\/research\/"/, `${name} nav`);
    assert.match(page, /<nav class="foot-nav" aria-label="Footer">[\s\S]*?<a href="\/results\/">Results<\/a>/, `${name} footer`);
  }
  assert.match(home, /<nav class="foot-nav" aria-label="Footer">[\s\S]*?<a href="\/results\/">Results<\/a>/);
  assert.match(sitemap, /<loc>https:\/\/lupine\.science\/results\/<\/loc>/);
  assert.match(llms, /^- Results \(what held and what did not, each with its scope\): https:\/\/lupine\.science\/results\/$/m);
});

test('About identifies the company, its accountable founder and inspectable public record', () => {
  const facts = [...about.matchAll(/<div(?: id="[a-z]+")?><dt>([^<]+)<\/dt>/g)].map((m) => m[1]);
  assert.deepEqual(facts, ['Company', 'Mission', 'Stage', 'Founder', 'Contact', 'Phone', 'Licences', 'Next appearance']);
  assert.match(about, /<dt>Phone<\/dt><dd><a href="tel:\+19404000727">940-400-0727<\/a> · <a href="\/contact\/">/);
  assert.match(about, /<div id="contact"><dt>Contact<\/dt><dd>Research partners, model builders, press and investors: /);
  const how = about.match(/<h2 id="how-we-work">How we work<\/h2>\s*<ul>([\s\S]*?)<\/ul>/)?.[1] || '';
  assert.equal([...how.matchAll(/<li>/g)].length, 3);
  assert.match(about, /href="https:\/\/github\.com\/alexwelcing\/lupine-rhizo\/blob\/main\/docs\/ai-and-data\.md"/);
  const faq = about.slice(about.indexOf('<h2 id="faq">'));
  const questions = [...faq.matchAll(/<h3>([^<]+)<\/h3>/g)].map((m) => m[1]);
  assert.equal(questions.length, 3);
  assert.match(questions[0], /peer-reviewed/);
  assert.match(questions[1], /multi-head/);
  assert.match(questions[2], /reuse your data/);
  assert.doesNotMatch(about, /What we cannot claim|Milestones|Latest notes/);
  assert.ok(about.includes(company.mission));
  assert.ok(about.includes(company.stage));
  assert.doesNotMatch(about, /Lupine Desktop and lupinectl (?:both )?(?:support|provide) local trajectory inspection, reference comparisons and simulation supervision/);
  assert.ok(about.includes(company.description), 'About renders the canonical company description');
  assert.ok(about.includes(company.founder.name));
  assert.match(about, /founder|responsib/i);
  assert.match(about, /No Lupine paper has been peer-reviewed or accepted yet\./);
  assert.match(about, /href="\/contact\/"/);
  assert.match(about, /href="\/corrections\/"/);
  assert.match(about, /CC BY 4\.0/);
  assert.match(about, /MIT/);
});

test('Figure 4 uses linear continuation and the correction note identifies the separate cubic fit', () => {
  const note = read('articles', 'a-smooth-environment-resolved-error-field', 'index.html');
  assert.match(note, /extrapolates linearly to coordination 7.*subsurface contribution at 11/);
  assert.match(note, /For this separate experiment we used a cubic function/);
  assert.match(note, /href="\/corrections\/#figure-4-method"/);
  assert.match(correctionsPage, /id="figure-4-method"[\s\S]*?common\.py#L355-L394/);
});

test('/corrections/ keeps every retired claim, each as Was / Now / Why with a date', () => {
  const ids = corrections.entries.map((e) => e.id);
  for (const id of [
    'verified-ai-predictions', 'runtime-correction', 'shared-directions', 'theorem-counts', 'elastic-correction',
    'gigatonnes', 'partners', 'environmental-series', 'proof-pack', 'tms-abstract', 'seventy-two-percent',
    'universal-underprediction', 'investor-material', 'funding-line',
  ]) {
    assert.ok(ids.includes(id), `corrections entry ${id} was dropped`);
    assert.match(correctionsPage, new RegExp(`<h2 id="${id}">`));
  }
  // a compacted entry keeps every disclosed failure it carried
  const tms = correctionsPage.slice(correctionsPage.indexOf('<h2 id="tms-abstract">'));
  assert.match(tms.slice(0, tms.indexOf('</dl>')), /classical alignment did not predict foundation-model alignment/);
  const intro = corrections.intro.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');
  assert.equal(intro.split(/(?<=[.!?])\s+/).length, 1, 'the intro is one sentence');
  assert.match(correctionsPage, /Corrections log · updated <time datetime="\d{4}-\d{2}-\d{2}">/);
});

test('llms.txt: facts, publication status, key links, then titles with status and URL only', () => {
  const sections = [...llms.matchAll(/^## (.+)$/gm)].map((m) => m[1]);
  assert.deepEqual(sections, ['Company facts', 'Publication status', 'Key links', 'Articles', 'Direction']);
  for (const link of [
    'https://lupine.science/results/', 'https://lupine.science/about/', 'https://lupine.science/corrections/',
    'https://library.lupine.science', 'https://lupi.live', 'https://github.com/alexwelcing/lupine-rhizo',
    'https://github.com/alexwelcing/lupine',
  ]) {
    assert.ok(llms.includes(`: ${link}\n`), `llms.txt key links miss ${link}`);
  }
  const articleLines = llms.slice(llms.indexOf('## Articles')).split('\n').filter((l) => l.startsWith('- '));
  assert.ok(articleLines.length > 0);
  for (const line of articleLines) {
    assert.match(line, /^- \[[^\]]+\]\(https:\/\/lupine\.science\/articles\/[a-z0-9-]+\/\): (Published|Working draft|Direction)$/, line);
  }
});

test('the README fits on one screen and points to docs/ for the rest', () => {
  const readme = fs.readFileSync(path.join(ROOT, 'README.md'), 'utf8');
  const lines = readme.trimEnd().split('\n');
  assert.ok(lines.length <= 45, `README.md has ${lines.length} lines`);
  assert.match(readme, /^## More$/m);
  for (const m of readme.matchAll(/\]\((docs\/[^)]+\.md)\)/g)) {
    assert.ok(fs.existsSync(path.join(ROOT, m[1])), `README links missing ${m[1]}`);
  }
});
