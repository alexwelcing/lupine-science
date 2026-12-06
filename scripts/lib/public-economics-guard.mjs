import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { JSDOM } from 'jsdom';

export const APPROVED_PUBLIC_ECONOMICS = [
  '72.4% fewer DFT evaluations',
  '$14.65 per 129 anchors',
];

export const PUBLIC_TEXT_EXTENSIONS = new Set([
  '.css', '.html', '.js', '.json', '.md', '.mjs', '.py', '.svg', '.txt', '.vtt', '.xml',
]);

const ECONOMIC_CLAIM_PATTERNS = [
  { label: 'blocked 4.65 per anchors', pattern: /\b4\.65\s+per\s+\d+\s+anchors/i },
  { label: 'blocked wall-hours cost', pattern: /\d+(?:\.\d+)?\s+wall-hours\s+of\s+execution\s+cost/i },
  { label: 'blocked compute-hours', pattern: /\b\d+(?:\.\d+)?\s*(?:CPU|GPU|wall)[- ]hours?\b/i },
  { label: 'blocked time per anchor', pattern: /\b(?:about\s+)?(?:\d+(?:\.\d+)?|[a-z]+(?:-[a-z]+)?)\s+minutes?\s+(?:an|per)\s+anchor\b/i },
  { label: 'blocked local path runtime', pattern: /(?:~|about\s+)?\d+(?:\.\d+)?\s*[-–—]\s*\d+(?:\.\d+)?\s*h(?:ours?)?\s*\/\s*path\s+locally\b/i },
  { label: 'blocked percentage lever', pattern: /\b\d+(?:\.\d+)?\s*[-–—]\s*\d+(?:\.\d+)?\s*%\s+lever\b/i },
  { label: 'blocked naive-vs-shared counts', pattern: /\b\d+(?:\.\d+)?\s+naive(?:\s+(?:evaluations?|anchors?))?\s+(?:vs\.?|versus|[-–—])\s+\d+(?:\.\d+)?\s+(?:shared|union|executed)(?:\s+(?:evaluations?|anchors?))?\b/i },
  { label: 'blocked reduction multiplier', pattern: /\b\d+(?:\.\d+)?\s*[×x]\s+(?:(?:reduction|decrease|savings?|cheaper)(?:\s+in)?|fewer)(?:\s+DFT\s+evaluations)?\b/i },
  { label: 'blocked local electricity', pattern: /sixty\s+cents\s+of\s+local\s+electricity/i },
];

const PDF_RECEIPT = 'tests/fixtures/public-economics-pdf-receipts.json';
const OPAQUE_RECEIPT = 'tests/fixtures/public-economics-opaque-receipts.json';

function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

function readPdfReceipts(root, pdfSurfaces) {
  if (pdfSurfaces.length === 0) return {};
  const receiptPath = path.join(root, PDF_RECEIPT);
  if (!fs.existsSync(receiptPath)) {
    throw new Error(`${PDF_RECEIPT} is missing for the public PDF inventory`);
  }
  const receipt = JSON.parse(fs.readFileSync(receiptPath, 'utf8'));
  if (receipt.schema !== 'lupine.public_economics_pdf_receipts.v1'
      || receipt.extraction !== 'pdftotext -layout') {
    throw new Error(`${PDF_RECEIPT} has an unsupported or incomplete contract`);
  }
  const receipts = receipt.pdfs;
  if (!receipts || Array.isArray(receipts) || typeof receipts !== 'object') {
    throw new Error(`${PDF_RECEIPT} must contain a pdfs object`);
  }
  const expected = [...pdfSurfaces].sort();
  const recorded = Object.keys(receipts).sort();
  if (JSON.stringify(recorded) !== JSON.stringify(expected)) {
    throw new Error(`${PDF_RECEIPT} does not exactly match the public PDF inventory`);
  }
  for (const relative of recorded) {
    const record = receipts[relative];
    if (!record || typeof record !== 'object'
        || !/^[a-f0-9]{64}$/.test(record.sha256 || '')
        || !/^[a-f0-9]{64}$/.test(record.text_sha256 || '')
        || !record.text?.startsWith('tests/fixtures/public-economics-pdf-text/')) {
      throw new Error(`${PDF_RECEIPT} has an incomplete receipt for ${relative}`);
    }
  }
  return receipts;
}

