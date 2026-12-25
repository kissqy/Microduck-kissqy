# 语音问答实时会话：长回答被自行中断 & 插话不打断

> 记录时间：2026-12-01　状态：**已实现并自测通过**（真机四场景全绿，待人工验收）
> 代码：`microduck-hd1910/firmware/duckvoice/src/session.rs`、`dialog.rs`、`audio.rs`、`realtime.rs`
> 协议：火山「端到端实时语音 2.0」，`volc.speech.dialog`，`/api/v3/realtime/dialogue`
> 自测脚本：`microduck-hd1910/firmware/duckvoice/selftest-realtime.sh` + `tools/analyze_playback.py`

## 0. 结论速览

| 编号 | 现象 | 最可能根因 | 修复方向 | 验证手段 |
|---|---|---|---|---|
| P1 | 长回答播到一半声音没了 / 会话自己结束 | ① ASR 把自己说的话识别成「再见」触发 Goodbye；② 尾部排空期空闲计时不刷新触发 Idle；③ 回声让服务端误报打断，`muted` 吞掉后半段；④ paplay 静默死亡后仍继续写；⑤ 未知服务端事件被丢弃，无从定位 | 播放健康自检 + 队列水位参与空闲判定 + Goodbye 加门控与回声比对 + 未知事件全量落日志 | 播放 monitor 录音做 RMS 时间线；日志断言无 Goodbye/Idle；TTS 字节数与实际播放字节数比对 |
| P2 | 播放时插话不打断 | 只依赖服务端 `interrupt_score` / `is_duplex_interrupted`；2.0 的 StartSession 未显式声明打断能力，服务端可能根本不回该字段，`server_hits` 永远为 0 | 以「播放期间收到非回声的 ASR 文本」作为打断主证据，score 仅作加速；并统计该字段出现率以确认服务端行为 | 注入一段用户语音，断言 ≤300 ms 停声且日志出现 `barge-in detected (asr text)` |

## 1. 现象描述

- **P1**：让它讲长内容（例如一段故事，回答 30 s 以上）时，播到中途声音停止，或直接进入「本次聊天结束」并播 `bye.wav`。表现为「它自己说一段长时间的语音，还没播完就自己结束对话」。
- **P2**：小悠正在说话时用户插话，机器人不停止输出，必须等它说完才能接话。

## 2. 现有链路

```
唤醒(dialog.rs:213) → 播 wake.wav → run_realtime(dialog.rs:349)
  → Source::open_pulse()  parec --device=aec_source
  → session::run() (session.rs:59) → run_async (session.rs:73)
      ├─ 主循环 tokio::select!  ticker(20 ms 推流) / socket.next()   session.rs:153-316
      ├─ 播放线程  收 TTSResponse → 写 paplay stdin                  session.rs:107-139
      └─ Aplay     paplay --device=aec_sink --raw 24k               session.rs:449-515
  → 结束后 play_bye(dialog.rs:396) + suspend_pulse_devices(audio.rs:162)
```

关键事实：

- `playing` 只在 `TTSResponse(352)` 置 true、`TTSResponse` 结束事件 `TTSEnded(359)` 置 false（session.rs:230-243）。
- 空闲判定只用 `last_voice`（session.rs:160），它在 ASR/Chat/TTS 事件上刷新。
- `Goodbye` 判定在任意 ASR 文本上无条件执行（session.rs:285-287）。
- 打断只认服务端两个字段（session.rs:244-282），未做任何本地兜底。
- 播放器启动失败 `Aplay::start().ok()`、写入失败 `let _ = aplay.write(...)` 全部吞错（session.rs:125-130）。

## 3. P1：长回答被自行中断

### 3.1 可疑点与各自的证实方法

