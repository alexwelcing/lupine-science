#!/usr/bin/env node
// Dev static server for public/ that also enforces public/_headers the way
// Cloudflare Pages does, so local checks exercise the same CSP and caching
// policy as production.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import zlib from 'node:zlib';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const PUBLIC = path.join(ROOT, 'public');
const PORT = Number(process.env.PORT || 8080);

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.avif': 'image/avif',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.vtt': 'text/vtt; charset=utf-8',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.ico': 'image/x-icon',
};
const COMPRESSIBLE = /^(text\/|application\/(json|xml)|image\/svg)/;

// Parse public/_headers (Cloudflare Pages format): rule lines are URL
// patterns at column 0, header lines are indented "Name: value".
function loadHeaderRules() {
  const file = path.join(PUBLIC, '_headers');
  if (!fs.existsSync(file)) return [];
  const rules = [];
  let current = null;
  for (const raw of fs.readFileSync(file, 'utf8').split('\n')) {
    if (!raw.trim() || raw.trim().startsWith('#')) continue;
    if (!/^\s/.test(raw)) {
      current = { pattern: raw.trim(), headers: [] };
      rules.push(current);
    } else if (current) {
      const idx = raw.indexOf(':');
      if (idx > 0) current.headers.push([raw.slice(0, idx).trim(), raw.slice(idx + 1).trim()]);
    }
  }
  return rules;
}

function patternToRegex(pattern) {
  // Cloudflare Pages supports * (splat) and :placeholder segments.
  const esc = pattern
    .replace(/[.+?^${}()|[\]\\]/g, '\\$&')
    .replace(/\*/g, '.*')
    .replace(/:[a-zA-Z0-9_]+/g, '[^/]+');
  return new RegExp(`^${esc}$`);
}

function headersFor(urlPath, rules) {
  // Pages semantics: later matching rules override earlier ones per header name.
  const out = new Map();
  for (const rule of rules) {
    if (patternToRegex(rule.pattern).test(urlPath)) {
      for (const [k, v] of rule.headers) out.set(k.toLowerCase(), [k, v]);
    }
  }
  return [...out.values()];
}

const server = http.createServer((req, res) => {
  const rules = loadHeaderRules(); // re-read per request: live editing
  let urlPath = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  let filePath = path.normalize(path.join(PUBLIC, urlPath));
  if (!filePath.startsWith(PUBLIC)) { res.writeHead(403).end(); return; }
  if (fs.existsSync(filePath) && fs.statSync(filePath).isDirectory()) {
    filePath = path.join(filePath, 'index.html');
    if (!urlPath.endsWith('/')) urlPath += '/';
  }
  if (!fs.existsSync(filePath)) {
    // extensionless files like /health
    if (fs.existsSync(filePath.replace(/\/$/, ''))) filePath = filePath.replace(/\/$/, '');
    else {
      const notFound = path.join(PUBLIC, '404.html');
      if (fs.existsSync(notFound)) {
        const body = fs.readFileSync(notFound);
        res.writeHead(404, { 'content-type': 'text/html; charset=utf-8', 'content-length': body.length });
        res.end(body);
      } else {
        res.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' });
        res.end('not found');
      }
      return;
    }
  }
  const ext = path.extname(filePath).toLowerCase();
  res.setHeader('content-type', MIME[ext] || 'application/octet-stream');
  for (const [k, v] of headersFor(urlPath, rules)) res.setHeader(k, v);
  // Browsers use single byte ranges for media seeking, including an initial
  // bytes=0- probe. The hosting edge must also support these for reliable seeking.
  if (ext === '.mp4' || ext === '.webm') {
    const size = fs.statSync(filePath).size;
    res.setHeader('Accept-Ranges', 'bytes');
    const range = req.method === 'GET' && /^bytes=(\d*)-(\d*)$/.exec(req.headers.range || '');
    if (range && (range[1] || range[2])) {
      const start = range[1] ? Number(range[1]) : Math.max(0, size - Number(range[2]));
      const end = range[1] && range[2] ? Math.min(size - 1, Number(range[2])) : size - 1;
      if (start > end) {
        res.writeHead(416, { 'Content-Range': `bytes */${size}` }).end();
        return;
      }
      res.writeHead(206, {
        'Content-Range': `bytes ${start}-${end}/${size}`,
        'Content-Length': end - start + 1,
      });
      fs.createReadStream(filePath, { start, end }).pipe(res);
      return;
    }
  }
  let body = fs.readFileSync(filePath);
  // Compress text like Cloudflare does (it serves Brotli), so local transfer
  // sizes and Lighthouse timings match production instead of overstating them.
  const accept = String(req.headers['accept-encoding'] || '');
  if (COMPRESSIBLE.test(MIME[ext] || '') && /\bbr\b/.test(accept)) {
    body = zlib.brotliCompressSync(body, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 5 } });
    res.setHeader('content-encoding', 'br');
    res.setHeader('vary', 'accept-encoding');
  } else if (COMPRESSIBLE.test(MIME[ext] || '') && /\bgzip\b/.test(accept)) {
    body = zlib.gzipSync(body);
    res.setHeader('content-encoding', 'gzip');
    res.setHeader('vary', 'accept-encoding');
  }
  res.setHeader('content-length', body.length);
  res.writeHead(200);
  res.end(body);
});

server.listen(PORT, () => console.log(`lupine.science dev server → http://localhost:${server.address().port} (serving ${PUBLIC}, _headers enforced)`));
