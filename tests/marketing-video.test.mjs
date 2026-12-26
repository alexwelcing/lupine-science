// A 200 response to bytes=0- can leave Chromium with a buffered but unseekable
// film. Exercise the real preview server and the shipped bytes on an OS-assigned port.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

test('preview serves the full seekable timeline, bounded ranges and rejected offsets', { timeout: 10000 }, async (t) => {
  const path = '/media/simulation-error-concept.mp4';
  const bytes = readFileSync(new URL('../public' + path, import.meta.url));
  const server = spawn(process.execPath, [fileURLToPath(new URL('../scripts/dev/serve.mjs', import.meta.url))], {
    env: { ...process.env, PORT: '0' }, stdio: ['ignore', 'pipe', 'inherit'],
  });
  t.after(() => server.kill());
  const [announcement] = await once(server.stdout, 'data', { signal: AbortSignal.timeout(4000) });
  const port = announcement.toString().match(/localhost:(\d+)/)?.[1];
  assert.ok(Number(port) > 0);
  const url = 'http://127.0.0.1:' + port + path;
  const head = await fetch(url, { method: 'HEAD' });
  assert.equal(head.status, 200);
  assert.equal(head.headers.get('accept-ranges'), 'bytes');
  assert.equal(head.headers.get('content-type'), 'video/mp4');
  assert.equal(Number(head.headers.get('content-length')), bytes.length);
  for (const [range, start, end] of [
    ['0-', 0, bytes.length], ['238-1023', 238, 1024], ['-512', bytes.length - 512, bytes.length],
  ]) {
    const res = await fetch(url, { headers: { Range: 'bytes=' + range } });
    assert.equal(res.status, 206);
    assert.equal(res.headers.get('content-range'), 'bytes ' + start + '-' + (end - 1) + '/' + bytes.length);
    assert.equal(Number(res.headers.get('content-length')), end - start);
    assert.deepEqual(Buffer.from(await res.arrayBuffer()), bytes.subarray(start, end));
  }
  const invalid = await fetch(url, { headers: { Range: 'bytes=' + bytes.length + '-' } });
  assert.equal(invalid.status, 416);
  assert.equal(invalid.headers.get('content-range'), 'bytes */' + bytes.length);
});
