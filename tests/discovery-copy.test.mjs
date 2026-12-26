// Guards the public front-door copy that is generated from data/company.json
// and data/corrections.json (scripts/lib/discovery.mjs) or hand-written in
// public/index.html. The rules are in docs/messaging-canon.md: no funding
// statements, no bare theorem counts, retired claims stay retired, failures
// sit beside passes, and every surface links the corrections log.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  loadCompany, loadCorrections, normalizeArticles, asOfDate, organizationGraph, renderFoundRegion,
  renderNextRegion, renderResultsMain, resultsJsonLd, renderAboutMain, renderLlmsTxt, faqEntries,
  aboutJsonLd, renderCorrectionsMain, RESULT_STATUSES, testedRows,
} from '../scripts/lib/discovery.mjs';
import { renderSiteFooter } from '../scripts/lib/brand-header.mjs';
import { marketingPageDefinitions } from '../scripts/lib/marketing-pages.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const company = loadCompany(ROOT);
const corrections = loadCorrections(ROOT);
const articles = normalizeArticles([
  { slug: 'example-note', title: 'Example note', meta: { date: '2026-10-01', status: 'Published', summary: 'An example.' } },
]);
const asOf = asOfDate(company, articles);

const generated = {
  'company.json': JSON.stringify(company),
  'JSON-LD': JSON.stringify(organizationGraph(company, { asOf })),
  'about JSON-LD': JSON.stringify(aboutJsonLd(company, asOf)),
  'homepage featured study': renderFoundRegion(company),
  'homepage Next': renderNextRegion(company, { asOf }),
  'site footer': renderSiteFooter(company),
  '/results/': renderResultsMain(company, { asOf }),
  'results JSON-LD': JSON.stringify(resultsJsonLd(company, asOf)),
  '/about/': renderAboutMain(company, articles, { asOf }),
  'llms.txt': renderLlmsTxt(company, articles, { asOf, leanCount: { count: 123, counted_at: '2026-01-01' } }),
  ...Object.fromEntries(marketingPageDefinitions(company).map((page) => [`/${page.dir}/`, page.main])),
  ...Object.fromEntries(marketingPageDefinitions(company).map((page) => [`${page.dir} JSON-LD`, JSON.stringify(page.jsonld)])),
};
const handWritten = {
  'public/index.html': fs.readFileSync(path.join(ROOT, 'public', 'index.html'), 'utf8'),
};
// The corrections log quotes retired wording on purpose, so it is checked for
// leaks and structure but not against the retired-claim patterns.
const correctionsLog = {
  'data/corrections.json': JSON.stringify(corrections),
  '/corrections/': renderCorrectionsMain(corrections),
};

// Leak blocklist (host names, local agent paths, credential and signed-URL
// markers, internal labels). Stored encoded so this guard does not itself
// carry the strings it forbids; matched case-insensitively as plain text.
const BLOCKLIST = Buffer.from('dGFpbGQ2ZjhjYgoudHMubmV0CmFsZWRldgovLmhlcm1lcwpIZXJtaXRhZ2UKQ292ZW5hbnQKQ2hyb21lIFJlbW90ZSBEZXNrdG9wCkBnbWFpbC5jb20KY3JlYXRlRnV0dXJlCkNvbmZpZGVudGlhbApETyBOT1QgRElTVFJJQlVURQpSYWlzaW5nIH4Kbm90IHJhaXNpbmcKQ2xvc2VkIHRvIGZ1cnRoZXIgaW52ZXN0b3JzCmltbWVkaWF0ZSBwYXJ0bmVycwpYLUFtei0KU2lnbmF0dXJlPQpjbGF1ZGUuYWkvY2hhdApjaGF0Z3B0LmNvbS9jLwpnZW1pbmkuZ29vZ2xlLmNvbS9hcHAv', 'base64')
  .toString('utf8').split('\n')
  .map((term) => new RegExp(term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'i'));
// signed-URL query parameter, assembled so the literal is not in this file
const LEAK_TOKEN = new RegExp(`[?&]${['tok', 'en'].join('')}=`);
// Funding statements are not published anywhere; only the neutral contact
// line may name investors. The corrections page records that a funding line
// was retired without repeating it.
// (the encoded blocklist above already covers the exact retired funding lines)
const FUNDING = [/\bfunded\b/i, /\braising\b/i, /\bthe ask\b/i];
// Retired headline claims (docs/messaging-canon.md, "Retired").
const RETIRED = [
  /Verified AI predictions/i, /makes AI predictions[^.]*trustworthy/i, /~\s?70\s?%/, /cos\s*(θ\s*)?≈\s*0\.69/,
  /participation ratio[^.]*1\.1[–-]2\.0/i, /build-locked theorems/i, /zero sorry/i, /17\.84\s*→\s*9\.92/,
  /5[–-]12\s*GtCO/i, /\bproof[- ]pack\b/i, /certificates? of synthes/i, /accelerating materials discovery/i,
  /Unlocking the materials/i, /corrects that error at runtime/i, /\bthe trust layer\b/,
];

