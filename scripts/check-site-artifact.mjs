import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { checkEdition } from './lib/check-edition.mjs';

// Inspect the downloaded artifact directly. Never fall back to checkout files.
const root = process.argv[2];
assert.ok(root, 'Pass the unpacked Pages artifact directory');
const read = file => readFileSync(join(root, file));
const covers = new Set();
let pages = 0;
const assets = await checkEdition(async path => {
  if (!path.endsWith('/')) return read(path.split('?')[0]);
  const html = read(path + 'index.html');
  const image = html.toString().match(/property="og:image" content="https:\/\/lupine\.science(\/[^"]+)"/);
  assert.ok(image, path + ' needs a public OG image');
  covers.add(image[1]);
  pages++;
  return html;
});
for (const file of covers) {
  const image = read(file);
  assert.equal(image.readUInt16BE(), 0xffd8, file);
  assert.equal(image.readUInt16BE(image.length - 2), 0xffd9, file);
}
const pdfs = ['papers/memorandum-correction-boundary-2026-07-20.pdf',
  'booklets/the-savings-stack.pdf', 'proof-packs/shared-dft-anchors.proofpack.pdf'];
for (const file of pdfs) {
  const pdf = read(file);
  assert.equal(pdf.toString('ascii', 0, 5), '%PDF-', file);
  assert.match(pdf.subarray(-64).toString('latin1'), /%%EOF\s*$/, file);
}
assert.equal(read('health').toString().trim(), 'ok');
console.log(`Matched ${pages} routes and ${assets} versioned assets. Checked ${covers.size} JPEG covers, ${pdfs.length} PDF envelopes and health.`);
