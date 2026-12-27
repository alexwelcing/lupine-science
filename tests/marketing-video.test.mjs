// A 200 response to bytes=0- can leave Chromium with a buffered but unseekable
// film. Exercise the real preview server and the shipped bytes on an OS-assigned port.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { chromium } from 'playwright-core';
import { chromiumExecutablePath } from '../scripts/lib/chromium-executable.mjs';

for (const path of ['/media/simulation-error-concept.mp4', '/media/copper-cut.mp4']) {
  test(`preview serves seekable ${path}, bounded ranges and rejected offsets`, { timeout: 10000 }, async (t) => {
    await checkVideoRanges(t, path);
  });
}

async function preview(t) {
  const server = spawn(process.execPath, [fileURLToPath(new URL('../scripts/dev/serve.mjs', import.meta.url))], {
    env: { ...process.env, PORT: '0' }, stdio: ['ignore', 'pipe', 'inherit'],
  });
  t.after(() => server.kill());
  const [announcement] = await once(server.stdout, 'data', { signal: AbortSignal.timeout(4000) });
  const port = announcement.toString().match(/localhost:(\d+)/)?.[1];
  assert.ok(Number(port) > 0);
  return 'http://127.0.0.1:' + port;
}

async function checkVideoRanges(t, path) {
  const bytes = readFileSync(new URL('../public' + path, import.meta.url));
  const url = await preview(t) + path;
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
}

test('the copper essay opening fragment and next passage agree with the visible text and announced cue', { timeout: 45000 }, async (t) => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  for (const [width, height] of [[1440, 900], [320, 568], [430, 761], [700, 390]]) {
    const touch = width < 780;
    const page = await browser.newPage({ viewport: { width, height }, hasTouch: touch, isMobile: touch, reducedMotion: 'reduce' });
    page.setDefaultTimeout(5000);
    await page.goto(url + '/copper/');
    await page.evaluate(() => document.fonts.ready);
    await page.locator('#film-toggle[aria-label="Play motion"]').waitFor();
    const start = page.locator('.begin[href="#inside"]');
    const box = await start.boundingBox();
    const controls = await page.locator('#film-controls').boundingBox();
    assert.ok(box.height >= 44);
    if (height > 530) assert.ok(box.y + box.height < controls.y, width + 'px opening action clears the timeline');
    const steps = [
      ['Inside copper', '#inside h2'], ['At the surface', '#surface h2'], ['Prediction', '#prediction h2'],
      ...(touch ? [['Study data', '#plot-title']] : []), ['Evidence', '#evidence h2'], ['Correction', '#limits h2'],
    ];
    for (const [label, selector] of steps) {
      const action = label === 'Inside copper' ? start : page.locator('#forward');
      if (touch) await action.tap();
      else await action.click();
      await page.waitForFunction(cue => document.querySelector('#film-status').textContent.startsWith(cue + '.'), label);
      assert.equal(await page.locator('#film-scrub').getAttribute('aria-valuetext'), label);
      const visible = await page.locator(selector).evaluate(el => {
        const r = el.getBoundingClientRect();
        return [r.top + 2, r.bottom - 2].every(y => el.contains(document.elementFromPoint(r.left + r.width / 2, y)));
      });
      assert.ok(visible, width + 'px ' + label + ' heading visible');
    }
    await page.locator('#film-scrub').press('Home');
    await page.waitForFunction(() => scrollY === 0);
    assert.equal(await page.locator('#film-toggle').getAttribute('aria-label'), 'Play motion');
    await page.close();
  }
});

test('the homepage offers direct paths, keyboard arithmetic and a working script-free comparison', { timeout: 45000 }, async (t) => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  for (const [width, height, scripts] of [[1280, 720, true], [320, 568, true], [390, 844, false]]) {
    const page = await browser.newPage({
      viewport: { width, height }, reducedMotion: 'reduce', javaScriptEnabled: scripts,
      hasTouch: width < 500, isMobile: width < 500,
    });
    page.setDefaultTimeout(6000);
    await page.goto(url);
    await page.evaluate(() => document.fonts.ready);
    for (const href of ['#company', '#study', '/contact/']) {
      assert.ok(await page.locator('header a[href="' + href + '"]').isVisible());
    }
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    const range = page.locator('#scale');
    if (scripts) {
      await page.locator('#motion[aria-label="Play motion"]').waitFor();
      await range.press('Home');
      for (let n = 0; n < 5; ++n) await range.press('PageUp');
      assert.equal(await range.inputValue(), '50');
      assert.match(await range.getAttribute('aria-valuetext'), /Hypothetical.*50 percent.*CHGNet −0.23873.*MACE-MP-0 medium −0.01791/);
      assert.match(await page.locator('#key').innerText(), /Hypothetical.*50%/);
      assert.ok(await page.locator('#scale:focus-visible').count());
      await range.press('End');
      assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.04101', '−0.04185']);
      await page.locator('#subtract').press('Enter');
      assert.equal(await range.inputValue(), '0');
    } else {
      assert.ok(await range.isHidden());
      await page.locator('.static').tap();
      await page.locator('#arithmetic .equations').waitFor();
      assert.match(await page.locator('.equations').innerText(), /Hypothetical.*[\s\S]+DFT-PBE[\s\S]+−0.04101[\s\S]+−0.04185/);
    }
    await page.close();
  }
});
