// Inspect actual pages from the built artifact at phone and desktop widths.
// Save what the browser saw even when an assertion fails.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright-core';
import { chromiumExecutablePath } from './lib/chromium-executable.mjs';

const baseURL = process.env.SMOKE_BASE_URL || 'http://127.0.0.1:4174';
const quick = process.argv.includes('--quick');
const output = 'artifacts/publication';
const alloyGuide = 'https://library.lupine.science/evidence/#fcc-alloy-01';
if (!quick) mkdirSync(output, { recursive: true });
const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
try {
  await checkPublication();
} finally {
  await browser.close();
}

async function checkPublication() {
  for (const width of quick ? [390] : [390, 1440]) {
    const page = await browser.newPage({
      baseURL,
      viewport: { width, height: width === 390 ? 844 : 960 },
      isMobile: width === 390,
      deviceScaleFactor: width === 390 ? 3 : 1,
      reducedMotion: 'reduce'
    });
    /** @type {string[]} */
    const errors = [];
    // With reduced motion each lighting canvas should draw exactly once,
    // even when fonts settle or the viewport reports the same size again.
    await page.addInitScript(() => {
      if (location.pathname !== '/') return;
      const clear = CanvasRenderingContext2D.prototype.clearRect;
      CanvasRenderingContext2D.prototype.clearRect = function (...args) {
        const data = this.canvas.dataset;
        data.passes = String(Number(data.passes || 0) + 1);
        clear.apply(this, args);
      };
    });
    page.on('pageerror', error => errors.push(error.message));
    page.on('response', response => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });
    const routes = quick ? ['/research/', '/studies/copper-110/']
      : ['/', '/copper/', '/approach/', '/research/', '/software/', '/studies/copper-110/', '/studies/alloy-lattice/', '/results/', '/corrections/', '/about/', '/contact/'];
    for (const route of routes) {
      const response = await page.goto(route);
      assert.equal(response?.status(), 200, route);
      await page.evaluate(() => document.fonts.ready);
      if (route === '/') {
        await page.locator('.lattice').evaluate(img => /** @type {HTMLImageElement} */ (img).decode());
        const resources = await page.evaluate(() => performance.getEntriesByType('resource')
          .map(entry => new URL(entry.name).pathname));
        const requested = resources.filter(path => path.startsWith('/assets/copper/') && path.endsWith('.avif'));
        // Catch a fallback fetch or a preload that does not match its CSS face.
        assert.deepEqual(resources.filter(path => path.startsWith('/fonts/')).sort(), [
          '/fonts/newsreader-cover.woff2', '/fonts/newsreader-emphasis.woff2', '/fonts/plex-legend.woff2'
        ], 'one copy of each cover subset');
        assert.equal(resources.filter(path => path.startsWith('/offset/') && path.endsWith('.avif')).length, 2);
        assert.equal(await page.locator('#film img').count(), 2);
        assert.equal(await page.locator('#instrument').getAttribute('data-playing'), null);
        await page.evaluate(() => window.dispatchEvent(new Event('resize')));
        const lights = page.locator('#film canvas');
        assert.deepEqual(await lights.evaluateAll(nodes => nodes.map(n =>
          n instanceof HTMLCanvasElement && n.height > 0 && n.dataset.passes)), ['1', '1']);
        const plate = width === 390 ? 'facet' : 'small';
        assert.deepEqual(requested, ['/assets/copper/' + plate + '.avif'], 'one responsive plate');
        assert.ok(await page.locator('.lattice').evaluate(img => img instanceof HTMLImageElement && img.naturalWidth > 0));
      }
      const file = route === '/studies/alloy-lattice/' ? 'alloy' : route.split('/')[1] || 'home';
      if (!quick) await page.screenshot({ path: `${output}/${file}-${width}.png`, animations: 'disabled', scale: 'css' });
      if (route === '/studies/alloy-lattice/') {
        assert.equal(await page.locator('.model-pair .trace').count(), 8);
        await page.locator('.model-menu a[href="#chgnet"]').press('Enter');
        await page.locator('#chgnet summary').press('Space');
        assert.equal(await page.locator('#chgnet tbody a:visible').count(), 6);
      }
      if (route === '/results/') {
        assert.ok(await page.locator('.cell-plate img').evaluate(img =>
          img instanceof HTMLImageElement && img.naturalWidth === 600));
        const readings = page.locator('.cell-sheet:visible dd');
        assert.deepEqual(await readings.allTextContents(), ['14.55', '14.61']);
        await page.locator('#metal-choice').selectOption({ label: 'Nickel' });
        assert.deepEqual(await readings.allTextContents(), ['9.16', '9.68']);
        assert.equal(new URL(page.url()).hash, '#elastic-nickel');
        assert.match(await page.title(), /^Nickel elastic constants/);
        await page.reload();
        assert.deepEqual(await readings.allTextContents(), ['9.16', '9.68']);
        assert.deepEqual(await page.locator('.cell-sheet:visible .shear a').allTextContents(), ['130.27', '129.95']);
        await page.getByRole('button', { name: 'Previous comparison' }).press('Enter');
        assert.equal(new URL(page.url()).hash, '#elastic-niobium');
        assert.equal(await page.locator('.cell-sheet:visible h3').textContent(), 'Niobium');
        await page.goBack();
        await page.locator('#elastic-nickel').waitFor({ state: 'visible' });
        assert.equal(await page.locator('#metal-choice option:checked').textContent(), 'Nickel');
        await page.goForward();
        await page.locator('#elastic-niobium').waitFor({ state: 'visible' });
        await page.locator('.cell-record summary').press('Space');
        assert.equal(await page.locator('.cell-record td a:visible').count(), 51);
      }
      if (route === '/studies/copper-110/') {
        await page.locator('.reveal summary').press('Space');
        assert.ok(await page.locator('.reading').isVisible(), 'keyboard reveal');
        await page.locator('input[value="Cu"]').press('ArrowRight');
        assert.equal(await page.locator('table[data-metal]:visible').getAttribute('data-metal'), 'Ag');
        assert.equal(await page.locator('circle.selected[data-symbol="Ag"]').count(), 4);
        assert.equal(await page.locator('line.selected[data-symbol="Ag"]').count(), 4);
        assert.equal(new URL(page.url()).hash, '#silver');
        await page.reload();
        assert.equal(await page.locator('table[data-metal]:visible').getAttribute('data-metal'), 'Ag');
        await page.locator('.section-heading a[href="#platinum"]').click();
        await page.locator('#platinum table').waitFor({ state: 'visible' });
        assert.equal(await page.locator('input:checked').getAttribute('value'), 'Pt');
        assert.ok(await page.locator('.scatter svg').evaluate(svg => {
          const title = svg.querySelector(':scope > text')?.getBoundingClientRect();
          const axes = svg.querySelector('.axes')?.getBoundingClientRect();
          return title && axes && title.top >= svg.getBoundingClientRect().top && title.bottom < axes.top;
        }), 'the computed axis title stays above the plot and clear of its grid');
        if (!quick) await page.locator('.comparisons').screenshot({ path: `${output}/comparison-${width}.png` });
        const platinum = page.locator('#platinum');
        const small = platinum.locator('tbody tr').nth(1);
        assert.equal(await small.locator('.miss').innerText(), '0.397');
        assert.match(await small.locator('a').getAttribute('href') ?? '', /#L110-L115$/);
        await platinum.locator('.precision summary').press('Space');
        assert.deepEqual(await platinum.locator('dl > div').nth(1).locator('data:visible').allTextContents(),
          ['0.21884267025760312', '0.6157456393640977']);
        await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
        assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0);
        assert.ok(await page.locator('.selector label, #platinum tbody a').evaluateAll(nodes =>
          nodes.every(node => {
            const box = node.getBoundingClientRect();
            return box.left >= 0 && box.right <= innerWidth && box.height >= 44;
          })));
        await page.evaluate(() => { document.documentElement.style.fontSize = ''; });
      }
      const problems = await page.evaluate(() => {
        const issues = [];
        if (document.documentElement.scrollWidth > innerWidth + 1) issues.push('page overflows horizontally');
        if (document.querySelectorAll('h1').length !== 1) issues.push('missing or duplicate title');
        for (const heading of document.querySelectorAll('h1, main h2')) {
          const box = heading.getBoundingClientRect();
          if (box.width < 1 || box.height < 1 || box.left < -1 || box.right > innerWidth + 1 ||
              !heading.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) {
            issues.push(`clipped or hidden heading: ${heading.textContent}`);
          }
        }
        for (const img of document.images) {
          if (img.currentSrc && img.loading !== 'lazy' && !img.naturalWidth) issues.push(img.currentSrc);
        }
        for (const face of document.fonts) {
          // Local fallback aliases can be absent on Linux. Web fonts must load.
          if (face.status === 'error' && !face.family.endsWith('-fallback')) issues.push(face.family);
        }
        return issues;
      });
      assert.deepEqual([...errors, ...problems], [], `${route} at ${width}px`);
      if (route === '/copper/') {
        await page.locator('#forward').press('Enter');
        await page.waitForFunction(() => document.querySelector('#film .datum')?.textContent === '12 neighbors');
        await page.locator('#forward').press('Enter');
        await page.waitForFunction(() => document.querySelector('#film .datum')?.textContent === '8 neighbors');
        await page.locator('button[data-delta="1"]').press('Enter');
        assert.match(await page.locator('#reading').innerText(), /Ni · CHGNet/);
      }
      if (route === '/') {
        await page.locator('#next').press('Enter');
        assert.equal(await page.locator('#symbol').textContent(), 'Ni');
        assert.deepEqual(await page.locator('#film canvas').evaluateAll(nodes =>
          nodes.map(n => n.getAttribute('data-passes'))), ['2', '2']);
        assert.equal(await page.locator('#study-data').getAttribute('href'), '/studies/copper-110/#nickel');
        const sphere = page.locator('.glass').first();
        await sphere.press('ArrowLeft');
        assert.equal(await page.locator('#instrument').getAttribute('data-turn'), '-15');
        await sphere.press('Home');
        await sphere.press('Enter');
        await page.locator('[data-topic="limits"]').press('Enter');
        assert.equal(await page.locator('.notes:visible').count(), 2);
        await page.keyboard.press('Escape');
        assert.equal(await page.locator('.notes:visible').count(), 0);
        await page.locator('.room header a[href="#alloys"]').press('Enter');
        const delta = page.locator('.gap-reading:visible strong');
        assert.equal(await delta.textContent(), '+7.115 mÅ');
        await page.locator('input[value="VASP"]').press('ArrowRight');
        assert.equal(await delta.textContent(), '−7.115 mÅ');
        // The HTML parser keeps noscript contents as raw text with scripting on.
        const intro = page.locator('#alloys .alloy-intro');
        assert.doesNotMatch(await intro.innerText(), /<a\b|<\/a>/i);
        assert.equal(await intro.locator('a:visible').count(), 3);
        assert.equal(await intro.locator('.alloy-check:visible').getAttribute('href'), alloyGuide);
        assert.equal(await page.locator('#alloys .alloy-link').last().getAttribute('href'),
          '/studies/alloy-lattice/?reference=OpenMX#sources');
        await page.locator('#alloys').screenshot({ path: `${output}/switch-${width}.png`, scale: 'css' });
        await page.locator('#alloys .alloy-link').first().press('Enter');
        await page.waitForURL('**/studies/alloy-lattice/?reference=OpenMX');
        assert.equal(await delta.textContent(), '−7.115 mÅ');
      }
      console.log(`PASS ${route} at ${width}px`);
    }
    // No scripting. Cross the document boundary in both directions with
    // the keyboard and verify the displayed sign, not just the URL.
    const fallback = await browser.newPage({
      baseURL, javaScriptEnabled: false, viewport: { width, height: width === 390 ? 844 : 960 }
    });
    if (quick) {
      await checkPrint(fallback);
      return;
    }
    await fallback.goto('/');
    const checked = fallback.locator('.alloy-choices:visible input:checked');
    const reading = fallback.locator('.gap-reading:visible strong');
    const compare = fallback.locator('#alloys .alloy-link:visible').first();
    await checked.press('ArrowRight');
    assert.equal(await reading.textContent(), '−7.115 mÅ');
    assert.equal(await fallback.locator('#alloys .alloy-link:visible').count(), 2);
    assert.equal(await fallback.locator('#alloys .alloy-check:visible').getAttribute('href'), alloyGuide);
    assert.equal(await fallback.locator('#alloys .alloy-link:visible').last().getAttribute('href'),
      '/studies/alloy-lattice/openmx/#sources');
    await compare.press('Enter');
    await fallback.waitForURL('**/studies/alloy-lattice/openmx/');
    assert.equal(await checked.getAttribute('value'), 'OpenMX');
    assert.equal(await reading.textContent(), '−7.115 mÅ');
    for (const anchor of ['models', 'sources']) {
      await fallback.locator('.alloy-intro a[href="#' + anchor + '"]').press('Enter');
      await fallback.waitForURL('**/openmx/#' + anchor);
      assert.equal(await checked.getAttribute('value'), 'OpenMX');
      assert.equal(await reading.textContent(), '−7.115 mÅ');
    }
    await fallback.goBack();
    await fallback.goBack();
    await checked.press('ArrowLeft');
    assert.equal(await reading.textContent(), '+7.115 mÅ');
    await fallback.goBack();
    assert.equal(await reading.textContent(), '−7.115 mÅ');
    await checked.press('ArrowLeft');
    await compare.press('Enter');
    await fallback.waitForURL('**/studies/alloy-lattice/');
    assert.equal(await reading.textContent(), '+7.115 mÅ');
    await fallback.locator('details summary').first().press('Space');
    const row = fallback.locator('a[aria-label="CrFeCoNi, OpenMX source for MACE-MPA-0 medium"]');
    const box = await row.boundingBox();
    assert.ok(box && box.width >= 44 && box.height >= 44);
    await checkPrint(fallback);
    await fallback.close();
    const conference = '/articles/tms-2027-measuring-what-we-can-trust/';
    const motion = await browser.newPage({
      baseURL, viewport: { width, height: width === 390 ? 844 : 960 },
      isMobile: width === 390, reducedMotion: 'no-preference'
    });
    /** @type {string[]} */
    const illustrations = [];
    motion.on('request', request => {
      const { pathname } = new URL(request.url());
      if (pathname.startsWith(conference + 'hero')) illustrations.push(pathname.slice(conference.length));
    });
    await motion.goto(conference);
    const play = motion.getByRole('button', { name: 'Play animation' });
    await play.waitFor();
    const image = motion.locator('[data-svg-hero] img');
    await image.evaluate(el => /** @type {HTMLImageElement} */ (el).decode());
    assert.deepEqual(illustrations, ['hero-still.svg'], 'load the animation only on demand');
    await play.press('Enter');
    await image.evaluate(el => /** @type {HTMLImageElement} */ (el).decode());
    assert.deepEqual(illustrations, ['hero-still.svg', 'hero.svg']);
    await motion.getByRole('button', { name: 'Pause animation' }).press('Space');
    await play.waitFor();
    assert.match(await image.getAttribute('src') ?? '', /hero-still\.svg/);
    await motion.close();
    // Chromium can replay the previous article’s full fonts from memory.
    // Inspect a first visit independently so a cache hit cannot mask a fetch.
    const guide = await browser.newPage({
      baseURL,
      viewport: { width, height: width === 390 ? 844 : 960 },
      isMobile: width === 390,
      reducedMotion: 'reduce'
    });
    await guide.goto(conference);
    assert.equal(await guide.locator('[data-svg-hero] button').isVisible(), false);
    await guide.evaluate(() => document.fonts.ready);
    const faces = await guide.evaluate(() => performance.getEntriesByType('resource')
      .map(entry => new URL(entry.name).pathname)
      .filter(path => path.startsWith('/fonts/newsreader-')).sort());
    assert.deepEqual(faces, ['/fonts/newsreader-tms-italic.woff2', '/fonts/newsreader-tms.woff2'],
      'one request per conference face with no unused preload');
    await guide.emulateMedia({ media: 'print' });
    await guide.evaluate(() => document.fonts.ready);
    assert.match(await guide.locator('h1').evaluate(el => getComputedStyle(el).fontFamily),
      /^"?Proof Unicode/, 'printed guide retains the static proof face');
    await guide.emulateMedia({ media: 'screen' });
    const shortcut = guide.locator('.guide-link');
    await shortcut.press('Enter');
    assert.equal(new URL(guide.url()).hash, '#cell-guide');
    await guide.locator('#cell-guide').waitFor();
    const nickel = guide.locator('.conference-cells a[href="/results/#elastic-nickel"]');
    const target = await nickel.boundingBox();
    assert.ok(target && target.height >= 44);
    await nickel.press('Enter');
    await guide.locator('#elastic-nickel:visible').waitFor();
    assert.equal(await guide.locator('#metal-choice option:checked').textContent(), 'Nickel');
    const catalog = '.cell-sheet:visible .cell-lupi a';
    assert.equal(await guide.locator(catalog).getAttribute('href'), 'https://lupi.live/library/potentials/?elements=Ni');
    await guide.goto('/');
    await guide.locator('.shear-links a[href="/results/#elastic-iron"]').press('Enter');
    await guide.locator('#elastic-iron:visible').waitFor();
    assert.equal(await guide.locator(catalog).getAttribute('href'), 'https://lupi.live/library/potentials/?elements=Fe');
    await guide.close();
    await page.close();
  }
  const enlarged = await browser.newPage({ baseURL, viewport: { width: 1024, height: 900 } });
  await enlarged.goto('/');
  await enlarged.addStyleTag({ content: ':root { font-size: 200% !important }' });
  await enlarged.evaluate(() => document.fonts.ready);
  assert.ok(await enlarged.evaluate(() => !performance.getEntriesByType('resource').some(entry =>
    /newsreader-plate.*\.woff2/.test(entry.name))), 'the cover comparison keeps the small display fonts');
  for (const width of [1024, 768, 360, 320]) {
    await enlarged.setViewportSize({ width, height: 900 });
    assert.ok(await enlarged.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
      'cover reflows at twice the text size at ' + width + 'px');
  }
  await enlarged.goto('/studies/alloy-lattice/');
  await enlarged.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await enlarged.locator('#mace-mpa-0-medium summary').press('Enter');
  await enlarged.evaluate(() => document.fonts.ready);
  assert.ok(await enlarged.evaluate(() => document.documentElement.scrollWidth <= innerWidth &&
    [...document.querySelectorAll('.gap-reading.vasp .gap-values span, #mace-mpa-0-medium td')].every(cell => {
      const range = document.createRange();
      range.selectNodeContents(cell);
      return range.getClientRects().length === 1;
    })), 'at 320px with doubled text, each lattice value stays on one line');
  await enlarged.close();
  const staticPage = await browser.newPage({ baseURL, javaScriptEnabled: false, viewport: { width: 320, height: 720 } });
  await staticPage.goto('/results/');
  assert.ok(await staticPage.locator('.cell-picker').isHidden());
  assert.deepEqual(await staticPage.locator('.cell-sheet:visible dd').allTextContents(), ['14.55', '14.61']);
  await staticPage.goto('/');
  await staticPage.locator('input[value="VASP"]').press('ArrowRight');
  assert.equal(await staticPage.locator('.gap-reading:visible strong').textContent(), '−7.115 mÅ');
  await staticPage.evaluate(() => document.fonts.ready);
  const routes = staticPage.locator('#alloys .alloy-intro a:visible');
  assert.equal(await routes.count(), 3);
  assert.ok(await routes.evaluateAll(links => links.every(link => {
    const rect = link.getBoundingClientRect();
    return rect.width >= 44 && rect.height >= 44 && rect.left >= 0 && rect.right <= innerWidth;
  })), 'all three alloy routes fit at 320px and retain full touch targets without scripts');
  await staticPage.locator('#alloys .alloy-link:visible').first().press('Enter');
  await staticPage.waitForURL('**/studies/alloy-lattice/openmx/');
  assert.equal(await staticPage.locator('.gap-reading:visible strong').textContent(), '−7.115 mÅ');
  await staticPage.locator('#chgnet summary').press('Space');
  assert.equal(await staticPage.locator('#chgnet tbody a:visible').count(), 6);
  await staticPage.goto('/');
  await staticPage.locator('.shear-links a[href="/results/#elastic-nickel"]').press('Enter');
  await staticPage.locator('#elastic-nickel:visible').waitFor();
  assert.equal(await staticPage.locator('.cell-sheet:visible .cell-lupi a').getAttribute('href'),
    'https://lupi.live/library/potentials/?elements=Ni');
  assert.deepEqual(await staticPage.locator('.cell-sheet:visible dd').allTextContents(), ['9.16', '9.68']);
  await staticPage.locator('.cell-record summary').press('Space');
  assert.equal(await staticPage.locator('.cell-record td a:visible').count(), 51);
  assert.ok(await staticPage.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await staticPage.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  assert.ok(await staticPage.evaluate(() => document.documentElement.scrollWidth <= innerWidth &&
    [...document.querySelectorAll('.cell-record td a, .cell-sheet:target dd a, .cell-sheet:target .shear a')].every(a => {
      const box = a.getBoundingClientRect();
      const cell = a.parentElement?.getBoundingClientRect();
      return cell && a.getClientRects().length === 1 && box.left >= cell.left - 1 && box.right <= cell.right + 1;
    })),
    'elastic readings must fit on one line at twice the text size');
  await staticPage.close();
}

/** @param {import('playwright-core').Page} fallback */
async function checkPrint(fallback) {
  // A failed screen image must not remove the cutaway from the printed method.
  await fallback.route('**/assets/copper/*.avif*', route => route.abort());
  await fallback.goto('/studies/copper-110/#silver');
  assert.equal(await fallback.locator('table[data-metal] tbody a:visible').count(), 36);
  await fallback.locator('#silver .precision summary').press('Enter');
  assert.equal(await fallback.locator('#silver .precision data:visible').count(), 8);
  assert.equal(await fallback.locator('#silver .miss').nth(1).innerText(), '0.081');
  await fallback.emulateMedia({ media: 'print' });
  assert.equal(await fallback.locator('#inputs img:visible').count(), 0);
  assert.equal(await fallback.locator('#inputs .print-facet:visible').count(), 1);
  assert.ok(await fallback.locator('.print-facet use[href="#cu-plane"]').evaluateAll(planes =>
    planes.length === 4 && planes.every(plane => plane.getBoundingClientRect().width > 0)));
  assert.equal(await fallback.locator('#inputs tbody tr:visible').count(), 3);
  assert.equal(await fallback.locator('.reading strong:visible').count(), 1);
  assert.equal(await fallback.locator('table[data-metal] tbody a[data-lines]:visible').count(), 36);
  await fallback.emulateMedia({ media: 'screen' });
  const methodSummary = fallback.locator('#inputs > summary');
  const focusOutline = () => methodSummary.evaluate(el => getComputedStyle(el).outlineStyle);
  await methodSummary.press('Enter');
  assert.equal(await fallback.locator('#inputs .print-facet:visible').count(), 0);
  assert.equal(await fallback.locator('#inputs img:visible').count(), 1);
  assert.notEqual(await focusOutline(), 'none');
  await fallback.emulateMedia({ media: 'print' });
  assert.equal(await focusOutline(), 'none');
  assert.equal(await fallback.locator('#inputs .print-facet:visible').count(), 1);
  await fallback.emulateMedia({ media: 'screen' });
  assert.notEqual(await focusOutline(), 'none');
  console.log('PASS Silver and print without scripts or the screen image');
}
