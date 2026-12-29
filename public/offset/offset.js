import { section, coreRadius, homeTilt, radius, signed } from '/offset/geometry.js?v=e6defa4cff3f8859';

const get = id => document.getElementById(id);
const stage = get('instrument');
for (const template of stage.querySelectorAll('template')) {
  template.replaceWith(template.content);
}
const guide = get('guide');
const explain = get('explain');
const motion = get('motion');
const expand = get('expand');
const mount = get('mount');
const reduce = matchMedia('(prefers-reduced-motion: reduce)');
const elements = JSON.parse(stage.querySelector('.metal').dataset.elements);
const records = JSON.parse(stage.querySelector('.metal').dataset.records);
const ledger = Object.keys(records);
const models = [...stage.querySelectorAll('.disc')].map(el => ({
  el, id:el.dataset.model, name:el.querySelector('h2').textContent,
  button:el.querySelector('.glass'), lens:el.querySelector('.lens'),
  pen:el.querySelector('canvas').getContext('2d'),
  ink:el.classList.contains('iris') ? '#cdcaff' : '#ffc397',
}));
// Recover the same reading on Back even when the browser evicts this page.
const restored = history.state?.studyMetal;
let current = ledger.indexOf(ledger.includes(restored) ? restored : 'Cu');
let turn = 0, tilt = homeTilt, zoom = 1, topic = '', readingFrom;
const supported = models.every(m => m.pen);
let frame, last, phase = 0, visible = true;
let playing = supported && !reduce.matches && !navigator.connection?.saveData;
const announce = label => { get('status').textContent = label; };

// One click selects one record, never a fraction of two records. The visible
// table and the geometry are backed by the same unrounded numbers.
function choose(step) {
  current = (current + step + ledger.length) % ledger.length;
  const symbol = ledger[current];
  const name = elements[symbol];
  if (step) history.replaceState({...history.state, studyMetal:symbol}, '');
  const label = name + ' (110) · Figure 4b';
  get('film').setAttribute('aria-label', label);
  get('symbol').textContent = symbol;
  get('element-name').textContent = name;
  get('study-data').href = '/studies/copper-110/#' + name.toLowerCase();
  const reports = [];
  for (const m of models) {
    const {el, id} = m;
    [m.forecast, m.error] = records[symbol][id];
    const residual = m.error - m.forecast;
    el.querySelector('.value').textContent = signed(m.error);
    el.querySelector('.forecast b').textContent = signed(m.forecast);
    el.querySelector('.residual').firstChild.nodeValue = signed(residual) + ' ';
    m.core = coreRadius(m.error, m.forecast);
    el.querySelector('.core').setAttribute('r', m.core);
    reports.push(m.name + '. Error ' + signed(m.error) + ' · Forecast ' + signed(m.forecast) +
      ' · Residual ' + signed(residual) + ' J/m²');
  }
  camera(tilt,zoom,false);
  if (step) announce(label + '. ' + reports.join('. '));
}
function camera(degrees, power, report = true, bearing = turn) {
  turn = Math.round(bearing) % 360;
  stage.dataset.turn = turn;
  stage.style.setProperty('--turn', turn + 'deg');
  tilt = Math.max(-78, Math.min(78, Math.round(degrees)));
  zoom = Math.max(1, Math.min(2, Math.round(power*10)/10));
  stage.dataset.tilt = tilt;
  stage.dataset.zoom = zoom;
  const details = stage.querySelector('.camera-state');
  details.textContent = 'Axis ' + turn + '°   ·   Tilt ' + tilt + '°   ·   ' + zoom + '×';
  details.hidden = (tilt === homeTilt && !turn && zoom === 1) || !!topic;
  stage.querySelector('.hint').hidden = !details.hidden || !!topic;
  get('zoom').textContent = zoom + '×';
  for (const m of models) {
    // Magnify about the midpoint of the cuts. Turning or zooming never
    // changes the projected cross sections or the stored values.
    m.lens.style.transform = !turn && zoom === 1 ? '' : 'rotate(' + turn + 'deg) translateY(' +
      ((1-zoom)*(section(m.error,tilt).cy+section(m.forecast,tilt).cy)/20) + '%) scale(' + zoom + ')';
    if (m.tilt === tilt && m.index === current) continue;
    m.tilt = tilt;
    m.index = current;
    const move = (selector, value) => {
      const ring = section(value, tilt);
      const ellipse = m.el.querySelector(selector);
      for (const [key, n] of Object.entries(ring)) ellipse.setAttribute(key, n);
      if (!tilt) {
        const line = m.el.querySelector('.edge-' + selector.slice(1));
        line.setAttribute('x1',-ring.rx);
        line.setAttribute('x2',ring.rx);
        line.setAttribute('y1',ring.cy);
        line.setAttribute('y2',ring.cy);
      }
      return ring;
    };
    m.el.querySelector('.profile').style.display = tilt ? 'none' : '';
    m.cut = move('.axis', m.error);
    m.prediction = move('.estimate', m.forecast);
    move('.horizon', 0);
    // The same fixed family of latitudes lights the gap in each view.
    // Keep it on the static SVG layer during animation.
    const sin = Math.abs(Math.sin(tilt*Math.PI/180)), cos = Math.cos(tilt*Math.PI/180);
    for (const layer of m.el.querySelectorAll('.halo ellipse')) {
      for (const [key,n] of Object.entries(m.cut)) layer.setAttribute(key,n);
    }
    let zone = '';
    for (let i=0; i<=22; i++) {
      const cy = m.cut.cy + (m.prediction.cy - m.cut.cy)*i/22;
      const r = Math.sqrt(radius*radius-(cy/cos)**2);
      zone += `M${r},${cy}A${r},${r*sin} 0 1 0 ${-r},${cy}A${r},${r*sin} 0 1 0 ${r},${cy}`;
    }
    m.el.querySelector('.zone').setAttribute('d',zone);
    if (supported) {
      // The meridian vertices change with tilt and metal, not with the light.
      m.band = Array.from({length:9}, (_, i) => {
        const cy = m.cut.cy + (m.prediction.cy-m.cut.cy)*i/8;
        return {cy, r:Math.sqrt(radius*radius-(cy/cos)**2)};
      });
      fitLight(m);
    }
  }
  if (report) announce(details.textContent);
  draw();
}
const reset = () => camera(homeTilt, 1, true, 0);
const adjust = {
  'turn-left':() => camera(tilt,zoom,true,turn-15), 'turn-right':() => camera(tilt,zoom,true,turn+15),
  'tilt-left':() => camera(tilt-9,zoom), 'tilt-right':() => camera(tilt+9,zoom),
  'zoom-in':() => camera(tilt,zoom+.2), 'zoom-out':() => camera(tilt,zoom-.2), reset,
};
for (const [id, action] of Object.entries(adjust)) get(id).addEventListener('click',action);
get('prev').addEventListener('click', () => choose(-1));
get('next').addEventListener('click', () => choose(1));

