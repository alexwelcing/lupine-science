// The poster is the default. Load the silent illustration only when wanted.
(() => {
  const film = document.getElementById('error-film');
  const controls = document.getElementById('film-controls');
  const toggle = document.getElementById('film-toggle');
  const scrub = document.getElementById('film-scrub');
  const status = document.getElementById('film-status');
  if (!film || !controls || !toggle || !scrub || !film.dataset.src) return;

  const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
  const connection = navigator.connection;
  let inView = false;
  let automaticAttempted = false;
  let failed = false;
  let request = 0;

  const automaticAllowed = () => !motion.matches && !connection?.saveData;
  const tell = (message) => {
    if (status) status.textContent = message;
  };
  const clock = (seconds) => {
    const whole = Math.max(0, Math.floor(seconds));
    return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
  };

  function updateProgress() {
    const duration = film.duration;
    const ready = Number.isFinite(duration) && duration > 0;
    const progress = ready ? Math.min(1000, Math.max(0, film.currentTime / duration * 1000)) : 0;
    // Duration alone is insufficient on origins that ignore Range requests.
    const ranges = film.seekable;
    scrub.disabled = !ready || !ranges.length || ranges.end(ranges.length - 1) < duration - 0.05;
    scrub.value = String(Math.round(progress));
    scrub.style.setProperty('--progress', `${progress / 10}%`);
    scrub.setAttribute('aria-valuetext', ready ? `${clock(film.currentTime)} of ${clock(duration)}` : 'Not loaded');
  }

  function updatePlayback() {
    const playing = !film.paused && !film.ended;
    toggle.dataset.playing = String(playing);
    toggle.setAttribute('aria-label', playing ? 'Pause illustration' : 'Play illustration');
    toggle.setAttribute('aria-pressed', String(playing));
    if (!failed) tell(playing ? 'Illustration playing.' : 'Illustration paused.');
  }

  function pause() {
    request += 1;
    film.pause();
    updatePlayback();
  }

  async function play() {
    if (failed || document.hidden || !inView) return;
    const currentRequest = ++request;
    if (!film.hasAttribute('src')) film.src = film.dataset.src;
    try {
      await film.play();
    } catch {
      if (failed || currentRequest !== request) return;
      updatePlayback();
      tell('Playback could not start. Select Play to try again.');
    }
  }

  function startAutomatically() {
    if (automaticAttempted || !automaticAllowed() || document.hidden || !inView) return;
    automaticAttempted = true;
    play();
  }

  film.muted = true;
  film.playsInline = true;
  controls.hidden = false;
  toggle.hidden = false;
  updatePlayback();
  updateProgress();
  if (!automaticAllowed()) tell('Static illustration. Select Play to load the motion.');

  toggle.addEventListener('click', () => {
    automaticAttempted = true;
    if (!film.paused && !film.ended) pause();
    else play();
  });

  scrub.addEventListener('input', () => {
    if (!Number.isFinite(film.duration) || film.duration <= 0) return;
    film.currentTime = Number(scrub.value) / 1000 * film.duration;
    updateProgress();
  });
  for (const event of ['loadedmetadata', 'durationchange', 'progress', 'canplay', 'timeupdate', 'seeked']) {
    film.addEventListener(event, updateProgress);
  }
  for (const event of ['play', 'pause', 'ended']) {
    film.addEventListener(event, updatePlayback);
  }

  film.addEventListener('error', () => {
    failed = true;
    pause();
    film.removeAttribute('src');
    film.load();
    controls.hidden = true;
    toggle.hidden = true;
    tell('Motion is unavailable. Showing the static illustration.');
  });

  // A policy change or leaving the page pauses playback. Returning does not
  // restart a previous play attempt or override a visitor's pause.
  motion.addEventListener('change', pause);
  connection?.addEventListener?.('change', () => {
    if (connection.saveData) pause();
  });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) pause();
    else startAutomatically();
  });

  if ('IntersectionObserver' in window) {
    const observer = new IntersectionObserver(([entry]) => {
      inView = entry.isIntersecting && entry.intersectionRatio >= 0.15;
      if (inView) startAutomatically();
      else pause();
    }, { threshold: 0.15 });
    observer.observe(film);
  } else {
    // Older browsers retain explicit playback without an automatic download.
    inView = true;
  }
})();
