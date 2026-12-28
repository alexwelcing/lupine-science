// Each fragment is an ordinary HTML target, including when scripts are off.
const comparison = document.querySelector('.comparisons');
const selector = comparison.querySelector('fieldset');
const status = comparison.querySelector('[role="status"]');
const cases = [...comparison.querySelectorAll('.case')].map(panel => {
  const symbol = panel.querySelector('table').dataset.metal;
  const input = selector.querySelector('input[value="' + symbol + '"]');
  const link = panel.querySelector('.permalink');
  if (navigator.clipboard?.writeText) {
    const copy = document.createElement('button');
    copy.type = 'button';
    copy.className = 'permalink';
    copy.textContent = 'Copy link';
    copy.setAttribute('aria-label', 'Copy link to the ' + panel.id + ' comparison');
    copy.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(link.href);
        if (panel.hidden) return;
        copy.textContent = 'Copied';
        status.textContent = 'Link to the ' + panel.id + ' comparison copied.';
      } catch {
        // Keep a normal link for browsers that refuse clipboard writes.
        copy.replaceWith(link);
        link.focus();
        status.textContent = 'Use the permalink to copy this comparison manually.';
      }
    });
    link.replaceWith(copy);
  }
  return { panel, symbol, input };
});

function selectMetal(current) {
  for (const { panel, input } of cases) {
    panel.hidden = panel !== current.panel;
    input.checked = !panel.hidden;
    const copy = panel.querySelector('button');
    if (copy) copy.textContent = 'Copy link';
  }
  for (const mark of comparison.querySelectorAll('[data-symbol]')) {
    const active = mark.dataset.symbol === current.symbol;
    mark.classList.toggle('selected', active);
    if (active && mark.localName === 'circle') mark.parentNode.append(mark);
  }
  status.textContent = current.panel.querySelector('h3').textContent + '. ' +
    current.panel.querySelector('.case-note').textContent;
}

function fromLocation() {
  const target = cases.find(item => item.panel.id === location.hash.slice(1));
  selectMetal(target || cases[0]);
  return target;
}

selector.addEventListener('change', () => {
  const choice = cases.find(item => item.input.checked);
  selectMetal(choice);
  // Arrowing through nine choices should not add nine Back entries or jump the page.
  history.replaceState(history.state, '', '#' + choice.panel.id);
});
window.addEventListener('hashchange', () => {
  const target = fromLocation();
  if (target) {
    target.panel.focus({ preventScroll: true });
    comparison.scrollIntoView();
  }
});
window.addEventListener('pageshow', fromLocation);
fromLocation();
selector.hidden = false;
comparison.querySelector('figcaption span').hidden = false;

const method = document.querySelector('#inputs');
if (method) {
  const showInputs = () => {
    if (location.hash === '#inputs') method.open = true;
  };
  document.querySelector('a[href="#inputs"]').addEventListener('click', () => { method.open = true; });
  window.addEventListener('hashchange', showInputs);
  showInputs();
}
