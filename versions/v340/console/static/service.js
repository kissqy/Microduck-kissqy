import {controlFetch} from './control-session.js';
import {ChoralePanel} from './chorale.js';
import {modelJointLimits,referenceAngle} from './joint-reference.js';
import {ServiceManagement} from './service-management.js';
import {showFeedback} from './feedback.js';
import {formatError} from './messages.js';
import {DeviceInspection} from './inspection.js';
import {FirmwarePanel} from './firmware.js';
import {GamepadRepair} from './gamepad-repair.js';

const finite=v=>typeof v==='number'&&Number.isFinite(v);
const fmt=(v,n=1)=>finite(v)?v.toFixed(n):'—';
const actions={'joint-midpoint':'中位校准','chorale-prepare':'启用合唱','chorale-start':'开始合唱','chorale-stop':'停止合唱','set-pad-settings':'手柄幅度设置',move:'关节移动',center:'整组顺序居中',capture:'关节标定',init:'Home 站姿','switch-mode':'服务模式切换','reconnect-service':'重新连接 HAT','upgrade-service':'升级 R17 / 0.15.1','enable-hotspot':'开启热点','set-action-scale':'动作缩放应用',relax:'停止并松开', 'verify-imu':'IMU 安装方向',reboot:'重启 Zero',shutdown:'关闭 Zero','resume-connection':'恢复连接'};
const feedbackTargets={'joint-midpoint':'service-job','chorale-prepare':'chorale-feedback','chorale-start':'chorale-feedback','chorale-stop':'chorale-feedback','repair-gamepad':'gamepad-repair-status','set-pad-settings':'control-feedback',move:'service-job',center:'service-job',capture:'service-job',init:'control-feedback',
  'switch-mode':'service-mode-job','forget-sudo-password':'service-mode-job','verify-imu':'service-imu-job',
  relax:'service-power-job',reboot:'service-power-job',shutdown:'service-power-job','resume-connection':'service-power-job',
  'set-action-scale':'management-status',
  
  'reconnect-service':'management-hat-status','upgrade-service':'firmware-status','enable-hotspot':'firmware-hotspot-status'};

