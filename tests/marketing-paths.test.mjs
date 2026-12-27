// Checks the public journeys and evidence boundaries, independent of layout.
// Uses only Node's standard library and committed output from the site build.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { loadCompany, testedRows, escapeHtml, wordCount } from '../scripts/lib/discovery.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PUBLIC = path.join(ROOT, 'public');
const company = loadCompany(ROOT);
const routes = ['/', '/approach/', '/research/', '/software/', '/about/', '/contact/'];
const pagePath = (route) => path.join(PUBLIC, route.replace(/^\//, ''), 'index.html');
const pages = Object.fromEntries(routes.map((route) => [route, fs.readFileSync(pagePath(route), 'utf8')]));
const main = (html) => html.match(/<main\b[^>]*>([\s\S]*?)<\/main>/)?.[1] || '';
const plain = (html) => html.replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]*>/g, ' ');
const hrefs = (html) => [...html.matchAll(/\bhref="([^"]+)"/g)].map((match) => match[1].replace(/&amp;/g, '&'));

test('company pages offer real destinations and existing fragment targets', () => {
  for (const [route, html] of Object.entries(pages)) {
    assert.equal([...html.matchAll(/<main\b/g)].length, 1, `${route}: one content landmark`);
    assert.equal([...html.matchAll(/<h1\b/g)].length, 1, `${route}: one main heading`);
    for (const href of hrefs(html).filter((value) => value.startsWith('/') || value.startsWith('#'))) {
      const url = new URL(href, `https://lupine.science${route}`);
      if (!url.pathname.endsWith('/')) continue;
      const file = pagePath(decodeURIComponent(url.pathname));
      assert.ok(fs.existsSync(file), `${route} links missing ${href}`);
      if (url.hash) {
        const target = fs.readFileSync(file, 'utf8');
        const id = decodeURIComponent(url.hash.slice(1));
        assert.ok(target.includes(`id="${id}"`), `${route} links missing target ${href}`);
      }
    }
  }
});

test('the main journey reaches simulation-error research, supporting approach and contact topics', () => {
  assert.ok(hrefs(main(pages['/'])).includes('/research/'), 'homepage offers the research programme');
  assert.ok(hrefs(main(pages['/'])).includes('/approach/'), 'homepage explains its supporting research method');
  assert.match(main(pages['/research/']), /<h1>Errors in atomic simulations/);
  assert.match(main(pages['/approach/']), /A reference is the value we compare a prediction with.*lab experiment or another calculation/);
  assert.ok(hrefs(main(pages['/'])).includes('/contact/#research'), 'homepage offers a research conversation');
  for (const href of ['/research/', '/contact/#research']) {
    assert.ok(hrefs(main(pages['/approach/'])).includes(href), `approach offers ${href}`);
  }
  for (const href of ['/results/', '/corrections/', '/articles/']) {
    assert.ok(hrefs(main(pages['/research/'])).includes(href), `research offers ${href}`);
  }
  assert.ok(hrefs(main(pages['/software/'])).includes('/contact/#simulation'));
});

test('the research opening explains the comparison before introducing the technical record', () => {
  const research = main(pages['/research/']);
  const intro = research.split('</header>')[0];
  assert.match(intro, /copper crystal.*lose neighbors/);
  assert.match(intro, /energy per unit area.*surface energy/);
  assert.match(intro, /gap between a prediction and its reference.*error.*measurement or another calculation/);
  assert.ok(hrefs(intro).includes('#fcc-110-blind'));
  assert.ok(hrefs(intro).includes('/articles/the-order-is-right-the-size-is-wrong/'));
  assert.match(research, /id="execution"[\s\S]*?10\.04 and 10\.03[\s\S]*?10\.0\./);
  const study = research.split('id="fcc-110-blind">')[1]?.split('</article>')[0] || '';
  assert.match(study, /face-centered cubic \(fcc\)/);
  assert.match(study, /surface energy errors.*\(100\) and \(111\).*error in the energy needed to remove one atom/);
  assert.match(study, /leaving face \(110\) out.*reference calculations \(DFT-PBE\).*estimates/);
  assert.match(study, /cannot tell us what a lab would measure/);
});

