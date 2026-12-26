// Pins the front door's information architecture: one page, one question.
//
//   /             what is this, and is it real?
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
import { fileURLToPath } from 'node:url';
import {
  loadCompany, loadCorrections, wordCount, rowWords, correctionWords, testedRows, highlights,
  resultGroups, RESULT_ROW_WORD_BUDGET, CORRECTION_WORD_BUDGET, RESULTS_LEDE, LEAN_SCOPE,
} from '../scripts/lib/discovery.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PUBLIC = path.join(ROOT, 'public');
const read = (...parts) => fs.readFileSync(path.join(PUBLIC, ...parts), 'utf8');
const company = loadCompany(ROOT);
const corrections = loadCorrections(ROOT);

const home = read('index.html');
const results = read('results', 'index.html');
const about = read('about', 'index.html');
const correctionsPage = read('corrections', 'index.html');
const llms = read('llms.txt');
const sitemap = read('sitemap.xml');

// The front door is static HTML. Strip its non-content containers before
// counting, so this structure/copy gate does not need the article DOM stack.
// This is deliberately limited to these committed page shells, not a general
// HTML parser; browser checks cover rendering and accessibility separately.
function visibleWords(html) {
  const content = html
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<(head|script|style|noscript|template|header|nav|footer)\b[^>]*>[\s\S]*?<\/\1>/gi, '')
    .replace(/<a\b[^>]*class="[^"]*\bskip\b[^"]*"[^>]*>[\s\S]*?<\/a>/gi, '')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&(?:quot|apos|lt|gt);/g, ' ')
    .replace(/&#(\d+);/g, (_, code) => String.fromCodePoint(Number(code)))
    .replace(/&#x([a-f\d]+);/gi, (_, code) => String.fromCodePoint(parseInt(code, 16)));
  return wordCount(content);
}

const HOME_BUDGET = 350;
const ABOUT_BUDGET = 450;

test(`homepage stays within ${HOME_BUDGET} visible words`, () => {
  const words = visibleWords(home);
  assert.ok(words <= HOME_BUDGET, `homepage has ${words} visible words`);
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

test('homepage introduces the research workbench with routes to software and a conversation', () => {
  const hero = home.match(/<section class="hero"[\s\S]*?<\/section>/)?.[0] || '';
  assert.equal([...home.matchAll(/<h1\b/g)].length, 1, 'one main headline');
  const headline = hero.match(/<h1[^>]*>([\s\S]*?)<\/h1>/)?.[1] || '';
  assert.ok(wordCount(headline) >= 3 && wordCount(headline) <= 14, 'short, readable main headline');
  assert.match(headline, /research workbench/i, 'headline names the instrumentation proposition');
  assert.match(headline, /materials AI/i, 'headline names the field it serves');
  assert.ok(home.includes(`<p>${company.oneLiner}</p>`), 'one-liner verbatim');
  assert.ok(home.includes(`Our mission: ${company.mission}`), 'mission verbatim');
  const routes = hero.match(/<div class="routes">([\s\S]*?)<\/div>/)?.[1] || '';
  const buttons = [...routes.matchAll(/<a[^>]*href="([^"]+)"[^>]*>([^<]+)/g)].map((m) => [m[1], m[2].trim()]);
  assert.deepEqual(buttons.map(([href]) => href), ['/articles/lupine-1-0-proof-carrying-atomistic-observatory/', '/about/#contact']);
  assert.match(buttons[0][1], /Lupine 1\.0/i);
  assert.match(buttons[1][1], /discuss|talk|contact|research/i);
  const stage = hero.match(/<p class="hero-stage">([\s\S]*?)<\/p>/)?.[1] || '';
  assert.match(stage, /early.stage|founder-led/i, 'company stage is visible beside the introduction');
  assert.match(stage, /not (?:yet )?peer-reviewed|no.*peer-reviewed/i, 'review status is visible beside the introduction');
  assert.match(stage, /correction.*(?:research|not.*deploy|not.*product)|no.*(?:deployable correction|correction.*ready to deploy)/i, 'correction boundary stays with the proposition');
});

test('homepage evidence: exactly three scoped cards, including the newer negative triage', () => {
  const found = home.slice(home.indexOf('<!-- discovery:found -->'), home.indexOf('<!-- /discovery:found -->'));
  const cards = found.split('<article class="found-card">').slice(1);
  assert.equal(cards.length, 3);
  assert.deepEqual(highlights(company).map((h) => h.status), ['Supported', 'Open', 'Failed']);
  for (const [i, h] of highlights(company).entries()) {
    assert.match(cards[i], new RegExp(`<span class="result result-${h.status.toLowerCase()}">${h.status}</span>`));
    assert.ok(cards[i].includes(`href="${h.href}"`), `card ${i + 1} links its evidence`);
    const sentences = h.text.split(/(?<=\.)\s+/).length;
    assert.ok(sentences <= 2, `card ${i + 1} has ${sentences} sentences`);
  }
  assert.match(cards[1], /a ceiling|still open/);
  assert.match(cards[2], /547/);
  assert.match(cards[2], /none of three|0\s*(?:\/|of)\s*3|no.*(?:policy|policies).*promot/i);
  assert.match(cards[2], /triage/i);
  assert.match(found, /<a href="\/results\/">Every result, failures included/);
});

test('homepage labels the 2027 direction and leads with actual instrument functions', () => {
  const thesis = home.match(/<section class="[^"]*\bdecision-context\b[^"]*"[\s\S]*?<\/section>/)?.[0] || '';
  assert.match(thesis, /Our 2027 direction/);
  assert.match(thesis, /From models to scientific workflows/);
  assert.match(thesis, /href="\/about\/#2027"/);
  assert.match(about, /id="2027"/);
  const work = home.match(/<div class="work-grid">([\s\S]*?)<\/div>/)?.[1] || '';
  assert.equal([...work.matchAll(/<h3\b/g)].length, 3, 'three instrument functions');
  assert.match(work, /trajector/i);
  assert.match(work, /reference/i);
  assert.match(work, /supervis/i);
  assert.match(work, /local/i);
  assert.match(work, /i-PI proxy routing is CI-tested with stock LAMMPS \(fix ipi\); CP2K, QE and VASP\/ASE snippets are documented, not CI-tested\./);
  assert.doesNotMatch(work, /Stock LAMMPS is CI-tested/i, 'the CI claim describes proxy routing, not LAMMPS generally');
  const release = fs.readFileSync(path.join(ROOT, 'articles', 'lupine-1-0-proof-carrying-atomistic-observatory.md'), 'utf8');
  const evidenceStatus = release.match(/^> \*\*Evidence Status:\*\*\s*(.+)$/m)?.[1] || '';
  assert.match(evidenceStatus, /In-flight i-PI proxy routing is CI-tested against stock LAMMPS \(fix ipi\)/);
  assert.match(evidenceStatus, /CP2K, Quantum ESPRESSO, and VASP\/ASE downstream snippets.*not yet CI-tested/);
  assert.match(work, /confidence-head.*untested/);
});

test('homepage distinguishes the Library and preserves access to detailed research', () => {
  const knowledge = home.match(/<section class="knowledge"[\s\S]*?<\/section>/)?.[0] || '';
  assert.match(knowledge, /href="https:\/\/library\.lupine\.science"/);
  assert.match(knowledge, /href="\/articles\/"/);
  assert.match(knowledge, /href="\/corrections\/"/);
  assert.doesNotMatch(knowledge, /Research connections|latest research|fully verified|all.*verified|complete.*verification/i, 'Library links do not promise inaccessible features or freshness');
  assert.match(home, /href="\/articles\/lupine-1-0-proof-carrying-atomistic-observatory\/"/);
  assert.match(home, /<span class="next-k">Next<\/span> <a href="\/articles\/tms-2027-measuring-what-we-can-trust\/">TMS2027, Orlando, 14–18 March 2027 — poster<\/a>/);
  assert.match(home, /\(a conference presentation, not a paper\)/);
  // Direction pieces retain their existing URLs and distinct knowledge role
  // through the research index, rather than becoming marketing promises.
  const index = read('articles', 'index.html');
  assert.match(index, /<details id="direction">/);
  for (const file of fs.readdirSync(path.join(ROOT, 'articles')).filter((name) => name.endsWith('.md'))) {
    const source = fs.readFileSync(path.join(ROOT, 'articles', file), 'utf8');
    if (/^> \*\*Status:\*\*\s*Direction\s*$/m.test(source)) {
      assert.ok(index.includes(`href="/articles/${file.replace(/\.md$/, '')}/"`), `${file} remains indexed`);
    }
  }
  for (const gone of [/class="tested-table"/, /id="lean"/, /rail-ledger/, /Recent notes/, /scope-strip/]) {
    assert.doesNotMatch(home, gone);
  }
});

test('homepage capability map is labelled and loads without visualization runtime', () => {
  assert.match(home, /<figcaption>Capability map · not a software screenshot<\/figcaption>/);
  const map = home.match(/<figure class="[^"]*workbench-figure[^"]*"[\s\S]*?<\/figure>/)?.[0] || '';
  for (const feature of ['Inspect trajectories', 'Switch elastic references', 'Supervise runs', 'Lupine Desktop', 'lupinectl']) {
    assert.ok(map.includes(feature), `capability map includes ${feature}`);
  }
  const rows = [...map.matchAll(/<div class="map-row">([\s\S]*?)<\/div><\/div>/g)].map((match) => match[1]);
  assert.equal(rows.length, 3);
  for (const row of rows.slice(0, 2)) assert.match(row, /Desktop \/ WebAssembly workbench/);
  assert.match(rows[2], /lupinectl · i-PI · MPI\/SLURM/);
  assert.doesNotMatch(map, /<img\b/, 'the capability map does not imply a product screenshot');
  assert.doesNotMatch(home, /<canvas\b|<video\b|ribbon-gpu|navigator\.gpu|<script[^>]*src=/);
  assert.match(home, /href="https:\/\/lupi\.live">LUPI<\/a>/, 'viewer remains accessible in footer');
});

test('/results/ carries every tested row, the cannot-claim list, the Lean scope and the ledgers', () => {
  assert.ok(results.includes(`<p class="lead">${RESULTS_LEDE}</p>`));
  for (const row of testedRows(company)) {
    const at = results.indexOf(`<tr id="${row.id}">`);
    assert.ok(at > 0, `${row.id} missing from /results/`);
    assert.equal(results.split(`<tr id="${row.id}">`).length - 1, 1, `${row.id} appears exactly once`);
    const tr = results.slice(at, results.indexOf('</tr>', at));
    assert.match(tr, new RegExp(`<span class="result result-[a-z-]+">${row.status}</span>`), row.id);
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
    'projection-law-round-2', 'round-5-barrier-correction', 'sparse-dft-anchors',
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

test('/results/ is offered in the nav, the footer, the sitemap and llms.txt', () => {
  for (const [name, page] of [['/about/', about], ['/results/', results], ['/corrections/', correctionsPage]]) {
    assert.match(page, /<nav class="site-nav" aria-label="Primary">[\s\S]*?<a href="\/results\/"/, `${name} nav`);
    assert.match(page, /<nav class="foot-nav" aria-label="Footer">[\s\S]*?<a href="\/results\/">Results<\/a>/, `${name} footer`);
  }
  assert.match(results, /<a href="\/results\/" aria-current="page">Results<\/a>/);
  assert.match(home, /<nav class="foot-nav" aria-label="Footer">[\s\S]*?<a href="\/results\/">Results<\/a>/);
  assert.match(sitemap, /<loc>https:\/\/lupine\.science\/results\/<\/loc>/);
  assert.match(llms, /^- Results \(what held and what did not, each with its scope\): https:\/\/lupine\.science\/results\/$/m);
});

test('/about/ is one description, the facts table, three bullets and three questions', () => {
  assert.match(company.description, /desktop\/WebAssembly workbench provides trajectory inspection; its Error geometry view switches four-tier elastic reference baselines\./);
  assert.match(company.description, /The lupinectl CLI provides i-PI proxy routing and MPI\/SLURM run supervision\./);
  assert.doesNotMatch(company.description, /Lupine Desktop and lupinectl (?:both )?(?:support|provide) local trajectory inspection, reference comparisons and simulation supervision/);
  assert.ok(about.includes(company.description), 'About renders the scoped tool description');
  const facts = [...about.matchAll(/<div(?: id="[a-z]+")?><dt>([^<]+)<\/dt>/g)].map((m) => m[1]);
  assert.deepEqual(facts, ['Company', 'Mission', 'Stage', 'Founder', 'Contact', 'Phone', 'Licences', 'Next appearance']);
  // the owner-published phone number links a tel: URI and the /contact/ page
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
  // the lists now on /results/ are not repeated here
  assert.doesNotMatch(about, /What we cannot claim|Milestones|Latest notes/);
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
