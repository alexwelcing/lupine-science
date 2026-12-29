// Keep the plain contact link and readable address when scripts are off.
for (const link of document.querySelectorAll('a.mail[data-u][data-d]')) {
  const address = link.dataset.u + '@' + link.dataset.d;
  const subject = link.dataset.subject;
  link.href = 'mailto:' + address + (subject ? '?subject=' + encodeURIComponent(subject) : '');
  if (!link.hasAttribute('data-keep-text')) link.textContent = address;
}

// Native radios and CSS work without this enhancement. Carry the selected
// reference from the homepage to a shareable study URL and retain anchors.
const plate = document.querySelector('.alloy-plate');
if (plate) {
  const links = [...document.querySelectorAll('.front .alloy-link')];
  const openMX = plate.querySelector('input[value="OpenMX"]');
  const syncReference = () => {
    const targets = links.length ? links : [location];
    for (const target of targets) {
      const url = new URL(target.href);
      if (openMX.checked) url.searchParams.set('reference', 'OpenMX');
      else url.searchParams.delete('reference');
      if (target === location) {
        url.pathname = url.pathname.replace(/\/openmx\/$/, '/');
        history.replaceState(history.state, '', url);
      } else target.setAttribute('href', url.pathname + url.search + url.hash);
    }
  };
  if (!links.length && new URL(location.href).searchParams.get('reference') === 'OpenMX') {
    openMX.checked = true;
  }
  if (!links.length && openMX.defaultChecked) syncReference();
  if (links.length) {
    syncReference();
    window.addEventListener('pageshow', syncReference);
  }
  plate.addEventListener('change', syncReference);
}