| # | 可疑点 | 代码位置 | 怎么证实 |
|---|---|---|---|
| A | 服务端 ASR 把**机器人自己的声音**（AEC 残差）识别成文本，其中含「再见 / 下次聊」等词，直接 `break EndReason::Goodbye` | session.rs:283-288 | 日志里 `asr` 文本与当轮 ChatResponse 文本高度重合即可确认；`Goodbye` 发生的时刻相对 `TTSEnded` 的位置 |
| B | 服务端一次性推完音频后，本地还在排空播放；这段时间没有新事件，`last_voice` 不刷新，30 s 空闲超时触发 `Idle` | session.rs:160、230-243 | 统计「TTSResponse 字节数 → 播放耗时」，若排空 > 30 s 即成立；日志中 `reason=Idle` 与 `TTSEnded` 时间差 |
| C | 回声导致服务端 `interrupt_score > 0.85` 连续 3 次，被误判为插话 → `playing=false, muted=true`，后续 TTS 全部丢弃直到 `TTSEnded` | session.rs:254-280、233 | 日志 `barge-in detected (server score)` 出现但当时用户没说话；AEC 残差峰值与语音同量级（历史实测 7000–11582） |
| D | paplay 进程中途退出（PipeWire 节点被挂起/切换设备），`write` 返回 `EPIPE` 被丢弃，声音消失但 `playing` 仍为 true | session.rs:125-130、492-495 | 日志缺失；需新增 `try_wait` 健康检查与写错误计数 |
| E | 服务端主动结束会话（`SessionFinished(152)` / `SessionFailed(153)` / 错误帧），当前未处理，未知事件落进 `_ => {}` 被静默丢弃 | session.rs:299-304 | 抓包/日志里出现 152/153 或 `MSG_ERROR` 但没有对应处理记录 |

> 说明：A、B、C 都能产生「声音/对话自己结束」的同一种外观，必须先补日志再谈修复，否则改一处漏一处。

### 3.2 修复方案

1. **播放健康自检**（对应 D）
   - `Aplay::write` 返回错误时记录 `warn!` 并计数 `player_write_errors`，随即重建播放器（最多 3 次/会话）。
   - 播放线程每 500 ms `child.try_wait()`，发现提前退出则 `warn!(code)` 并重建。
   - 会话结束时日志汇总 `player_restarts / write_errors / bytes_written`。
2. **空闲判定改为「无活动 + 播放队列空」**（对应 B）
   - 增加 `Arc<AtomicUsize> queued_bytes`：`play_tx.send` 前累加，播放线程写完递减。
   - 空闲条件改为 `last_voice.elapsed() > idle && queued_bytes == 0 && !playing`。
3. **Goodbye 门控**（对应 A）
   - 仅当 `!playing && !muted` 且文本 ≤ 12 字时才判定再见。
   - 回声过滤：维护最近一轮 ChatResponse 文本 `bot_text`；ASR 文本与 `bot_text` 的最长公共子串 ≥ 文本长度 60% 时判为回声，直接丢弃（日志 `echo ignored`）。
4. **打断误触发抑制**（对应 C）
   - 服务端 score 路径必须同时满足「ASR 文本非空且非回声」，否则不计 `server_hits`。
5. **未知事件全量落日志**（对应 E）
   - `_ => {}` 改为 `info!(msg_type, event, len, head)`，头部字段截断 200 字符。
   - 显式处理 `SessionFinished(152)`→`EndReason::Goodbye`、`SessionFailed(153)`/错误帧→`Failed(payload)`。
6. **`muted` 有上限**：进入 `muted` 后若 30 s 内未收到 `TTSEnded`，自动解除，避免永久静音。

### 3.3 验收标准

- 连续 3 次 ≥60 s 的回答：`aec_sink.monitor` 录音中无 >400 ms 静音空洞；日志无 `reason=Goodbye` / `reason=Idle`；
- 下行 TTS 字节数与实际写入播放器字节数偏差 <2%；
- 人工听感：内容完整、结尾自然收住。

> **实测修正（2026-12-01）**：服务端 TTS 音频本身句间就有 300–900 ms 停顿（把下行 PCM 单独存盘分析，同样存在这些空洞），所以「空洞时长」不能作为判据。改用 **`written`（实际写入播放器字节数）≥ `tts_bytes`（下行总字节数）× 98%** 判断是否播完；空洞只作为参考信息输出。

## 4. P2：插话不打断

### 4.1 根因

当前唯一依据是 `ASRResponse.payload.extra.is_duplex_interrupted` 和 `interrupt_score`（session.rs:246-280），并且本地能量判据被明确禁用（session.rs:51-52，原因是 AEC 残差与语音同量级）。

问题在于：**2.0 的 StartSession 没有声明任何打断/全双工相关配置**（session.rs:407-426 只有 dialog/asr/tts 基础字段）。若服务端默认不返回这两个字段，`server_hits` 恒为 0，插话永远不会触发——这与「完全没反应」的现象一致。

### 4.2 修复方案（不依赖服务端开关）

