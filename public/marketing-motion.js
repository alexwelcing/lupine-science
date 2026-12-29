// The document is the timeline. Normal scrolling, native fragments and text
// selection keep working even when motion is paused or a canvas isn't available.
import { createCrystal } from '/crystal.mjs?v=92e4a49273248892';

const root = document.body;
const byId = id => document.getElementById(id);
const film = byId('film');
const canvas = film.querySelector('canvas');
const controls = byId('film-controls');
const toggle = byId('film-toggle');
const scrub = byId('film-scrub');
const passages = [...document.querySelectorAll('[data-cue]')];
const chart = document.querySelector('.scatter');
let timeline = [];
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const narrow = matchMedia('(max-width:780px)');
const short = matchMedia('(max-height:530px)');
const connection = navigator.connection;
let running = !reduced.matches && !connection?.saveData;
let onScreen = true;
let render = null;
let elapsed = 0;
let last = 0;
let requested = false;
let invalid = true;
let stops = [];
let end = 1;
let chapter = 0;
let pose = -1;
let cueTimer;

// The slider exposes its current value. When navigating by other means,
// announce only the passage the reader actually settles on.
function announcePassage() {
  clearTimeout(cueTimer);
  cueTimer = setTimeout(() => {
    if (document.activeElement === scrub || chapter < 0) return;
    const passage = timeline[chapter];
    const heading = passage.querySelector('h1, h2, figcaption span').textContent.trim();
    byId('film-status').textContent = scrub.getAttribute('aria-valuetext') + '. ' + heading;
  }, 180);
}

function measure() {
  const deck = controls.offsetHeight;
  const height = document.documentElement.clientHeight;
  const head = document.querySelector('.site-header').offsetHeight;
  const compact = narrow.matches && !short.matches;
  const top = compact ? film.offsetHeight : head;
  const size = Math.min(1450, Math.round(canvas.clientWidth * Math.min(2, Math.max(1.4, devicePixelRatio))));
  if (size && canvas.width !== size) canvas.width = canvas.height = size;
  end = Math.max(1, document.documentElement.scrollHeight - height);
  timeline = passages.slice();
  if (narrow.matches) timeline.splice(timeline.indexOf(byId('evidence')), 0, chart);
  stops = timeline.map((p, i) => {
    if (!i) return 0;
    const r = p.getBoundingClientRect();
    const inset = i <= 2 && compact ? top : head;
    const align = (height - deck - inset - r.height) / 2;
    return Math.max(0, Math.min(end, r.top + scrollY - inset - align));
  });
  // Move to the beginning of long passages on compact displays.
  for (let i = 1; i < timeline.length; i++) {
    const p = timeline[i];
    const inset = i <= 2 && compact ? top : head;
    const first = p.getBoundingClientRect().top + scrollY + parseFloat(getComputedStyle(p).paddingTop);
    stops[i] = Math.min(stops[i], first - inset - 10);
  }
  // Follow one atom uses a real fragment. Match the browser's native alignment
  // so the next press advances a full passage even when its text is short.
  const inside = byId('inside');
  stops[1] = inside.getBoundingClientRect().top + scrollY
    - parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop)
    - parseFloat(getComputedStyle(inside).scrollMarginTop);
  invalid = false;
  chapter = -1;
  pose = -1;
}

function schedule() {
  if (requested) return;
  requested = true;
  requestAnimationFrame(frame);
}

function motion(allowed) {
  running = allowed;
  root.classList.toggle('stopped', !running);
  toggle.dataset.playing = String(running);
  toggle.setAttribute('aria-label', running ? 'Pause motion' : 'Play motion');
  last = 0;
  schedule();
}

