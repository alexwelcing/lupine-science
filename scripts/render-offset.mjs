// Source-neutral ground for the two conceptual spheres. The interactive
// cuts, core and animated mesh are drawn separately from the Figure 4 pairs.
// Reproduce with node scripts/render-offset.mjs using the locked sharp.
import sharp from 'sharp';
import { fileURLToPath } from 'node:url';

const n = 1024;
const raw = {width:n, height:n, channels:3};
const {sin, cos, exp, sqrt, abs, floor} = Math;
let seed = 57611;
const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
const grain = Float32Array.from({length:65536}, () => random() - .5);
const sample = (x,y) => grain[(x & 255) + ((y & 255) << 8)];
const ease = t => t*t*(3-2*t);
function noise(x,y) {
  const a = floor(x), b = floor(y), u = ease(x-a), v = ease(y-b);
  return (1-v)*((1-u)*sample(a,b) + u*sample(a+1,b))
    + v*((1-u)*sample(a,b+1) + u*sample(a+1,b+1));
}
function mist(x,y) {
  let f = 0;
  for (let i=1; i<=128; i*=2) f += noise(x*i,y*i)/sqrt(i);
  return f;
}
const bell = v => exp(-v*v);
const warm = Buffer.alloc(n*n*3), cool = Buffer.alloc(n*n*3);
for (let i=0; i<n*n; i++) {
  const x = (i%n+.5-n/2)/(.46*n), y = (floor(i/n)+.5-n/2)/(.46*n);
  const r = sqrt(x*x+y*y), z = sqrt(Math.max(0,1-r*r));
  const a = Math.atan2(y,x);
  const curl = mist(x*2.1+z, y*2.1-z);
  const w = .11*sin(3*a+5*r)*r + curl*.14;
  const veil = mist(3*x + 2*w + z, 6*y + 3*w - 3*z);
  const fibre = mist(x*8+z, 35*(y+.17*curl+.14*x-.19*z));
  const grain = random() + random() + random() - 1.5;
  const spark = random()**260 * (.5 + .5*sin(11*x + 8*y + curl));
  const edge = (.72-.32*y-.19*x+.14*cos(6*a+curl));
  const cloud = .11 + .18*veil + .08*fibre + .16*curl;
  const shell = .30*bell((1-r)*8) + .21*bell((1-r)*28) + .33*bell((1-r)*140);
  const arc = .09*bell((z-.4+.14*sin(a*3)) * 11);
  const body = .088 + (cloud*1.15 + shell + arc)*edge + .045*grain + .32*spark;
  const glow = (.19*bell((1-r)*24) + .07*bell((1-r)*6))*edge;
  const k = Math.max(0, r<1 ? body : glow);
  const light = k*k;
  const c = (low, high) => Math.min(252, Math.round(255*(low*k+high*light)));
  warm[3*i]=c(1.16,.3); warm[3*i+1]=c(.49,.42); warm[3*i+2]=c(.31,.37);
  cool[3*i]=c(.48,.42); cool[3*i+1]=c(.46,.45); cool[3*i+2]=c(1.12,.42);
}
for (const [name, pixels] of [['ember',warm],['iris',cool]]) {
  const dest = fileURLToPath(new URL('../public/offset/' + name + '.webp', import.meta.url));
  console.log(name, (await sharp(pixels,{raw}).webp({quality:86}).toFile(dest)).size);
}