1. **以 ASR 文本作为打断主证据**：播放期间（`playing && !muted`）收到 `ASRResponse(451)` 且满足
   - `origin_text` 非空、去空白后 ≥2 字；
   - 与 `bot_text` 不构成回声（复用 3.2.3 的相似度判定）；
   - 连续 2 帧满足（约 100–150 ms）
   → 判定插话：`playing=false; muted=true; barge=true`，日志 `barge-in detected (asr text)`。
2. **score 保留为加速通道**：`interrupt_score > 0.85` 且文本非回声，连续 3 帧仍可直接打断。
3. **字段存在性统计**：每轮会话统计 `asr_frames`、`with_interrupt_score`、`with_flag`，会话结束打一条 `info!`，用于确认服务端 2.0 到底给不给这两个字段（也是后续是否要联系火山支持的依据）。
4. **打断后的收敛**：kill 播放器并清空队列 → 继续推流 → 等待服务端新一轮回答；若 30 s 内无新 TTS，按 3.2.6 解除 `muted` 并走空闲结束。
5. 备用（若服务端确实不返回播放期 ASR）：打开 StartSession 中 `dialog.extra` / `asr.extra` 的打断开关，按官方文档确认字段名后再启用；**先抓包确认字段，不猜。**

### 4.3 验收标准

- 播放中注入「等一下」：≤300 ms 内停声，日志 `barge-in detected (asr text)`，随后正常回答新问题；
- 无插话时连续 3 次长回答：**不得**出现任何 `barge-in detected`（自打断率为 0）；
- 会话结束日志中 `with_interrupt_score` 计数可见，作为服务端能力证据。

### 4.4 服务端实测事实（2026-12-01，抓包 + 日志）

| 事实 | 证据 |
|---|---|
| `451 ASRResponse` 每帧都带 `extra.interrupt_score` | 真实提问 0.90–0.96；静音/末尾帧 0.28 |
| `450` 事件顶层带 `is_duplex_interrupted` 与 `round_id` | payload：`{"asr_task_id":…,"is_duplex_interrupted":false,"question_id":…,"round_id":1}` |
| `350`/`559` 是句级起止与轮次结束，无害 | 之前落进未知事件日志 |
| **上行音频停止约 10 s 后服务端会直接掐断会话** | `599 AudioASRIdleTimeoutError(status 52000009)` → 错误帧 `sami error: codes=52000042, desc=DialogAudioIdleTimeoutError` |

最后一条是 P1 的一个真实触发链：采集进程（parec/arecord）中途退出或 PipeWire 把节点挂起后，采集线程原先直接 `break`，不再推流，服务端约 10 s 后结束会话——表现就是「它自己说一半就结束了」。
已在采集线程加看门狗：读失败/EOF 自动重建采集进程，连续 5 次失败才结束会话并记 `reason=Failed("microphone lost")`。

## 5. 自测流程

分四层，前三层可自动化，第四层人工。

### L0 单元测试（`cargo test`，无硬件的 CI 门槛）

| 用例 | 断言 |
|---|---|
| `echo_text_is_ignored` | 「下次聊点别的吧」与 bot 文本重合 ≥60% 判回声 |
| `goodbye_ignored_while_playing` | `playing=true` 时 ASR 含「再见」不结束 |
| `goodbye_detected_when_idle` | 非播放态「好的再见」→ true |
| `idle_waits_for_queue` | `queued_bytes>0` 时不触发 Idle |
| `barge_in_from_asr_text` | 两帧非回声文本 → barge |
| `barge_in_ignores_echo_text` | 两帧回声文本 → 不 barge |
| `unknown_event_is_logged` | 未知 event 解析不 panic 且保留 event 号 |
| `session_finished_ends` | 152 → Goodbye；153 → Failed |

### L1 离线回放（不接麦克风，验证会话生命周期）

1. 录一段「讲个长故事」的 16 k 单声道 wav 存为 `/tmp/long-ask.wav`。
2. `DUCKVOICE_INPUT_WAV=/tmp/long-ask.wav duckvoice run`（或 `selftest realtime --pcm /tmp/long-ask.wav` 先单验下行）。
3. 脚本断言：日志中 `realtime session ended` 的 `reason` 不是 `Goodbye`；下行总时长 ≥ 预期；`TTSResponse` 事件数 > 1。

### L2 真机自动化（一条命令，输出报告）

新增 `microduck-hd1910/firmware/duckvoice/selftest-realtime.sh`，前置：`bash ops/scripts/robot-ip.sh` 取实时 IP。