test('selected research retains the canonical scope, verdict and evidence destination', () => {
  const research = main(pages['/research/']);
  for (const id of ['fcc-110-blind', 'small-cell-elastic', 'ambiguity-triage-547']) {
    const row = testedRows(company).find((item) => item.id === id);
    assert.ok(row, `${id}: source record exists`);
    const article = research.split(`id="${id}">`)[1]?.split('</article>')[0] || '';
    assert.ok(article.includes(escapeHtml(row.what)), `${id}: study title`);
    assert.ok(article.includes(escapeHtml(row.scope)), `${id}: complete scope`);
    assert.ok(article.includes(`>${row.status}</span>`), `${id}: verdict`);
    assert.ok(hrefs(article).includes(row.href), `${id}: source link`);
    assert.ok(hrefs(article).includes(`/results/#${id}`), `${id}: full evidence record`);
  }
  assert.match(research, /16 elemental cubic metals/);
  assert.match(research, /three failed, one abstained/i);
  assert.match(research, /No Lupine paper has been peer-reviewed or accepted yet\./);
  assert.match(research, /confidence-head models remain untested/i);
});

test('software integration coverage agrees with the release rather than generalizing its CI result', () => {
  const software = plain(main(pages['/software/']));
  const release = fs.readFileSync(path.join(ROOT, 'articles', 'lupine-1-0-proof-carrying-atomistic-observatory.md'), 'utf8');
  const evidence = release.match(/^> \*\*Evidence Status:\*\*\s*(.+)$/m)?.[1] || '';
  assert.match(evidence, /i-PI proxy routing is CI-tested against stock LAMMPS \(fix ipi\)/);
  assert.match(evidence, /CP2K, Quantum ESPRESSO, and VASP\/ASE downstream snippets.*not yet CI-tested/);
  assert.match(software, /i-PI proxy routing is CI-tested with stock LAMMPS\s+fix ipi/);
  assert.match(software, /CP2K, Quantum ESPRESSO and VASP\/ASE downstream snippets are documented but not yet CI-tested/);
  assert.match(software, /four reference tiers/);
  assert.match(software, /A trajectory records where atoms are.*Lupine Desktop and the WebAssembly workbench, you can inspect a trajectory/);
  assert.match(software, /Error geometry workbench[\s\S]*?Switch among four reference tiers/);
  assert.match(software, /lupinectl[\s\S]*?i-PI proxy[\s\S]*?MPI\/SLURM launches/);
  assert.doesNotMatch(software, /Lupine Desktop and lupinectl (?:both )?(?:support|provide) local trajectory inspection, reference comparisons and simulation supervision/);
  assert.doesNotMatch(software, /Stock LAMMPS is CI-tested/i);
  assert.ok(pages['/software/'].includes('href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/"'));
  assert.match(software, /CLI functions are distinct from the workbench/);
  assert.match(software, /not evidence of a deployable general correction/);
});

test('software licensing separates project-owned material from upstream rights and links its notice', () => {
  const software = main(pages['/software/']);
  const text = plain(software);
  assert.match(text, /Project-owned code is MIT/i);
  assert.match(text, /first-party prose, figures and structured data are CC BY 4\.0/i);
  assert.match(text, /Third-party dependencies, datasets, potentials and sources retain their upstream licen[cs]es/i);
  assert.ok(hrefs(software).includes('https://github.com/alexwelcing/lupine-rhizo/blob/main/NOTICE.md'), 'the licensing boundary links its source notice');
});

test('contact preserves public details and invites discussion without posting a form', () => {
  const contact = main(pages['/contact/']);
  for (const id of ['research', 'simulation', 'ai-operations']) {
    assert.ok(contact.includes(`id="${id}"`), `${id}: conversation route exists`);
  }
  assert.ok(contact.includes(`href="tel:${company.phone.e164}"`));
  assert.ok(contact.includes(company.phone.display));
  assert.ok(contact.includes(`data-u="${company.email.user}" data-d="${company.email.domain}"`));
  assert.ok(contact.includes(`${company.email.user} [at] ${company.email.domain}`), 'email remains readable without JavaScript');
  assert.match(contact, /not an automatic assessment, promised result or contracted service/);
  for (const [route, html] of Object.entries(pages)) {
    assert.doesNotMatch(main(html), /<form\b/i, `${route}: no submission flow`);
  }
});

test('marketing pages remain concise enough to read before opening the research corpus', () => {
  for (const [route, budget] of [['/approach/', 450], ['/research/', 650], ['/software/', 550], ['/contact/', 350]]) {
    const words = wordCount(plain(main(pages[route])));
    assert.ok(words <= budget, `${route}: ${words} words exceeds ${budget}`);
  }
});