for (const [name, text] of Object.entries({ ...generated, ...handWritten, ...correctionsLog })) {
  test(`${name}: no leak-blocklist strings`, () => {
    for (const pattern of [...BLOCKLIST, LEAK_TOKEN]) assert.ok(!pattern.test(text), `${name} contains a blocklisted string`);
  });
}

for (const [name, text] of Object.entries({ ...generated, 'public/index.html': handWritten['public/index.html'] })) {
  test(`${name}: no funding statements or retired headline claims`, () => {
    for (const pattern of [...FUNDING, ...RETIRED]) assert.doesNotMatch(text, pattern, `${name} matches ${pattern}`);
  });
}

test('company.json has no funding field', () => {
  assert.equal('funding' in company, false);
});

test('the marketing proposition does not imply endorsements, adoption or guaranteed outcomes', () => {
  const unsupported = [
    /\b(?:endorsed|approved|certified)\s+by\s+NIST\b/i,
    /\bNIST(?:-endorsed|\s+(?:endorses|approves|certifies|partner))\b/i,
    /\b(?:trusted|used) by\s+(?:leading\s+)?(?:labs|laboratories|companies|customers)\b/i,
    /\b(?:our customers include|our partners include|partnered with|deployed at)\b/i,
    /\b(?:we|Lupine(?: Science)?)\s+(?:guarantee[sd]?|certif(?:y|ies))\s+(?:the\s+)?(?:physics|accuracy|predictions|results|synthesis|safety)\b/i,
    /\bguaranteed\s+(?:accurate|accuracy|discovery|synthesis|savings)\b/i,
    /\b(?:proven|validated|production-ready)\s+autonomous\s+(?:discovery|scientific|laboratory|lab)\s+workflows?\b/i,
  ];
  for (const [name, text] of Object.entries({ ...generated, ...handWritten })) {
    for (const pattern of unsupported) assert.doesNotMatch(text, pattern, `${name} implies an unsupported external assurance or outcome`);
  }
});

