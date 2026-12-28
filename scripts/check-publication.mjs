// Inspect actual pages from the built artifact at phone and desktop widths.
// Save what the browser saw even when an assertion fails.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright-core';
import { chromiumExecutablePath } from './lib/chromium-executable.mjs';

const baseURL = process.env.SMOKE_BASE_URL || 'http://127.0.0.1:4174';
const output = 'artifacts/publication';
mkdirSync(output, { recursive: true });
const browser = await chromium.launch({ executablePath: chromiumExecutablePath() });
try {
  for (const width of [390, 1440]) {
    const page = await browser.newPage({
      baseURL,
      viewport: { width, height: width === 390 ? 844 : 960 },
      isMobile: width === 390,
      deviceScaleFactor: width === 390 ? 3 : 1,
      reducedMotion: 'reduce'
    });
    /** @type {string[]} */
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('response', response => {
      if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
    });
    for (const route of ['/', '/studies/copper-110/', '/results/', '/corrections/', '/about/', '/contact/']) {
      const response = await page.goto(route);
      assert.equal(response?.status(), 200, route);
      await page.evaluate(() => document.fonts.ready);
      if (route === '/') {
        const resources = await page.evaluate(() => performance.getEntriesByType('resource')
          .map(entry => new URL(entry.name).pathname));
        const requested = resources.filter(path => path.startsWith('/assets/copper/') && path.endsWith('.avif'));
        // Catch a fallback fetch or a preload that does not match its CSS face.
        assert.deepEqual(resources.filter(path => path.startsWith('/fonts/')).sort(), [
          '/fonts/newsreader-cover.woff2', '/fonts/newsreader-emphasis.woff2', '/fonts/plex-legend.woff2'
        ], 'one copy of each cover subset');
        const plate = width === 390 ? 'facet' : 'small';
        assert.deepEqual(requested, ['/assets/copper/' + plate + '.avif'], 'one responsive plate');
        assert.ok(await page.locator('.lattice').evaluate(img => img instanceof HTMLImageElement && img.naturalWidth > 0));
      }
      const file = route.split('/')[1] || 'home';
      await page.screenshot({ path: `${output}/${file}-${width}.png`, animations: 'disabled', scale: 'css' });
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
        await page.locator('.comparisons').screenshot({ path: `${output}/comparison-${width}.png` });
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
      console.log(`PASS ${route} at ${width}px`);
    }
    await page.close();
  }
  const enlarged = await browser.newPage({ baseURL, viewport: { width: 1024, height: 900 } });
  await enlarged.goto('/');
  await enlarged.addStyleTag({ content: ':root { font-size: 200% !important }' });
  await enlarged.evaluate(() => document.fonts.ready);
  for (const width of [1024, 768, 360]) {
    await enlarged.setViewportSize({ width, height: 900 });
    assert.ok(await enlarged.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
      'cover reflows at twice the text size at ' + width + 'px');
  }
  await enlarged.close();
} finally {
  await browser.close();
}