function extractPdfText(absolute) {
  const result = spawnSync('pdftotext', ['-layout', absolute, '-'], {
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
  });
  if (result.error?.code === 'ENOENT') return null;
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`pdftotext failed for ${absolute}: ${result.stderr.trim() || `exit ${result.status}`}`);
  }
  return result.stdout;
}

function readOpaqueReceipts(root, opaqueSurfaces) {
  if (opaqueSurfaces.length === 0) return {};
  const receiptPath = path.join(root, OPAQUE_RECEIPT);
  if (!fs.existsSync(receiptPath)) {
    throw new Error(`${OPAQUE_RECEIPT} is missing for opaque public surfaces`);
  }
  const receipt = JSON.parse(fs.readFileSync(receiptPath, 'utf8'));
  if (receipt.schema !== 'lupine.public_economics_opaque_receipts.v1'
      || !receipt.files || Array.isArray(receipt.files) || typeof receipt.files !== 'object') {
    throw new Error(`${OPAQUE_RECEIPT} has an unsupported or incomplete contract`);
  }
  const expected = [...opaqueSurfaces].sort();
  const recorded = Object.keys(receipt.files).sort();
  if (JSON.stringify(recorded) !== JSON.stringify(expected)) {
    throw new Error(`${OPAQUE_RECEIPT} does not exactly match the opaque public inventory`);
  }
  for (const relative of recorded) {
    if (!/^[a-f0-9]{64}$/.test(receipt.files[relative])) {
      throw new Error(`${OPAQUE_RECEIPT} has an invalid digest for ${relative}`);
    }
  }
  return receipt.files;
}

export function walkFiles(directory) {
  if (!fs.existsSync(directory)) return [];
  return fs.readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const absolute = path.join(directory, entry.name);
    return entry.isDirectory() ? walkFiles(absolute) : [absolute];
  });
}

export function scanPublicSurfaces(root) {
  const publicRoot = path.join(root, 'public');
  if (!fs.existsSync(publicRoot)) {
    throw new Error('public publication root is missing');
  }
  const surfaces = walkFiles(publicRoot)
    .sort()
    .map((absolute) => path.relative(root, absolute).split(path.sep).join('/'));

  if (surfaces.length === 0) {
    throw new Error('public publication inventory is empty');
  }
  return surfaces;
}

export function publicEconomicsTextSurfaces(root) {
  return scanPublicSurfaces(root).filter((relative) => PUBLIC_TEXT_EXTENSIONS.has(path.extname(relative).toLowerCase()));
}

export function publicText(relative, raw) {
  if (!relative.endsWith('.html')) return raw;
  const document = new JSDOM(raw).window.document;
  const metadata = [...document.querySelectorAll('meta[content]')].map((node) => node.content);
  const imageText = [...document.querySelectorAll('img')].flatMap((node) => [node.alt, node.title].filter(Boolean));
  const structured = [...document.querySelectorAll('script[type="application/ld+json"], script[type="application/json"]')]
    .map((node) => node.textContent);
  document.querySelectorAll('style, script').forEach((node) => node.remove());
  return [document.body?.textContent || '', ...metadata, ...imageText, ...structured].join('\n');
}

