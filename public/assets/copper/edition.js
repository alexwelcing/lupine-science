// Keep the plain contact link and readable address when scripts are off.
for (const link of document.querySelectorAll('a.mail[data-u][data-d]')) {
  const address = link.dataset.u + '@' + link.dataset.d;
  link.href = 'mailto:' + address;
  link.textContent = address;
}
