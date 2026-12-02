import {Camera} from '/camera.js';

const $ = id => document.getElementById(id);
const client = Array.from(crypto.getRandomValues(new Uint8Array(16)), n => n.toString(16).padStart(2,'0')).join('');
const idleAxes = () => ({lx:0,ly:0,rx:0,ry:0,lt:0,rt:0,dx:0,dy:0});
let hello=null;
let page='control', seq=0, ai=null, aiLoading=null, source=null;
let toastTimer=null, lastStatus=null, statusRequest=0;
let catalog=null, catalogKind='actions', catalogRequest=0;
let inputMode=null, modeReplySeq=-1;

function note(node, message='', error=false) {
  node.hidden=!message; node.textContent=message; node.classList.toggle('error',error);
}
function report(message, error=false) {
  note($('notice'), message, error);
  clearTimeout(toastTimer);
  if (message) toastTimer=setTimeout(()=>note($('notice')),error?7000:2800);
}
const speaker=$('speaker-volume'), speakerValue=$('speaker-value');
let volumeBusy=false, volumeKnown=false;
async function syncVolume(value) {
  if(volumeBusy)return;
  volumeBusy=true;
  speaker.disabled=true;
  note($('speaker-message'));
  try {
    const result=value===undefined?await command('get_volume'):await command('set_volume',{volume:value});
    const actual=result.audio?.volume;
    if(!Number.isInteger(actual)||actual<0||actual>100)throw Error('声卡未返回当前音量');
    speaker.value=String(actual);
    speakerValue.textContent=actual+'%';
    volumeKnown=true;
  } catch(err) {
    volumeKnown=false;
    speakerValue.textContent='—';
    note($('speaker-message'),err.message,true);
  } finally {
    speaker.disabled=false;
    volumeBusy=false;
  }
}
speaker.addEventListener('input',()=>{speakerValue.textContent=speaker.value+'%';});
speaker.addEventListener('change',()=>syncVolume(Number(speaker.value)));

function connection(state,label) {
  $('connection').dataset.state=state;
  $('connection').lastElementChild.textContent=label;
}
async function api(path,body,options={}) {
  const method=body===undefined?'GET':'POST';
  let response;
  try {
    response=await fetch(path,{method,credentials:'same-origin',cache:'no-store',
      ...(body===undefined?{}:{headers:{'Content-Type':'application/json'},body:JSON.stringify(body)}),...options});
  } catch (err) { throw new Error('连接 ZERO 失败 · '+err.message); }
  const raw=await response.text();
  let data;
  try {data=raw?JSON.parse(raw):{};} catch {throw new Error('ZERO 返回了无法解析的响应 · HTTP '+response.status);}
  if (!response.ok || data.accepted===false || data.error && !('running' in data) && !('online' in data)) {
    const err=new Error(String(data.reason||data.error||data.message||('HTTP '+response.status)));
    err.status=response.status;err.inputMode=data.input_mode;
    throw err;
  }
  return data;
}

const timeoutSignal = ms => {
  const controller=new AbortController();
  const timer=setTimeout(()=>controller.abort(),ms);
  return {signal:controller.signal,done:()=>clearTimeout(timer)};
};
async function command(action,fields={}) {
  const deadline=timeoutSignal(action==='webpad_state'?1800:12000);
  const order=++seq;
  try {
    const reply=await api('/api/mobile/control',{action,...fields,client,seq:order},{signal:deadline.signal});
    if(reply.input_mode)showInputMode(reply.input_mode,order);
    return reply;
  } catch(err) {
    if(action==='webpad_state')showInputMode(err.inputMode||null,order);
    throw err;
  } finally {deadline.done();}
}
async function release() {
  const order=++seq;
  const reply=await api('/api/mobile/release',{client,seq:order},{keepalive:true});
  if(reply.input_mode)showInputMode(reply.input_mode,order);
  return reply;
}