test('the 2027 program cites context without claiming compatibility or autonomous validation', () => {
  assert.ok(company.context2027, 'the forward-looking program is explicit');
  assert.match(company.context2027.text, /2027 (?:research )?direction/);
  assert.match(company.context2027.text, /UMA v2.*MIRAP v1.*are preprints/i);
  assert.match(company.context2027.text, /UMA v2, revised March 4, 2026/);
  assert.match(company.context2027.text, /MIRAP v1, December 10, 2026/);
  assert.match(company.context2027.text, /NIST AIMS workshop program, June 16–17, 2026/);
  assert.match(company.context2027.text, /context, not validation of Lupine, model compatibility or autonomous readiness/);
  assert.match(company.context2027.text, /https:\/\/arxiv\.org\/abs\/2506\.23971v2/);
  assert.match(company.context2027.text, /https:\/\/arxiv\.org\/abs\/2612\.16718v1/);
  assert.match(company.context2027.text, /https:\/\/www\.nist\.gov\//);
  assert.match(generated['/about/'], /id="2027"/);
});

test('AI operation is an accountable operating model, and speed remains a belief', () => {
  assert.match(company.description, /founder-led and almost entirely AI-operated/);
  assert.match(company.oneLiner, /errors in atomic simulations/);
  assert.match(company.description, /founder.*responsible for public claims/i);
  const approach = company.operatingApproach;
  assert.ok(approach, 'the operating approach is explicit');
  assert.match(approach.belief, /\bWe believe\b/);
  assert.match(approach.limitation, /not (?:a )?comparative timing result|(?:has not|not been).*established|not a timing benchmark/i);
  assert.match(approach.limitation, /not.*demonstrated autonomous materials-design platform/i);
  assert.match(approach.sourceHref, /^https:\/\/github\.com\/alexwelcing\/lupine-rhizo\/blob\/(?:main|[a-f\d]{40})\/glim-think\/README\.md$/);
  assert.match(approach.sourceType, /First-party.*not independent.*autonomy or speed/i);
  assert.match(approach.sourceBlobSha, /^[a-f\d]{40}$/);
  assert.ok(generated['/approach/'].includes(approach.belief), 'the belief stays visible with the operating approach');
  assert.ok(generated['/approach/'].includes(approach.limitation), 'the measurement boundary is visible with the belief');
  assert.match(generated['/approach/'], /first-party/i, 'system documentation is labelled as first-party evidence');
  assert.match(generated['/approach/'], /human|founder/i);
  assert.match(generated['/approach/'], /responsib/i);
  for (const [name, text] of Object.entries(generated)) {
    assert.doesNotMatch(text, /(?:independently|externally) (?:validated|proven) (?:autonomy|speed|scientific reliability)|\b(?:measured|demonstrated) \d+(?:\.\d+)?[x×] (?:speedup|faster)/i, `${name} implies unestablished operating performance`);
  }
});

test('investors appear only in the neutral contact line', () => {
  assert.equal(company.contactLine, 'Research partners, model builders, press and investors');
  for (const [name, text] of Object.entries(generated)) {
    const withoutContact = text.split(company.contactLine).join('');
    assert.doesNotMatch(withoutContact, /investor/i, `${name} mentions investors outside the contact line`);
  }
});

test('the 72.4% projection stays off the homepage and the company record', () => {
  for (const [name, text] of Object.entries({ ...generated, 'public/index.html': handWritten['public/index.html'] })) {
    assert.doesNotMatch(text, /72\.4\s?%/, `${name} shows 72.4%`);
  }
});

test('no theorem count is printed on generated surfaces or the homepage', () => {
  assert.doesNotMatch(generated['llms.txt'], /\b123\b/, 'llms.txt printed the Lean count');
  for (const [name, text] of Object.entries({ ...generated, 'public/index.html': handWritten['public/index.html'] })) {
    assert.doesNotMatch(text, /\b\d{2,}\+?\s+(?:build-locked\s+)?(?:Lean\s+4\s+)?theorems?\b/i, `${name} prints a theorem count`);
  }
  assert.match(generated['llms.txt'], /it does not check the physics, the reference data or the pipeline/);
});

test('tested rows use the closed result vocabulary and keep failures beside passes', () => {
  const rows = testedRows(company);
  assert.ok(rows.length > 0);
  for (const row of rows) assert.ok(RESULT_STATUSES.includes(row.status), row.what);
  const statuses = new Set(rows.map((r) => r.status));
  for (const required of ['Supported', 'Open', 'Failed', 'Abstained']) assert.ok(statuses.has(required), `no ${required} row`);
  assert.throws(() => testedRows({ tested: [{ what: 'x', status: 'Proven' }] }), /outside/);
});

test('r = 0.906 always travels with its null and per-model qualifiers', () => {
  for (const [name, text] of Object.entries({ ...generated, ...handWritten, ...correctionsLog })) {
    for (const match of text.matchAll(/r = 0\.906[^)]*\)/g)) {
      assert.match(match[0], /0\.44/, `${name}: r = 0.906 without the permutation null`);
      assert.match(match[0], /three of the four models/, `${name}: r = 0.906 without the per-model qualifier`);
    }
  }
});

test('every front-door surface links the corrections log', () => {
  assert.match(generated['site footer'], /href="\/corrections\/"/);
  assert.match(generated['/results/'], /href="\/corrections\/"/);
  assert.match(generated['llms.txt'], /https:\/\/lupine\.science\/corrections\//);
  assert.match(handWritten['public/index.html'], /<footer class="foot">[\s\S]*href="\/corrections\/"/);
});

test('the FAQ answers peer review plainly and asks nothing about raising', () => {
  const faq = faqEntries(company);
  const peer = faq.find((e) => /peer-reviewed/i.test(e.q));
  assert.ok(peer, 'peer-review question present');
  assert.match(peer.a, /^No Lupine paper has been peer-reviewed or accepted yet\./);
  assert.ok(faq.every((e) => !/raising|funding|invest/i.test(e.q)));
  assert.ok(faq.every((e) => !/\bthe team\b/i.test(e.q + e.a)));
});

test('the corrections page lists each retired headline with a date and a reason', () => {
  const page = correctionsLog['/corrections/'];
  for (const heading of [
    'Verified AI predictions', '~70% of dominant error directions are shared', 'Theorem counts as evidence',
    '17.84 → 9.92 GPa', '5–12 GtCO₂/yr', 'Organisations described as partners', 'Proof pack',
    'hyper-ribbon', '72.4% shown without its baseline', 'investor one-pager', 'The funding status line',
  ]) {
    assert.ok(page.includes(heading), `corrections page is missing "${heading}"`);
  }
  const entries = page.split('<h2 ').slice(1);
  assert.equal(entries.length, corrections.entries.length);
  for (const entry of entries) {
    assert.match(entry, /<dt>Was<\/dt>/);
    assert.match(entry, /<dt>Now<\/dt>/);
    assert.match(entry, /<dt>Why<\/dt>/);
    assert.match(entry, /<time datetime="\d{4}-\d{2}-\d{2}">/);
  }
});
