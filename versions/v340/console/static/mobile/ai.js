import {AIPanel} from '../ai-panel.js';

const speechConsole='https://console.volcengine.com/speech/new/setting/activate';
const visionConsole='https://console.volcengine.com/ark/region:cn-beijing/openManagement?LLM=%7B%7D&advancedActiveKey=model';

export function mountAI(panel,{api,padButton,report}){
  panel.innerHTML=`
    <div class="mai">
      <header class="mai-heading"><h1>鸭鸭对话</h1><span id="ai-connected" class="badge">连接中</span></header>
      <div class="mai-live">
        <div class="mai-meter" id="ai-mic-monitor" data-live="false">
          <svg viewBox="0 0 100 28" role="img" aria-label="鸭鸭的麦克风音量"><path id="ai-mic-wave-line"/><path id="ai-mic-wave-active"/></svg>
          <div><strong>鸭鸭的麦克风</strong><small><span id="ai-mic-state">等待读取</span> · <span id="ai-mic-db">— dBFS</span></small><small id="ai-mic-sent">已上传 0.0 秒</small></div>
        </div>
        <div class="mai-buttons"><button type="button" id="ai-start" class="mai-primary">启动 AI</button><button type="button" id="ai-stop" disabled>停止 AI</button></div>
      </div>
      <div id="ai-message" role="status" hidden></div>
      <section class="mai-card mai-conversation" aria-labelledby="mai-talk-title">
        <div class="mai-card-head"><h2 id="mai-talk-title">对话记录</h2><small id="ai-chat-state" role="status">等待读取</small></div>
        <div id="ai-dialogue" role="log" aria-live="off" tabindex="0" aria-label="对话记录"><div class="ai-chat-empty">对着鸭鸭说话，就能在这里看到你们的对话。</div></div>
        <div class="mai-chat-actions"><button type="button" id="ai-commit" disabled>结束本句</button><button type="button" id="ai-chat-latest" hidden>回到最新 ↓</button>
          <label class="mai-check" title="允许鸭鸭播放豆包语音"><input type="checkbox" id="ai-speech-enabled">启用说话</label></div>
        <div id="ai-lock" class="mai-subtle"></div>
      </section>
      <details class="mai-card mai-fold"><summary>拍照识图</summary>
        <div class="mai-stack"><label>想让鸭鸭看什么？<input id="ai-vision-question" type="text" maxlength="300" placeholder="眼前是什么？"></label>
          <div class="mai-buttons"><button type="button" id="ai-vision-capture" class="mai-primary">拍照识图</button><label class="mai-check"><input type="checkbox" id="ai-vision-enabled">摄像头常开 · 15 帧</label></div>
          <small id="ai-camera-state"></small><div id="ai-vision-state" role="status"></div><small id="ai-vision-timing" hidden></small>
          <div id="ai-vision-display" hidden><a id="ai-vision-open" target="_blank" rel="noopener noreferrer" hidden><img id="ai-vision-frame" alt="鸭鸭刚拍下的照片"></a><p id="ai-vision-result"></p></div>
        </div>
      </details>
      <details class="mai-card mai-fold"><summary>语音与模型设置</summary>
        <div class="mai-stack">
          <div><div class="mai-field-head"><label for="ai-api-key">豆包语音密钥</label><a href="${speechConsole}" target="_blank" rel="noopener noreferrer">开通语音 ↗</a></div>
            <input id="ai-api-key" type="password" autocomplete="new-password" spellcheck="false"><small id="ai-key-state">正在从 ZERO 读取…</small></div>
          <div><div class="mai-field-head"><label for="ai-vision-api-key">视觉密钥</label><small id="ai-vision-key-state">正在从 ZERO 读取…</small></div>
            <input id="ai-vision-api-key" type="password" autocomplete="new-password" spellcheck="false"></div>
          <div><div class="mai-field-head"><label for="ai-vision-model">视觉模型 ID</label><a href="${visionConsole}" target="_blank" rel="noopener noreferrer">开通模型 ↗</a></div>
            <input id="ai-vision-model" type="text" spellcheck="false" placeholder="模型 ID 或接入点 ID"></div>
          <label>鸭鸭的角色与回复规则<textarea id="ai-persona" rows="4" maxlength="4000"></textarea></label>
          <button type="button" id="ai-save" class="mai-primary">保存配置</button>
          <div class="mai-field-head"><label for="ai-voice-id">说话音色</label><small id="ai-voice-state"></small></div>
          <select id="ai-voice-id" aria-label="说话音色"></select>
          <div class="mai-buttons"><button type="button" id="ai-voice-use">使用所选音色</button><button type="button" id="ai-voice-manage">管理音色</button></div>
          <label class="mai-check"><input id="mai-audio-muted" type="checkbox">HAT 静音</label>
        </div>
      </details>
      <dialog id="ai-voice-manager" aria-labelledby="ai-voice-manager-title">
        <div class="mai-card-head"><h2 id="ai-voice-manager-title">音色管理</h2><button type="button" id="ai-voice-close">关闭</button></div>
        <div id="ai-voice-list" role="list" aria-label="已保存的音色"></div>
        <button type="button" id="ai-voice-remove">删除选中音色</button>
        <div class="mai-stack"><label>音色名称<input type="text" id="ai-voice-name" maxlength="40" placeholder="例如 讲故事"></label>
          <label>音色 ID<input type="text" id="ai-voice-new-id" spellcheck="false" maxlength="150"></label><button type="button" class="mai-primary" id="ai-voice-add">添加音色</button></div>
      </dialog>
      <details class="mai-card mai-fold"><summary>动作与表情</summary><div class="mai-stack">
        <div class="mai-buttons"><button type="button" id="mai-home">Start · 回 HOME</button><button type="button" id="mai-relax">卸力</button></div>
        <div class="mai-field-head"><h3>表情 · <span id="ai-expression-count">0</span></h3><button type="button" id="ai-refresh">刷新清单</button></div><div class="mai-chips" id="ai-expressions">尚未读取</div>
        <h3>身体动作 · <span id="ai-skill-count">0</span></h3><div class="mai-chips" id="ai-skills">尚未读取</div><small id="ai-head-ranges"></small>
      </div></details>
      <details class="mai-card mai-fold"><summary>运行日志</summary><div class="mai-stack">
        <div class="mai-field-head"><small id="ai-stream-state" role="status">等待读取</small><button type="button" id="ai-reconnect">重新连接</button></div>
        <div id="ai-trace" role="log" aria-live="off"></div>
        <div class="mai-buttons"><label class="mai-check"><input type="checkbox" id="ai-follow" checked>跟随</label><button type="button" id="ai-recent">最近日志</button><button type="button" id="ai-clear">清空显示</button><a href="/api/ai/log/download" download>下载完整日志</a></div>
      </div></details>
    </div>`;
  const element=id=>panel.querySelector('#'+id);
  const muted=element('mai-audio-muted');
  const operations={
    status:'读取 AI 状态',configure:'保存配置',voices:'保存音色清单',voice:'切换音色',
    start:'启动 AI',stop:'停止 AI',audio:'设置 HAT 音频',speech:'设置说话',
    'camera-mode':'设置摄像头',commit:'提交本句',vision:'拍照识图',skills:'刷新动作清单',log:'读取运行日志'
  };
  const shared=new AIPanel({
    manualLifecycle:true,
    async request(path,body){
      try{return await api(path,body);}catch(error){
        const name=path.split('?')[0].split('/').pop();
        throw Error((operations[name]||name)+' · '+error.message);
      }
    },
    onStatus:s=>{muted.checked=!!s.muted;},
    onProblem(message,node){
      const box=node.getBoundingClientRect();
      if(box.top>window.innerHeight||box.bottom<0||element('ai-voice-manager').open)report?.(message,true);
    }
  });
  muted.addEventListener('change',async()=>{
    try{shared.acceptStatus(await api('/api/ai/audio',{muted:muted.checked}));shared.paint();}
    catch(error){muted.checked=!!shared.status?.muted;shared.problem(error);}
  });
  for(const [id,name] of [['mai-home','start'],['mai-relax','select']]){
    element(id).addEventListener('click',async()=>{
      try{await padButton(name);shared.note(name==='start'?'已发送 Start 指令':'已发送卸力指令');}
      catch(error){shared.problem(error);}
    });
  }
  return {
    enter(){return shared.reconnect();},
    leave(){shared.suspend();const dialog=element('ai-voice-manager');if(dialog.open)dialog.close();},
    destroy(){this.leave();shared.replyAudio.clear();}
  };
}
