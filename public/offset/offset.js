// Replay arithmetic on two published pairs. No fitted parameters or simulation.
const byId = id => document.getElementById(id);
const amount = byId('scale');
const action = byId('subtract');
const toggle = byId('motion');
const reduction = matchMedia('(prefers-reduced-motion: reduce)');
const key = byId('key');
const discs = [...document.querySelectorAll('[data-model]')].map(el => ({
  el, label:el.querySelector('h2').textContent, value:el.querySelector('.value'),
  forecast:Number(el.dataset.forecast), start:Number(el.dataset.error),
}));
const display = n => (n < 0 ? '−' : '+') + Math.abs(n).toFixed(5);
const initial = key.textContent;
let transition;
let visible = true;
let running = !reduction.matches && !navigator.connection?.saveData;
let animation;

function project(percent, announce = false) {
  const t = percent / 100;
  const reports = [];
  for (const disc of discs) {
    const gap = disc.start - t * disc.forecast;
    disc.el.style.setProperty('--offset', gap * 100 + '%');
    disc.value.textContent = display(gap);
    reports.push(disc.label + ' ' + display(gap));
  }
  amount.value = String(percent);
  amount.style.setProperty('--progress', percent + '%');
  byId('percent').textContent = percent + '%';
  action.firstChild.textContent = percent === 100 ? 'Restore starting errors ' : 'Subtract both forecasts ';
  action.querySelector('span').textContent = percent === 100 ? '←' : '→';
  const message = percent === 0 ? initial :
    percent === 100 ? 'CHGNet moved closer to zero. MACE-MP-0 medium overshot and moved farther away.' :
    'Hypothetical gap = starting error minus ' + percent + '% of each forecast.';
  key.textContent = message;
  const spoken = 'Hypothetical subtraction, ' + percent + ' percent. ' + reports.join(', ') + ' joules per square meter.';
  amount.setAttribute('aria-valuetext', spoken);
  if (announce) byId('status').textContent = spoken + ' ' + message;
}

function finish() {
  if (transition) {
    cancelAnimationFrame(transition.frame);
    project(transition.to, true);
    transition = null;
  }
}
function move() {
  const from = amount.valueAsNumber;
  const to = transition ? 100 - transition.to : from === 100 ? 0 : 100;
  if (transition) cancelAnimationFrame(transition.frame);
  transition = null;
  if (!running || reduction.matches) return project(to, true);
  const begin = performance.now();
  transition = {to};
  function advance(time) {
    const part = Math.min(1, Math.max(0, (time - begin) / 1250));
    if (part === 1) return finish();
    const curve = part * part * (3 - 2 * part);
    project(Math.round(from + (to - from) * curve));
    transition.frame = requestAnimationFrame(advance);
  }
  transition.frame = requestAnimationFrame(advance);
}
function scrub(percent) {
  if (transition) cancelAnimationFrame(transition.frame);
  transition = null;
  project(percent);
}
amount.addEventListener('input', () => scrub(amount.valueAsNumber));
amount.addEventListener('change', () => project(amount.valueAsNumber, true));
action.addEventListener('click', move);
project(0);
document.querySelector('.static').hidden = true;
document.querySelector('.action').hidden = false;

// The longer displacement can be moved by hand. The native slider and
// single-tap button remain available for the same operation without dragging.
const handle = discs[0].el.querySelector('.base');
handle.classList.add('movable');
handle.querySelector('img').draggable = false;
let drag;
handle.addEventListener('pointerdown', event => {
  if (!event.isPrimary || event.button !== 0) return;
  const travel = -discs[0].forecast * handle.getBoundingClientRect().width;
  drag = {id:event.pointerId, x:event.clientX, start:amount.valueAsNumber, travel};
  handle.setPointerCapture(event.pointerId);
  scrub(drag.start);
});
handle.addEventListener('pointermove', event => {
  if (drag?.id !== event.pointerId) return;
  const percent = drag.start + (event.clientX - drag.x) * 100 / drag.travel;
  scrub(Math.round(Math.min(100, Math.max(0, percent))));
});
handle.addEventListener('lostpointercapture', event => {
  if (drag?.id !== event.pointerId) return;
  drag = null;
  project(amount.valueAsNumber, true);
});

// Optical engraving. Draw a moving family of inclined circles in the two
// local coordinate frames. Light and depth are illustrative. The only
// encoding of data is the lateral displacement of a complete lower half.
const tau = 2 * Math.PI;
const layers = discs.map(({el}) => {
  const [upper,lower] = [...el.querySelectorAll('canvas')].map(c => c.getContext('2d'));
  return {upper,lower};
});
let last = 0;
let phase = 0;
function render(t) {
  const spin = .25 * Math.sin(t * .29);
  for (let i = 0; i < layers.length; i++) {
    const {upper,lower} = layers[i];
    for (const pen of [upper, lower]) {
      pen.clearRect(0, 0, 720, 360);
      pen.globalCompositeOperation = 'lighter';
    }
    for (let j = 0; j < 35; j++) {
      const u = j/34;
      const az = (.23 + spin + .68*u) * (i === 0 ? 1 : -1);
      const el = .18 + u * 1.16 + .13 * Math.cos(t * .43 + 2*u + i);
      const r = 338 - 29*u*u;
      for (const pen of [upper,lower]) {
        pen.strokeStyle = i === 0 ? '#ffc694' : '#bcbcff';
        pen.globalAlpha = .09 + .25 * Math.pow((1 + Math.sin(u*8 - .97*t))*.5, 12);
        pen.beginPath();
        pen.ellipse(360,pen===upper ? 360 : 0,r,r*Math.sin(el),az,0,tau);
        pen.stroke();
      }
      for (let k=0;k<18;k++) {
        const a = (t*.054 + k/18 + j*.3923) * tau;
        const x = Math.cos(a) * r;
        const y = Math.sin(a) * r * Math.sin(el);
        const v = x * Math.sin(az) + y * Math.cos(az);
        const z = Math.sin(a) * Math.cos(el);
        const p = v<0 ? upper : lower;
        p.globalAlpha = .18 + .42 * (1+z);
        p.fillStyle = '#ffedd5';
        const w = k%7===0 ? 2.6 : 1.2;
        p.fillRect(360 + x * Math.cos(az) - y * Math.sin(az),v+(v<0?360:0),w,w);
      }
    }
  }
}
function refresh(now) {
  if (now-last >= 41) {
    if (last) phase += Math.min(now-last,100)/1000;
    last = now;
    render(phase);
  }
  animation = requestAnimationFrame(refresh);
}
function playback() {
  cancelAnimationFrame(animation);
  last = 0;
  toggle.setAttribute('aria-label', running ? 'Pause motion' : 'Play motion');
  if (running && visible && !document.hidden) animation = requestAnimationFrame(refresh);
  else finish();
}
if (layers.every(({upper,lower}) => upper && lower)) {
  toggle.hidden = false;
  toggle.addEventListener('click', () => { running = !running; playback(); });
  reduction.addEventListener('change', () => { running = false; playback(); });
  document.addEventListener('visibilitychange', playback);
  if ('IntersectionObserver' in window) {
    new IntersectionObserver(entries => {
      visible = entries[0].isIntersecting;
      playback();
    }).observe(document.querySelector('.pair'));
  }
  playback();
} else {
  running = false;
}
