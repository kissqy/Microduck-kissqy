// The static guide in each language also works without JavaScript.
const toggle = document.querySelector('[data-russian-switch]');
const url = new URL(location.href);
const explicit = url.searchParams.get('lang');
let language = explicit;
try {
  language ||= localStorage.getItem('microduck-site-language');
  if (explicit === 'zh' || explicit === 'ru') localStorage.setItem('microduck-site-language', explicit);
} catch {}
if (language === 'ru') {
  const {prepareRussian} = await import('./russian.js?v=20261222');
  const translate = await prepareRussian(location.pathname.includes('/gallery/') ? 'gallery' : 'topics');
  document.documentElement.lang = 'ru';
  translate();
  toggle.textContent = '中文';
  toggle.lang = toggle.hreflang = 'zh-CN';
  url.searchParams.set('lang', 'zh');
} else {
  url.searchParams.set('lang', 'ru');
}
toggle.href = url.href;
