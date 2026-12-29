// A geometrical film, not molecular dynamics. In half-cell units the fcc
// sites have even parity. Cleave between layers 0 and 1, along a cube axis.
// View angle, radii, light and timing are all illustrative.
const tau = Math.PI * 2;
const clamp = v => Math.max(0, Math.min(1, v));
const mix = (a, b, t) => a + (b - a) * t;
function smooth(a, b, t) {
  const u = clamp((t - a) / (b - a));
  return u * u * (3 - 2 * u);
}

export function crystalSites() {
  const sites = [];
  for (let z = -3; z <= 4; z++) {
    for (let x = -5; x <= 5; x++) {
      for (let y = -5; y <= 5; y++) {
        if ((x + y + z) % 2) continue;
        const d = x * x + y * y + z * z;
        sites.push({ x, y, z, center: !d, shell: d === 2, plane: z === 1 || z === 0 });
      }
    }
  }
  return sites;
}

// Cache a few studio-lit sphere textures, so each frame only needs a depth
// sort and one blit per site. Normals and reflected strip lights are analytic.
function texture(kind) {
  const c = document.createElement('canvas');
  const r = 100;
  c.width = c.height = r * 2;
  const ctx = c.getContext('2d');
  const image = ctx.createImageData(c.width, c.height);
  const gold = kind === 'hot';
  const pearl = kind === 'pearl';
  const upper = kind === 'upper';
  const sq = n => n * n;
  const bell = n => Math.exp(-n * n);
  for (let j = 0; j < r * 2; j++) {
    for (let i = 0; i < r * 2; i++) {
      const x = (i - r + .5) / r;
      const y = (j - r + .5) / r;
      const d = Math.hypot(x, y);
      if (d >= 1) continue;
      const z = Math.sqrt(1 - d * d);
      const ry = 2 * z * y, rx = 2 * z * x;
      const spec = bell((ry + .81 - rx * .24) * 23) * bell((rx + .24) * 2.4) * smooth(.4, .7, z);
      const key = Math.pow(clamp(-.3 * x - .88 * y + .38 * z), 4);
      const fresnel = Math.pow(1 - z, 2);
      const edge = bell((d - .936) * 27) * clamp(.2 - .9 * x - .46 * y);
      const soft = bell((x + .73) * 9) * bell((y + .15) * 2.7);
      const bounce = bell((rx - .91) * 9) * bell((ry + .03) * 1.7);
      const reflected = (.55 + .45 * Math.cos(x * 11)) * bell((ry - .63 - .22 * rx) * 3);
      const cool = (.046 + key * .48 + edge * .84 + bounce * .64 + fresnel + soft * .36 + reflected * .18) * (pearl ? 1.2 : gold ? .55 : .96);
      const fire = gold ? .37 + .96 * key + .8 * fresnel + .43 * reflected + .45 * edge + .51 * bell((d - .88) * 10) - .22 * bell((x - .15) * 2) * bell((y - .01) * 4) :
        (upper ? clamp(y + .12) : clamp(.04 - y)) * (.23 + .76 * bell((d - .8) * 7) + .45 * fresnel);
      const white = spec * 1.52 + sq(key) * .34 + .32 * edge;
      const p = (j * r * 2 + i) * 4;
      image.data[p] = 7 + 164 * cool + 292 * fire + white * 255;
      image.data[p + 1] = 8 + 193 * cool + fire * (gold ? 108 : 95) + white * 237;
      image.data[p + 2] = 12 + 226 * cool + fire * 26 + white * 211;
      image.data[p + 3] = 255 * clamp((1 - d) * r);
    }
  }
  ctx.putImageData(image, 0, 0);
  return c;
}

