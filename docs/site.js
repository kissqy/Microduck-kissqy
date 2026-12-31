/* Shared navigation, same-page language choice and lazy training preview. */
(()=>{'use strict';
 const tutorial=new URLSearchParams(location.search).get('tutorial');
 if(document.body.dataset.sitePage==='0'&&['connect','overview','calibration','imu','control','camera','firmware'].includes(tutorial)){location.replace('build/start.html'+(new URLSearchParams(location.search).get('lang')==='ru'?'?lang=ru':'')+'#'+tutorial);return;}
 const pageNumber = document.body.dataset.sitePage;
 const homeLink = pageNumber === '0' ? './' : '../';
 const addLink = (parent, href, label, english, after) => {
  if (!parent || Array.from(parent.querySelectorAll('a')).some(link => link.getAttribute('href') === href)) return;
  const link = document.createElement('a');
  link.className = 'btn';
  link.href = href;
  link.textContent = label;
  link.dataset.en = english;
  if (after) after.after(link);
  else parent.append(link);
 };
 const addExploreClip = parent => addLink(parent, homeLink + '#free-exploration', '自由探索实机片段', 'Free exploration clip');
 const addLaserClip = parent => addLink(parent, homeLink + '#laser-tracking', '激光追踪实机视频', 'Laser tracking video');
 if (pageNumber === '0') {
  const bilibili = document.querySelector('main > .actions a.demo-video-link');
  if (bilibili) addLink(bilibili.parentElement, 'build/face.html', 'M4 补光鸭脸专题', 'M4 face board and fill light', bilibili);
 } else if (document.getElementById('control') && document.getElementById('camera')) {
  const controls = document.querySelector('#control .demo-video-link')?.parentElement;
  addExploreClip(controls);
  addLaserClip(controls);
  const camera = document.getElementById('camera');
  let actions = camera.querySelector('.actions');
  if (!actions) {
   actions = document.createElement('div');
   actions.className = 'actions';
   camera.append(actions);
  }
  addLaserClip(actions);
 } else if (pageNumber === '5') {
  addExploreClip(document.querySelector('#board .demo-video-link')?.parentElement);
 }
 const originals=new WeakMap();
 const summaries=[
  'Follow the four chapters: buy the parts, assemble and wire the robot, flash and calibrate it, then optionally train new movements. The printing pack, real robot gallery and community are all on this homepage.',
  'The main checklist includes HAT, IMU, HUB and the battery adapter, plus the remaining robot parts. Prices and checkboxes use the existing shared price data. Open “Hand soldering” beside the boards for the full PCB, component and tool list.',
  'Set servo IDs and centre each servo before fitting brackets. Follow the photos for the legs, torso, battery cradle, head and neck. Use the 3D model for orientation and the wiring guide to check connectors.',
  'Download the latest released console, flash the R3 image if needed, join the setup hotspot, set Wi-Fi and your radxa system password, then connect over SSH. Check each servo and the IMU before HOME and walking. Gamepad pairing, phone access, AI, camera, updates and troubleshooting follow on this page.',
  'Real training uses the local training studio with a compatible NVIDIA GPU and Linux or WSL2. Prepare the environment, select a course, inspect metrics and logs, evaluate in simulation, then export and validate on the robot. The embedded preview uses simulated data only.',
  'Choose the four M4 head parts from plates 1, 2 and 8 in the complete print set, then follow the board installation and wiring guide.'
 ];
 const labels={'成品板':'Assembled boards','电子与供电':'Electronics and power','轴承':'Bearings','螺丝与紧固件':'Screws and fasteners','线材与连接件':'Wires and connectors','整机零件一览':'Parts overview','手工焊':'Hand soldering','完成标准':'Completion check','实体手柄配对':'Physical gamepad pairing','关节标定：一颗一颗核对':'Calibrate each joint','IMU 与 3D 姿态核对':'Verify the IMU and 3D pose','HOME、保持与行走':'HOME, standing and walking','常用手柄按键':'Gamepad controls','升级固件与结束使用':'Firmware updates and shutdown','遇到问题，从现象找入口':'Troubleshooting','打开鸭子的头部视野':'Open the camera view','先读懂这几个区域':'Understand the console','把查到的 IP 填进中控':'Connect over SSH','下载并刷入配套系统镜像':'Flash the R3 system image','鸭子全套打印件 · 缝合怪版':'Complete FrankenDuck printing pack'};
 document.querySelectorAll('h2,h3,a.self-solder-link').forEach(el=>{const en=labels[el.textContent.trim()];if(en&&!el.children.length&&!el.dataset.en)el.dataset.en=en;});
 let language='zh';try{language=new URLSearchParams(location.search).get('lang')||localStorage.getItem('microduck-site-language')||'zh';}catch{}
 const summary=document.createElement('aside');summary.className='translated-summary';summary.hidden=true;
 const summaryTitle=document.createElement('h2');summaryTitle.textContent='Quick guide';
 const guideSummaries = {
  roller: 'Keep the ankle servos in place. Fit the bearings, mount the wheels and check that all four turn freely before switching to roller mode.',
  model: 'Rotate the model or use the orange button to separate the printed parts. Select a joint or board to inspect its position. No robot connection is required.',
  wiring: 'Choose the single-servo diagram for numbering. Use the hardware test diagram to check the boards and audio. Disconnect power before changing connections and verify pin labels at both ends.'
 };
 const summaryText=document.createElement('p');
 summaryText.textContent=guideSummaries[document.body.dataset.buildGuide] || summaries[Number(pageNumber)||0];
 summary.append(summaryTitle,summaryText);
 document.querySelector('.face-hero, .page-head')?.after(summary);
 const selector = document.querySelector('[data-language-toggle]');
 const guide = document.createElement('a');
 guide.href = homeLink+'guides/ru.html';
 guide.textContent = 'Пошаговая инструкция на русском →';
 const section = document.body.dataset.buildGuide || ['home','shopping','assembly','start','advanced','face'][Number(pageNumber)];
 const englishSummary=summaryText.textContent;
 let resetRussian, request=0;
 async function applyLanguage(next,changeUrl=false) {
  const id=++request;
  next=['en','ru'].includes(next)?next:'zh';
  selector.value=next;
  let startRussian;
  if(next==='ru'){
   try{
    const module=await import('./i18n/russian.js?v=20261225-roller');
    startRussian=await module.prepareRussian(section);
   }catch(error){
    if(id!==request)return;
    console.warn('Unable to load Russian translation',error);
    next='en';
    selector.value=next;
   }
  }
  if(id!==request)return;
  resetRussian?.();
  resetRussian=null;
  language=next;
  document.documentElement.lang=language==='zh'?'zh-CN':language;
  for(const el of document.querySelectorAll('[data-en]')){
   if(!originals.has(el))originals.set(el,[...el.childNodes]);
   if(language==='en')el.textContent=el.dataset.en;
   else if(el.childNodes[0]!==originals.get(el)[0])el.replaceChildren(...originals.get(el));
  }
  summary.hidden=language==='zh';
  summaryTitle.textContent=language==='ru'?'Кратко о разделе':'Quick guide';
  summaryText.textContent=englishSummary;
  if(language==='ru'){
   summary.append(guide);
   resetRussian=startRussian();
  }else guide.remove();
  if(changeUrl){
   const url=new URL(location.href);
   url.searchParams.set('lang',language);
   history.replaceState(history.state,'',url);
  }
  try{localStorage.setItem('microduck-site-language',language);}catch{}
 }
 selector.addEventListener('change',()=>applyLanguage(selector.value,true));
 applyLanguage(language);
 const training=document.getElementById('training-console');
 function loadTraining(){const frame=document.getElementById('training-demo'),template=document.getElementById('training-demo-source');if(training?.open&&frame&&template&&!frame.hasAttribute('srcdoc'))frame.srcdoc=template.content.textContent;}
 training?.addEventListener('toggle',loadTraining);
 const anchorHeader=document.querySelector('.site-header');
 let activeTarget=null,alignmentFrame=0;
 function queueTargetAlignment(){
  if(!activeTarget||alignmentFrame)return;
  alignmentFrame=requestAnimationFrame(()=>{
   alignmentFrame=0;
   if(!activeTarget?.isConnected)return;
   const offset=parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop)||0;
   if(Math.abs(activeTarget.getBoundingClientRect().top-offset)>1)activeTarget.scrollIntoView({block:'start',behavior:'auto'});
  });
 }
 function updateAnchorOffset(){
  const height=anchorHeader?.getBoundingClientRect().height||0;
  document.documentElement.style.setProperty('--site-anchor-offset',Math.ceil(height+12)+'px');
  queueTargetAlignment();
 }
 function releaseTargetAlignment(){
  activeTarget=null;
  if(alignmentFrame)cancelAnimationFrame(alignmentFrame);
  alignmentFrame=0;
 }
 function openTarget(){
  releaseTargetAlignment();
  let id;try{id=decodeURIComponent(location.hash.slice(1));}catch{return;}
  if(!id)return;const target=document.getElementById(id);if(!target)return;
  activeTarget=target;
  let current=target;while(current){if(current.tagName==='DETAILS')current.open=true;current=current.parentElement;}
  loadTraining();updateAnchorOffset();queueTargetAlignment();
 }
 updateAnchorOffset();
 // Correct late layout changes while following a link, and yield as soon as the user takes over.
 if(typeof ResizeObserver==='function'){
  const headerObserver=new ResizeObserver(updateAnchorOffset);
  if(anchorHeader)headerObserver.observe(anchorHeader);
  const contentObserver=new ResizeObserver(queueTargetAlignment);
  const content=document.querySelector('main.wrap');if(content)contentObserver.observe(content);
 }
 window.addEventListener('resize',updateAnchorOffset);
 window.addEventListener('load',queueTargetAlignment,{once:true});
 document.addEventListener('load',event=>{if(event.target.tagName==='IMG')queueTargetAlignment();},true);
 document.addEventListener('toggle',queueTargetAlignment,true);
 document.fonts?.ready.then(queueTargetAlignment);
 window.addEventListener('wheel',releaseTargetAlignment,{passive:true});
 window.addEventListener('touchstart',releaseTargetAlignment,{passive:true});
 document.addEventListener('pointerdown',releaseTargetAlignment,true);
 document.addEventListener('keydown',event=>{if(['ArrowUp','ArrowDown','PageUp','PageDown','Home','End',' '].includes(event.key))releaseTargetAlignment();});
 window.addEventListener('hashchange',openTarget);openTarget();
 document.addEventListener('click',event=>{const link=event.target.closest('a[href^="#"]');if(link&&link.hash===location.hash)openTarget();});
})();

