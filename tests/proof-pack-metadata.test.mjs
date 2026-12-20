import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { PDFDocument } from 'pdf-lib';

import { readProofPackMetadata } from '../scripts/lib/proof-pack-metadata.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
function temporaryFile(name) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'proof-pack-metadata-'));
  return { directory, filename: path.join(directory, name) };
}

test('reads page count, byte size, and embedded update date from a valid proof pack', async () => {
  const { directory, filename } = temporaryFile('valid-record.pdf');
  try {
    const document = await PDFDocument.create();
    document.addPage();
    document.addPage();
    document.setCreationDate(new Date('2026-08-03T00:00:00Z'));
    document.setModificationDate(new Date('2026-11-12T00:00:00Z'));
    const bytes = await document.save();
    fs.writeFileSync(filename, bytes);
    const metadata = await readProofPackMetadata(filename);
    assert.equal(metadata.pageCount, 2);
    assert.equal(metadata.size, `${Math.round(bytes.length / 1024)} KB`);
    assert.equal(metadata.updatedDate, '2026-11-12');
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
});

test('falls back to the creation date when a PDF has no modification date', async () => {
  const { directory, filename } = temporaryFile('created-only.pdf');
  try {
    const document = await PDFDocument.create({ updateMetadata: false });
    document.addPage();
    document.setCreationDate(new Date('2026-08-03T00:00:00Z'));
    const bytes = await document.save({ updateMetadata: false });
    fs.writeFileSync(filename, bytes);
    const loaded = await PDFDocument.load(bytes, { updateMetadata: false });
    assert.equal(loaded.getModificationDate(), undefined);
    const metadata = await readProofPackMetadata(filename);
    assert.equal(metadata.updatedDate, '2026-08-03');
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
});

test('rejects malformed bytes that merely contain a PDF page marker', async () => {
  const { directory, filename } = temporaryFile('malformed.pdf');
  try {
    fs.writeFileSync(filename, 'not a PDF\n/Type /Page\n');
    await assert.rejects(readProofPackMetadata(filename), /not a valid PDF/);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
});

test('uses the parsed PDF page tree rather than raw marker counts', async () => {
  const { directory, filename } = temporaryFile('one-page.pdf');
  try {
    const document = await PDFDocument.create();
    document.addPage();
    document.setCreationDate(new Date('2026-08-03T00:00:00Z'));
    document.setModificationDate(new Date('2026-08-03T00:00:00Z'));
    fs.writeFileSync(filename, await document.save());
    const metadata = await readProofPackMetadata(filename);
    assert.equal(metadata.pageCount, 1);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
});
