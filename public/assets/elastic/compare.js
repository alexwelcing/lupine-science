// The static table is also the data source. Leave the panel mean and all
// source links intact when scripts are disabled or the markup is incomplete.
const picker = document.querySelector('.cell-picker');
const select = picker?.querySelector('select');
const rows = [...document.querySelectorAll('#elastic-record tbody tr')];
const display = document.querySelector('.cell-values');
const cells = [...document.querySelectorAll('.cell-values dd')];
const label = display?.querySelector('.cell-label span');
const fallback = document.querySelector('.static-metal');

if (picker && select && label && fallback && cells.length === 2 && rows.length === 17 &&
    rows.every(row => row.cells.length === 4 && row.querySelectorAll('td a').length === 3)) {
  rows.forEach((row, index) => select.add(new Option(row.cells[0].textContent, String(index))));
  function update() {
    const source = rows[select.selectedIndex];
    label.textContent = source.cells[0].textContent;
    cells.forEach((cell, index) => {
      cell.replaceChildren(source.cells[index + 1].querySelector('a').cloneNode(true));
    });
  }
  select.addEventListener('change', update);
  for (const button of picker.querySelectorAll('button')) {
    button.addEventListener('click', () => {
      select.selectedIndex = (select.selectedIndex + Number(button.dataset.step) + rows.length) % rows.length;
      update();
    });
  }
  window.addEventListener('pageshow', update);
  update();
  fallback.hidden = true;
  picker.hidden = false;
}
