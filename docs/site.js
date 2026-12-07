/* Shared navigation, same-page language choice and lazy training preview. */
(()=>{'use strict';
 const tutorial=new URLSearchParams(location.search).get('tutorial');
 if(document.body.dataset.sitePage==='0'&&['connect','overview','calibration','imu','control','camera','firmware'].includes(tutorial)){location.replace('build/start.html#'+tutorial);return;}
 // Add the face guide to pages served by both the current and earlier guide templates.
 const buildLink = document.querySelector('.route-nav a[href$="advanced.html"]');
 if (buildLink) {
  const facePath = buildLink.getAttribute('href').replace(/advanced\.html$/, 'face.html');
  const makeFaceLink = (suffix, label, english) => {
   const link = document.createElement('a');
   link.href = facePath + suffix;
   link.textContent = label;
   link.dataset.en = english;
   return link;
  };
  const nav = buildLink.closest('nav');
  if (!nav.querySelector('a[href$="face.html"]')) {
   nav.setAttribute('aria-label', '主导航');
   buildLink.after(makeFaceLink('', '05 鸭脸集成板', '05 Face board'));
  }
  const fullPack = document.querySelector('.actions a[href$="Microduck-Print-FrankenDuck-20261120.rar"]');
  if (fullPack && !fullPack.parentElement.querySelector('a[href$="face.html#print"]')) {
   const printLink = makeFaceLink('#print', 'M4 补光鸭脸打印包与摆盘', 'M4 face print files and plate layout');
   printLink.className = 'btn';
   fullPack.after(printLink);
  }
 }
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
  const printing = document.getElementById('printing');
  const facePrint = printing?.querySelector('a[href$="face.html#print"]');
  if (facePrint) addLink(facePrint.parentElement, 'https://makerworld.com.cn/zh/models/3415902-ledya-lian-ji-cheng-tou-gai-da-yin-mo-xing#profileId-4046694', 'MakerWorld 鸭脸打印配置 ↗', 'M4 face print profile on MakerWorld ↗', facePrint);
  const footer = document.querySelector('main > .site-footer');
  if (printing && footer) footer.before(printing);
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
  'Use the 3D viewer first. Number unknown servos one at a time, centre them before attaching the frame, then assemble the legs, body and head. Both external-supply and battery wiring photos are included for numbering and hardware tests. Left and right refer to the robot itself.',
  'Download the latest released console, flash the R3 image if needed, join the setup hotspot, set Wi-Fi and your radxa system password, then connect over SSH. Check each servo and the IMU before HOME and walking. Gamepad pairing, phone access, AI, camera, updates and troubleshooting follow on this page.',
  'Real training uses the local training studio with a compatible NVIDIA GPU and Linux or WSL2. Prepare the environment, select a course, inspect metrics and logs, evaluate in simulation, then export and validate on the robot. The embedded preview uses simulated data only.',
  'Download the M4 face print files and plate layout, check the fill light, ToF window and head shell parts, and follow the installation guide.'
 ];
 const labels={'成品板':'Assembled boards','电子与供电':'Electronics and power','轴承':'Bearings','螺丝与紧固件':'Screws and fasteners','线材与连接件':'Wires and connectors','整机零件一览':'Parts overview','手工焊':'Hand soldering','完成标准':'Completion check','实体手柄配对':'Physical gamepad pairing','关节标定：一颗一颗核对':'Calibrate each joint','IMU 与 3D 姿态核对':'Verify the IMU and 3D pose','HOME、保持与行走':'HOME, standing and walking','常用手柄按键':'Gamepad controls','升级固件与结束使用':'Firmware updates and shutdown','遇到问题，从现象找入口':'Troubleshooting','打开鸭子的头部视野':'Open the camera view','先读懂这几个区域':'Understand the console','把查到的 IP 填进中控':'Connect over SSH','下载并刷入配套系统镜像':'Flash the R3 system image','鸭子全套打印件 · 缝合怪版':'Complete FrankenDuck printing pack'};
 document.querySelectorAll('h2,h3,a.self-solder-link').forEach(el=>{const en=labels[el.textContent.trim()];if(en&&!el.children.length&&!el.dataset.en)el.dataset.en=en;});
 let language='zh';try{language=new URLSearchParams(location.search).get('lang')||localStorage.getItem('microduck-site-language')||'zh';}catch{}
 const summary=document.createElement('aside');summary.className='translated-summary';summary.hidden=true;
 const summaryTitle=document.createElement('h2');summaryTitle.textContent='Quick guide';
 const summaryText=document.createElement('p');summaryText.textContent=summaries[Number(document.body.dataset.sitePage)||0];summary.append(summaryTitle,summaryText);
 document.querySelector('.page-head')?.after(summary);
 function applyLanguage(next){
  language=next==='en'?'en':'zh';document.documentElement.lang=language==='en'?'en':'zh-CN';
  document.querySelectorAll('[data-en]').forEach(el=>{if(!originals.has(el))originals.set(el,el.textContent);el.textContent=language==='en'?el.dataset.en:originals.get(el);});
  summary.hidden=language!=='en';
  const button=document.querySelector('[data-language-toggle]');if(button){button.textContent=language==='en'?'中文':'English';button.setAttribute('aria-label',language==='en'?'切换中文':'Switch to English');}
  try{localStorage.setItem('microduck-site-language',language);}catch{}
 }
 document.querySelector('[data-language-toggle]')?.addEventListener('click',()=>{applyLanguage(language==='en'?'zh':'en');const url=new URL(location.href);url.searchParams.set('lang',language);history.replaceState(null,'',url);});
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
