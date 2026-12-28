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
  await page.waitForFunction(() => Math.abs(document.querySelector('#mount').getBoundingClientRect().top) < 2);
  assert.match(await page.locator('#expand').textContent(), /Exit view/i);
  await checkTargets(page);
}

async function checkTargets(page) {
  const problems = await page.evaluate(() => {
    const stage = document.querySelector('#mount #instrument');
    const issues = [];
    if (!stage || document.fullscreenElement || document.querySelector('dialog[open], [aria-modal="true"]')) {
      issues.push('comparison must remain in the page');
    }
    if (document.documentElement.scrollWidth > innerWidth) issues.push('page overflow');
    for (const el of document.querySelectorAll('#instrument button')) {
      if (!el.getClientRects().length || el.disabled) continue;
      const r = el.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      // Short screens can scroll vertically. When the center is in view it
      // must be clickable, including the controls beside long metal names.
      const covered = y >= 0 && y < innerHeight && !el.contains(document.elementFromPoint(x, y));
      if (r.width < 44 || r.height < 44 || r.left < -0.1 || r.right > innerWidth + 0.1 || covered) {
        issues.push([el.id || el.className, r.width, r.height, covered]);
      }
    }
    return issues;
  });
  assert.deepEqual(problems, [], JSON.stringify(page.viewportSize()) + ' reachable controls');
}

// Inspect the rendered artwork alongside the source-table and projection tests.
// Recover both signed errors from the SVG centres in the unrotated camera.
async function checkRenderedSpheres(page) {
  const readings = await page.locator('#film .disc').evaluateAll(discs => discs.map(disc => {
    const img = disc.querySelector('.optic img');
    const cos = Math.cos(Number(document.querySelector('#instrument').dataset.tilt) * Math.PI/180);
    const recover = selector => -disc.querySelector(selector).cy.baseVal.value * 0.60 / (460*cos);
    const value = selector => Number(disc.querySelector(selector).textContent.replace('−', '-'));
    const canvas = disc.querySelector('canvas');
    return {
      image: img.complete && img.naturalWidth > 0 && img.getBoundingClientRect().height > 0,
      drawn: canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data.some(n => n > 0),
      error: recover('.axis') - value('.value'),
      forecast: recover('.estimate') - value('.forecast b')
    };
  }));
  assert.equal(readings.length, 2);
  for (const {image, drawn, error, forecast} of readings) {
    assert.ok(image && drawn, 'the self-hosted texture and projected light must both render');
    assert.ok(Math.abs(error) <= .000005 && Math.abs(forecast) <= .000005, 'signed values agree to display precision');
  }
}

async function camera(page) {
  return page.locator('#instrument').evaluate(el => ({
    turn: Number(el.dataset.turn), tilt: Number(el.dataset.tilt), zoom: Number(el.dataset.zoom),
  }));
}

test('scrolling enlarges the same spheres, then continues into the study', { timeout: 20000 }, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  const page = await browser.newPage({ viewport: {width:1280, height:800}, reducedMotion:'no-preference' });
  page.setDefaultTimeout(5000);
  await page.goto(url);
  await page.evaluate(() => document.fonts.ready);
  const sphere = page.locator('.ember .glass');
  const initial = await sphere.boundingBox();
  const distance = (await page.locator('#mount').boundingBox()).y;
  assert.ok(distance > 0);
  await page.mouse.move(initial.x + initial.width / 2, initial.y + initial.height / 2);
  await page.mouse.wheel(0, Math.round(distance));
  await checkFullView(page);
  await page.waitForFunction(width => document.querySelector('.ember .glass').getBoundingClientRect().width > width, initial.width);
  const enlarged = await sphere.boundingBox();
  const before = await camera(page);
  await page.mouse.move(enlarged.x + enlarged.width / 2, enlarged.y + enlarged.height / 2);
  await page.mouse.down();
  await page.mouse.move(enlarged.x + enlarged.width * .8, enlarged.y + enlarged.height * .65, {steps:6});
  await page.mouse.up();
  assert.notEqual((await camera(page)).turn, before.turn);
  assert.notEqual((await camera(page)).tilt, before.tilt);
  assert.ok(await page.locator('#guide').isHidden(), 'dragging is not a click');
  await page.mouse.wheel(0, 800);
  await page.waitForFunction(() => document.querySelector('#study').getBoundingClientRect().top < innerHeight);
  await page.mouse.wheel(0, -2000);
  await page.waitForFunction(() => scrollY === 0);
  await page.waitForFunction(width => Math.abs(document.querySelector('.ember .glass').getBoundingClientRect().width - width) < 1, initial.width);
});