export class ServicePanel {
  constructor(cfg,choose){
    this.$=id=>document.getElementById(id);
    this.cfg=cfg;this.id=20;this.seq=0;this.client=crypto.randomUUID().replaceAll('-','');
    this.lastJob='';this.mountDirty=false;this.calibrationDirty=false;
    this.gamepadRepair=new GamepadRepair(this);
    this.chorale=new ChoralePanel(this);
    window.addEventListener('r17-pad-settings',e=>this.post({action:'set-pad-settings',...e.detail,supported:true}));
    this.s=null;this.options={};this.dirty=false;this.ownsMotion=false;this.posting=false;this.lastSample=0;
    this.root=document.createElement('section');this.root.id='service-panel';this.root.className='service-console';this.root.hidden=!cfg.service_enabled;
    document.querySelector('main footer').before(this.root);
    this.root.innerHTML=`
      <div class="service-hero" id="service-hero">
        <div class="service-view-side" id="service-view-side"></div>
      </div>
      <div class="service-joint-row" id="service-joint-row">
        <div class="service-observation" id="service-observation"></div>
        <div class="service-workbench-stack" id="service-workbench-stack">
        <section class="panel service-editor" id="service-editor">
          <div class="panel-head"><div><h2>关节工作台</h2></div><span id="service-count" class="muted tiny">0 / 15 已标定</span></div>
          <div class="service-editor-body">
            <div class="service-calibration-column" role="group" aria-label="关节标定、反馈与保存">
            <div class="service-calibration">
              <h3>实际关节标定</h3>
              <div class="service-fields">
                <label class="field">已知角度 / °<input id="service-known-angle" type="number" step="0.1" value="0"></label>
                <label class="field">编码器递增时<select id="service-direction"><option value="1">关节角度增加（+1）</option><option value="-1">关节角度减少（−1）</option></select></label>
                <label class="field">实际最小角 / °<input id="service-min" type="number" step="0.1" placeholder="实物限位"><small class="service-limit-reference" id="service-model-min" title="官方模型参考，不是实物机械限位">模型参考 —</small></label>
                <label class="field">实际最大角 / °<input id="service-max" type="number" step="0.1" placeholder="实物限位"><small class="service-limit-reference" id="service-model-max" title="官方模型参考，不是实物机械限位">模型参考 —</small></label>
              </div>
              <div class="service-confirm-row"><p id="service-calibration-mode" class="service-calibration-instruction muted" role="status"></p><span class="joint-save-buttons"><button type="button" class="button" id="service-midpoint" title="将所选舵机的当前位置设为 2048">中位校准</button><button type="button" class="button accent" id="service-capture">保存当前关节</button></span></div>
              <p id="service-calibration-detail" class="tiny muted"></p>
            </div>
            </div>
            <div class="service-feedback-column" role="group" aria-label="关节移动与 IMU 安装">
            <div class="service-selection">
              <label class="field">选择关节<select id="service-joint-select"></select></label>
              <div class="service-value"><span>当前位置 / counts</span><strong id="service-raw">—</strong></div>
              <div class="service-value"><span>已标定角度 / °</span><strong id="service-angle">—</strong></div>
            </div>
            <div id="service-feedback-values" class="service-feedback-values"></div>
            <div class="service-movement">
              <div class="service-target-row">
                <label class="field">目标 / counts<input id="service-position" type="number" min="0" max="4095" step="1" placeholder="等待反馈"></label>
                <input id="service-slider" aria-label="所选关节目标位置" type="range" min="0" max="4095" step="1" value="2048">
                <label class="field">移动时长<select id="service-duration"><option value="2000">2 秒</option><option value="4000">4 秒</option><option value="1000">1 秒</option></select></label>
              </div>
              <div class="service-action-row"><button class="button" id="service-minus" title="当前位置减 57 counts，约 5°">−57 counts</button><button class="button accent" id="service-move">移动到目标</button><button class="button" id="service-plus" title="当前位置加 57 counts，约 5°">+57 counts</button></div>
            </div>
            </div>
          </div>
          <div class="panel-note service-job" id="service-job" role="status" aria-live="polite"></div>
        </section>
        </div>
      </div>
      <section class="panel service-inspection" id="service-inspection">
        <div class="panel-head"><div><h2>逐设备通信</h2><span id="inspection-source" class="badge neutral">待检测</span><span id="inspection-status" class="tiny muted" role="status">未检测</span></div><div class="service-action-row"><button class="button accent" id="inspection-start">开始检测</button><button class="button" id="inspection-stop" disabled>停止检测</button></div></div>
        <div id="inspection-devices" class="inspection-devices"></div>
        <div id="inspection-feedback" class="panel-note service-job" role="status" aria-live="polite"></div>
      </section>
      <div class="service-setup-row" id="service-setup-row">
        <section class="panel service-imu">
          <div class="panel-head"><div><h2>IMU 安装核对</h2><span id="service-imu-state" class="badge neutral">尚未确认</span></div></div>
          <div class="service-setup-body">
            <label class="field">安装四元数 / w x y z<input id="service-mount" placeholder="等待服务配置" spellcheck="false" title="按实际安装方向填写；直立时重力约为 [0, 0, −1]"></label>
            <button class="button" id="service-verify-imu">保存安装确认</button>
          </div><div id="service-imu-job" class="panel-note service-job" role="status" aria-live="polite"></div>
        </section>
        <section class="panel service-power">
          <div class="panel-head"><div><h2>Zero 电源</h2></div></div>
          <div class="service-setup-body"><div id="service-power-actions" class="service-power-actions"><div class="service-action-row"><button class="button" id="service-reboot">重启 Zero</button><button class="button" id="service-shutdown" title="运动模式使用手柄关机，其余模式卸力后关机">关闭 Zero</button><button class="button" id="service-resume">恢复连接</button></div></div><p id="service-power-state" role="status" class="tiny muted"></p></div>
          <div id="service-power-job" class="panel-note service-job" role="status" aria-live="polite"></div>
        </section>
      </div>`;
    this.inspection=new DeviceInspection(cfg,this.$('service-inspection'));
    if(cfg.service_enabled){
      document.body.classList.add('service-mode');
      const hero=document.querySelector('.hero-grid');hero.before(this.root);
      const twin=document.querySelector('.twin-panel');
      const stage=this.$('service-hero');stage.classList.add('r17-three-columns');
      stage.replaceChildren(twin,this.$('control-panel'),this.$('camera-panel'));hero.remove();
      this.$('service-mount').addEventListener('input',()=>{this.mountDirty=true;});
      this.root.querySelector('.service-calibration').addEventListener('input',()=>{this.calibrationDirty=true;});
      this.management=new ServiceManagement(this);
      this.firmware=new FirmwarePanel(this);
      this.$('reset-view').textContent='↺ 整机视角';
      const chart=document.querySelector('.motor-detail');chart.classList.add('panel','service-joint-chart');
      chart.querySelector('.eyebrow').textContent='关节曲线';
      chart.querySelector('#joint-extra').hidden=true;
      this.$('service-observation').append(chart);
      this.$('service-editor').querySelector('.service-target-row').append(this.$('service-move').closest('.service-action-row'));
      const bottom=document.createElement('div');bottom.className='service-workbench-bottom';
      bottom.setAttribute('aria-label','关节标定保存');
      const saved=document.createElement('div');saved.className='service-saved-controls';
      const selection=this.root.querySelector('.service-selection');
      const confirm=this.root.querySelector('.service-calibration .service-confirm-row');
      selection.append(this.$('service-capture').parentElement);
      const readback=document.createElement('div');readback.className='service-calibration-feedback';
      readback.append(selection,this.$('service-feedback-values'));
      saved.append(this.$('service-calibration-mode'),readback,this.$('service-calibration-detail'));
      confirm.remove();
      bottom.append(saved);
      this.$('service-editor').querySelector('.service-calibration-column').append(bottom);
      const imuRow=document.createElement('div');imuRow.className='service-workbench-bottom service-imu-only';
      imuRow.setAttribute('aria-label','IMU 安装标定');
      imuRow.append(this.$('service-setup-row').querySelector('.service-imu'));
      this.$('service-editor').querySelector('.service-feedback-column').append(imuRow);
      this.$('service-setup-row').remove();
      this.$('service-hero').after(this.$('motors'));
      document.querySelector('#motors h2').textContent='全部关节反馈';
      // Merge raw readback into the workbench. Current position is already here.
      this.$('service-feedback-values').append(this.$('joint-registers'));
      document.querySelector('#motors .register-details').remove();
      const navMotors=document.querySelector('nav a[href="#motors"]');if(navMotors)navMotors.title='全部关节反馈';

    }

    for(let i=0;i<cfg.ids.length;i++){
      const option=document.createElement('option');option.value=cfg.ids[i];option.textContent=`${cfg.ids[i]} · ${cfg.labels[i]}`;
      this.$('service-joint-select').append(option);
    }
    this.$('service-joint-select').onchange=e=>choose(Number(e.target.value));
    this.$('service-position').addEventListener('input',()=>{this.dirty=true;this.$('service-slider').value=this.$('service-position').value;});
    this.$('service-slider').addEventListener('input',()=>{this.dirty=true;this.$('service-position').value=this.$('service-slider').value;});
    for(const action of ['reboot','shutdown'])this.$('service-'+action).onclick=()=>this.post({action});;
    this.$('service-resume').onclick=()=>this.post({action:'resume-connection'});
    this.$('service-move').onclick=()=>this.move();
    this.$('service-minus').onclick=()=>this.move(-57);this.$('service-plus').onclick=()=>this.move(57);
    this.$('service-midpoint').onclick=()=>this.post({action:'joint-midpoint',id:this.id});
    this.$('service-capture').onclick=()=>{
      const values=['service-known-angle','service-min','service-max'].map(id=>this.$(id).value.trim());
      if(values.some(x=>!x||!finite(Number(x))))return this.feedback('capture','请填写已知角度和两个实际限位','warning');
      this.post({action:'capture',id:this.id,angle_deg:Number(values[0]),direction:Number(this.$('service-direction').value),min_deg:Number(values[1]),max_deg:Number(values[2])});
    };
    this.$('service-sudo-forget').onclick=()=>{this.$('service-sudo-password').value='';this.post({action:'forget-sudo-password'});};
    this.$('service-verify-imu').onclick=()=>{
      const q=this.$('service-mount').value.trim().split(/[ ,，]+/).map(Number);
      this.post({action:'verify-imu',confirmed:true,mount_wxyz:q});
    };
    if(cfg.service_enabled){
      const nav=document.querySelector('nav a[href="#control-panel"]');
      const calibrationNav=nav.cloneNode(true);calibrationNav.href='#service-editor';calibrationNav.childNodes[1].textContent='关节标定';nav.after(calibrationNav);
      document.querySelector('#motors .badge').textContent='舵机';
      const heads=document.querySelectorAll('#motors thead th');heads[5].textContent='速度 raw';heads[6].textContent='电流 raw';heads[9].remove();heads[10].remove();heads[11].textContent='扭矩';
      heads[2].insertAdjacentHTML('beforebegin','<th class="saved-direction" title="实际安装标定的方向；编码器 counts 递增时角度增加为正向，减少为反向">方向</th><th>当前位置 / counts</th>');
      heads[2].insertAdjacentHTML('afterend','<th title="官方默认站立姿态；仅供对照，非当前标定值">官方站立 °</th><th class="model-limit" title="官方模型参考；并非已验证的实物机械限位">模型最小 °</th><th class="model-limit" title="官方模型参考；并非已验证的实物机械限位">模型最大 °</th><th class="saved-limit" title="从关节标定读取，未保存时显示横线">已保存最小 °</th><th class="saved-limit" title="从关节标定读取，未保存时显示横线">已保存最大 °</th>');
      heads[3].classList.add('target-angle');
      this.$('plot-field').insertAdjacentHTML('afterbegin','<option value="raw">编码器位置 / 目标 counts</option>');this.$('plot-field').value='angle';
      this.$('plot-field').querySelector('[value="current"]').textContent='电流 raw';
      this.$('plot-field').querySelector('[value="velocity"]').textContent='速度 raw';
      document.querySelector('#motors .panel-note.important').remove();
    }
    window.addEventListener('pagehide',()=>{this.suspend();this.invalidatePageOperation();});window.addEventListener('blur',()=>this.suspend());
    document.addEventListener('visibilitychange',()=>{if(document.hidden)this.suspend();});
  }
  feedback(action,message,status='info',output=''){
    if(this.workspaceModeController&&feedbackTargets[action]==='service-mode-job'){
      if(action!=='switch-mode')this.workspaceModeController.workspaceModeFeedback(message,status==='error'?'error':status==='completed'?'success':'running');
      return;
    }
    showFeedback(this.$(feedbackTargets[action]),message,status);
    if(action==='reconnect-service')showFeedback(this.$('management-hat-status'),message+(output?'\n'+output:''),status);
  }
  select(id){
    if(this.id!==id){this.id=id;this.dirty=false;this.calKey=null;this.calibrationDirty=false;}
    this.paint();
  }
  move(delta){
    const row=this.s?.servos.find(r=>r.id===this.id),value=delta===undefined?this.$('service-position').value.trim():null;
    const position=delta===undefined?(value===''?NaN:Number(value)):row?.position_raw+delta;
    if(!Number.isInteger(position)||position<0||position>4095)return this.feedback('move','目标超出 0～4095，不能跨编码器端点移动','warning');
    this.post({action:'move',id:this.id,position,duration_ms:Number(this.$('service-duration').value)});
  }
  canResumeConnections(){
    const s=this.s||{},workspace=this.workspaceModeController;
    if(this.options?.replay||this.options?.offline||document.hidden||this.posting||this.centerConfirmation||s.service_operation||s.service_control?.busy||s.service_control?.stopping||s.service_control?.job?.status==='running'||workspace?.busy||workspace?.state?.active===true||workspace?.state?.pending)return false;
    const endpointFailed=Object.values(s.channels||{}).some(channel=>channel.status==='error'&&['robotd','tof'].includes(channel.error_source));
    return s.connection_paused===true||s.connection?.active===true&&s.connection?.connected===true&&endpointFailed;
  }
  async post(command,keepalive=false){
    if(command.action==='switch-mode')return this.switchMode(command.target);
    if(!this.cfg.service_enabled||(this.options.replay&&command.action!=='relax'))return;
    if(command.action==='resume-connection'&&!this.canResumeConnections())return;
    if(command.action==='shutdown'&&(this.s?.connection?.active!==true||this.s?.connection_paused||this.posting||this.s?.service_control?.job?.status==='running'&&['reboot','shutdown'].includes(this.s.service_control.job.action)))return;
    if(command.action==='enable-hotspot'&&(this.options.offline||this.s?.connection?.active!==true||this.s?.connection?.connected!==true||this.s?.connection_paused||this.s?.service_operation||this.s?.service_control?.busy||this.s?.service_control?.stopping))return;
    if(['relax','reboot','shutdown'].includes(command.action))this.centerConfirmation?.cancel();
    const special={
      'joint-midpoint':'service-midpoint','chorale-prepare':'chorale-prepare','chorale-start':'chorale-start','chorale-stop':'chorale-stop',
      'reconnect-service':'management-reconnect','upgrade-service':'firmware-flash','enable-hotspot':'firmware-hotspot',
      'repair-gamepad':'gamepad-repair-start',
      'set-pad-settings':'control-mouth','set-action-scale':'management-scale-apply'};
    const configurationAction=['joint-midpoint','chorale-prepare','chorale-stop','repair-gamepad','switch-mode','reconnect-service','upgrade-service','enable-hotspot','set-action-scale'].includes(command.action);
    const workspace=this.workspaceModeController;
    if(!['relax','reboot','shutdown','resume-connection','forget-sudo-password'].includes(command.action)&&((special[command.action]?this.$(special[command.action]).disabled:this.blocked)||workspace?.busy||workspace?.entryPending||workspace?.lifecycleResuming||workspace?.stopped||this.posting||this.centerConfirmation||document.hidden||!configurationAction&&performance.now()-this.lastSample>2000))return;
    // The bulk-center entry is absent; an old UI caller cannot dispatch it.
    if(command.action==='center')return;
    const operationEpoch=this.operationEpoch||0;
    if(command.action!=='relax')this.posting=true;
    if(['move','center','init'].includes(command.action))this.ownsMotion=true;
    let receiptKnown=false;
    try{
      const privileged=['chorale-prepare','repair-gamepad','switch-mode','reconnect-service','upgrade-service','enable-hotspot','set-pad-settings','set-action-scale','reboot','shutdown'].includes(command.action);
      const password=privileged?this.$('service-sudo-password').value:'';
      if(password)command.sudo_password=password;
      const body=JSON.stringify({client:this.client,seq:++this.seq,command});
      delete command.sudo_password;
      const response=await controlFetch('/api/service',{method:'POST',headers:{'Content-Type':'application/json','X-Control-Token':this.cfg.control_token},body,keepalive,signal:keepalive?undefined:AbortSignal.timeout(5000)});
      const data=await response.json();receiptKnown=true;
      if(operationEpoch!==(this.operationEpoch||0))return {accepted:false,uncertain:true,error:'页面状态已变化，请核对原操作实际结果。'};
      if(!response.ok||!data.accepted)throw Error(data.error||'服务未接收指令');
      if(['relax','reboot','shutdown'].includes(command.action))this.ownsMotion=false;
      this.feedback(command.action,data.message,['forget-sudo-password','resume-connection'].includes(command.action)?'completed':'running');
      return data;
    }catch(e){if(operationEpoch===(this.operationEpoch||0))this.feedback(command.action,e.message,'error');return {accepted:false,error:e.message,uncertain:e.uncertain??!receiptKnown};}
    finally{if(operationEpoch===(this.operationEpoch||0)){this.posting=false;this.paint();}}
  }
  suspend(){this.centerConfirmation?.cancel();if(this.ownsMotion){this.ownsMotion=false;this.post({action:'relax'},true);}}
  invalidatePageOperation(){this.operationEpoch=(this.operationEpoch||0)+1;this.posting=false;this.ownsMotion=false;}
  resetSession(){
    this.invalidatePageOperation();
    this.ownsMotion=false;this.centerConfirmation?.cancel();this.centerConfirmation=null;
    this.client=crypto.randomUUID().replaceAll('-','');this.seq=0;this.lastSample=0;
    this.options={...this.options,offline:true};this.management?.invalidate({resetFailures:false});
    if(this.inspection){this.inspection.manual=false;this.inspection.base=null;}
    this.paint();
  }
  switchMode(target){
    return this.workspaceModeController?.requestWorkspaceMode(target)??false;
  }
  render(s,options={}){this.s=s;this.options=options;this.lastSample=performance.now();if(options.replay||options.offline)this.suspend();if(s.service_control?.job?.status&&s.service_control.job.status!=='running')this.ownsMotion=false;this.paint();this.management?.render(s,options);this.firmware?.render(s,options);}
  paint(){
    if(!this.cfg.service_enabled||!this.s)return;
    const s=this.s,b=s.bus||{},fresh=s.service_sample_fresh,job=s.service_control?.job;
    const workspace=this.workspaceModeController;
    this.blocked=!fresh||!s.service_compatible||b.mode!=='commissioning'||b.phase!=='ready'||b.torque_state!=='off'||!!s.service_control?.busy||!!s.service_control?.stopping||workspace?.busy||workspace?.entryPending||workspace?.lifecycleResuming||workspace?.stopped||workspace?.permissions?.calibration?.allowed===false||this.options.replay||this.options.offline;
    const credential=s.service_control||{},remembered=credential.sudo_password_saved===true;
    this.$('service-sudo-status').textContent=remembered?(credential.sudo_password_scope==='windows-user'?'已记住密码':'本次运行已记住密码'):'登录和维护共用此密码';
    this.$('service-sudo-forget').disabled=!remembered||!!credential.busy||this.posting;
    const set=(id,v)=>this.$(id).textContent=v;
    this.inspection.render(s,this.options);
    for(const action of ['reboot','shutdown'])this.$('service-'+action).disabled=!!(s.service_control?.job?.status==='running'&&['reboot','shutdown'].includes(s.service_control?.job?.action));
    const shutdownConnected=s.connection?.active===true&&!s.connection_paused&&!this.options.replay;
    this.$('service-shutdown').disabled ||= !shutdownConnected||this.posting;
    this.$('service-shutdown').title=shutdownConnected?'运动模式使用手柄关机，其余模式卸力后关机':'请先连接 Zero，再关机';
    this.$('service-resume').disabled=!this.canResumeConnections();
    const power=job&&['reboot','shutdown'].includes(job.action);
    set('service-power-state',power?(job.status==='completed'?(job.result?.reconnected?'Zero 已重新上线。':job.action==='reboot'?'重启请求已提交；Zero 启动后请点击顶部重连。':job.result?.shutdown_requested===true?(job.result.message||'关机请求已接收')+'。上电后可恢复连接。':'尚未确认关机请求已接收，请检查实际状态。'):job.status==='error'?formatError(job.error):job.action==='shutdown'?'正在提交关机请求…':'正在提交系统重启指令…'):'运动模式使用手柄关机，其余模式卸力后关机。');
    set('service-count',`${s.saved_calibrated_count??s.calibrated_count??0} / 15 已保存标定`);
    this.$('service-joint-select').value=this.id;
    const limits=modelJointLimits[this.id];
    set('service-model-min',`模型参考 ${referenceAngle(limits?.[0])}°`);
    set('service-model-max',`模型参考 ${referenceAngle(limits?.[1])}°`);
    const row=s.servos.find(r=>r.id===this.id),cal=row?.calibration;
    if(row){set('service-raw',row.status==='live'?row.position_raw:'—');set('service-angle',row.calibrated&&row.status==='live'?fmt(row.angle_deg,2):row.calibrated?'—':'未标定');
      if(!this.dirty&&row.status==='live'){this.$('service-position').value=row.position_raw;this.$('service-slider').value=row.position_raw;}
      const key=JSON.stringify([row.id,cal?.zero_raw,cal?.direction,cal?.min_rad,cal?.max_rad,cal?.calibrated]);
      const captureKey=job?.action==='capture'&&job.status==='completed'?`${job.at}:${job.status}`:null;
      if(captureKey&&this.captureJob!==captureKey){this.calibrationDirty=false;this.captureJob=captureKey;}
      if(this.calKey!==key&&!this.calibrationDirty&&!this.root.querySelector('.service-calibration')?.contains(document.activeElement)){
        this.calKey=key;this.$('service-direction').value=cal?.direction??'';this.$('service-min').value=finite(cal?.min_rad)?(cal.min_rad*180/Math.PI).toFixed(2):'';this.$('service-max').value=finite(cal?.max_rad)?(cal.max_rad*180/Math.PI).toFixed(2):'';
      }
    set('service-calibration-detail',cal?.calibrated?`已保存零位 ${cal.zero_raw} counts · 方向 ${cal.direction} · ${s.calibration?.calibration_path||'等待保存路径'}`:'未保存实际零位');
    }
    set('service-calibration-mode',b.mode==='motion'?'当前为运动模式；支撑好机身后，点击左侧“切换到标定模式”。':b.mode==='commissioning'?'请手动调整关节到相应的位置后点击“保存当前关节”。':'等待服务模式反馈。');
    const saved=s.calibration?.calibration,q=saved?.imu_mount_quat,imuKey=JSON.stringify([q,saved?.imu_mount_verified]);
    const imuJob=job?.action==='verify-imu'&&job.status==='completed'?`${job.at}:${job.status}`:null;
    if(imuJob&&this.imuJob!==imuJob){this.mountDirty=false;this.imuJob=imuJob;}
    if(Array.isArray(q)&&this.imuKey!==imuKey&&!this.mountDirty&&document.activeElement!==this.$('service-mount')){this.$('service-mount').value=q.join(' ');this.imuKey=imuKey;}
    set('service-imu-state',saved?.imu_mount_verified===true?'已保存确认':saved?'尚未保存确认':'等待标定回读');
    for(const id of ['service-move','service-minus','service-plus','service-capture','service-verify-imu'])this.$(id).disabled=!!(this.blocked||this.posting||this.centerConfirmation);
    const commissioning=(b.mode||workspace?.state?.service_process_mode)==='commissioning';
    this.$('service-midpoint').disabled=!commissioning || b.torque_state==='on' || this.posting
      || !!s.service_control?.busy || !!s.service_control?.stopping || !!s.connection_paused
      || !!workspace?.busy || !!workspace?.state?.active || !!workspace?.stopped
      || !!this.options.replay || !!this.options.offline;
    const key=job?`${job.at}:${job.action}:${job.status}:${job.error||''}:${job.result?.reconnected||''}:${job.result?.input?.status||''}:${job.action==='init'?job.phase+':'+job.message:''}`:'';
    if(job&&key!==this.lastJob){
      this.lastJob=key;
      const message=job.action==='joint-midpoint'
        ? (job.status==='completed'?job.result?.message:`ID ${job.command?.id} · ${job.error||'正在校准中位…'}`)
        : job.action==='init'?`Home 站姿 · ${{running:'执行中',completed:'已确认到位',error:'未完成'}[job.status]||job.status} · ${job.error||job.result?.message||job.message||'等待执行反馈'}`:
        job.action==='shutdown'?(job.status==='error'?'关机请求未确认 · '+job.error:job.status==='completed'?(job.result?.shutdown_requested===true?job.result.message||'关机请求已接收':'未取得关机接收确认，请检查实际状态。'):'正在提交关机请求…'):
        job.action==='enable-hotspot'?(job.status==='error'?'热点切换未完成 · '+job.error:job.status==='completed'?'热点切换请求已处理；以调度回执为准，尚未确认热点已开启。':job.message||'正在提交热点切换请求…'):
        job.status==='completed'&&['delete-model'].includes(job.action)?job.result?.message||'模型已删除，官方模型保留':
        `${actions[job.action]||job.action} · ${{running:'执行中，等待反馈',completed:'服务已完成',error:'未完成'}[job.status]||job.status}${job.error?' · '+job.error:''}`;
      const input=job.result?.input,inputNote=input?.status==='recovering'?'手柄连接恢复中':input?.status==='error'?`手柄暂不可用：${input.error}`:input?.status==='ready'?'手柄连接已恢复':'';
      this.feedback(job.action,message+(inputNote?' · '+inputNote:''),job.status,job.result?.message||'');
    }
    this.gamepadRepair.render();
    this.chorale.render(s,this.options);
    this.workspaceModeController?.paintWorkspaceModes();
  }
}