```bash
# 在 PC 上跑，脚本自己取机器人 IP（也可 DUCKVOICE_ROBOT_IP=… 覆盖）
bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh                 # 全部四个场景
bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh long-answer
bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh barge-in idle goodbye
```

脚本会临时停掉 `duckvoice.service`（独占声卡），结束或异常退出时自动拉起。

每个场景统一做三件事：

1. 板上用 `duckvoice selftest session --wav <注入语料>` 直接跑一整段真实会话（wav 当麦克风，放完继续送静音模拟常开麦）；
2. 同时用 `parec --device=aec_sink.monitor --format=s16le --rate=24000 --channels=1` 录下**实际播放声音**；
3. 结束后把 `session.log`（tracing JSON）与录音一起拉回本地分析。

产物：`/tmp/duckvoice-selftest/<时间戳>/<场景>/`（`playback.raw`、`session.log`、`report.json`、`report.txt`）。

判定指标（脚本内 python 实现，20 ms 窗）：

| 指标 | 计算 | 阈值 |
|---|---|---|
| 是否播完 | 日志 `written` ÷ `tts_bytes` | ≥98% |
| 总发声时长 | RMS ≥ max(100, 峰值×3%) 的累计 | ≥15 s |
| 重放空洞 | 连续静音时长 | **仅作参考**（内容本身句间就有 300–900 ms 停顿） |
| 自打断次数 | 无注入场景的 `barge_count` | 0 |
| 停声证据（barge-in） | 录音中出现 ≥200 ms 空洞 | 存在 |
| 会话结束原因 | 日志 `reason=` | 与场景期望一致 |

**注入语料**：用 `duckvoice selftest tts-file` 把文本合成成 16k wav，再用 python3 拼接：
- `sv-long.wav` = 提问 + 2 s 静音
- `sv-barge.wav` = 提问 + 5 s 静音 + 「等一下，先停一下。」+ 2 s 静音
- `sv-idle.wav` = 「你好呀。」+ 2 s 静音
- `sv-goodbye.wav` = 「你好呀。」+ 4 s 静音 + 「再见。」+ 2 s 静音

> 语料末尾必须留静音：服务端靠 800 ms 停顿判句，文件放完不再有帧就永远不出 ASR 终稿。
> 也正因为如此，`Source` 才需要 `DUCKVOICE_WAV_HOLD=1` 在文件放完后继续送静音，否则服务端会判音频空闲并掐断会话。

### L3 人工现场回归（真机 5 分钟）

1. 唤醒 → 让它讲一段 2 分钟的故事，全程不插话：听完整、不中断、结尾不突然消失。
2. 再讲一遍，在第 5 秒说「等一下」：立即停、能接话。
3. 讲完不说话，等 30 s：播告别语并回到待机。
4. 说「再见」：立即播告别语并待机。
5. 全程用 `journalctl -u duckvoice -f -o cat` 旁观，确认无 `barge-in` 误报。

## 6. 代码改动清单

| 文件 | 改动 |
|---|---|
| `src/session.rs` | 播放器健康检查与重建；`pending` 水位参与空闲判定；Goodbye 门控；回声比对；ASR 文本打断；450/152/153/51/52 处理；`muted` 上限；会话汇总日志；采集看门狗 |
| `src/audio.rs` | `DUCKVOICE_PULSE_SOURCE` 覆盖；`Source::reopen()` 重建采集进程；`DUCKVOICE_WAV_HOLD=1` 让 wav 源放完后持续送静音（模拟常开麦克风） |
| `src/protocol.rs` | 新增 `EV_ASR_INFO(450)`；删掉未使用的消息/事件常量，零告警 |
| `src/tts.rs` | 新增 `render_wav()`：把一句话合成成 16k wav，供自测注入语料 |
| `src/main.rs` | 新增 `selftest session`（wav 当麦克风跑真实会话）与 `selftest tts-file`；所有子命令统一初始化日志 |
| `microduck-hd1910/firmware/duckvoice/selftest-realtime.sh` | 新增：四场景自动化 + 失败重试 + 播放录音 + 报告 |
| `microduck-hd1910/firmware/duckvoice/tools/analyze_playback.py` | 新增：播放 RMS 分析与 PASS/FAIL 判定 |

## 7. 风险与回滚

