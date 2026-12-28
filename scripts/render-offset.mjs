// Engraved light studies for the comparison at /offset/. These are illustrations.
// No study inputs. The page rotates each complete texture to the Figure 4 error angle.
// node scripts/render-offset.mjs  (uses the repository's existing sharp)
import sharp from 'sharp';
import { fileURLToPath } from 'node:url';

const size = 1024;
const TAU = Math.PI * 2;
const { sin, cos, exp, sqrt, abs } = Math;
const field = new Float32Array(size * size);
const rim = new Float32Array(size * size);
let state = 57611;
const random = () => (state = state * 16807 % 2147483647) / 2147483647;
const noise = () => random() + random() + random() - 1.5;
const bell = x => exp(-x * x);
function grain(x, y, power, sheet = field) {
  x = (x + 1) * size / 2;
  y = (y + 1) * size / 2;
  if (x < 0 || x >= size - 1 || y < 0 || y >= size - 1) return;
  const i = (y | 0) * size + (x | 0);
  const dx = x % 1, dy = y % 1;
  sheet[i] += power * (1-dx) * (1-dy);
  sheet[i+1] += power * dx * (1-dy);
  sheet[i+size] += power * (1-dx) * dy;
  sheet[i+size+1] += power * dx * dy;
}

// Tilt successive families of engraved ellipses through a sphere. The plane
// y=0 is a bright section. Polar caustics are just accumulated line density.
function trace(turn, tilt, radius, energy, stride, scatter, field) {
  const u = cos(turn), v = sin(turn), h = sin(tilt);
  for (let i = 0; i < stride; i++) {
    const t = (i + random()) * TAU / stride;
    const c = cos(t), s = sin(t);
    const a = c * radius;
    const b = s * radius * h;
    const x = u * a - v * b, y = v * a + u * b;
    const shimmer = (.55 + .45 * sin(3 * t + turn)) ** 2;
    grain(x + noise()*scatter, y + noise()*scatter,
      energy * (.11 + shimmer) * (.2 + .8 * abs(s)) * (1 + .35 * s), field);
  }
}
for (let j = 0; j < 6; ++j) {
  const angle = [-.34, .46, 1.98, .08, 1.21, -.78][j];
  for (let i = 0; i < 135; ++i) {
    const t = i / 134;
    const r = .947 - .126 * t*t - (j % 2 ? .03 : 0);
    const w = 1 - .81 * t;
    trace(angle + .8*t, .14 + 1.37*t, r, .22 * w, 3500, .001, field);
    if (i % 19 === 0) trace(angle + .8*t, .14 + 1.37*t, r, .35*w, 4700, .0007, rim);
  }
}
for (let j = 0; j < 158; j++) {
  trace(.12 * sin(.11*j), .06 + .18 * j/158, .94 - random()*.05, .15, 3000, .003, field);
}
// Light grazing the cut face and the outer envelope.
for (let i = 0; i < 860000; ++i) {
  const theta = random() * TAU;
  const r = .953 - .7 * random() ** 3;
  const x = r * cos(theta), y = r * sin(theta);
  const intensity = (.4 + random()**20*12) * (.65 + .35 * cos(theta*4 + 2));
  grain(x + noise()*.006, y + noise()*.006, intensity*.34);
  const X = random()*1.9 - .95;
  const Y = noise() * (.002 + random()**4*.25) * sqrt(1 - X*X);
  grain(X, Y, random()**3 * .9 * (.36+.64*bell((X-.22)*2.4)));
}
for (let i=0; i<16000; i++) {
  const x = random()*2 - 1, y = random()*2 - 1;
  if (x*x + y*y < .91) grain(x,y,random()**5*11,rim);
}
async function expose(name, palette) {
  const bytes = Buffer.alloc(size*size*3);
  const channel = (k, i) => 1 - exp(-Math.max(0,k) * palette[i]);
  for (let i = 0; i < field.length; ++i) {
    const x = 2*(i%size)/size-1, y=2*((i/size)|0)/size-1;
    const r = Math.hypot(x,y);
    const falloff = Math.min(1,Math.max(0,(.977-r)*65));
    const lum = field[i] * (.66 + .34 * sin(5*y-3*x+2));
    const bright = (.02+bell(y*9)*.24+bell(y*60)*.39+bell((r-.94)*40)*.29)*falloff;
    for(let c=0;c<3;c++){
      const k = (bright+lum*.56)*palette[c+3];
      bytes[3*i+c] = Math.min(255,Math.floor(255 * (channel(k,c) + .41*rim[i]*palette[c+3])));
    }
  }
  const raw = { width:size, height:size, channels:3 };
  const bloom = await sharp(bytes,{raw}).blur(11).raw().toBuffer();
  for(let i=0;i<bytes.length;i++) bytes[i]=Math.min(255,Math.round(.94*bytes[i]+.44*bloom[i]));
  const file = fileURLToPath(new URL('../public/offset/' + name + '.webp', import.meta.url));
  console.log(name, await sharp(bytes,{raw}).resize(800).webp({quality:88}).toFile(file));
}
await expose('ember',[1.76,.63,.22,1,.9,.86]);
await expose('iris',[.63,.47,1.83,1,1,1]);