// Read in place. Only the central controls and the ink inside the two
// spheres change. No modal, scroll lock, or duplicate interaction surface.
function read(which, from) {
  if (!topic && which) readingFrom = from;
  topic = which;
  const open = !!topic;
  stage.toggleAttribute('data-reading', open);
  guide.hidden = !open;
  motion.hidden = open || !supported;
  get('camera').hidden = open;
  explain.setAttribute('aria-expanded', open);
  explain.textContent = open ? 'Close' : 'Read';
  camera(tilt,zoom,false);
  stage.querySelector('.purpose').hidden = !open;
  for (const b of guide.querySelectorAll('button')) b.setAttribute('aria-pressed', b.dataset.topic === topic);
  for (const m of models) {
    m.button.setAttribute('aria-expanded', open);
    m.el.querySelector('.notes').hidden = !open;
    for (const note of m.el.querySelectorAll('[data-text]')) note.hidden = note.dataset.text !== topic;
  }
  if (open) {
    const spoken = models.map(m => m.name + '. ' + m.el.querySelector('[data-text="'+topic+'"]').innerText);
    announce(spoken.join('. '));
    if (from) {
      guide.querySelector('[aria-pressed="true"]').focus({preventScroll:true});
      if (guide.getBoundingClientRect().top < 0) mount.scrollIntoView();
    }
  } else {
    readingFrom?.focus({preventScroll:true});
  }
  playback();
}
for (const b of guide.querySelectorAll('button')) b.addEventListener('click', () => read(b.dataset.topic));
explain.addEventListener('click', () => read(topic ? '' : 'values', explain));
for (const {button} of models) {
  let drag, moved = false;
  button.setAttribute('aria-controls', 'guide');
  button.setAttribute('aria-describedby', 'directions');
  button.setAttribute('aria-expanded', 'false');
  button.disabled = false;
  button.addEventListener('pointerdown', e => {
    if (!e.isPrimary || e.button !== 0) return;
    moved = false;
    if (topic) return;
    drag = { x:e.clientX, y:e.clientY, start:tilt, bearing:turn, id:e.pointerId, width:button.clientWidth };
    button.setPointerCapture(e.pointerId);
  });
  button.addEventListener('pointermove', e => {
    if (drag?.id !== e.pointerId) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y;
    if (!moved && Math.hypot(dx,dy) < 6) return;
    // Let a vertical swipe start page scrolling without changing the view.
    if (!moved && e.pointerType === 'touch' && Math.abs(dy) >= Math.abs(dx)) return;
    moved = true;
    camera(drag.start - dy * 150 / drag.width, zoom, false, drag.bearing + dx * 200 / drag.width);
  });
  button.addEventListener('lostpointercapture', () => {
    drag = null;
    if (moved) announce(stage.querySelector('.camera-state').textContent);
  });
  button.addEventListener('click', e => {
    if (e.detail && moved) return;
    read(topic ? '' : 'values',button);
  });
  button.addEventListener('keydown', e => {
    const key = {ArrowLeft:'turn-left', ArrowRight:'turn-right', ArrowUp:'tilt-right', ArrowDown:'tilt-left', '+':'zoom-in', '=':'zoom-in', '-':'zoom-out', Home:'reset'}[e.key];
    if (!key || e.metaKey || e.ctrlKey || e.altKey) return;
    e.preventDefault();
    adjust[key]();
  });
}

