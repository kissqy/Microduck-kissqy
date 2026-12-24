// Loaded only when Russian is selected. Each page requests its own vocabulary.
const cache = new Map();
function dictionary(name) {
  if (!cache.has(name)) {
    const url = new URL('./ru/' + name + '.json', import.meta.url);
    const pending = fetch(url).then(response => {
      if (!response.ok) throw Error('Translation unavailable: ' + name);
      return response.json();
    }).catch(error => { cache.delete(name); throw error; });
    cache.set(name, pending);
  }
  return cache.get(name);
}

export async function prepareRussian(page) {
  const [common, local] = await Promise.all([dictionary('common'), dictionary(page)]);
  const words = Object.assign(Object.create(null), {'Roller skates': 'Ролики'}, common, local);
  return () => translatePage(words);
}

function translatePage(words) {
  const originalText = new WeakMap();
  const savedAttributes = [];
  const title = document.title;
  document.title = words[title] || title;
  const lookup = key => words[key.trim()] ?? words[key.trim().replace(/\s+/g, ' ')];
  const translated = value => {
    const result = lookup(value);
    if (result !== undefined) return result;
    const message = value.trim().match(/^(3D 需要支持 WebGL 的浏览器.*?。)（(.+)）$/);
    if (message && lookup(message[1])) return lookup(message[1]) + ' (' + message[2] + ')';
    return value.trim()
      .replace(/^(\d+) \/ (\d+) 项已备齐$/, 'Готово $1 из $2')
      .replace(/^当前显示 (\d+) 个其他仓库$/, 'Других репозиториев показано: $1')
      .replace(/(\d+) 个视频/g, 'Видео: $1').replace(/(\d+) 张照片/g, 'Фото: $1')
      .replace(/^当前模型参考角度：(.+?)°。高亮位置表示舵机外壳；请旋转模型核对其连接方向。$/, 'Угол на модели — $1°. Выделен корпус привода. Поверните модель и проверьте ориентацию крепления.');
  };

  // Change text nodes in place to keep links, controls and event listeners intact.
  function convert(node) {
    const parent = node.parentElement;
    if (!parent || !node.data.trim() || parent.closest('script, style, template, code, pre, select, [translate="no"]')) return;
    const raw = node.data;
    const english = parent.dataset?.en;
    const value = (english && lookup(english)) ?? translated(raw);
    if (value === raw.trim()) return;
    const localized = raw.replace(/\S[\s\S]*\S|\S/, () => value);
    if (localized !== raw) {
      originalText.set(node, [raw, localized]);
      node.data = localized;
    }
  }
  function walk(root, visit) {
    if (root.nodeType === Node.TEXT_NODE) return visit(root);
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) visit(walker.currentNode);
  }
  function attribute(el, key, value) {
    const old = el.getAttribute(key);
    if (!value || value === old) return;
    savedAttributes.push([el, key, old, value]);
    el.setAttribute(key, value);
  }
  for (const el of document.querySelectorAll('[aria-label], [title], [data-label], img[alt]')) {
    for (const key of ['aria-label','title','data-label','alt']) {
      const value = el.getAttribute(key);
      if (!value) continue;
      let result = lookup(value);
      if (!result && key === 'aria-label' && el.matches('input[data-prepared]')) {
        const name = el.closest('label')?.querySelector('strong [data-en]')?.dataset.en;
        const product = (name && lookup(name)) || lookup(value.replace(/ 已备齐$/, ''));
        if (product) result = 'В наличии: ' + product;
      }
      attribute(el, key, result);
    }
  }
  // Carry the choice even if browser storage is unavailable. Preserve part queries and hashes.
  const base = new URL('../', import.meta.url);
  const repository = 'https://github.com/kissqy/Microduck-kissqy/blob/main/';
  const guides = new Set([
    'README', 'DUCK-SHOPPING-LIST', 'docs/README', 'docs/ASSEMBLY-NOTES',
    'docs/AUTHOR-JOURNEY', 'docs/BODY-ASSEMBLY', 'docs/BUILD-TOOLS', 'docs/HEAD-ASSEMBLY',
    'docs/MICRODUCK-BUILD-GUIDE', 'docs/MICRODUCK-COMPARISON', 'docs/MICRODUCK-FAQ',
    'docs/REPOSITORY-LAYOUT', 'hardware/README', 'hardware/3d-print-frankenduck/README',
    'hardware/AMP2.0-VERSION', 'hardware/BANANA-POWER', 'hardware/IMU-FIRMWARE'
  ]);
  function localizeLink(a) {
    if (!a.matches('a[href]') || a.matches('[href^="#"], [download], [data-russian-switch], [hreflang]') ||
        a.textContent.trim() === 'English') return;
    const url = new URL(a.getAttribute('href'), document.baseURI);
    if (url.href.startsWith(repository)) {
      const path = url.href.slice(repository.length).split(/[?#]/)[0];
      if (path === 'START-HERE.txt') url.pathname = url.pathname.replace(/\.txt$/, '.ru.md');
      else if (path.endsWith('.md') && guides.has(path.slice(0, -3))) {
        if (url.hash === new URL('#采购清单', base).hash) url.hash = 'список-покупок';
        else if (url.hash === new URL('#tof-与喇叭接线图解', base).hash) url.hash = 'подключение-tof-и-динамика';
        else if (url.hash) return;
        url.pathname = url.pathname.replace(/\.md$/, '.ru.md');
      } else return;
      attribute(a, 'href', url.href);
      return;
    }
    if (!url.href.startsWith(base.href)) return;
    const route = url.pathname.slice(base.pathname.length);
    if (/^(?:index\.html|build\/(?:(?:index|shopping|model|wiring|assembly|start|advanced|face)\.html)?|(?:topics|gallery)\/(?:[\w-]+\.html)?)?$/.test(route)) {
      url.searchParams.set('lang', 'ru');
      attribute(a, 'href', url.href);
    } else if (/^guides\/(?:index\.html|en\.html)?$/.test(route)) {
      url.pathname = base.pathname + 'guides/ru.html';
      attribute(a, 'href', url.href);
    }
  }
  document.querySelectorAll('a[href]').forEach(localizeLink);
  walk(document.body, convert);
  // Wiring cards, viewer controls and purchase progress are built or refreshed after page load.
  const observer = new MutationObserver(records => {
    for (const record of records) {
      if (record.type === 'characterData') convert(record.target);
      else if (record.type === 'attributes') localizeLink(record.target);
      else for (const child of record.addedNodes) {
        walk(child, convert);
        if (child.nodeType === Node.ELEMENT_NODE) {
          localizeLink(child);
          child.querySelectorAll('a[href]').forEach(localizeLink);
        }
      }
    }
    observer.takeRecords();
  });
  observer.observe(document.body, {subtree: true, childList: true, characterData: true, attributeFilter: ['href']});
  return () => {
    observer.disconnect();
    document.title = title;
    walk(document.body, node => {
      const state = originalText.get(node);
      if (state && node.data === state[1]) node.data = state[0];
    });
    for (const [el, key, old, current] of savedAttributes) {
      if (el.getAttribute(key) === current) el.setAttribute(key, old);
    }
  };
}
