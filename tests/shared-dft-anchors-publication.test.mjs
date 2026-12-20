import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'shared-dft-anchors';
const ARTICLE = path.join(ROOT, 'articles', `${SLUG}.md`);
const PAGE = path.join(ROOT, 'public', 'articles', SLUG, 'index.html');
const ARTICLE_INDEX = path.join(ROOT, 'public', 'articles', 'index.html');
const HERO = path.join(ROOT, 'public', 'articles', SLUG, 'hero.jpg');
const PUBLIC_MANIFEST = path.join(ROOT, 'public', 'articles', SLUG, `${SLUG}.proofpack.json`);
const PUBLIC_BUILD_MANIFEST = path.join(ROOT, 'public', 'proof-packs', `${SLUG}.proofpack.json`);
const PUBLIC_PDF = path.join(ROOT, 'public', 'proof-packs', `${SLUG}.proofpack.pdf`);
const WITHHELD = path.join(ROOT, 'evidence', 'withheld', SLUG);

test('shared-anchor publication fail-closes to the frozen public claim', () => {
  const article = fs.readFileSync(ARTICLE, 'utf8');
  const page = fs.readFileSync(PAGE, 'utf8');
  const articleIndex = fs.readFileSync(ARTICLE_INDEX, 'utf8');
  const hero = fs.readFileSync(HERO);
  const approvedClaim = '72.4% fewer DFT evaluations';

  assert.match(article, new RegExp(approvedClaim.replace('.', '\\.')));
  assert.match(page, new RegExp(approvedClaim.replace('.', '\\.')));
  assert.doesNotMatch(article, /^> \*\*Proof Pack:\*\*/m);
  assert.doesNotMatch(page, /class="proof-download"/);
  assert.match(page, /https:\/\/lupine\.science\/articles\/shared-dft-anchors\/hero\.jpg\?v=4/);
  assert.equal((page.match(/hero\.jpg\?v=4/g) || []).length, 4, 'OG, Twitter, JSON-LD, and visible hero must share v4');
  assert.match(articleIndex, /<a href="\/articles\/shared-dft-anchors\/">/);
  assert.deepEqual([...hero.subarray(0, 3)], [0xff, 0xd8, 0xff]);

  const forbidden = ['558', '154', '3.62', '72.4 percent', 'projected evaluations by 72.4%', '$14.65', '$4.65'];
  for (const marker of forbidden) {
    assert.equal(article.includes(marker), false, `article must not contain ${marker}`);
    assert.equal(page.includes(marker), false, `page must not contain ${marker}`);
  }

  assert.equal(fs.existsSync(PUBLIC_MANIFEST), false, 'unreviewed proof-pack manifest must not be public');
  assert.equal(fs.existsSync(PUBLIC_BUILD_MANIFEST), false, 'unreviewed proof-pack build manifest must not be public');
  assert.equal(fs.existsSync(PUBLIC_PDF), false, 'unreviewed proof-pack PDF must not be public');
  assert.equal(fs.existsSync(path.join(WITHHELD, `${SLUG}.proofpack.json`)), true);
  assert.equal(fs.existsSync(path.join(WITHHELD, `${SLUG}.proofpack-build.json`)), true);
  assert.equal(fs.existsSync(path.join(WITHHELD, `${SLUG}.proofpack.pdf`)), true);
});
