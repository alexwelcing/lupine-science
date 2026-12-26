// Conceptual diagrams. All geometry is constructed here, in artwork units.
import fs from 'node:fs';
const output = new URL('../public/media/', import.meta.url);
fs.mkdirSync(output, { recursive: true });
const blue = '#215981', gold = '#b96022';
const xy = ([x,y]) => x.toFixed(1) + ' ' + y.toFixed(1);
const line = (points, color, weight = 1, opacity = 1, dash = '') =>
  '<path d="M' + points.map(xy).join('L') + '" stroke="' + color + '" stroke-width="' + weight +
  '" opacity="' + opacity + '"' + (dash ? ' stroke-dasharray="' + dash + '"' : '') + '/>';
const dot = (p, color, r) => '<circle cx="' + p[0].toFixed(1) + '" cy="' + p[1].toFixed(1) +
  '" fill="' + color + '" r="' + r + '"/>';
const series = (n, fn) => Array.from({length:n}, (_, i) => fn(i));
function save(name, artwork) {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 360 172">\n' +
    artwork.join('\n') + '\n</svg>\n';
  fs.writeFileSync(new URL(name + '.svg', output), svg);
}

const planes = [];
for (const level of [0,1]) {
  const color = level ? gold : blue;
  const at = (i,j) => [180 + (i-j)*15, 57 + (i+j)*4.9 - level*42];
  for (let i=0; i<11; i++) {
    planes.push(line([at(i,0),at(i,10)], color, .8, .58), line([at(0,i),at(10,i)],color,.8,.58));
    for (let j=0; j<11; j++) {
      if (level && !(i%5 || j%5)) planes.push(line([at(i,j),[at(i,j)[0],at(i,j)[1]+42]],blue,1,.65,'2 3'));
      planes.push(dot(at(i,j),color,i%5 || j%5 ? 1.8 : 3.5));
    }
  }
}
save('reference',planes);

const crystal = [];
for (let j=0; j<7; j++) {
  const surface = j===0;
  const at = (i,k) => [40+i*23+(k%2)*11.5, 28+k*19.9 + (k===0 ? -11*Math.exp(-(((i-7)/2.6)**2)) : 0)];
  for (let i=0; i<13-j%2; i++) {
    const site = at(i,j);
    if (i<12-j%2) crystal.push(line([site,at(i+1,j)],surface?gold:blue,1,.6));
    if (j<6) for (const next of [i-1+j%2,i+j%2]) {
      if (next>=0 && next<13-(j+1)%2) crystal.push(line([site,at(next,j+1)],blue,.7,.55));
    }
    crystal.push(dot(site,surface?gold:blue,surface?4.7:3.2));
  }
}
save('environment',crystal);

const wave = x => 95+40*Math.sin(x*.031)-17*Math.cos(x*.013);
const rounded = y => Math.round(y/19)*19;
const steps = [];
for (let i=0; i<30; i++) {
  const x=32+i*10, y=rounded(wave(x));
  if (i) steps.push([x,steps.at(-1)[1]]);
  steps.push([x,y]);
}
save('precision',[
  ...series(7, i=>line([[25,19+i*19],[332,19+i*19]],blue,.65,.32,'1 4')),
  line(steps,gold,1.6),
  line(series(291,i=>[32+i,wave(32+i)]),blue,1.7),
  ...series(15,i=>dot(steps[4*i],gold,2.5)),
]);

const tracks = [];
for (let i=0;i<19;i++) {
  const path = series(70,j=>[8+5*j,86+(.5+i/36)*42*Math.sin(j*.09+i*.12)+3.6*(i-9)]);
  const ink=i%5===0?gold:blue;
  const marker=13+i*2;
  tracks.push(line(path,ink,1,.7),dot(path[marker],ink,3.4));
}
save('trajectories',tracks);