const shortCall=$('short-call'), longCall=$('long-call');
class Handset {
  axes=idleAxes(); active=false; used=false; button=false; timer=0; epoch=0; flight=false; ready=false; preparing=null;
  playDeadUntil=0;
  get playingDead() {return this.playDeadUntil>performance.now();}
  async prepare() {
    if(this.ready)return;
    if (!this.preparing) {
      this.preparing=command('connect').then(()=>{this.ready=true;}).finally(()=>{this.preparing=null;});
    }
    await this.preparing;
  }
  move() {
    if(this.button || !hello)return;
    if(!Object.values(this.axes).some(x=>x!==0)) { if(this.active) this.stop(false,true);return; }
    if(!this.active) {
      this.active=true; this.epoch++;
      this.tick();
      this.timer=setInterval(()=>this.tick(),100);
    }
  }
  async tick() {
    if(!this.active||this.flight)return;
    this.flight=true;
    const epoch=this.epoch;
    let sendRelease=false;
    try {
      await this.prepare();
      if(epoch!==this.epoch||!this.active||document.hidden)return;
      this.used=true;
      const axes={...this.axes};
      await command('webpad_state',{frame:{axes,buttons:[]}});
      if(epoch===this.epoch && (axes.lx||axes.ly||axes.rx||axes.ry))this.playDeadUntil=0;
      if(epoch===this.epoch && axes.rt) {
        // One acknowledged RT press per tap, even on the first connection.
        this.axes.rt=0;
        this.move();
        sendRelease=this.active;
      } else if(epoch===this.epoch && !this.axes.rt && shortCall.disabled) {
        shortCall.disabled=false;
      }
    } catch(err) {
      if(epoch===this.epoch) {this.ready=false;clearInputs();this.stop();note($('drive-message'),'遥控 · '+err.message,true);}
    } finally {
      this.flight=false;
      if(sendRelease)this.tick();
    }
  }
  stop(quiet=false, neutral=false) {
    const owned=this.used || (!neutral && this.playingDead);
    const epoch=++this.epoch;
    this.active=false;this.button=false;this.used=false;
    if(!neutral)this.playDeadUntil=0;
    clearInterval(this.timer);this.timer=0;this.axes=idleAxes();
    if(!owned){shortCall.disabled=false;return Promise.resolve();}
    // Releasing a trigger can leave ZERO's finite play-dead action running.
    const pending=neutral?command('webpad_state',{frame:{axes:idleAxes(),buttons:[]}}):release();
    return pending.catch(async err=>{
      if(this.epoch!==epoch)return;
      if(!quiet)note($('drive-message'),'释放遥控 · '+err.message,true);
      if(neutral)await release().catch(failure=>note($('drive-message'),'释放遥控 · '+failure.message,true));
    }).finally(()=>{if(this.epoch===epoch)shortCall.disabled=false;});
  }
  async playDead() {
    if(!catalog?.play_dead_local)throw Error('请先更新 ZERO 上的手机中控');
    if(this.button || this.playingDead)throw Error('上一个动作正在执行');
    clearInputs();
    const stopped=this.stop();
    this.button=true;
    this.playDeadUntil=Infinity; // pagehide or explicit stop can cancel before the reply arrives.
    const epoch=this.epoch;
    try {
      await stopped;
      if(epoch!==this.epoch || document.hidden)return false;
      const result=await command('skill',{skill:'play_dead'});
      if(epoch!==this.epoch || document.hidden)return false;
      if(result.play_dead_local!==true)throw Error('ZERO 上的手机中控版本已变化，请刷新页面');
      this.playDeadUntil=performance.now()+result.play_dead_hold_ms;
      return true;
    } catch(err) {
      if(epoch!==this.epoch || document.hidden)return false;
      await this.stop();
      throw err;
    } finally {if(epoch===this.epoch)this.button=false;}
  }
  async tap(name) {
    if(this.button && !(name==='select' && this.playingDead))throw Error('上一个遥控按键还在等待回执');
    clearInputs();
    const stopped=this.stop(false,!this.playingDead);
    this.button=true;
    const epoch=++this.epoch;
    try {
      await stopped;
      await this.prepare();
      if(epoch!==this.epoch||document.hidden)throw Error('页面已离开，操作已取消');
      this.used=true;
      await command('webpad_state',{frame:{axes:idleAxes(),buttons:[name]}});
      if(epoch!==this.epoch||document.hidden)throw Error('页面已离开，操作未确认');
      const idle=await command('webpad_state',{frame:{axes:idleAxes(),buttons:[]}});
      if(epoch===this.epoch)this.used=false;
      return idle;
    } finally {
      if(epoch===this.epoch)await this.stop();
    }
  }
}
const pad=new Handset();
const stick=$('stick'),headStick=$('head-stick');
const sticks=[stick,headStick];
const pointers=new Map(),keys=new Map(sticks.map(el=>[el,new Set()]));
const turns=[...document.querySelectorAll('[data-turn]')];
const holdButtons=[...turns,longCall];

