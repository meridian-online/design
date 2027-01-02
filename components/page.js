// The component pages' own script: the two switches, and the live drawing that
// follows them. The specimens are drawn by the sheet's script (`sheet-draw.js`).
(() => {
  const root = document.documentElement;
  const dark = () => root.classList.contains('dark');
  const still = () => root.dataset.reducedMotion === 'on';
  const keep = (key, value) => { try { localStorage.setItem(key, String(value)); } catch { /* storage is off */ } };
  let live = null;

  const press = () => {
    for (const b of document.querySelectorAll('[data-set-theme]')) b.setAttribute('aria-pressed', String((b.dataset.setTheme === 'dark') === dark()));
    for (const b of document.querySelectorAll('[data-set-motion]')) b.setAttribute('aria-pressed', String((b.dataset.setMotion === 'off') === still()));
    live?.set(dark(), still());
  };
  document.addEventListener('click', e => {
    const theme = e.target.closest('[data-set-theme]')?.dataset.setTheme;
    const motion = e.target.closest('[data-set-motion]')?.dataset.setMotion;
    if (theme) { root.classList.toggle('dark', theme === 'dark'); keep('meridian-dark', theme === 'dark'); }
    if (motion) { root.dataset.reducedMotion = motion === 'off' ? 'on' : 'off'; keep('meridian-less-motion', motion === 'off'); }
    if (theme || motion) press();
  });
  press();

  const box = document.querySelector('[data-module]');
  if (!box) return;
  const canvas = box.querySelector('canvas'), note = box.querySelector('[role=status]');
  // Tab past either end of the drawing goes on to the page's next stop. Later
  // than the event, which is sent while the drawing is busy and would miss its
  // own loss of focus.
  const leave = (event, side, pick) => canvas.addEventListener(event, () => setTimeout(() => {
    const stops = [...document.querySelectorAll('a[href], button, input, select, textarea, summary, [tabindex]')]
      .filter(e => e !== canvas && e.tabIndex >= 0 && !e.disabled && !e.closest('[inert]') && !e.matches('body > input') && e.checkVisibility());
    stops.filter(e => canvas.compareDocumentPosition(e) & side).at(pick)?.focus();
  }));
  leave('leave-next', Node.DOCUMENT_POSITION_FOLLOWING, 0);
  leave('leave-previous', Node.DOCUMENT_POSITION_PRECEDING, -1);

  // The drawing brings a hidden text box that asks for the keyboard as it arrives.
  // The page keeps it: nobody has gone into the drawing yet.
  const decline = e => { if (e.target.matches('body > input')) e.target.blur(); };
  document.addEventListener('focusin', decline);

  import(new URL(box.dataset.module, location.href))
    .then(async module => {
      await module.default();
      live = new module.Live(dark(), still());
      await live.start(canvas, box.dataset.part);
      requestAnimationFrame(() => document.removeEventListener('focusin', decline));
      canvas.style.outline = ''; // the runner turns it off; page.css draws it
      note.remove();
      box.dataset.ready = 'true';
    })
    .catch(error => {
      console.error(error);
      box.dataset.ready = 'false';
      note.textContent = 'The live drawing did not start. It needs a browser with WebGL.';
    });
})();
