// Figure 4b is embedded at full precision in the accessible table. A choice
// indexes a real row. No fractional states or refitting in the browser.
const get = id => document.getElementById(id);
const picker = get('metal');
const rows = new Map(Array.from(document.querySelectorAll('#values tbody tr'), row =>
  [row.cells[0].textContent, row]));
const signed = n => (n < 0 ? '−' : '+') + Math.abs(n).toFixed(5);
const stage = get('instrument');
const full = get('immersive');
const guide = get('guide');
const expand = get('expand');
const motion = get('motion');
const reduce = matchMedia('(prefers-reduced-motion: reduce)');
const models = Array.from(stage.querySelectorAll('.disc'), el => {
  const id = el.dataset.model;
  const readout = guide.querySelector('[data-reading="' + id + '"]');
  return {
    el, id, readout, elColor:el.classList.contains('iris') ? '#d6caff' : '#ffd3a3', name:el.querySelector('h2').textContent,
    pen:el.querySelector('canvas').getContext('2d'),
    orbits:Array.from(el.querySelectorAll('.tracks ellipse'), ring => {
      // Same projection as the static SVG. Angle encodes error. Depth,
      // phase and speed are graphical conventions, never atomic motion.
      const angle = Number(ring.getAttribute('transform').slice(7, -1)) * Math.PI / 180;
      return { metal:ring.dataset.metal, angle, u:Math.cos(angle), v:Math.sin(angle) };
    }),
  };
});

function choose(announce = true) {
  const metal = picker.value;
  const name = picker.selectedOptions[0].textContent;
  const label = name + ' (110) · Figure 4b';
  get('film').setAttribute('aria-label', label);
  get('symbol').textContent = metal;
  get('element-name').textContent = get('chosen').textContent = name;
  const reports = [];
  for (const {el, id, readout, name:model} of models) {
    const cell = rows.get(metal).querySelector('[data-series="' + id + '"]');
    const error = Number(cell.dataset.error);
    const forecast = Number(cell.dataset.forecast);
    el.querySelector('.axis').setAttribute('transform', 'rotate(' + -150 * error + ')');
    el.querySelector('.estimate').setAttribute('transform', 'rotate(' + -150 * forecast + ')');
    el.querySelector('img').style.transform = 'rotate(' + -150 * error + 'deg)';
    el.querySelector('.value').textContent = signed(error);
    el.querySelector('.forecast b').textContent = signed(forecast);
    const text = 'Error ' + signed(error) + ' · Forecast ' + signed(forecast) +
      ' · Residual ' + signed(error - forecast) + ' J/m²';
    readout.querySelector('p').textContent = text;
    reports.push(model + '. ' + text);
  }
  if (announce) get('status').textContent = label + '. ' + reports.join('. ');
  draw();
}
picker.hidden = false;
picker.addEventListener('change', () => choose());
for (const [id, step] of [['prev', -1], ['next', 1]]) {
  get(id).hidden = false;
  get(id).addEventListener('click', () => {
    picker.selectedIndex = (picker.selectedIndex + step + picker.length) % picker.length;
    choose();
  });
}

// Move the same instrument into the HTML top layer. No system fullscreen,
// duplicate IDs, state resets or reloads. The guide can open above either view.
function toggleView() {
  if (full.open) {
    full.close();
    get('mount').append(stage);
  } else {
    full.append(stage);
    full.showModal();
  }
  expand.querySelector('span').textContent = full.open ? 'Exit view' : 'Full view';
  expand.focus({preventScroll:true});
  sizeCanvas();
}
if (typeof full.showModal === 'function') {
  get('explain').hidden = guide.hidden = expand.hidden = false;
  expand.addEventListener('click', toggleView);
  full.addEventListener('cancel', event => { event.preventDefault(); toggleView(); });
  function explain(model) {
    for (const m of models) m.readout.classList.toggle('picked', m === model);
    guide.showModal();
    guide.scrollTop = 0;
    playback();
  }
  get('explain').addEventListener('click', () => explain());
  for (const model of models) {
    const glass = model.el.querySelector('.glass');
    glass.disabled = false;
    glass.addEventListener('click', () => explain(model));
  }
  get('close').addEventListener('click', () => guide.close());
  guide.addEventListener('close', playback);
  guide.addEventListener('click', event => {
    if (event.target.closest('a')) {
      guide.close();
      if (full.open) toggleView();
    } else if (event.target === guide && event.clientX < guide.getBoundingClientRect().left) {
      guide.close();
    }
  });
  document.querySelector('.static').hidden = true;
}