function showInputMode(mode,order) {
  if(order<modeReplySeq)return;
  modeReplySeq=order;
  if(inputMode===mode)return;
  inputMode=mode;
  const head=mode==='head';
  $('drive-title').textContent=head?'头部遥控':mode==='drive'?'行走遥控':'摇杆遥控';
  $('driver').classList.toggle('head-controls',head);
  headStick.hidden=!head;
  turns[0].parentElement.hidden=head;
  for(const label of document.querySelectorAll('.axis-label'))label.hidden=!head;
  stick.setAttribute('aria-label',head?'左摇杆，左右转头、上下俯仰，松手回中':'左摇杆，拖动或用方向键，松手回中');
}
function paintStick(el,x,y) {
  const r=x||y?el.getBoundingClientRect().width*.27:0;
  el.querySelector('.thumb').style.transform='translate('+x*r+'px,'+y*r+'px)';
  el.classList.toggle('held',!!(x||y));
}
function stickAxes(el) {
  const k=keys.get(el);
  let x=Number(k.has('ArrowRight'))-Number(k.has('ArrowLeft'));
  let y=Number(k.has('ArrowDown'))-Number(k.has('ArrowUp'));
  for(const v of pointers.values())if(v.el===el){x=v.x;y=v.y;break;}
  const scale=Math.max(1,Math.hypot(x,y));
  x/=scale;y/=scale;
  paintStick(el,x,y);
  return [x,y];
}
function refreshInputs() {
  [pad.axes.lx,pad.axes.ly]=stickAxes(stick);
  [pad.axes.rx,pad.axes.ry]=stickAxes(headStick);
  if(inputMode!=='head'){
    let turn=0;
    for(const v of pointers.values())turn+=Number(v.el.dataset.turn||0);
    pad.axes.rx=Math.max(-1,Math.min(1,turn));
    pad.axes.ry=0;
  }
  const held=new Set([...pointers.values()].map(v=>v.el));
  for(const b of holdButtons)b.classList.toggle('held',held.has(b));
  pad.axes.lt=held.has(longCall)?1:0;
  pad.move();
}
function clearInputs() {
  pointers.clear();for(const el of sticks){keys.get(el).clear();paintStick(el,0,0);}
  holdButtons.forEach(b=>b.classList.remove('held'));
  shortCall.disabled=false;
}
function pointerPosition(el,e) {
  if(!sticks.includes(el))return {el};
  const box=el.getBoundingClientRect();
  return {el,x:(e.clientX-box.left-box.width/2)/(box.width*.4),y:(e.clientY-box.top-box.height/2)/(box.height*.4)};
}
for (const el of [...sticks,...holdButtons]) {
  el.addEventListener('pointerdown',e=>{
    if(e.button!==0 || !hello || pad.button)return;
    if([...pointers.values()].some(v=>v.el===el))return;
    e.preventDefault();el.setPointerCapture(e.pointerId);
    note($('drive-message'));pointers.set(e.pointerId,pointerPosition(el,e));refreshInputs();
  });
  if(sticks.includes(el))el.addEventListener('pointermove',e=>{
    if(pointers.get(e.pointerId)?.el===el) {pointers.set(e.pointerId,pointerPosition(el,e));refreshInputs();}
  });
  for(const type of ['pointerup','pointercancel','lostpointercapture'])el.addEventListener(type,e=>{
    if(pointers.delete(e.pointerId))refreshInputs();
  });
  el.addEventListener('contextmenu',e=>e.preventDefault());
}
for(const el of sticks){
  const held=keys.get(el);
  el.addEventListener('keydown',e=>{
    if(!pad.button && ['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(e.key)){e.preventDefault();held.add(e.key);refreshInputs();}
  });
  el.addEventListener('keyup',e=>{if(held.delete(e.key)){e.preventDefault();refreshInputs();}});
  el.addEventListener('blur',()=>{if(held.size){held.clear();refreshInputs();}});
}
for(const el of holdButtons){
  el.addEventListener('keydown',e=>{
    if(!hello||pad.button||![' ','Enter'].includes(e.key))return;
    e.preventDefault();
    if(!e.repeat){pointers.set(el,{el});refreshInputs();}
  });
  el.addEventListener('keyup',e=>{if(pointers.delete(el)){e.preventDefault();refreshInputs();}});
  el.addEventListener('blur',()=>{if(pointers.delete(el))refreshInputs();});
}
shortCall.addEventListener('click',()=>{
  if(!hello||pad.button||shortCall.disabled)return;
  note($('drive-message'));
  shortCall.disabled=true;
  pad.axes.rt=1;
  pad.move();
});
for(const button of document.querySelectorAll('[data-tap]'))button.addEventListener('click',async()=>{
  try {
    const name=button.dataset.tap;
    const reply=await pad.tap(name);
    const label={drive:'行走',head:'头部'}[reply.input_mode];
    note($('drive-message'),name==='y'?(label?'当前遥控 · '+label:'切换指令已接收'):name==='start'?'HOME / 保持指令已发送':'卸力指令已发送');
  }
  catch(err) {note($('drive-message'),button.textContent+' · '+err.message,true);}
});

let filming=false;
const camera=new Camera($('camera'),(state,message)=>{
  filming=state==='live'||state==='connecting';
  $('camera-toggle').lastElementChild.textContent=state==='connecting'?'取消连接':state==='live'?'关闭视频':'打开视频';
  $('camera-card').classList.toggle('on',state==='live');
  $('camera-stats').textContent='';
  note($('camera-message'),state==='idle'||state==='live'?'':message,state==='error');
},stats=>{
  $('camera-stats').textContent=Number.isFinite(stats.fps)?Math.round(stats.fps)+' FPS':'';
});
$('camera-toggle').onclick=()=>{
  if(filming){camera.disconnect();return;}
  try {
    if(location.protocol==='https:')throw Error('当前视频服务使用局域网 WS 信令，请用鸭子的局域网 HTTP 地址打开。');
    if(!window.RTCPeerConnection)throw Error('当前浏览器无法建立 WebRTC 视频连接，请用系统浏览器打开。');
    camera.connect(location.hostname,8443);
  } catch(err){note($('camera-message'),'视频连接 · '+err.message,true);}
};

const labels={roller_stand:'滑轮站立',sit_toggle:'坐下 / 站起',ground_pick:'低头捡取',roulade:'前滚翻',kick_left:'左脚踢球',kick_right:'右脚踢球',play_dead:'装死',getup:'起身',sitstand:'坐下 / 站起'};
function renderCatalog() {
  const container=$('catalog');container.replaceChildren();
  if(!catalog)return;
  const names=new Map();
  if(catalogKind==='faces') {
    for(const row of catalog.expressions||[])if(row.skill)names.set(row.skill,row.label||row.name);
  } else {
    for(const row of [...(catalog.built_in||[]),...(catalog.skills||[])]) {
      const key=typeof row==='string'?row:row.name;
      if(key)names.set(key,labels[key]||(typeof row==='object'&&row.label)||key);
    }
  }
  if(!names.size)note($('catalog-message'),'固件暂无可用'+(catalogKind==='faces'?'表情':'动作'));
  for(const [name,label] of names) {
    const b=document.createElement('button');b.type='button';b.textContent=label;
    b.addEventListener('click',async()=>{
      const activeKind=catalogKind;
      try {
        if(name==='play_dead'){
          if(!await pad.playDead())return;
        }else {
          if(pad.active || pad.used || pad.playingDead){clearInputs();await pad.stop();}
          await command('skill',{skill:name});
        }
        if(activeKind===catalogKind)note($('catalog-message'),label+' · 指令已接收');
      } catch(err){if(activeKind===catalogKind)note($('catalog-message'),label+' · '+err.message,true);}
    });
    container.append(b);
  }
}
async function loadCatalog() {
  const request=++catalogRequest;
  note($('catalog-message'),'读取动作清单…');
  try {
    const result=await api('/api/mobile/skills');
    if(request!==catalogRequest)return;
    if(!Array.isArray(result.skills))throw Error('固件未返回动作清单');
    catalog=result;note($('catalog-message'));renderCatalog();
  } catch(err) {
    if(request!==catalogRequest)return;
    catalog=null;renderCatalog();note($('catalog-message'),'读取动作清单 · '+err.message,true);
  }
}
for(const b of document.querySelectorAll('[data-kind]'))b.onclick=()=>{
  catalogKind=b.dataset.kind;
  document.querySelectorAll('[data-kind]').forEach(el=>el.setAttribute('aria-pressed',String(el===b)));
  if(catalog)note($('catalog-message'));
  renderCatalog();
};
$('reload-skills').onclick=loadCatalog;

const humanMode={motion:'运动',commissioning:'标定',calibration:'标定',numbering:'编号',test:'测试',control:'控制中',setup:'准备',idle:'待机',relaxed:'已卸力',hold:'保持'};
const word = v=>v==null||v===''?'—':String(v);
function quantity(n,unit){return typeof n==='number'&&Number.isFinite(n)?n.toFixed(1)+' '+unit:'—';}
function uptime(n) {
  if(typeof n!=='number'||n<0)return '—';
  const m=Math.floor(n/60);
  return m>=60?Math.floor(m/60)+' 小时 '+m%60+' 分钟':m>0?m+' 分钟':Math.floor(n)+' 秒';
}
function details(id, rows) {
  const root=$(id);
  root.replaceChildren(...rows.map(([label,value])=>{
    const row=document.createElement('div'),dt=document.createElement('dt'),dd=document.createElement('dd');
    dt.textContent=label;dd.textContent=word(value);row.append(dt,dd);return row;
  }));
}
function paintStatus(s) {
  const missing=s.online===false?'已断开':s.servo_sample_fresh===false?'等待反馈':'—';
  $('battery').textContent=s.battery_v==null?missing:quantity(s.battery_v,'V');
  $('cpu-temp').textContent=quantity(s.cpu_temp_c,'°C');
  const servos=s.servo_online!=null?s.servo_online+(s.servo_total!=null?' / '+s.servo_total:'')+' 在线':missing;
  const imu=s.imu_ready==null?(s.online===false?'已断开':'等待反馈'):(s.imu_ready?'已就绪':'未就绪');
  details('robot-details',[['固件版本',s.firmware],['运行模式',humanMode[s.mode]||s.mode],['阶段',humanMode[s.phase]||s.phase],
    ['IMU',imu],['舵机',servos],['舵机最高温',quantity(s.hottest_servo_c,'°C')],
    ['实体手柄',s.physical_gamepad==null?'—':s.physical_gamepad?'已连接':'未连接']]);
  const network=s.discovery||{};
  const ip=network.ip||hello?.addresses?.[0]||s.ips?.[0];
  const address=ip?'http://'+ip+':'+(hello?.port||location.port||8091)+'/':null;
  const rows=[['中控地址',address],['主机名',s.hostname||hello?.hostname],['局域网 IP',ip]];
  if(network.ip_error)rows.push(['读取 IP',network.ip_error]);
  rows.push(['CPU 使用率',quantity(s.cpu_percent,'%')],['开机时长',uptime(s.uptime_s)]);
  details('zero-details',rows);
}
function statusReceived(s,order=seq) {
  lastStatus=s;paintStatus(s);
  if(s.input_mode && order===seq)showInputMode(s.input_mode,order);
  connection('ready','ZERO 已连接');
  $('last-read').textContent='更新于 '+new Date().toLocaleTimeString('zh-CN',{hour12:false});
  note($('system-message'),s.online===false?(s.message||'机器人服务未连接'):'',s.online===false);
}
function streamStatus() {
  if(source)return;
  if(!window.EventSource){refreshStatus();return;}
  const stream=new EventSource('/api/mobile/status/stream');
  source=stream;
  stream.onmessage=event=>{
    if(source!==stream)return;
    try {statusRequest++;statusReceived(JSON.parse(event.data));}
    catch(err) {note($('system-message'),'系统状态推送 · '+err.message,true);}
  };
  stream.onerror=()=>{
    if(source!==stream)return;
    const message=lastStatus?.online===false?lastStatus.message:
      (lastStatus?'连接中断，当前显示上次读数。':'尚未收到系统状态。');
    note($('system-message'),message||'机器人服务未连接。',true);
    if(!lastStatus)connection('error','状态未读取');
    if(stream.readyState===EventSource.CLOSED){stream.close();source=null;refreshStatus();}
  };
}
async function refreshStatus() {
  const request=++statusRequest, order=seq;
  try {const s=await api('/api/mobile/status');if(request===statusRequest)statusReceived(s,order);}
  catch(err){
    if(request!==statusRequest)return;
    connection('error','连接异常');
    note($('system-message'),'读取系统状态 · '+err.message,true);
    if(!lastStatus)paintStatus({});
  }
}
$('refresh-system').onclick=refreshStatus;
$('connection').onclick=()=>hello?switchPage('system'):start();

async function enterAI() {
  try {
    if(!aiLoading)aiLoading=import('./ai.js').then(({mountAI})=>mountAI($('screen-ai'),{api,report,padButton:name=>pad.tap(name)})).catch(err=>{aiLoading=null;throw err;});
    ai=await aiLoading;
    if(page==='ai'&&!document.hidden)await ai.enter?.();
  } catch(err){report('AI 页面 · '+err.message,true);}
}
function switchPage(next) {
  if(!['control','ai','system'].includes(next))return;
  const old=page;
  if(old!==next) {
    clearInputs();pad.stop(true);
    if(old==='control'&&filming)camera.disconnect();
    if(old==='ai')ai?.leave?.();
    source?.close();source=null;
  }
  page=next;
  for(const el of document.querySelectorAll('.screen'))el.hidden=el.id!=='screen-'+next;
  for(const b of document.querySelectorAll('[data-page]')){
    if(b.dataset.page===next)b.setAttribute('aria-current','page');else b.removeAttribute('aria-current');
  }
  if(old!==next)window.scrollTo(0,0);
  if(!hello)return;
  if(next==='system')streamStatus();
  if(next==='ai')enterAI();
  if(next==='control') {
    if(old!==next||!volumeKnown)syncVolume();
    if(!catalog)loadCatalog();
    const ready=pad.ready?command('webpad_status'):pad.prepare();
    ready.catch(err=>note($('drive-message'),'手柄接口 · '+err.message,true));
  }
}
for(const b of document.querySelectorAll('[data-page]'))b.onclick=()=>switchPage(b.dataset.page);
function suspend() {
  clearInputs();pad.stop(true);if(filming)camera.disconnect();
  ai?.leave?.();source?.close();source=null;
}
document.addEventListener('visibilitychange',()=>{
  if(document.hidden)suspend();else if(hello)switchPage(page);
});
window.addEventListener('pagehide',suspend);
window.addEventListener('pageshow',e=>{if(e.persisted && hello)switchPage(page);});
window.addEventListener('offline',()=>{suspend();connection('error','网络断开');});
window.addEventListener('online',()=>{if(hello){refreshStatus();switchPage(page);}});

$('shutdown-zero').onclick=async()=>{
  const button=$('shutdown-zero');
  if(!hello || button.disabled || !window.confirm('确定关闭 ZERO？鸭子将卸力并关机。'))return;
  button.disabled=true;
  const deadline=timeoutSignal(24000);
  note($('shutdown-message'),'正在提交关机请求…');
  try {
    const reply=await api('/api/mobile/shutdown',{},{signal:deadline.signal});
    if(reply.shutdown_requested!==true)throw Error('未收到 ZERO 的关机回执');
    note($('shutdown-message'),reply.message||'关机请求已接收');
  } catch(err) {
    note($('shutdown-message'),'关机未确认 · '+err.message,true);
    button.disabled=false;
  } finally {deadline.done();}
};
async function start() {
  $('connection').disabled=true;
  connection('pending','连接中');note($('startup-error'));
  try {
    hello=await api('/api/mobile/hello');
    $('setup-network').hidden=hello.setup_hotspot!==true;
    $('connection').title='查看连接状态';
    connection('ready','ZERO 已连接');refreshStatus();switchPage(page);
  } catch(err) {
    hello=null;
    $('connection').title='重试';
    connection('error','重试');
    note($('startup-error'),err.message,true);
  } finally {$('connection').disabled=false;}
}
start();
