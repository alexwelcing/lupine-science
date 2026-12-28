// Keep the plain contact link and readable address when scripts are off.
for (const link of document.querySelectorAll('a.mail[data-u][data-d]')) {
  const address = link.dataset.u + '@' + link.dataset.d;
  link.href = 'mailto:' + address;
  link.textContent = address;
}

const comparison = document.querySelector('.comparisons');
if (comparison) {
  const selector = comparison.querySelector('fieldset');
  const tables = comparison.querySelectorAll('table[data-metal]');
  const status = comparison.querySelector('[role="status"]');
  function selectMetal() {
    const choice = selector.querySelector(':checked');
    for (const dot of comparison.querySelectorAll('circle[data-symbol]')) {
      const active = dot.dataset.symbol === choice.value;
      dot.classList.toggle('selected', active);
      if (active) dot.parentNode.append(dot);
    }
    for (const table of tables) {
      table.hidden = table.dataset.metal !== choice.value;
      if (!table.hidden) status.textContent = table.caption.textContent + ', four models';
    }
  }
  selector.addEventListener('change', selectMetal);
  window.addEventListener('pageshow', selectMetal);
  selectMetal();
  selector.hidden = false;
  comparison.querySelector('figcaption span').hidden = false;
}

const method = document.querySelector('#inputs');
if (method) {
  const showInputs = () => {
    if (location.hash === '#inputs') method.open = true;
  };
  document.querySelector('a[href="#inputs"]').addEventListener('click', () => { method.open = true; });
  window.addEventListener('hashchange', showInputs);
  showInputs();
}
