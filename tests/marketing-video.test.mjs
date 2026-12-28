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

async function checkFullView(page) {
  const problems = await page.evaluate(() => {
    const modal = document.querySelector('#immersive');
    const issues = [];
    if (!modal.open || document.fullscreenElement) issues.push('not an in-page dialog');
    if (modal.scrollWidth > innerWidth || modal.scrollHeight > innerHeight + 1) issues.push('overflow');
    for (const el of modal.querySelectorAll('button:not([hidden]),select')) {
      const r = el.getBoundingClientRect();
      if (r.width < 44 || r.height < 44 || r.left < 0 || r.right > innerWidth ||
          r.top < 0 || r.bottom > innerHeight ||
          !el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2))) {
        issues.push(el.id || el.className);
      }
    }
    return issues;
  });
  assert.deepEqual(problems, [], JSON.stringify(page.viewportSize()) + ' reachable controls');
}

test('the same two spheres expand, explain selected data in place and restore focus', { timeout: 45000 }, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  for (const [width, height] of [[1280, 720], [320, 568], [390, 844]]) {
    const touch = width < 500;
    const page = await browser.newPage({
      viewport: { width, height }, reducedMotion: 'reduce', hasTouch: touch, isMobile: touch,
    });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    page.setDefaultTimeout(5000);
    await page.goto(url);
    await page.evaluate(() => document.fonts.ready);
    const activate = selector => touch ? page.locator(selector).tap() : page.locator(selector).press('Enter');
    for (const href of ['#company', '#study', '/contact/']) {
      assert.ok(await page.locator('header a[href="' + href + '"]').isVisible());
    }
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await page.locator('#motion[aria-label="Play motion"]').waitFor();
    if (!touch) {
      await page.setViewportSize({width:1024, height:768});
      await page.locator('#metal').selectOption('Al');
      const [left, prev, next, right] = await Promise.all(
        ['.ember .glass', '#prev', '#next', '.iris .glass'].map(sel => page.locator(sel).boundingBox()));
      assert.ok(left.x + left.width <= prev.x && next.x + next.width <= right.x,
        'long metal names leave both arrow targets clear of the spheres');
      await page.locator('#metal').selectOption('Cu');
      await page.setViewportSize({width, height});
    }
    const size = (await page.locator('.ember .glass').boundingBox()).width;
    await activate('#expand');
    await checkFullView(page);
    assert.ok((await page.locator('.ember .glass').boundingBox()).width > size);
    if (!touch) assert.equal(await page.locator('#expand:focus-visible').count(), 1);
    await activate('#next');
    assert.equal(await page.locator('#metal').inputValue(), 'Ni');
    assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.22128', '−0.14482']);
    await activate('.iris .glass');
    assert.match(await page.locator('#guide').innerText(), /Nickel \(110\)/);
    assert.match(await page.locator('#guide .picked').innerText(), /MACE-MP-0 medium[\s\S]*Residual \+0.22705/);
    await page.keyboard.press('Escape');
    assert.ok(await page.locator('#guide').isHidden());
    assert.equal(await page.locator('.iris .glass:focus').count(), 1);
    await page.setViewportSize(touch ? { width:height, height:width } : { width:1920, height:1080 });
    await checkFullView(page);
    await page.setViewportSize({width, height});
    await checkFullView(page);
    if (touch) await activate('#expand');
    else await page.keyboard.press('Escape');
    assert.equal(await page.locator('#mount #expand:focus').count(), 1);
    assert.equal(await page.locator('#metal').inputValue(), 'Ni');
    await activate('#prev');
    assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.43645', '+0.00602']);
    await activate('#explain');
    assert.match(await page.locator('#readouts').innerText(), /−0.04101[\s\S]*−0.04185/);
    await activate('#close');
    await activate('#expand');
    await activate('#explain');
    await page.locator('#guide a[href="#experiment"]').click();
    await page.waitForURL(url + '/#experiment');
    assert.ok(await page.locator('#immersive').isHidden());
    assert.ok(await page.locator('#guide').isHidden());
    assert.ok(await page.locator('#experiment').evaluate(el => el.getBoundingClientRect().top < innerHeight));
    assert.deepEqual(errors, []);
    await page.close();
  }
});

test('motion is optional, pauses offscreen and respects an explicit pause', {timeout:20000}, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  const page = await browser.newPage({reducedMotion:'reduce'});
  await page.addInitScript(() => {
    const clear = CanvasRenderingContext2D.prototype.clearRect;
    window.paints = 0;
    CanvasRenderingContext2D.prototype.clearRect = function(...args) {
      window.paints++;
      return clear.apply(this, args);
    };
  });
  await page.goto(url);
  const paints = () => page.evaluate(() => window.paints);
  const still = async () => {
    await page.waitForTimeout(120);
    const count = await paints();
    await page.waitForTimeout(150);
    assert.equal(await paints(), count);
  };
  const moving = async () => page.waitForFunction(n => window.paints > n + 4, await paints(), {timeout:3000});
  await still();
  await page.locator('#motion').press('Space');
  await moving();
  await page.locator('#company').scrollIntoViewIfNeeded();
  await still();
  await page.evaluate(() => window.scrollTo(0, 0));
  await moving();
  await page.locator('#motion').click();
  await page.locator('#company').scrollIntoViewIfNeeded();
  await page.evaluate(() => window.scrollTo(0, 0));
  await still();
  assert.equal(await page.locator('#motion').getAttribute('aria-label'), 'Play motion');
});

test('static copper and no-canvas paths retain the calculated comparison and limits', {timeout:20000}, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  for (const scripts of [false, true]) {
    const page = await browser.newPage({
      viewport: {width:390, height:844}, javaScriptEnabled:scripts, hasTouch:true, isMobile:true,
    });
    page.setDefaultTimeout(4000);
    if (scripts) await page.addInitScript(() => { HTMLCanvasElement.prototype.getContext = () => null; });
    await page.goto(url);
    assert.ok(await page.locator('#motion').isHidden());
    assert.equal(await page.locator('.axis:visible').count(), 2);
    if (scripts) {
      await page.locator('#expand').tap();
      await checkFullView(page);
      await page.locator('#metal').selectOption('Ag');
      assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.24066', '−0.02185']);
      await page.locator('.ember .glass').tap();
      assert.match(await page.locator('#guide').innerText(), /Silver \(110\)/);
    } else {
      assert.ok(await page.locator('#expand').isHidden());
      await page.locator('.static').tap();
      await page.locator('#arithmetic .equations').waitFor();
      assert.match(await page.locator('.equations').innerText(), /residual[\s\S]+DFT-PBE[\s\S]+−0.04101[\s\S]+−0.04185/);
    }
    await page.close();
  }
});
