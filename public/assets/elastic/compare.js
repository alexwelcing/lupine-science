// Only enhance the static comparisons. Each fragment, result and source link
// is already available in the HTML, including when the clipboard is blocked.
const plate = document.querySelector('.cell-plate');
const picker = plate?.querySelector('.cell-picker');
const select = picker?.querySelector('select');
const statusLine = plate?.querySelector('[role="status"]');
const sheets = [...document.querySelectorAll('.cell-sheet')];
const panel = sheets.pop();

if (plate && picker && select && statusLine && panel && sheets.length === 16) {
  const pageTitle = document.title;
  const choices = [panel, ...sheets].map((sheet, index) => {
    const name = sheet.querySelector('h3').textContent;
    const link = sheet.querySelector('.cell-link');
    const url = new URL('/results/' + link.hash, location.origin).href;
    select.add(new Option(name, String(index)));
    return { sheet, name, link, url };
  });

  const manual = document.createElement('input');
  manual.readOnly = true;
  manual.hidden = true;
  manual.className = 'cell-address';
  manual.setAttribute('aria-label', 'Copy this comparison address');
  plate.append(manual);
  let current;

  for (const choice of choices) {
    if (!navigator.clipboard?.writeText) break;
    const copy = document.createElement('button');
    copy.type = 'button';
    copy.className = 'cell-link';
    copy.textContent = 'Copy link';
    copy.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(choice.url);
        if (current !== choice) return;
        copy.textContent = 'Copied';
        copy.setAttribute('aria-label', 'Copied link to ' + choice.name + ' comparison');
        statusLine.textContent = 'Link copied for ' + choice.name + '.';
      } catch {
        if (current !== choice) return;
        copy.replaceWith(choice.link);
        manual.value = choice.url;
        manual.hidden = false;
        manual.focus();
        manual.select();
        statusLine.textContent = 'Copy the selected address or use the permalink.';
      }
    });
    choice.link.replaceWith(copy);
  }

  function show(choice) {
    select.selectedIndex = choices.indexOf(choice);
    if (choice === current) return;
    for (const { sheet } of choices) sheet.hidden = sheet !== choice.sheet;
    const copy = choice.sheet.querySelector('button.cell-link');
    document.title = choice.sheet === panel ? pageTitle : choice.name + ' elastic constants · ' + pageTitle;
    if (copy) {
      copy.textContent = 'Copy link';
      copy.setAttribute('aria-label', 'Copy link to ' + choice.name + ' comparison');
    }
    manual.hidden = true;
    if (current) {
      const errors = [...choice.sheet.querySelectorAll('dd')].map(dd => dd.textContent);
      statusLine.textContent = choice.name + '. Mean absolute errors in GPa. One cell ' + errors[0] + ', 27 cells ' + errors[1] + '.';
    }
    current = choice;
  }

  function restore() {
    const target = choices.find(item => item.link.hash === location.hash);
    show(target || choices[0]);
    return target;
  }

  function choose(index) {
    const choice = choices[index];
    if (choice === current) return;
    // A deliberate change gets a history entry without jumping the control.
    history.pushState(history.state, '', choice.link.hash);
    show(choice);
  }

  restore();
  plate.classList.add('enhanced');
  picker.hidden = false;
  select.addEventListener('change', () => choose(select.selectedIndex));
  for (const button of picker.querySelectorAll('button')) {
    button.addEventListener('click', () => {
      choose((select.selectedIndex + Number(button.dataset.step) + choices.length) % choices.length);
    });
  }
  window.addEventListener('pageshow', restore);
  window.addEventListener('hashchange', () => {
    const target = restore();
    if (target && target.sheet !== panel) {
      plate.scrollIntoView({ block: 'start', behavior: 'instant' });
      select.focus({ preventScroll: true });
    }
  });
}
