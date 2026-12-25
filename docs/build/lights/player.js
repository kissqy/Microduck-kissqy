'use strict';

const $=id=>document.getElementById(id);

const lamps=[[1.25,23.8,-4.2,23.8],[1.45,18.8,-4.2,18.8],[1.45,13.8,-4.2,13.8],[18.5,1.95,25.3,1.95],[67.75,24.5,73.25,24.5],[67.75,19.5,73.25,19.5],[13.5,6,5.8,6]].map(([x,y,a,b],i)=>{
  const node=(type,u,v)=>{
    const el=document.createElement('span');el.className=type;
    el.style.left=(u+7.5)/84*100+'%';el.style.top=(v+3.5)/41*100+'%';
    $('board').append(el);return el;
  };
  const el=node(i===6?'led main':'led',x,y);el.append(document.createElement('i'));
  node('pin',a,b).textContent='D'+(i+1);
  return el;
});
// Audio loads on play. The silent mode uses the original precomputed beat frames.
const media=$('media');
const stamp=s=>String(Math.floor(s/60)).padStart(2,'0')+':'+String(Math.floor(s)%60).padStart(2,'0');
let music=true, active=0, playing=false, single=false, rate=1, savedVolume=.60;
let painted=null;
let frames=[],fps=50,cursor=0,anchor=0,raf=0,shown=-1,cols=[],epoch=0;
const tabs=Array.from({length:3},(_,i)=>{
  const button=document.createElement('button');
  button.type='button';
  button.innerHTML='<span class="track-mark" aria-hidden="true"><i></i><i></i><i></i></span><span></span>';
  button.onclick=()=>{
    if(i===active && music && !playing){start();return}
    if(i!==active)choose(i,music||playing);
  };
  $('tabs').append(button);
  return button;
});
const tracks=()=>music?demo.music:demo.sim;
const translations={
  "Microduck · M4 脸板律动试听": ["Microduck · M4 light show preview", "Microduck · Предпросмотр подсветки M4"],
  "M4 脸板律动": ["M4 light show", "Подсветка M4"],
  "预览模式": ["Preview mode", "Режим просмотра"],
  "音乐试听": ["Music", "Музыка"],
  "模拟节拍": ["Beats", "Ритмы"],
  "选择试听音乐": ["Choose a track", "Выберите трек"],
  "选择模拟节拍": ["Choose a beat", "Выберите ритм"],
  "灯光播放器": ["Light show player", "Плеер подсветки"],
  "脸板俯视示意图，左侧 D1 至 D3，上方 D4、D7，右侧 D5、D6。": ["Face board from above. D1–D3 on the left, D4 and D7 at the top, D5 and D6 on the right.", "Вид платы сверху. Слева D1–D3, вверху D4 и D7, справа D5 и D6."],
  "霓虹重拍": ["Neon Beat", "Неон"],
  "像素跳跳": ["Pixel Hop", "Пиксели"],
  "落日放克": ["Dusk Funk", "Закат"],
  "低频电音": ["Bass EDM", "Электро"],
  "街机舞曲": ["Arcade", "Аркада"],
  "律动放克": ["Funk", "Фанк"],
  "低频重拍": ["Bass hits", "Бас"],
  "高频跳色": ["Treble", "Верхи"],
  "演唱起伏": ["Vocals", "Вокал"],
  "准备": ["Ready", "Готово"],
  "单向拖尾": ["Light trail", "След"],
  "反向双追光": ["Twin chase", "Две волны"],
  "向外炸开": ["Burst", "Всплеск"],
  "向心汇聚": ["Converge", "К центру"],
  "播放": ["Play", "Пуск"],
  "暂停": ["Pause", "Пауза"],
  "慢放 ½×": ["Slow ½×", "½×"],
  "预览进度": ["Playback position", "Позиция воспроизведения"],
  "静音": ["Mute", "Выключить звук"],
  "取消静音": ["Unmute", "Включить звук"],
  "音量": ["Volume", "Громкость"],
  "连播": ["All", "Все"],
  "单曲": ["One", "Один"],
  "单曲循环": ["Repeat one track", "Повторять один трек"],
  "列表连播，点击切换为单曲循环": ["Playing all tracks. Switch to repeat one.", "Играют все треки. Нажмите, чтобы повторять один."],
  "单曲循环，点击切换为列表连播": ["Repeating one track. Switch to play all.", "Повторяется один трек. Нажмите, чтобы играть все."],
  "含闪动效果，可暂停后拖动进度查看。": ["Flashing lights. Pause and drag to inspect.", "Свет мигает. На паузе двигайте ползунок."],
  "待播放": ["Ready", "Готово"],
  "单曲循环中": ["On repeat", "Повтор"],
  "列表连播中": ["Playlist", "Все треки"],
  "模拟播放中": ["Beats on", "Ритм"],
  "已暂停": ["Paused", "Пауза"],
  "请点播放继续": ["Press Play to resume", "Нажмите «Пуск»"],
  "播放失败，请用浏览器打开": ["Playback failed. Open in a browser.", "Сбой. Откройте в браузере."],
  "无法播放，请用浏览器打开": ["Can't play. Open in a browser.", "Не играет. Откройте в браузере."],
  "试听": ["Preview", "Слушать"],
  "帧": ["Frame", "Кадр"]
};
// On the face board page, follow the site language without restarting a track.
const embedded=window.frameElement;
const host=embedded?.ownerDocument.documentElement;
const video=embedded?.closest('#fill')?.querySelector('#singing-demo video');
if(embedded)document.documentElement.classList.add('embedded');
let language='zh', lastStatus='待播放';
function t(key){
  return language==='zh'?key:translations[key]?.[language==='en'?0:1]??key;
}
function frameLabel(mark,n){
  const label=language==='zh'?'第 '+(n+1)+' 帧':t('帧')+' '+(n+1);
  return mark+' · '+label;
}
function trackLabels(){
  const items=tracks();
  $('tabs').setAttribute('aria-label',t(music?'选择试听音乐':'选择模拟节拍'));
  tabs.forEach((button,k)=>{
    const name=t(items[k].name);
    button.lastElementChild.textContent=name;
    button.title=music?t('试听')+' '+name:name;
  });
  $('trackInfo').querySelector('b').textContent=t(music?items[active].genre:'模拟节拍');
}
function loopLabel(){
  $('loopLabel').textContent=t(single?'单曲':'连播');
  $('loop').title=t(single?'单曲循环，点击切换为列表连播':'列表连播，点击切换为单曲循环');
}
const fixedLabels=[];
for(const el of document.querySelectorAll('title, h1, #real, #sim, #slow, footer > span:first-child')){
  const text=el.lastChild;
  const key=text.nodeValue;
  fixedLabels.push(()=>{text.nodeValue=t(key)});
}
for(const el of document.querySelectorAll('[aria-label]')){
  const key=el.getAttribute('aria-label');
  fixedLabels.push(()=>el.setAttribute('aria-label',t(key)));
}
function localize(){
  let lang=host?.lang||new URLSearchParams(location.search).get('lang');
  if(!lang)try{lang=localStorage.getItem('microduck-site-language')}catch{}
  language=['en','ru'].includes(lang)?lang:'zh';
  document.documentElement.lang=language==='zh'?'zh-CN':language;
  if(embedded)embedded.title=t('Microduck · M4 脸板律动试听');
  fixedLabels.forEach(apply=>apply());
  trackLabels();
  loopLabel();
  volumeUI();
  $('action').textContent=t(playing?'暂停':'播放');
  $('state').textContent=t(lastStatus);
  $('mode').textContent=t(painted.mode);
  $('seek').setAttribute('aria-valuetext',frameLabel($('elapsed').textContent,Number($('seek').value)));
  size();
}