export function createCrystal(canvas) {
  const ctx = canvas.getContext('2d');
  const sprites = Object.fromEntries(['upper', 'lower', 'pearl', 'hot'].map(k => [k, texture(k)]));
  const atoms = crystalSites();
  const focus = atoms.find(a => a.center);
  const shell = atoms.filter(a => a.shell);
  let seed = 5279;
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const dust = Array.from({ length: 580 }, () => [random(), random(), random(), random()]);

  function line(a, b, color, w = 1) {
    ctx.strokeStyle = color;
    ctx.lineWidth = w;
    ctx.beginPath();
    ctx.moveTo(a.u, a.v);
    ctx.lineTo(b.u, b.v);
    ctx.stroke();
  }

  function halo(u, v, size, color, aspect = 1) {
    ctx.save();
    ctx.translate(u, v);
    ctx.scale(1, aspect);
    const light = ctx.createRadialGradient(0, 0, 0, 0, 0, size);
    light.addColorStop(0, color);
    light.addColorStop(1, 'transparent');
    ctx.fillStyle = light;
    ctx.fillRect(-size, -size, size * 2, size * 2);
    ctx.restore();
  }

  // Travel from the cleaved specimen to the central nearest-neighbor shell.
  // At 1 the crystal is intact, at 2 the four sites across (100) are gone.
  return function render(position, time = 0) {
    const W = canvas.width;
    if (!W || !ctx) return;
    ctx.setTransform(W / 1000, 0, 0, W / 1000, 0, 0);
    ctx.clearRect(0, 0, 1000, 1000);
    const spin = Math.sin(time * tau / 19);
    const breath = Math.cos(time * tau / 19);
    const zoom = smooth(.05, .94, position);
    const cleavage = smooth(1.08, 1.93, position);
    const apart = (1 - smooth(.12, .84, position)) * (3.6 + breath * 1.2) + cleavage * 2.05;
    const scale = mix(54, 218, zoom);
    const pitch = mix(.29, .30, zoom) + spin * .026;
    const yaw = .385 + .117 * spin + .96 * zoom - .89 * cleavage;
    const roll = -.31 + .24 * zoom + .035 * breath;
    const ca = Math.cos(yaw), sa = Math.sin(yaw), cb = Math.cos(pitch), sb = Math.sin(pitch);
    const cr = Math.cos(roll), sr = Math.sin(roll);
    function project(x, y, z) {
      const X = x * ca - y * sa;
      const Y = y * ca + x * sa;
      const V = Y * sb - z * cb;
      return { u: 500 + scale * (X * cr - V * sr), v: 495 + scale * (X * sr + V * cr), depth: Y * cb + z * sb };
    }
    const mass = 1 - smooth(.06, .76, position);
    ctx.globalCompositeOperation = 'lighter';
    halo(500, 520, 492, 'rgba(194,78,33,.28)');
    ctx.save();
    ctx.translate(500, 495);
    ctx.rotate(roll);
    ctx.globalAlpha = mass;
    halo(0, 0, 527, 'rgba(249,79,12,.56)', .48);
    for (const [a, b, c, f] of dust) {
      const x = (a - .5) * 1000, y = (b - .5) * 630 * c + Math.sin(f * tau + time * tau / 19) * 20;
      ctx.fillStyle = 'rgba(255,176,111,' + (.1 + f * .8) + ')';
      ctx.fillRect(x, y, .4 + f * 1.85, .4 + f * 1.85);
    }
    ctx.restore();
    ctx.globalCompositeOperation = 'source-over';
    const disp = z => z - (1 - zoom) * .5 + (z > 0 ? (1 + zoom) : (-1 + zoom)) * apart / 2;
    const visible = [];
    for (const a of atoms) {
      const local = a.center || a.shell;
      const distant = a.z > 0;
      const opacity = local ? (distant ? 1 - smooth(1.4, 1.84, position) : 1) : mass;
      if (!opacity) continue;
      const p = project(a.x, a.y, disp(a.z));
      const radius = mix(.558, a.center ? .41 : .245, zoom) * scale;
      Object.assign(a, p, { radius, opacity, local });
      if (p.u < -radius || p.u > 1000 + radius || p.v < -radius || p.v > 1000 + radius) continue;
      visible.push(a);
    }
    visible.sort((a, b) => a.depth - b.depth);
    // Nearest-neighbor lines indicate adjacency in the ideal lattice only.
    if (zoom > 0) {
      ctx.save();
      for (const a of shell) {
        if (a.z > 0 && cleavage > .84) continue;
        ctx.globalAlpha = zoom * (a.z > 0 ? 1 - cleavage : 1);
        line(focus, a, '#ffb373', 2.5);
        for (const b of shell) {
          if (b.z > 0 && cleavage > .84) continue;
          if (a.depth <= b.depth || (a.x-b.x)**2 + (a.y-b.y)**2 + (a.z-b.z)**2 !== 2) continue;
          ctx.globalAlpha = zoom * ((a.z > 0 || b.z > 0) ? 1 - cleavage : 1);
          line(a, b, '#b7daf477', 1.3);
        }
      }
      ctx.restore();
    }

    for (const a of visible) {
      const hue = a.center || (a.plane && zoom < .5) ? 'hot' :
        (a.local && zoom >= .5 ? 'pearl' : (a.z > 0 ? 'upper' : 'lower'));
      let light = .25 + .53 * smooth(-3, 5.2, a.depth) + .14 * (a.x + 5) / 10;
      if (a.plane) light = .54 + .43 * smooth(-4, 3, a.depth);
      else if (a.x !== 5 && a.y !== 5 && a.z !== 4) light *= .38;
      else if (a.z === 4) light = .43 + .48 * smooth(-6, 7, a.depth);
      const { u, v, radius: r } = a;
      ctx.globalAlpha = a.opacity;
      ctx.drawImage(sprites[hue], u - r, v - r, r * 2, r * 2);
      ctx.globalAlpha = (1 - mix(light, 1, zoom)) * a.opacity;
      ctx.fillStyle = '#090a12';
      ctx.beginPath();
      ctx.arc(u, v, r, 0, tau);
      ctx.fill();
    }
    ctx.save();
    ctx.globalAlpha = mass;
    ctx.setLineDash([2, 6]);
    for (const [x, y] of [[-5.6, -5.6], [5.6, 5.6], [5.6, -5.6], [-5.6, 5.6]]) {
      line(project(x, y, disp(1)), project(x, y, disp(0)), '#ffd29e99', 1.6);
    }
    ctx.restore();
    ctx.globalCompositeOperation = 'lighter';
    ctx.save();
    ctx.globalAlpha = mass * .92;
    ctx.translate(500, 495);
    ctx.rotate(roll);
    halo(-37, 5, 507, '#fa4d09aa', .27);
    halo(-190, -3, 286, '#ff7818ac', .062);
    halo(174, 4, 224, '#ff4b0890', .048);
    ctx.restore();
    ctx.globalAlpha = zoom;
    halo(focus.u, focus.v, 167, '#ff600050');
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
  };
}
