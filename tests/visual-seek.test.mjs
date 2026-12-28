// A uniform approved fixture cannot reveal a decoder stuck on its first frame.
// Exercise the gate's exact seek operation against two distinct decoded colors.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { chromium } from 'playwright-core';
import { chromiumExecutablePath } from '../scripts/lib/chromium-executable.mjs';
import { seekMediaFrame } from '../release/visual-checks/visual/lib/seek.mjs';

test('publication seek decodes a different frame and returns to the earlier frame while paused', { timeout: 20000 }, async (t) => {
  const dir = await mkdtemp(path.join(os.tmpdir(), 'lupine-seek-'));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const file = path.join(dir, 'two-colors.webm');
  execFileSync('ffmpeg', [
    '-hide_banner', '-loglevel', 'error',
    '-f', 'lavfi', '-i', 'color=c=red:s=64x64:r=10:d=1',
    '-f', 'lavfi', '-i', 'color=c=blue:s=64x64:r=10:d=1',
    '-filter_complex', '[0:v][1:v]concat=n=2:v=1:a=0',
    '-an', '-c:v', 'libvpx', '-deadline', 'realtime', '-g', '1', file,
  ], { timeout: 8000, stdio: 'pipe' });
  const bytes = await readFile(file);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath(), headless: true });
  t.after(() => browser.close());
  const page = await browser.newPage();
  await page.setContent(`<video id="sample" width="64" height="64" muted preload="auto" src="data:video/webm;base64,${bytes.toString('base64')}"></video>`);
  const video = page.locator('#sample');
  for (const [seconds, channel] of [[0.25, 0], [1.25, 2], [0.25, 0]]) {
    await video.evaluate(seekMediaFrame, seconds);
    const frame = await video.evaluate((media) => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = 1;
      const context = canvas.getContext('2d');
      context.drawImage(media, 0, 0, 1, 1);
      return { pixel: [...context.getImageData(0, 0, 1, 1).data], paused: media.paused, time: media.currentTime };
    });
    assert.equal(frame.paused, true, `frame at ${seconds}s remains paused`);
    assert.ok(Math.abs(frame.time - seconds) <= 0.0001, `seek reached ${seconds}s`);
    assert.ok(frame.pixel[channel] > 220, `decoded ${channel === 0 ? 'red' : 'blue'} frame at ${seconds}s: ${frame.pixel}`);
    assert.ok(frame.pixel[channel === 0 ? 2 : 0] < 35, `the other frame's color is absent at ${seconds}s`);
    assert.equal(frame.pixel[3], 255);
  }
});
