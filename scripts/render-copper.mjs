// Optional export of the exact same geometrical renderer as the live essay.
// CHROME_PATH=/path/to/chromium node scripts/render-copper.mjs
// Needs the project's playwright-core and sharp, local Chromium and FFmpeg.
// No study data, molecular dynamics or narrated track in these frames.
import { chromium } from 'playwright-core';
import sharp from 'sharp';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH });
const media = fileURLToPath(new URL('../public/media/', import.meta.url));
try {
  const page = await browser.newPage();
  await page.setContent('<canvas width="960" height="960"></canvas>');
  const src = await readFile(new URL('../public/crystal.mjs', import.meta.url), 'utf8');
  await page.evaluate(async (text) => {
    const lib = await import(URL.createObjectURL(new Blob([text], { type: 'text/javascript' })));
    const crystal = document.querySelector('canvas');
    const draw = lib.createCrystal(crystal);
    const frame = document.createElement('canvas');
    frame.width = frame.height = crystal.width;
    const ctx = frame.getContext('2d');
    window.renderFrame = (pos, t, still) => {
      draw(pos, t);
      if (still) return crystal.toDataURL().split(',')[1];
      ctx.fillStyle = '#101116';
      ctx.fillRect(0, 0, 960, 960);
      ctx.drawImage(crystal, 0, 0);
      ctx.font = '16px monospace';
      ctx.fillStyle = '#f4e5da';
      ctx.fillText('LUPINE SCIENCE     /     CONCEPTUAL ILLUSTRATION', 34, 45);
      ctx.fillText('Ideal copper lattice     /     (100) cut', 34, 926);
      return frame.toDataURL('image/jpeg', .96).split(',')[1];
    };
  }, src);
  const frame = async (p, t, still = false) => Buffer.from(await page.evaluate(
    ([pos, time, poster]) => window.renderFrame(pos, time, poster), [p, t, still]), 'base64');
  for (const [p, label] of ['split', 'bulk', 'surface'].entries()) {
    await sharp(await frame(p, 0, true)).webp({ quality: 91 }).toFile(media + 'copper-' + label + '.webp');
  }
  if (!process.argv.includes('--stills')) {
    const encoder = spawn('ffmpeg', ['-loglevel', 'error', '-y', '-f', 'image2pipe', '-framerate', '24',
      '-i', 'pipe:0', '-an', '-c:v', 'libx264', '-b:v', '715k', '-pix_fmt', 'yuv420p',
      '-movflags', '+faststart', media + 'copper-cut.mp4'], { stdio: ['pipe', 'inherit', 'inherit'] });
    const done = once(encoder, 'exit');
    for (let i = 0; i < 288; i++) {
      const t = i / 24;
      const p = Math.max(0, Math.min(1, (t - 1.6) / 3.2)) + Math.max(0, Math.min(1, (t - 6.4) / 3.5));
      if (!encoder.stdin.write(await frame(p, t))) await once(encoder.stdin, 'drain');
    }
    encoder.stdin.end();
    if ((await done)[0] !== 0) throw Error('Copper sequence export failed');
  }
} finally {
  await browser.close();
}
