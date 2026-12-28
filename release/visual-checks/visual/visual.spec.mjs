import { writeFile } from 'node:fs/promises';
import path from 'node:path';
import { expect, test } from '@playwright/test';
import { loadManifest } from './lib/config.mjs';
import { deterministicInitScript } from './lib/determinism.mjs';
import { validateR3FSnapshot } from './lib/r3f.mjs';
import { seekMediaFrame } from './lib/seek.mjs';

const manifestPath = path.resolve(process.env.VISUAL_MANIFEST || 'visual/manifest.json');
const manifest = await loadManifest(manifestPath);

test.use({ viewport: manifest.viewport });

for (const check of manifest.checks) {
  test(check.id, async ({ page }, testInfo) => {
    await page.addInitScript({ content: deterministicInitScript(manifest) });
    await page.goto(check.url, { waitUntil: check.waitUntil || 'networkidle' });
    if (check.readySelector) await page.locator(check.readySelector).waitFor({ state: 'visible' });

    if (check.kind === 'video-frame') {
      await page.locator(check.selector).evaluate(seekMediaFrame, check.timeSeconds);
    }

    if (check.kind === 'r3f') {
      const snapshot = await page.evaluate(async () => {
        const probe = globalThis.__LUPINE_VISUAL_SCENE__;
        return typeof probe === 'function' ? await probe() : null;
      });
      validateR3FSnapshot(snapshot, check.scene || {});
      const evidence = testInfo.outputPath('r3f-scene.json');
      await writeFile(evidence, JSON.stringify(snapshot, null, 2) + '\n');
      await testInfo.attach('r3f-scene.json', { path: evidence, contentType: 'application/json' });
    }

    const target = check.selector ? page.locator(check.selector) : page;
    await expect(target).toHaveScreenshot(`${check.id}.png`, {
      maxDiffPixelRatio: check.threshold,
      ...(check.maxDiffPixels === undefined ? {} : { maxDiffPixels: check.maxDiffPixels })
    });
  });
}