export function validatePublicEconomics(text, { relative = '' } = {}) {
  const normalized = text.replace(/\s+/g, ' ').trim();
  const failures = [];

  for (const { label, pattern } of ECONOMIC_CLAIM_PATTERNS) {
    const match = normalized.match(pattern);
    if (match) failures.push({ label, match: match[0] });
  }

  const approvedCost = APPROVED_PUBLIC_ECONOMICS.find((claim) => claim.startsWith('$'));
  for (const match of normalized.matchAll(/\$\s?\d[\d,]*(?:\.\d+)?(?:\s*(?:thousand|million|billion|[kmb]))?/gi)) {
    const approvedAtThisOffset = approvedCost && normalized.slice(match.index).startsWith(approvedCost);
    if (approvedAtThisOffset) continue;
    const label = /^\$\s?4\.65$/i.test(match[0]) ? 'blocked $4.65 cost' : 'unapproved dollar claim';
    failures.push({ label, match: match[0] });
  }

  const approvedSavings = APPROVED_PUBLIC_ECONOMICS.find((claim) => claim.includes('%'));
  for (const match of normalized.matchAll(/\d+(?:\.\d+)?\s*%\s+(?:(?:fewer|more)\s+(?:DFT\s+)?evaluations|(?:cost|compute|evaluation)\s+savings?|(?:reduction|decrease|increase)\s+in\s+(?:cost|compute|(?:DFT\s+)?evaluations))\b/gi)) {
    const approvedAtThisOffset = approvedSavings && normalized.slice(match.index).startsWith(approvedSavings);
    if (approvedAtThisOffset) continue;
    failures.push({ label: 'unapproved savings claim', match: match[0] });
  }

  return failures;
}

export function assertPublicEconomics(relative, raw) {
  const failures = validatePublicEconomics(publicText(relative, raw), { relative });
  if (failures.length === 0) return;
  const details = failures.map(({ label, match }) => `${label}: ${match}`).join('; ');
  throw new Error(`${relative}: ${details} is not approved public economics`);
}

export function validatePublicSurfaceInventory(root, { pdfTextExtractor = extractPdfText } = {}) {
  const surfaces = scanPublicSurfaces(root);
  const pdfSurfaces = surfaces.filter((relative) => relative.endsWith('.pdf'));
  const opaqueSurfaces = surfaces.filter((relative) => {
    const extension = path.extname(relative).toLowerCase();
    return extension !== '.pdf' && !PUBLIC_TEXT_EXTENSIONS.has(extension);
  });
  const pdfReceipts = readPdfReceipts(root, pdfSurfaces);
  const opaqueReceipts = readOpaqueReceipts(root, opaqueSurfaces);
  for (const relative of surfaces) {
    const absolute = path.join(root, relative);
    if (relative.endsWith('.pdf')) {
      const receipt = pdfReceipts[relative];
      const actual = sha256(fs.readFileSync(absolute));
      if (actual !== receipt.sha256) {
        throw new Error(`${relative}: digest mismatch against ${PDF_RECEIPT}`);
      }
      const receiptTextPath = path.resolve(root, receipt.text);
      const receiptTextRoot = path.resolve(root, 'tests/fixtures/public-economics-pdf-text');
      if (!receiptTextPath.startsWith(`${receiptTextRoot}${path.sep}`) || !fs.existsSync(receiptTextPath)) {
        throw new Error(`${relative}: extracted-text receipt is missing or escapes its fixture root`);
      }
      const receiptText = fs.readFileSync(receiptTextPath);
      if (sha256(receiptText) !== receipt.text_sha256) {
        throw new Error(`${relative}: extracted-text digest mismatch against ${PDF_RECEIPT}`);
      }
      assertPublicEconomics(relative, receiptText.toString('utf8'));
    }
    const extension = path.extname(relative).toLowerCase();
    if (opaqueReceipts[relative]) {
      const actual = sha256(fs.readFileSync(absolute));
      if (actual !== opaqueReceipts[relative]) {
        throw new Error(`${relative}: digest mismatch against ${OPAQUE_RECEIPT}`);
      }
      continue;
    }
    const raw = relative.endsWith('.pdf') ? pdfTextExtractor(absolute) : fs.readFileSync(absolute, 'utf8');
    // CI images without Poppler scan the hash-bound committed extraction.
    // PDF QA also extracts and scans the current bytes wherever available.
    if (raw === null) continue;
    assertPublicEconomics(relative, raw);
  }
  return surfaces;
}