// The heading scrolls away normally. Grow into the space it vacates. The
// mount reserves its final height, so the study never moves during growth.
let full = false, pending = false;
function layout() {
  pending = false;
  const top = mount.getBoundingClientRect().top;
  const intro = top + scrollY;
  full = top <= 1;
  const inset = full ? 0 : reduce.matches ? intro : Math.min(intro,top);
  stage.style.setProperty('--intro', inset + 'px');
  stage.style.setProperty('--progress', 1 - inset / (intro || 1));
  stage.toggleAttribute('data-full',full);
  const label = expand.querySelector('span');
  const title = full ? 'Exit view' : 'Full view';
  if (label.textContent !== title) label.textContent = title;
}
function onScroll() {
  if (!pending) {
    pending = true;
    requestAnimationFrame(layout);
  }
}
function toggleView() {
  window.scrollTo({top:full ? 0 : mount.getBoundingClientRect().top + scrollY, behavior:'instant'});
  layout();
  expand.focus({preventScroll:true});
}
expand.addEventListener('click',toggleView);
document.addEventListener('keydown', e => {
  if (e.key !== 'Escape' || stage.getBoundingClientRect().bottom <= 0 || !stage.contains(document.activeElement) && document.activeElement !== document.body) return;
  if (topic) read('');
  else if (full && stage.getBoundingClientRect().bottom > 0) toggleView();
});
window.addEventListener('scroll',onScroll,{passive:true});
window.addEventListener('resize',resize);
document.fonts?.ready.then(resize);
reduce.addEventListener('change', () => { playing = false; playback(); layout(); });

