// Runs before the page is drawn, so a reader who chose dark never sees light.
(() => {
  const root = document.documentElement;
  const kept = (key, query) => {
    try { const v = localStorage.getItem(key); if (v !== null) return v === 'true'; } catch { /* storage is off */ }
    return matchMedia(query).matches;
  };
  root.classList.toggle('dark', kept('meridian-dark', '(prefers-color-scheme: dark)'));
  root.dataset.reducedMotion = kept('meridian-less-motion', '(prefers-reduced-motion: reduce)') ? 'on' : 'off';
})();