function status(label,err=false){
  lastStatus=label;
  $('state').textContent=t(label);
  $('state').dataset.error=String(err);
}
function flag(value){
  playing=value;
  document.body.classList.toggle('running',playing);
  $('action').textContent=t(value?'暂停':'播放');
  $('play').setAttribute('aria-pressed',String(value));
  status(value?(music?(single?'单曲循环中':'列表连播中'):'模拟播放中'):'已暂停');
}
function size(){
  const el=$('peaks'),w=el.clientWidth,h=el.clientHeight,dpr=Math.min(2,devicePixelRatio||1);
  el.width=w*dpr;el.height=h*dpr;
  const count=Math.max(1,Math.min(frames.length,Math.floor(w/4)));
  cols=[];
  for(let i=0;i<count;i++){
    let hi=0,attack=false;
    for(let f=Math.floor(i*frames.length/count);f<Math.floor((i+1)*frames.length/count);f++){
      const frame=frames[f];
      attack ||= !!frame.hit;
      if(music)hi=Math.max(hi,frame.amp);
      else for(const led of frame.rgb)hi=Math.max(hi,...led);
    }
    cols.push({hit:attack,h:music ? .07+.93*Math.pow(hi/255,.82) : (attack?1:.13+hi/400)});
  }
  drawPeaks();
}
function drawPeaks(){
  const el=$('peaks'),ctx=el.getContext('2d'),w=el.width,h=el.height,step=w/cols.length;
  ctx.clearRect(0,0,w,h);
  cols.forEach((bar,i)=>{
    ctx.fillStyle=i/cols.length<=cursor/Math.max(1,frames.length-1)?(bar.hit?'#ffd79c':'#e9ad5c'):(bar.hit?'#8ba2ad':'#526674');
    ctx.fillRect(i*step,(1-bar.h)*h/2,step*.58,bar.h*h);
  });
}
function render(poster=false){
  const n=Math.max(0,Math.min(frames.length-1,Math.floor(cursor+.00001)));
  if(n===shown&&!poster)return;
  // Idle cover shows the first lit frame, playback starts at time zero.
  const frame=poster?frames.find(f=>f.rgb.every(rgb=>Math.max(...rgb)>25))||frames[0]:frames[n];
  shown=poster?-1:n;
  lamps.forEach((el,i)=>{
    const color=frame.rgb[i],prior=painted?.rgb[i];
    if(prior&&color[0]===prior[0]&&color[1]===prior[1]&&color[2]===prior[2])return;
    const peak=Math.max(...color);
    el.style.setProperty('--rgb',peak?color.map(x=>Math.round(255*x/peak)).join(','):'0,0,0');
    el.style.setProperty('--int',Math.pow(peak/255,.68));
  });
  if(painted?.mode!==frame.mode)$('mode').textContent=t(frame.mode);
  painted=frame;
  $('seek').value=n;
  const mark=stamp(n/fps);
  if($('elapsed').textContent!==mark)$('elapsed').textContent=mark;
  $('seek').setAttribute('aria-valuetext',frameLabel(mark,n));
  $('ruler').style.setProperty('--position',n/Math.max(1,frames.length-1)*100+'%');
  drawPeaks();
}
function tick(now){
  if(!playing)return;
  if(music)cursor=Math.min(frames.length-1,media.currentTime*fps);
  else cursor=(cursor+Math.max(0,now-anchor)*fps*rate/1000)%frames.length;
  anchor=now;
  render();
  raf=requestAnimationFrame(tick);
}
function stop(){
  epoch++;
  cancelAnimationFrame(raf);
  media.pause();
  flag(false);
}
function start(){
  if(playing)return;
  if(music)video?.pause();
  const mark=++epoch;
  cancelAnimationFrame(raf);
  anchor=performance.now();
  flag(true);
  if(music){
    if(media.ended)media.currentTime=0;
    media.playbackRate=rate;
    const result=media.play();
    if(result)result.catch(error=>{
      if(mark!==epoch)return;
      stop();
      status(error.name==='NotAllowedError'?'请点播放继续':'播放失败，请用浏览器打开',true);
    });
  }
  raf=requestAnimationFrame(tick);
}
function choose(i,playNow){
  stop();
  active=i;
  const items=tracks(),track=items[i];
  frames=track.frames;
  fps=music?demo.fps:demo.simFps;
  cursor=0;shown=-1;
  tabs.forEach((b,k)=>b.setAttribute('aria-pressed',String(k===i)));
  trackLabels();
  $('trackInfo').querySelector('small').textContent='0'+(i+1)+' / 03';
  $('seek').max=frames.length-1;
  $('length').textContent=stamp(frames.length/fps);
  if(music){
    media.src=track.audio;
    media.defaultPlaybackRate=media.playbackRate=rate;
    media.loop=single;
  }else{
    media.removeAttribute('src');media.load();
  }
  size();render(true);
  if(playNow)start();else status('待播放');
}
function source(useMusic){
  if(music===useMusic)return;
  music=useMusic;
  document.body.classList.toggle('sim',!music);
  $('real').setAttribute('aria-pressed',String(music));
  $('sim').setAttribute('aria-pressed',String(!music));
  $('volumeBox').hidden=$('loop').hidden=!music;
  choose(0,false);
}
media.addEventListener('ended',()=>{
  if(music&&playing&&media.ended)choose(single?active:(active+1)%tracks().length,true);
});
media.addEventListener('pause',()=>{
  if(music&&playing&&media.paused&&!media.ended&&media.readyState>0)stop();
});
media.addEventListener('error',()=>{
  if(!music||!media.error)return;
  stop();status('无法播放，请用浏览器打开',true);
});
$('real').onclick=()=>source(true);
$('sim').onclick=()=>source(false);
$('play').onclick=()=>playing?stop():start();
$('loop').onclick=()=>{
  single=!single;media.loop=single;
  $('loop').setAttribute('aria-pressed',String(single));
  loopLabel();
  if(playing)flag(true);
};
$('slow').onclick=()=>{
  rate=rate===1 ? .5 : 1;
  media.defaultPlaybackRate=media.playbackRate=rate;
  $('slow').setAttribute('aria-pressed',String(rate===.5));
};
$('seek').oninput=()=>{
  cursor=Number($('seek').value);
  if(music)media.currentTime=cursor/fps;
  anchor=performance.now();render();
};
function volumeUI(){
  const muted=media.muted||media.volume===0;
  const percent=muted?0:Math.round(media.volume*100);
  $('volume').value=percent;
  $('volume').style.setProperty('--vol',percent+'%');
  $('mute').setAttribute('aria-pressed',String(muted));
  $('mute').title=t(muted?'取消静音':'静音');
  $('mute').setAttribute('aria-label',$('mute').title);
}
$('volume').oninput=e=>{
  const v=Number(e.target.value)/100;
  if(v>0)savedVolume=v;
  media.volume=v;media.muted=v===0;
  volumeUI();
};
$('mute').onclick=()=>{
  const unmute=media.muted||media.volume===0;
  if(unmute&&media.volume===0)media.volume=savedVolume;
  media.muted=!unmute;volumeUI();
};
media.volume=savedVolume;
if(Math.abs(media.volume-savedVolume)>.02)$('volume').hidden=true;
volumeUI();
document.addEventListener('visibilitychange',()=>{if(document.hidden&&playing)stop()});
window.addEventListener('pagehide',stop);
window.addEventListener('resize',size);
choose(0,false);
localize();
if (embedded) {
  new MutationObserver(localize).observe(host,{attributes:true,attributeFilter:['lang']});
  new ResizeObserver(()=>{
    const height=Math.ceil(document.querySelector('main').getBoundingClientRect().height);
    if(height)embedded.style.height=height+'px';
  }).observe(document.querySelector('main'));
  video?.addEventListener('play',()=>{ if(music&&playing)stop(); });
}
