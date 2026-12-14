// Native fragment links let site.js open folded sections and handle the sticky header.
(() => {
  const menu = document.querySelector('.assembly-index');
  const toggle = menu.querySelector('summary');
  const list = menu.querySelector('nav');
  const desktop = matchMedia('(min-width: 1200px)');
  const entries = Array.from(list.querySelectorAll('a:not(.index-top)'), link => ({
    link, section: document.getElementById(link.hash.slice(1))
  })).filter(entry => entry.section);

  function close() {
    menu.open = false;
    toggle.focus({preventScroll: true});
  }
  menu.open = desktop.matches;
  desktop.addEventListener('change', () => { menu.open = desktop.matches; });
  list.addEventListener('click', event => {
    if (!desktop.matches && event.target.closest('a')) menu.open = false;
  });
  document.addEventListener('pointerdown', event => {
    if (!desktop.matches && !menu.contains(event.target)) menu.open = false;
  });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && menu.open &&
        (menu.contains(event.target) || (!desktop.matches && !document.querySelector('dialog[open]')))) {
      close();
    }
  });
  menu.addEventListener('focusout', event => {
    if (!desktop.matches && event.relatedTarget && !menu.contains(event.relatedTarget)) menu.open = false;
  });

  let active = null;
  let frame = 0;
  function update() {
    frame = 0;
    if (!menu.open) return;
    const line = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) + 12;
    let current = null;
    for (const {link, section} of entries) {
      if (section.getBoundingClientRect().top > line) break;
      current = link;
    }
    if (window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 2) {
      current = entries.at(-1)?.link;
    }
    if (current === active) return;
    active?.removeAttribute('aria-current');
    active = current;
    if (active) {
      active.setAttribute('aria-current', 'location');
      if (active.offsetTop < list.scrollTop ||
          active.offsetTop + active.offsetHeight > list.scrollTop + list.clientHeight) {
        list.scrollTop = active.offsetTop - list.clientHeight / 2;
      }
    }
  }
  function schedule() {
    if (menu.open && !frame) frame = requestAnimationFrame(update);
  }
  menu.addEventListener('toggle', schedule);
  window.addEventListener('scroll', schedule, {passive: true});
  window.addEventListener('resize', schedule);
  if ('ResizeObserver' in window) {
    const observer = new ResizeObserver(schedule);
    observer.observe(document.querySelector('.site-header'));
    observer.observe(document.querySelector('main.wrap'));
  }
  schedule();
})();
