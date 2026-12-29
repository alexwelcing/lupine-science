// Optional art regeneration, independent of the offline website build:
// node scripts/render-alloy-cells.mjs path/to/data/candidates/round1_cloud/manifest.json
// Companion occupations only, snapped to the ideal periodic FCC grid. See
// /data/alloy-lattice-v1/CREDITS.txt for source, attribution and limitations.
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const bytes = readFileSync(process.argv[2]);
assert.equal(createHash('sha256').update(bytes).digest('hex'), '396922e67a1c1aeb9fb746207f03128a569f8f5cc2fd1ef3c1dc0da4d5cf1690');
const { structures } = JSON.parse(bytes).row_fixtures.relaxation_stability;
function sites(id) {
  const cell = structures.find(s => s.material_id === 'hea-' + id);
  const pitch = cell.metadata.lattice_angstrom / 2;
  const grid = cell.positions.map((xyz, i) => {
    const p = xyz.map(v => Math.round(v / pitch));
    assert.ok(Math.hypot(...xyz.map((v, j) => v - p[j] * pitch)) < 0.3);
    assert.equal(Math.abs((p[0] + p[1] + p[2]) % 2), 0);
    return { point: p.map(n => (n + 6) % 6), atom: cell.symbols[i] };
  });
  assert.equal(new Set(grid.map(s => String(s.point))).size, 108);
  return grid;
}

// A different highlight for each species. The cell edge is fixed across all
// illustrations so apparent atom size cannot encode the lattice differences.
const palette = {
  Co: ['d7f8ff', '78bcff', '3977b9', '132341', '74b9ef'],
  Ni: ['ffffff', 'e9f3ff', '98b1c4', '24374c', 'c3d9e2'],
  Cr: ['ffebbd', 'ffa469', 'bd562a', '45181a', 'ffae72'],
  Fe: ['fff0ff', 'd4a4fb', '8752b9', '321d54', 'c0a4ff']
};
const gradients = Object.entries(palette).map(([name, colors]) => {
  const stops = ['ffffff', ...colors].map((c, i) => `<stop offset="${[0, .14, .35, .56, .81, 1][i]}" stop-color="#${c}"/>`);
  return `<radialGradient id="${name}" cx=".47" cy=".46" fx=".31" fy=".23" r=".57">${stops.join('')}</radialGradient>`;
});
function project(grid) {
  const az = 0.58, el = 0.39;
  return grid.map(({ point, atom }) => {
    const [x, y, z] = point.map(n => (n - 2.5) * 28.5);
    const horizontal = x * Math.cos(az) - y * Math.sin(az);
    const depth = x * Math.sin(az) + y * Math.cos(az);
    const vertical = depth * Math.sin(el) - z * Math.cos(el);
    return { atom, x: Math.round(horizontal), y: Math.round(vertical), d: depth * Math.cos(el) + z * Math.sin(el) };
  }).sort((a, b) => a.d - b.d).map(({ x, y, d, atom }) =>
    `<circle cx="${x}" cy="${y}" r="19.8" fill="url(#${atom})"${d < 0 ? ' opacity=".86"' : ''}/>`).join('');
}
function save(name, label, grids) {
  const width = 300 * grids.length;
  const groups = grids.map((grid, i) => `<g transform="translate(${150 + i * 300} 136)">${project(grid)}</g>`);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} 272" width="${width}" height="272" role="img">
<title>${label}</title>
<desc>Idealized FCC sites, each cell shown at the same scale. Cobalt is blue, nickel silver, chromium orange and iron violet. Occupations adapted from Lupine Science, FCC-ALLOY-01, CC BY 4.0.</desc>
<defs>${gradients.join('')}</defs>
${groups.join('\n')}
</svg>\n`;
  writeFileSync(new URL('../public/assets/alloy/' + name + '.svg', import.meta.url), svg);
}

const binary = sites('coni');
save('series', 'Companion structures for CoNi, CrCoNi and CrFeCoNi', [binary, sites('cocrni'), sites('cocrfeni')]);
save('order', 'A random occupation and constructed alternating CoNi planes',
  [binary, binary.map(({ point }) => ({ point, atom: point[2] % 2 ? 'Ni' : 'Co' }))]);