test('touch and keyboard explore the same data, read it in place and return to the page', { timeout: 60000 }, async t => {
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
    const topic = id => activate('#guide [data-topic="' + id + '"]');
    for (const href of ['#company', '#study', '/contact/']) {
      assert.ok(await page.locator('header a[href="' + href + '"]').isVisible());
    }
    await page.locator('#motion[aria-label="Play motion"]').waitFor();
    await checkRenderedSpheres(page);
    await checkTargets(page);
    if (!touch) {
      await page.setViewportSize({width:1024, height:768});
      for (let i = 0; i < 3; ++i) await activate('#prev');
      assert.equal(await page.locator('#symbol').textContent(), 'Al');
      await checkTargets(page);
      for (let i = 0; i < 3; ++i) await activate('#next');
      await page.setViewportSize({width, height});
    }
    await activate('#expand');
    await checkFullView(page);
    if (!touch) assert.equal(await page.locator('#expand:focus-visible').count(), 1);
    await activate('#next');
    assert.equal(await page.locator('#symbol').textContent(), 'Ni');
    assert.equal(await page.locator('#element-name').textContent(), 'Nickel');
    const values = () => page.locator('.value, .forecast b').allTextContents();
    const numeric = await values();
    assert.deepEqual(numeric, ['−0.22128', '−0.26240', '−0.14482', '−0.37187']);
    await checkRenderedSpheres(page);
    const start = await camera(page);
    assert.ok(Number.isFinite(start.tilt) && Number.isFinite(start.zoom));
    const sphere = page.locator('.iris .glass');
    if (touch) {
      assert.match(await sphere.evaluate(el => getComputedStyle(el).touchAction), /auto|pan-y|manipulation/);
      await activate('#turn-right');
      await activate('#tilt-right');
      await activate('#zoom-in');
    } else {
      await sphere.press('ArrowRight');
      await sphere.press('ArrowUp');
      await sphere.press('=');
    }
    const moved = await camera(page);
    assert.equal(moved.turn, start.turn + 15);
    assert.equal(moved.tilt, start.tilt + 9);
    for (const lens of await page.locator('.lens').all()) {
      assert.ok(await lens.evaluate(el => el.style.transform.includes('rotate(15deg)')));
    }
    assert.ok(moved.zoom > start.zoom);
    const readout = page.locator('.camera-state');
    assert.match(await readout.textContent(), /Axis 15°.*Tilt 27°.*1\.2×/);
    for (const el of [readout, page.locator('#reference')]) {
      assert.ok(await el.evaluate(node => {
        const rect = node.getBoundingClientRect();
        return rect.height > 0 && rect.top >= 0 && rect.bottom <= window.innerHeight;
      }), 'camera and reference are visible together');
    }
    assert.deepEqual(await values(), numeric, 'view controls preserve the selected calculations');
    if (touch) await activate('#reset');
    else await sphere.press('Home');
    assert.deepEqual(await camera(page), start);
    assert.deepEqual(await values(), numeric);
    await activate('.iris .glass');
    await page.locator('#instrument #guide').waitFor();
    assert.equal(await page.locator('.disc .notes:visible').count(), 2);
    assert.match(await page.locator('.iris .notes').innerText(), /\+0\.22705/);
    await checkTargets(page);
    await topic('shape');
    const notes = async () => (await page.locator('.disc .notes').allInnerTexts()).join(' ');
    assert.match(await notes(), /core/i);
    await topic('study');
    assert.match(await notes(), /\(110\)/);
    await topic('limits');
    assert.ok(await page.locator('#instrument a[href="#study"]').isVisible());
    assert.ok(await page.locator('#instrument a[href="#experiment"]').isVisible());
    await topic('values');
    await page.keyboard.press('Escape');
    assert.ok(await page.locator('#guide').isHidden());
    assert.equal(await page.locator('.iris .glass:focus').count(), 1);
    await page.setViewportSize(touch ? { width:height, height:width } : { width:1920, height:1080 });
    await checkTargets(page);
    await page.setViewportSize({width, height});
    await checkTargets(page);
    if (touch) await activate('#expand');
    else await page.keyboard.press('Escape');
    await page.waitForFunction(() => scrollY === 0);
    assert.equal(await page.locator('#mount #expand:focus').count(), 1);
    assert.deepEqual(await values(), numeric);
    await activate('#prev');
    assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.43645', '+0.00602']);
    await activate('#explain');
    assert.match(await notes(), /−0\.04101[\s\S]*−0\.04185/);
    await activate('#explain');
    assert.ok(await page.locator('#guide').isHidden());
    await activate('#expand');
    await activate('#explain');
    await topic('limits');
    await activate('#instrument a[href="#experiment"]');
    await page.waitForURL(url + '/#experiment');
    assert.ok(await page.locator('#experiment').evaluate(el => el.getBoundingClientRect().top < innerHeight));
    assert.deepEqual(errors, []);
    await page.close();
  }
});