function frame(now) {
  requested = false;
  if (invalid) measure();
  const y = Math.max(0, Math.min(end, scrollY));
  let i = 0;
  while (i + 1 < stops.length && y >= stops[i + 1]) i++;
  const fraction = (y - stops[i]) / Math.max(1, (stops[i + 1] ?? end) - stops[i]);
  const progress = Math.min(stops.length - 1, i + fraction);
  const current = Math.round(progress);
  if (current !== chapter || !scrub.hasAttribute('aria-valuetext')) {
    chapter = current;
    const label = timeline[current].dataset.cue || 'Study data';
    controls.querySelector('.cue').textContent = label;
    scrub.setAttribute('aria-valuetext', label);
    const scene = short.matches ? 0 : Math.min(current, 2);
    byId('frame-name').textContent = ['Ideal crystal', 'Interior', '(100) surface'][scene];
    film.querySelector('.datum').textContent = ['(100)', '12 neighbors', '8 neighbors'][scene];
  }
  const readout = Math.round(y / end * 1000);
  if (Number(scrub.value) !== readout) scrub.value = readout;
  scrub.parentElement.style.setProperty('--position', readout / 10 + '%');
  byId('previous').disabled = y < 2;
  byId('forward').disabled = y >= end - 2;
  const visible = onScreen && !document.hidden && !(byId('site-index').popover && byId('site-index').matches(':popover-open'));
  toggle.dataset.outside = String(!onScreen);
  if (!render || !visible) {
    last = 0;
    return;
  }
  // A paused/reduced reader gets distinct stills with no animated interpolation.
  const next = short.matches ? 0 : Math.min(2, running ? progress : current);
  if (next !== pose || (running && now - last >= 32)) {
    if (running && last) elapsed += Math.min(100, now - last) / 1000;
    last = now;
    render(next, elapsed);
    pose = next;
  }
  if (running) schedule();
}

function go(y, immediate = false) {
  window.scrollTo({ top:y, behavior: immediate || !running || reduced.matches ? 'instant' : 'smooth' });
}
function remeasure() {
  invalid = true;
  schedule();
}

function setupTimeline() {
  if (!canvas.getContext('2d')) return;
  render = createCrystal(canvas);
  root.classList.add('live');
  controls.hidden = false;
  toggle.addEventListener('click', () => {
    motion(!running);
    byId('film-status').textContent = running ? 'Motion enabled' : 'Motion paused';
  });
  scrub.addEventListener('input', () => go(end * Number(scrub.value) / 1000, true));
  byId('previous').addEventListener('click', () => go(stops.filter(y => y < scrollY - 12).at(-1) ?? 0));
  byId('forward').addEventListener('click', () => go(stops.find(y => y > scrollY + 12) ?? end));
  reduced.addEventListener('change', () => motion(false));
  connection?.addEventListener?.('change', () => { if (connection.saveData) motion(false); });
  document.addEventListener('visibilitychange', schedule);
  byId('site-index').addEventListener('toggle', schedule);
  window.addEventListener('resize', remeasure);
  window.addEventListener('scroll', schedule, { passive:true });
  window.addEventListener('scroll', announcePassage, { passive:true });
  document.fonts.ready.then(remeasure);
  new ResizeObserver(remeasure).observe(root);
  if ('IntersectionObserver' in window) {
    new IntersectionObserver(([entry]) => {
      onScreen = entry.intersectionRatio >= .2;
      schedule();
    }, { threshold:.2 }).observe(canvas);
  }
  motion(running);
}

function setupPlot() {
  const plot = document.querySelector('.scatter svg');
  const points = [...plot.querySelectorAll('.observation')];
  const selection = byId('selection');
  const readout = byId('reading');
  let index = -1;
  function inspect(n) {
    if (index === n) return;
    index = n;
    const point = points[index];
    for (const coord of ['cx', 'cy']) selection.setAttribute(coord, point.getAttribute(coord));
    selection.setAttribute('visibility', 'visible');
    const pair = point.dataset;
    const predicted = document.createElement('span');
    const difference = document.createElement('span');
    predicted.textContent = 'Predicted ' + Number(pair.prediction).toFixed(3);
    difference.textContent = 'Model − ref ' + Number(pair.observed).toFixed(3);
    readout.replaceChildren(pair.label + ' · J/m²', document.createElement('br'), predicted, ' ', difference);
  }
  function pointAt(event) {
    const cursor = new DOMPoint(event.clientX, event.clientY).matrixTransform(plot.getScreenCTM().inverse());
    let best = 28;
    let target = index;
    points.forEach((dot, i) => {
      const distance = Math.hypot(cursor.x - dot.cx.baseVal.value, cursor.y - dot.cy.baseVal.value);
      if (distance < best) {
        best = distance;
        target = i;
      }
    });
    inspect(target);
  }
  plot.addEventListener('click', pointAt);
  plot.addEventListener('pointermove', event => { if (event.pointerType === 'mouse') pointAt(event); });
  const panel = document.querySelector('.inspection');
  for (const btn of panel.querySelectorAll('button')) {
    btn.addEventListener('click', () => inspect((index + points.length + Number(btn.dataset.delta)) % points.length));
  }
  inspect(points.findIndex(point => point.dataset.label === 'Cu · CHGNet'));
  panel.hidden = false;
}

setupPlot();
setupTimeline();
