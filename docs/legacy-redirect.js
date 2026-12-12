/* The static refresh is sufficient for plain URLs. Preserve old deep links too. */
(() => {
  'use strict';
  if (!(location.search || location.hash) || !window.MicroduckLegacyRoute) return;
  const base = new URL('.', document.currentScript.src);
  const path = location.pathname.slice(base.pathname.length);
  const route = window.MicroduckLegacyRoute(path, location.search, location.hash);
  if (!route) return;
  const target = new URL(route, base);
  if (target.pathname === base.pathname + 'index.html') target.pathname = base.pathname;
  const id = location.hash.slice(1);
  if (path.startsWith('compare/')) {
    if (/^(evidence|proof-title|advantages-title|compare-title|repository-[1-5]|scope-title)$/.test(id)) {
      target.hash = id;
    } else if (id === 'start' || id === 'start-title') {
      target.hash = 'four-parts';
    }
  } else if (path === 'console-guide.html') {
    if (id === 'top') target.hash = 'main-content';
    if (id === 'print-guide') target.hash = 'help';
  } else if (/^console-(bate|v302|v313|v315)\//.test(path)) {
    if (id === 'hardware-power-modes' || id === 'numbering-power-modes') {
      target.pathname = base.pathname + 'build/assembly.html';
      target.hash = id;
    } else if (id === 'modes') target.hash = 'overview';
    else if (id === 'updates') target.hash = 'firmware';
    else if (id === 'start') target.hash = 'first-connect';
  }
  // Keep paths computed by the route table, and keep user parameters in the query only.
  const lang = target.searchParams.get('lang');
  target.search = location.search;
  if (lang === 'en' && !target.searchParams.has('lang')) target.searchParams.set('lang', 'en');
  location.replace(target.href);
})();
