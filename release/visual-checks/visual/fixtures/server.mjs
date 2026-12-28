import { createReadStream } from 'node:fs';
import { stat } from 'node:fs/promises';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.dirname(fileURLToPath(import.meta.url));
const contentTypes = { '.html': 'text/html; charset=utf-8', '.webm': 'video/webm', '.json': 'application/json' };

const server = http.createServer(async (request, response) => {
  if (request.url === '/health') {
    response.writeHead(200, { 'content-type': 'application/json' });
    response.end('{"ok":true}');
    return;
  }
  const pathname = request.url === '/' ? '/index.html' : new URL(request.url, 'http://localhost').pathname;
  const filePath = path.join(root, pathname);
  if (!filePath.startsWith(`${root}${path.sep}`)) {
    response.writeHead(403).end();
    return;
  }
  try {
    const info = await stat(filePath);
    // Chromium needs byte ranges to seek the fixture instead of replaying frame zero.
    const range = /^bytes=(\d+)-(\d*)$/.exec(request.headers.range || '');
    const start = range ? Number(range[1]) : 0;
    const end = range?.[2] ? Math.min(Number(range[2]), info.size - 1) : info.size - 1;
    if (start > end) {
      response.writeHead(416, { 'content-range': 'bytes */' + info.size }).end();
      return;
    }
    response.writeHead(range ? 206 : 200, {
      'content-type': contentTypes[path.extname(filePath)] || 'application/octet-stream',
      'accept-ranges': 'bytes',
      ...(range ? { 'content-range': 'bytes ' + start + '-' + end + '/' + info.size } : {}),
      'content-length': end - start + 1,
      'cache-control': 'no-store'
    });
    createReadStream(filePath, { start, end }).pipe(response);
  } catch {
    response.writeHead(404).end();
  }
});

server.listen(4173, '127.0.0.1');
