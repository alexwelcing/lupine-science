// Keep the plain contact link and readable address when scripts are off.
for (const link of document.querySelectorAll('a.mail[data-u][data-d]')) {
  const address = link.dataset.u + '@' + link.dataset.d;
  link.href = 'mailto:' + address;
  link.textContent = address;
}

// Native radios and CSS work without this enhancement. Carry the selected
// reference from the homepage to a shareable study URL and retain anchors.
const plate = document.querySelector('.alloy-plate');
if (plate) {
  const compare = document.querySelector('.front .alloy-link');
  const studyPath = compare?.getAttribute('href');
  const openMX = plate.querySelector('input[value="OpenMX"]');
  const syncReference = () => {
    if (compare) {
      compare.href = studyPath + (openMX.checked ? '?reference=OpenMX' : '');
    } else {
      const url = new URL(location.href);
      if (openMX.checked) url.searchParams.set('reference', 'OpenMX');
      else url.searchParams.delete('reference');
      history.replaceState(history.state, '', url);
    }
  };
  if (!compare && new URL(location.href).searchParams.get('reference') === 'OpenMX') {
    openMX.checked = true;
  }
  if (compare) {
    syncReference();
    window.addEventListener('pageshow', syncReference);
  }
  plate.addEventListener('change', syncReference);
}
