(() => {
  'use strict';
  const wall = document.getElementById('photo-track');
  if (!wall) return;
  const demos = [
    {id: 'laser-tracking', title: '激光追踪实机视频', english: 'Laser tracking in action',
      attachment: '7d3de91b-db72-484d-b417-99568fbe9a33', width: 480, height: 864, duration: '0:31'},
    {id: 'free-exploration', title: '自由探索模式实机片段', english: 'Free exploration in action',
      attachment: 'faea869c-b8e3-4fc9-ad3b-96ac602b4937', width: 390, height: 854, duration: '0:51'},
    {id: 'face-light-demo', title: 'LED 脸板实机演示', english: 'Face board lights in action',
      attachment: '28848904-d696-4fec-bedf-225c60e9df86', width: 480, height: 864, duration: '0:34',
      file: 'assets/face-m4/led-demo.mp4', poster: 'assets/face-m4/led-demo.webp'},
    {id: 'banana-switch-demo', title: '自锁开关香蕉板实机演示', english: 'Latching power switch in action',
      attachment: 'c7b7b08a-c9b6-4a0a-bc03-21e8a450b3a7', width: 480, height: 864, duration: '0:28',
      file: 'assets/showcase/banana-switch-demo.mp4'},
    {id: 'duck-running', title: '奔跑吧鸭鸭', english: 'Duck on the run',
      attachment: '8abb521b-f9b8-4ba3-8710-97dcf2b73a70', width: 480, height: 864, duration: '0:36',
      file: 'assets/showcase/running-duck.mp4'}
  ];
  const demoCards = demos.map(demo => {
    const source = 'https://github.com/user-attachments/assets/' + demo.attachment;
    const poster = demo.poster || 'assets/showcase/video-posters/' + demo.attachment + '.webp';
    const card = document.createElement('article');
    card.id = demo.id;
    card.className = 'media-card video-card';
    card.dataset.mediaCard = '';
    card.dataset.kind = 'video';
    card.innerHTML = `
      <div class="video-stage"><video controls playsinline preload="none"
        width="${demo.width}" height="${demo.height}" style="--media-ratio:${demo.width}/${demo.height}"
        poster="${poster}" src="${demo.file || source}"></video></div>
      <div class="card-caption"><h2></h2><span class="media-kind">${demo.duration}</span></div>
      <a class="media-open" href="${source}" target="_blank" rel="noopener noreferrer"></a>
      <p class="media-error" hidden></p>`;
    return card;
  });
  wall.prepend(...demoCards);
  document.querySelectorAll('a[data-video-jump]').forEach(link => {
    const card = demoCards.find(demo => demo.id === link.dataset.videoJump);
    if (card) {
      link.href = '#' + card.id;
      link.target = '_self';
    }
  });
  function labelDemos() {
    const english = document.documentElement.lang === 'en';
    demoCards.forEach((card, index) => {
      const label = english ? demos[index].english : demos[index].title;
      card.setAttribute('aria-label', label);
      card.querySelector('video').setAttribute('aria-label', label);
      card.querySelector('h2').textContent = label;
      card.querySelector('.media-open').textContent = english ? 'Open original video ↗' : '打开原视频 ↗';
      card.querySelector('.media-error').textContent = english
        ? 'Video unavailable. Open the original video to watch.' : '视频暂未加载成功，可打开原视频查看。';
    });
  }
  labelDemos();
  document.querySelector('[data-language-toggle]')?.addEventListener('click', labelDemos);

  const cards = Array.from(wall.querySelectorAll('[data-media-card]'));
  const videos = Array.from(wall.querySelectorAll('video'));
  const filters = Array.from(document.querySelectorAll('[data-media-filter]'));
  const count = document.getElementById('media-count');
  const photos = Array.from(wall.querySelectorAll('[data-gallery-photo]'));
  const dialog = document.getElementById('photo-dialog');
  const image = document.getElementById('photo-dialog-image');
  const title = document.getElementById('photo-dialog-title');
  const photoCount = document.getElementById('photo-dialog-count');
  const original = document.getElementById('photo-dialog-original');
  let frame = 0, lastWidth = -1, activePhoto = 0, lastFocused = null;

  function layout() {
    frame = 0;
    const width = wall.clientWidth;
    if (!width) return;
    lastWidth = width;
    const gap = width < 600 ? 14 : 20;
    const columns = width >= 1100 ? 4 : width >= 800 ? 3 : width >= 520 ? 2 : 1;
    const cardWidth = (width - gap * (columns - 1)) / columns;
    const visible = cards.filter(card => !card.hidden);
    visible.forEach(card => { card.style.width = `${cardWidth}px`; });
    const heights = Array(columns).fill(0);
    const positions = visible.map(card => {
      const column = heights.indexOf(Math.min(...heights));
      const y = heights[column];
      heights[column] += card.offsetHeight + gap;
      return {card, x: column * (cardWidth + gap), y};
    });
    wall.classList.add('masonry-ready');
    positions.forEach(({card, x, y}) => {
      card.style.transform = `translate3d(${x}px,${y}px,0)`;
    });
    wall.style.height = `${Math.max(0, ...heights) - (visible.length ? gap : 0)}px`;
  }

  function scheduleLayout() {
    if (!frame) frame = requestAnimationFrame(layout);
  }

  function filterMedia(kind) {
    cards.forEach(card => {
      card.hidden = kind !== 'all' && card.dataset.kind !== kind;
      if (card.hidden) card.querySelector('video')?.pause();
    });
    filters.forEach(button => button.setAttribute('aria-pressed', String(button.dataset.mediaFilter === kind)));
    const visible = cards.filter(card => !card.hidden);
    const videoCount = visible.filter(card => card.dataset.kind === 'video').length;
    const imageCount = visible.length - videoCount;
    count.textContent = kind === 'video' ? `${videoCount} 个视频` : kind === 'photo' ? `${imageCount} 张照片` : `${videoCount} 个视频 · ${imageCount} 张照片`;
    scheduleLayout();
  }
  filters.forEach(button => button.addEventListener('click', () => filterMedia(button.dataset.mediaFilter)));

  if ('ResizeObserver' in window) {
    const observedHeights = new WeakMap();
    const resize = new ResizeObserver(entries => {
      if (entries.some(entry => {
        if (entry.target === wall) return Math.abs(entry.contentRect.width - lastWidth) > 0.5;
        const previous = observedHeights.get(entry.target);
        observedHeights.set(entry.target, entry.contentRect.height);
        return previous === undefined || Math.abs(previous - entry.contentRect.height) > 0.5;
      })) scheduleLayout();
    });
    resize.observe(wall);
    cards.forEach(card => resize.observe(card));
  }
  window.addEventListener('resize', scheduleLayout, {passive: true});
  wall.querySelectorAll('img').forEach(img => img.addEventListener('load', scheduleLayout));

  // GitHub renders some attachment URLs as short-lived playback URLs.
  // Resolve those from the public homepage at runtime; never commit signed URLs.
  const attachmentId = /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i;
  let homepageSources = null, homepageSourcesAt = 0;
  const resolvingVideos = new WeakMap();

  function getHomepageSources() {
    if (!homepageSources || Date.now() - homepageSourcesAt > 240000) {
      homepageSourcesAt = Date.now();
      homepageSources = fetch('https://api.github.com/repos/kissqy/Microduck-kissqy/readme', {
        headers: {Accept: 'application/vnd.github.html+json'},
        credentials: 'omit',
        signal: AbortSignal.timeout(12000)
      }).then(async response => {
        if (!response.ok) throw new Error('Homepage video sources unavailable');
        const homepage = new DOMParser().parseFromString(await response.text(), 'text/html');
        const sources = new Map();
        homepage.querySelectorAll('video[src]').forEach(item => {
          const source = item.getAttribute('src');
          const id = source.match(attachmentId)?.[0];
          if (id && source.startsWith('https://')) sources.set(id, source);
        });
        return sources;
      }).catch(error => { homepageSources = null; throw error; });
    }
    return homepageSources;
  }

  function resolveHomepageVideo(video) {
    if (resolvingVideos.has(video)) return resolvingVideos.get(video);
    const id = video.dataset.attachmentSrc.match(attachmentId)?.[0];
    if (!id) return Promise.resolve(false);
    const pending = getHomepageSources().then(sources => {
      const source = sources.get(id);
      if (!source || video.getAttribute('src') === source) return false;
      const resume = !video.paused;
      video.src = source;
      video.load();
      if (resume) video.play().catch(() => {});
      return true;
    }).finally(() => resolvingVideos.delete(video));
    resolvingVideos.set(video, pending);
    return pending;
  }

  videos.forEach(video => {
    video.dataset.attachmentSrc = video.getAttribute('src') || video.querySelector('source')?.getAttribute('src') || '';
    const errorMessage = video.closest('[data-media-card]').querySelector('.media-error');
    video.addEventListener('loadedmetadata', () => {
      if (video.videoWidth && video.videoHeight) video.style.aspectRatio = `${video.videoWidth}/${video.videoHeight}`;
      errorMessage.hidden = true;
      scheduleLayout();
    });
    video.addEventListener('play', () => videos.forEach(other => { if (other !== video) other.pause(); }));
    const showVideoError = () => {
      errorMessage.hidden = false;
      scheduleLayout();
    };
    const recoverVideo = () => resolveHomepageVideo(video).then(resolved => {
      if (!resolved) showVideoError();
    }).catch(showVideoError);
    video.addEventListener('error', recoverVideo);
    video.querySelectorAll('source').forEach(source => source.addEventListener('error', recoverVideo));
    if (video.hasAttribute('data-homepage-video')) recoverVideo();
  });
  if ('IntersectionObserver' in window) {
    const lazy = new IntersectionObserver(entries => entries.forEach(entry => {
      if (!entry.isIntersecting) return;
      const video = entry.target;
      video.preload = 'metadata';
      if (video.readyState === 0 && video.paused) video.load();
      lazy.unobserve(video);
    }), {rootMargin: '400px 0px'});
    videos.forEach(video => lazy.observe(video));
  }

  function setHash(hash) {
    const url = new URL(location.href);
    url.hash = hash;
    history.replaceState(null, '', url);
  }
  function showPhoto(index, updateHash = true) {
    activePhoto = (index + photos.length) % photos.length;
    const photo = photos[activePhoto];
    image.src = photo.href;
    image.alt = photo.querySelector('img').alt;
    title.textContent = photo.dataset.title;
    photoCount.textContent = `${activePhoto + 1} / ${photos.length}`;
    original.href = photo.dataset.original;
    if (updateHash) setHash(photo.id);
  }
  function openPhoto(index, updateHash = true) {
    if (!dialog || typeof dialog.showModal !== 'function') return false;
    lastFocused = document.activeElement;
    showPhoto(index, updateHash);
    videos.forEach(video => video.pause());
    if (!dialog.open) dialog.showModal();
    document.documentElement.classList.add('photo-dialog-open');
    return true;
  }
  photos.forEach((photo, index) => photo.addEventListener('click', event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey || event.button !== 0) return;
    if (openPhoto(index)) event.preventDefault();
  }));
  if (dialog) {
    document.getElementById('photo-dialog-close').addEventListener('click', () => dialog.close());
    document.getElementById('photo-dialog-previous').addEventListener('click', () => showPhoto(activePhoto - 1));
    document.getElementById('photo-dialog-next').addEventListener('click', () => showPhoto(activePhoto + 1));
    dialog.addEventListener('keydown', event => {
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
      event.preventDefault();
      showPhoto(activePhoto + (event.key === 'ArrowRight' ? 1 : -1));
    });
    dialog.addEventListener('click', event => {
      if (event.target !== dialog) return;
      const box = dialog.getBoundingClientRect();
      if (event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom) dialog.close();
    });
    dialog.addEventListener('close', () => {
      document.documentElement.classList.remove('photo-dialog-open');
      if (photos.some(photo => `#${photo.id}` === location.hash)) setHash('photo-gallery');
      lastFocused?.focus({preventScroll: true});
    });
    const stage = dialog.querySelector('.photo-dialog__stage');
    let start = null;
    stage.addEventListener('pointerdown', event => {
      if (event.pointerType === 'touch' && !event.target.closest('button')) start = {x:event.clientX,y:event.clientY};
    });
    stage.addEventListener('pointerup', event => {
      if (!start) return;
      const dx = event.clientX - start.x, dy = event.clientY - start.y;
      start = null;
      if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.5) showPhoto(activePhoto + (dx < 0 ? 1 : -1));
    });
    stage.addEventListener('pointercancel', () => { start = null; });
  }
  function openHash() {
    const hash = location.hash;
    const demo = demoCards.find(card => '#' + card.id === hash);
    if (demo) {
      if (dialog?.open) dialog.close();
      if (demo.hidden) filterMedia('video');
      scheduleLayout();
      // The initial fragment can be resolved before these cards exist. Align after masonry.
      requestAnimationFrame(() => {
        if (location.hash === hash) demo.scrollIntoView({block: 'start', behavior: 'auto'});
      });
      return;
    }
    const photoIndex = photos.findIndex(photo => `#${photo.id}` === hash);
    if (photoIndex >= 0) { filterMedia('photo'); openPhoto(photoIndex, false); }
    else if (hash === '#photo-gallery') filterMedia('photo');
    else if (hash === '#more-videos' || hash === '#balance-video') filterMedia('video');
  }
  document.addEventListener('click', event => {
    const link = event.target.closest('a[href^="#"]');
    if (link && link.hash === location.hash && demoCards.some(card => '#' + card.id === link.hash)) {
      openHash();
    }
  });
  window.addEventListener('hashchange', openHash);
  filterMedia('all');
  openHash();
})();