- 回声比对阈值过严会漏判真实再见 → 阈值 60% 且仅作用于「播放中」，另保留 L3 人工项。
- 打断改由 ASR 文本触发后，若服务端在播放期不推 ASR，则插话仍无效 → 由 4.2.3 的计数日志判断，再决定是否开 StartSession 开关。
- 所有改动合并为一个二进制版本，保留上一版 `duckvoice` 于板上做 `mv` 回滚。

## 8. 实施与自测结果（2026-12-01）

实施顺序：加日志与计数 → 定位到 D/E（播放器静默死亡、采集断流触发服务端空闲超时）→ 实现全部修复 → 单测 → 真机四场景。

### 8.1 单元测试

`cargo test` 47 项全绿（新增：回声过滤、文本裁剪、打断证据三档、低分不误打断等 11 项）。

### 8.2 真机自测

命令：`bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh`（产物在 `/tmp/duckvoice-selftest/<时间戳>/`）

| 场景 | 结果 | 关键指标 |
|---|---|---|
| long-answer | PASS | 长故事：下行 5.72 MB / 写入 5.72 MB（100%），发声 77.8 s，`barge_count=0`，结束原因 `Idle` |
| barge-in | PASS | 插话即停：`barge-in detected kind=server score score=0.90 text="等一下"`，`barge_count=1`，写入 0.44 MB / 下行 1.42 MB（其余静音丢弃） |
| idle | PASS | 回答播完后静音 8 s → `reason=Idle`，写入 = 下行 |
| goodbye | PASS | 「再见」→ `reason=Goodbye`，播本地 `bye.wav` |

无插话场景 `barge_count=0`、无 `player write failed` / `player exited early`，自打断率为 0。

### 8.3 已知限制

- 打断后服务端仍会把这一轮的 TTS 推完（我们本地静音丢弃，等 `TTSEnded` 后再恢复），新一轮从用户**下一句**开始；若要「打断即转新问题」，需要服务端支持取消当前轮。
- 2.0 会话单次上限 5 分钟、空闲 30 s 挂断是产品约束；超长内容会被上限截断。

### 8.4 待人工验收（L3）

按第 5 节 L3 清单：长故事完整播放、播放中插话、静默 30 s 挂断、说「再见」挂断，全程 `journalctl -u duckvoice -f -o cat` 旁观无 `barge-in` 误报。

> 未提交：按项目规则，等真机人工验收通过且用户明确说「提交」后再 commit/push。

## 9. 唤醒回归：三个叠加根因（2026-12-01）

修复上述问题后出现「连唤醒词都唤不醒」，排查后是三个独立问题叠在一起：

| # | 根因 | 证据 | 修复 |
|---|---|---|---|
| 1 | 待机监听直连 ALSA `plughw:aic3104`，PipeWire 用过声卡后该路数据带约 **4400 直流偏置**、底噪 RMS≈5000、峰值 2 万+，能量 VAD 的相对阈值永远比不过 | 抓 `/tmp/mictest.raw` 算均值 4370、RMS 5000 | 待机改走 `aec_source`（`Source::open_standby`），`next_frame` 逐帧去直流；底噪峰值降到 2284 |
| 2 | `parec --channels=1` 输出**单声道**，代码按双声道读（`FRAME_SAMPLES*4`），把语音读成半速 + 混叠 | `parec ch1` 2 s≈51.8 KB、`ch2`≈102.4 KB | 按实际声道数读取（Alsa=2 / Pulse=1），单声道直通 |
| 3 | 收到 SIGTERM 后 tokio 运行时析构等待阻塞在 `read` 上的采集线程，进程不退出，留下孤儿 `arecord`/`parec` 占住声卡；重启越多越唤不醒 | `ps` 里多个 `timeout 14/25 ./duckvoice run` 存活数分钟，各自还拉起 `parec` | `run()` 结束直接 `process::exit`；所有音频子进程加 `PR_SET_PDEATHSIG=SIGKILL` |

验证方式（无需真人）：`pactl load-module module-null-sink sink_name=ducktest rate=16000 channels=1`，
用 `DUCKVOICE_PULSE_SOURCE=ducktest.monitor` 启动，`paplay --device=ducktest` 放 `小悠小悠` 的 TTS 语料，
日志依次出现 `mic level` → `utterance` → `wake word heard="小 悠 小 悠"` → `realtime session started`。

排查开关：`RUST_LOG=duckvoice=debug` 时每 2 秒一条 `mic level`（帧峰值），可区分「没读到音频」和「读到了但转不出字」。