test('a horizontal touch turns the axis while a vertical swipe scrolls through the scene', {timeout:18000}, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({executablePath:chromiumExecutablePath()});
  t.after(() => browser.close());
  const page = await browser.newPage({
    viewport:{width:390,height:844}, isMobile:true, hasTouch:true, reducedMotion:'reduce',
  });
  page.setDefaultTimeout(4000);
  await page.goto(url);
  await page.locator('#expand').tap();
  await checkFullView(page);
  const start = await camera(page);
  const session = await page.context().newCDPSession(page);
  const drag = async (dx,dy) => {
    const rect = await page.locator('.iris .glass').boundingBox();
    for (let i=0; i<=8; i++) {
      const x = rect.x + rect.width/2 + dx*i/8;
      const y = rect.y + rect.height/2 + dy*i/8;
      await session.send('Input.dispatchTouchEvent', {
        type: i ? 'touchMove' : 'touchStart', touchPoints:[{x,y}],
      });
    }
    await session.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  };
  await drag(92, 0);
  assert.notEqual((await camera(page)).turn, start.turn);
  assert.equal((await camera(page)).tilt, start.tilt);
  assert.ok(await page.locator('#guide').isHidden());
  // Separate the gestures. Chromium can suppress the synthetic click when
  // the second touch lands during its post-swipe tap suppression interval.
  await page.waitForTimeout(250);
  await page.locator('#reset').tap();
  await page.locator('#instrument[data-turn="0"]').waitFor();
  assert.deepEqual(await camera(page), start);
  await drag(0,-250);
  await page.waitForFunction(() => document.querySelector('#study').getBoundingClientRect().top < innerHeight);
  assert.deepEqual(await camera(page), start);
  assert.ok(await page.locator('#guide').isHidden());
});

test('the moving light keeps its pixel density and covers the cuts and core after resize', {timeout:20000}, async t => {
  const url = await preview(t);
  const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
  t.after(() => browser.close());
  const page = await browser.newPage({viewport:{width:1920, height:1080}, reducedMotion:'reduce'});
  await page.goto(url);
  await page.locator('#expand').click();
  const check = async (width, cropped) => {
    await page.waitForFunction(w => document.querySelector('canvas').width === w, width, {timeout:3000});
    const layers = await page.locator('.lens').evaluateAll(lenses => lenses.map(lens => {
      const canvas = lens.querySelector('canvas');
      const pen = canvas.getContext('2d');
      const {a,d,f} = pen.getTransform();
      const css = getComputedStyle(canvas);
      const size = parseFloat(getComputedStyle(lens).height);
      const core = lens.querySelector('.core').r.baseVal.value;
      const edges = [-core, core];
      for (const ellipse of lens.querySelectorAll('.axis,.estimate')) {
        const cy = ellipse.cy.baseVal.value, ry = ellipse.ry.baseVal.value;
        edges.push(cy-ry, cy+ry);
      }
      return {height:canvas.height, width:canvas.width, a, d, f, size,
        top:parseFloat(css.top), displayed:parseFloat(css.height), edges};
    }));
    assert.equal(layers.length, 2);
    for (const layer of layers) {
      assert.equal(layer.width, width);
      if (cropped) assert.ok(layer.height < width);
      assert.ok(Math.abs(layer.a - width/1000) < 1e-6 && layer.a === layer.d);
      // Canvas and SVG must agree to within a tenth of a CSS pixel.
      for (const y of layer.edges) {
        const row = layer.f + layer.d*y;
        assert.ok(row >= 4*layer.d && row <= layer.height - 4*layer.d);
        const cssY = layer.top + row*layer.displayed/layer.height;
        assert.ok(Math.abs(cssY - layer.size*(.5 + y/1000)) < .1);
      }
    }
  };
  await check(720, true);
  for (const id of ['next','turn-right','turn-right','tilt-right','zoom-in']) await page.locator('#' + id).click();
  await page.setViewportSize({width:1280, height:720});
  await check(620, true);
  await page.setViewportSize({width:390, height:844});
  for (let i=0; i<12; i++) await page.locator('#tilt-left').click();
  await check(390, false);
  await page.locator('#reset').click();
  await check(390, true);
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
      for (let i = 0; i < 4; i++) await page.locator('#prev').tap();
      assert.equal(await page.locator('#symbol').textContent(), 'Ag');
      assert.deepEqual(await page.locator('.value').allTextContents(), ['−0.24066', '−0.02185']);
      await page.locator('.ember .glass').tap();
      assert.equal(await page.locator('#element-name').textContent(), 'Silver');
      assert.ok(await page.locator('#guide').isVisible());
      assert.match(await page.locator('.ember .notes').innerText(), /−0\.04130/);
    } else {
      assert.ok(await page.locator('#expand').isHidden());
      await page.locator('.static').tap();
      await page.locator('#arithmetic .equations').waitFor();
      assert.match(await page.locator('.equations').innerText(), /residual[\s\S]+DFT-PBE[\s\S]+−0.04101[\s\S]+−0.04185/);
    }
    await page.close();
  }
});