// Lighting only. Orthographic points along the two source circles and
// between them trace the spherical zone. The core projects a sphere of
// the radius specified in geometry.js. No fitted or intermediate datum.
const tau = 2*Math.PI;
// Keep the original pixel grid, but don't composite empty rows above and
// below the light. Bound every projected meridian vertex, including both
// end rings, and the core. Allow 10 units for sparks and antialiasing.
// Round outward in blocks so dragging needn't resize on every degree.
function fitLight(m) {
  const {canvas} = m.pen;
  const s = canvas.width;
  const sin = Math.abs(Math.sin(tilt*Math.PI/180));
  let lo = -m.core, hi = m.core;
  for (const {cy, r} of m.band) {
    lo = Math.min(lo, cy - r*sin);
    hi = Math.max(hi, cy + r*sin);
  }
  const row = y => (y + 500)*s/1000;
  const top = Math.max(0, 32 * Math.floor(row(lo-10)/32));
  const bottom = Math.min(s, 32 * Math.ceil(row(hi+10)/32));
  m.top = top;
  if (canvas.height !== bottom-top) canvas.height = bottom-top;
  canvas.style.top = 100*top/s + '%';
  canvas.style.height = 100*canvas.height/s + '%';
}
function draw() {
  if (!supported) return;
  const sin = Math.sin(tilt*Math.PI/180), cos = Math.cos(tilt*Math.PI/180);
  for (const m of models) {
    const {pen,core,cut,prediction,ink} = m;
    const s = pen.canvas.width;
    pen.setTransform(s/1000,0,0,s/1000,s/2,s/2-m.top);
    pen.clearRect(-500,-500,1000,1000);
    pen.strokeStyle = ink;
    // Illuminate the nearer halves of the cuts. Depth uses the same tilt
    // as their projection. The moving strands are texture within this zone.
    pen.fillStyle = '#fff1cf';
    for (const ring of [cut,prediction]) {
      const primary = ring === cut;
      const t = (primary ? 1 : -1)*phase*.36;
      for (let i=0; i<360; i++) {
        const a = t + i*tau/360, z = Math.sin(a);
        const x = ring.rx*Math.cos(a), y = ring.cy+ring.rx*z*sin;
        const w = (i%37 ? 2.1 : 6) * (1 + .42*z);
        pen.globalAlpha = (primary ? .85 : .38) * (.6+.4*Math.sin(a*3-t*5));
        pen.fillRect(x-w/2,y-w/2,w,w);
      }
    }
    // Meridians on the selected zone, illuminated by a moving light.
    pen.lineWidth = 1.05;
    for (let j=0; j<96; j++) {
      const a = j*tau/96 + phase*.09, depth = Math.sin(a);
      if (depth < 0) continue;
      pen.globalAlpha = .48*(.6+.4*Math.sin(a*9-phase)) * depth;
      pen.beginPath();
      const x = Math.cos(a);
      for (const {cy, r} of m.band) pen.lineTo(r*x, cy+r*depth*sin);
      pen.stroke();
    }
    pen.fillStyle = ink;
    // Spins about a fixed axis. The lighting speed is illustrative.
    const twist = phase*.23;
    pen.globalAlpha = .27;
    pen.lineWidth = 1;
    pen.beginPath();
    for (let i=0; i<18; i++) {
      const a = twist+i*tau/18;
      const r = Math.abs(Math.cos(i*.121+twist))*core;
      pen.moveTo(core*Math.cos(a), core*Math.sin(a));
      pen.ellipse(0,0,core,r,a,0,tau);
    }
    pen.stroke();
    for (let j=0; core && j<860; j++) {
      const h = (j+.5)/430-1;
      const a = j*2.39996323 + twist;
      const r = core*Math.sqrt(1-h*h);
      const z = Math.sin(a)*r;
      const w = j%11 ? 2.6 : 4.8;
      pen.globalAlpha = .5 + .38*z/core;
      pen.fillRect(Math.cos(a)*r, sin*z - h*core*cos, w,w);
    }
  }
}
function sizeLight() {
  if (!supported) return false;
  // Reserve at the largest scroll size. Don't reallocate on each frame.
  // Only the animated light is rasterized here. Keep the cuts and core vector-sharp.
  const s = Math.min(720,Math.ceil(Math.min(innerWidth,innerHeight*.86)*devicePixelRatio));
  if (s <= 0 || models.every(m => m.pen.canvas.width === s)) return false;
  for (const m of models) m.pen.canvas.width = s;
  return true;
}
function resize() {
  layout();
  // Fonts and the visual viewport can move the controls without changing
  // a single pixel of the lighting layer.
  if (!sizeLight()) return;
  for (const m of models) fitLight(m);
  draw();
}
function tick(now) {
  if (last !== undefined) {
    phase += Math.min(now-last,64)/1000;
    draw();
  }
  last = now;
  frame = requestAnimationFrame(tick);
}
function playback() {
  if (!supported) return;
  cancelAnimationFrame(frame);
  last = undefined;
  motion.setAttribute('aria-label',playing ? 'Pause motion' : 'Play motion');
  const active = playing && visible && !document.hidden && !topic;
  stage.toggleAttribute('data-playing',active);
  if (active) frame = requestAnimationFrame(tick);
}
for (const id of ['prev','next','camera','explain','expand']) get(id).hidden = false;
stage.querySelector('.static').hidden = true;
stage.querySelector('.hint').hidden = false;
if (supported) {
  motion.hidden = false;
  motion.addEventListener('click', () => {playing = !playing; playback();});
  document.addEventListener('visibilitychange',playback);
  if ('IntersectionObserver' in window) {
    new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      playback();
    }).observe(get('film'));
  }
}
// The initial selection draws both lights. Size their canvases first.
sizeLight();
choose(0);
layout();
playback();