/* Optional 2027 appearance for the site and build chapters. All documents
   keep their own URLs, static content, language tools and navigation. */
(() => {
  'use strict';
  const html = document.documentElement;
  const tools = document.querySelector('.site-header .header-tools');
  const src = document.currentScript?.src;
  if (!src || !tools || tools.querySelector('.skin-switch')) return;
  const storageKey = 'microduck-site-skin-2027';
  const css = document.createElement('link');
  css.rel = 'stylesheet';
  css.href = new URL('newyear-2027.css', src).href;
  css.onload = install;
  document.head.append(css);

  function install() {
    const strings = {
      zh: ['切换皮肤','普通','新年','祝所有鸭友　2027年','羊羊得意　要咩有咩','','放大新年横幅','关闭'],
      en: ['Theme','Classic','New Year','To our Microduck friends','Happy 2027!','May all your wishes come true!','Enlarge New Year banner','Close'],
      ru: ['Тема','Обычная','Новый год','Друзья Microduck!','С Новым 2027 годом!','Пусть сбудутся все желания!','Увеличить открытку','Закрыть']
    };
    const home = document.body.dataset.sitePage === '0';
    const meta = document.querySelector('meta[name="theme-color"]');
    const themeColor = meta?.content;
    const node = (tag, className, parent) => {
      const el = document.createElement(tag);
      el.className = className;
      if (parent) parent.append(el);
      return el;
    };
    const group = node('div','skin-switch',tools);
    group.setAttribute('role','group');
    group.setAttribute('translate','no');
    group.setAttribute('data-nosnippet','');
    const icons = ["<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\"><circle cx=\"10\" cy=\"10\" r=\"7.8\"/><path d=\"M10 2.2a7.8 7.8 0 000 15.6Z\" fill=\"currentColor\"/></svg>","<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\"><rect x=\"2\" y=\"4\" width=\"16\" height=\"10.5\" rx=\"5.2\"/><ellipse cx=\"10\" cy=\"9\" rx=\"3.8\" ry=\"5\"/><path d=\"M7 2h6m-6 14.5h6M10 17v2\"/></svg>"];
    const choices = ['classic','newyear'].map((key,i) => {
      const btn = node('button','',group);
      btn.type = 'button';
      btn.dataset.skin = key;
      btn.innerHTML = icons[i] + '<span></span>';
      btn.onclick = () => {
        if (html.dataset.skin === key) return;
        const anchor = Array.from(document.querySelectorAll('main section[id], main .purchase-group, main .chapter'))
          .find(el => el.getBoundingClientRect().bottom > 140 && el.getBoundingClientRect().top < innerHeight);
        const top = anchor?.getBoundingClientRect().top;
        apply(key);
        try { localStorage.setItem(storageKey,key); } catch {}
        if (scrollY > 120 && anchor) window.scrollBy(0,anchor.getBoundingClientRect().top - top);
      };
      return btn;
    });

    const brand = document.querySelector('.site-header .brand');
    if (brand) brand.insertAdjacentHTML('afterbegin', '<svg class="ny-logo" aria-hidden="true" fill="none" viewBox="0 0 48 48"><path d="M3 26V21a21 19 0 0142 0v8H3Z" fill="#ffe2a0"></path><path d="M2 29h44l-4 6H6Z" fill="#ff9d35"></path><path d="M8 38h32l-5 5H13Z" fill="#f9c961"></path><circle cx="22" cy="17.5" fill="#d33717" r="9"></circle><circle cx="22" cy="17.5" fill="#510604" r="5.5"></circle><circle cx="20" cy="15" fill="#fff" r="1.9"></circle><rect fill="#571005" height="4" rx="2" width="7" x="33" y="16"></rect></svg>');
    document.querySelectorAll('.project-cards .project-notice__heading').forEach((heading,i) => {
      const label = node('small','ny-caption');
      label.setAttribute('translate','no');
      label.setAttribute('aria-hidden','true');
      label.setAttribute('data-nosnippet','');
      label.innerHTML = ["<svg aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"1.8\" viewBox=\"0 0 24 24\"><path d=\"M7 5h10q2 0 2 2v10q0 2-2 2H7q-2 0-2-2V7q0-2 2-2M9 9h6v6H9zM9 2v3m6-3v3M9 19v3m6-3v3M2 9h3m-3 6h3m14-6h3m-3 6h3\"></path></svg><span></span>","<svg aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"1.8\" viewBox=\"0 0 24 24\"><path d=\"M12 2 3 6v6c1 6 4 8 9 10 5-2 8-4 9-10V6zM8 12l3 3 5-6\"></path></svg><span></span>"][i] || '';
      heading.prepend(label);
    });
    const captions = Array.from(document.querySelectorAll('.ny-caption'));
    const main = document.querySelector('main.wrap');
    let banner, pair, zoom;
    if (home && main) {
      banner = node('button','banner');
      banner.type = 'button';
      banner.setAttribute('translate','no');
      banner.setAttribute('data-nosnippet','');
      banner.setAttribute('aria-haspopup','dialog');
      banner.innerHTML = '<span class="greeting"><small></small><strong></strong><em></em></span>';
      pair = node('img','pair',banner);
      pair.alt = '';
      pair.width = 342;
      pair.height = 228;
      main.prepend(banner);
      banner.onclick = () => {
        const labels = locale();
        if (!zoom) {
          zoom = node('dialog','',document.body);
          zoom.id = 'banner-zoom';
          zoom.setAttribute('data-nosnippet','');
          zoom.onclick = () => zoom.close();
        }
        const close = node('button','');
        close.type = 'button';
        close.textContent = '×';
        close.setAttribute('aria-label',labels[7]);
        const copy = banner.cloneNode(true);
        copy.classList.add('poster-art');
        copy.removeAttribute('aria-haspopup');
        copy.setAttribute('aria-label',labels[7]);
        zoom.setAttribute('aria-label',labels.slice(3,6).filter(Boolean).join(' · '));
        zoom.replaceChildren(close,copy);
        zoom.showModal();
      };
    }
    function locale() {
      return strings[html.lang.split('-')[0]] || strings.zh;
    }
    function translate() {
      const labels = locale();
      group.setAttribute('aria-label',labels[0]);
      choices.forEach((b,i) => { b.lastElementChild.textContent = labels[i+1]; });
      const names = labels === strings.zh ? ['HARDWARE · 硬件','MODEL · 模型'] :
        labels === strings.ru ? ['ПЛАТЫ','МОДЕЛИ'] : ['HARDWARE','MODELS'];
      captions.forEach((el,i) => { el.querySelector('span').textContent = names[i]; });
      if (!banner) return;
      banner.querySelector('small').textContent = labels[3];
      banner.querySelector('strong').textContent = labels[4];
      banner.querySelector('em').textContent = labels[5];
      banner.setAttribute('aria-label',[labels[6],...labels.slice(3,6)].filter(Boolean).join(' · '));
    }
    function apply(value) {
      const skin = value === 'classic' ? 'classic' : 'newyear';
      html.dataset.skin = skin;
      choices.forEach(b => b.setAttribute('aria-pressed',String(b.dataset.skin === skin)));
      if (meta) meta.content = skin === 'newyear' ? '#21171a' : themeColor;
      if (pair && skin === 'newyear' && !pair.hasAttribute('src')) pair.src = new URL('newyear-2027-pair.svg', src).href;
    }
    let preference;
    try { preference = localStorage.getItem(storageKey); } catch {}
    translate();
    apply(preference);
    new MutationObserver(translate).observe(html, {attributes:true, attributeFilter:['lang']});
    window.addEventListener('storage',e => { if(e.key === storageKey) apply(e.newValue); });
    window.addEventListener('pageshow',e => {
      if (e.persisted) { try { apply(localStorage.getItem(storageKey)); } catch {} }
    });
  }
})();