let frame, last, phase = 0;
let visible = true;
const supported = models.every(m => m.pen);
let playing = supported && !reduce.matches && !navigator.connection?.saveData;
function sizeCanvas() {
  if (!supported) return;
  for (const {pen} of models) {
    const size = Math.min(1536, Math.round(pen.canvas.clientWidth * devicePixelRatio));
    if (size > 0 && pen.canvas.width !== size) {
      pen.canvas.width = pen.canvas.height = size;
    }
  }
  draw();
}

// Trace the nine projected great circles. An orthographic projection of
// a tilted circle of radius 444 has semiaxes 444 and 138 in 1000 view units.
// Draw only the moving points and arcs. The engraved ground and dials stay static.
function draw() {
  if (!supported) return;
  for (const {pen, orbits, elColor} of models) {
    const size = pen.canvas.width;
    const k = size / 1000;
    pen.setTransform(k, 0, 0, k, size/2, size/2);
    pen.clearRect(-500, -500, 1000, 1000);
    pen.fillStyle = '#fff4d8';
    for (let i = 0; i < orbits.length; i++) {
      const {u, v, metal, angle} = orbits[i];
      const active = picker.value === metal;
      const start = phase * (i % 2 ? -.27 : .27) + i * 2.4;
      // The selected ellipse has two brighter arcs. Their ends follow
      // the same projected angle as the points on that ellipse.
      const direction = i % 2 ? -1 : 1;
      pen.strokeStyle = elColor;
      for (let head = 0; head < 2; head++) {
        const t = start + head*Math.PI;
        const brightness = (active ? .79 : .32) * (.76 + .24*Math.sin(t));
        for (let n = 0; n < (active ? 3 : 1); n++) {
          pen.globalAlpha = brightness / (n + 1);
          pen.lineWidth = active ? 3 - n : 1.65;
          pen.beginPath();
          pen.ellipse(0, 0, 444, 138, angle, t - direction * (n+1) * .33, t, direction < 0);
          pen.stroke();
        }
        const x = 444*Math.cos(t), y = 138*Math.sin(t);
        pen.globalAlpha = Math.min(1, brightness * 1.7);
        pen.beginPath();
        pen.arc(u*x - v*y, v*x + u*y, active ? 4.8 : 2.8, 0, 2*Math.PI);
        pen.fill();
      }
      for (let j = 0; j < 54; j++) {
        const a = start + j * Math.PI / 27;
        const depth = Math.sin(a);
        const x = 444 * Math.cos(a), y = 138 * depth;
        const w = (active ? 3 : 2) * (1 + .52*depth) * (j%9 ? .7 : 1.25);
        pen.globalAlpha = (active ? .8 : .43) + .17 * depth;
        pen.fillRect(u*x - v*y - w/2, v*x + u*y - w/2, w, w);
      }
    }
  }
}
function tick(now) {
  if (last !== undefined) phase += Math.min(now - last, 64) / 1000;
  last = now;
  draw();
  frame = requestAnimationFrame(tick);
}
function playback() {
  if (!supported) return;
  cancelAnimationFrame(frame);
  last = undefined;
  motion.setAttribute('aria-label', playing ? 'Pause motion' : 'Play motion');
  const active = playing && visible && !document.hidden && !guide.open;
  stage.toggleAttribute('data-playing', active);
  if (active) frame = requestAnimationFrame(tick);
}
choose(false);
if (supported) {
  motion.hidden = false;
  motion.addEventListener('click', () => { playing = !playing; playback(); });
  reduce.addEventListener('change', () => { playing = false; playback(); });
  document.addEventListener('visibilitychange', playback);
  window.addEventListener('resize', sizeCanvas);
  if ('IntersectionObserver' in window) {
    new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      playback();
    }).observe(get('film'));
  }
  sizeCanvas();
  playback();
}
