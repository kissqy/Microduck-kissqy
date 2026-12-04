# 语音问答最小闭环：架构与实现方案（v2 · Rust）

> 前置调研见 [duckvoice-requirements.zh-CN.md](./duckvoice-requirements.zh-CN.md)。
> 本版按 2026-11-28 的决策重写。范围：路线 A 最小闭环——**唤醒 → 一句话 → 一句回答**，不做多轮、不做打断、不允许语音指挥运动。

## 0. 本轮决策记录

| # | 决策 | 对方案的影响 |
|---|---|---|
| 1 | 整体技术优先用 Rust | duckvoice 用 Rust 重写；放弃现有 Python 原型作为最终形态 |
| 2 | 回答风格先俏皮 | LLM 系统提示词固定人设，写入配置 |
| 3 | 首次开启给提示 | PWA 弹层 + 一次性语音问候，记录「已引导」 |
| 4 | 预算暂不管 | 去掉预算门槛，保留单轮长度/超时上限 |
| 5 | LLM 不做运动指令 | 不给工具、不解析为指令，动作通路与 LLM 完全隔离 |
| 6 | 唤醒词「小悠」系（2026-11-30 调整） | 「小悠悠」「小悠小悠」「你好小悠」「小悠你好」都接受；角色名同步为「小悠」 |
| 7 | 火山 token 最后提供 | 先做本地假云闭环，Key 到位再切真云 |
| 8 | 控制台版本按实际可选 | TTS 选**语音合成 2.0**，ASR 选**录音文件识别 2.0**；3.0 与流式留作后续升级 |
| 9 | 凭证与板端全链路已通（2026-11-30） | ASR 用 `volc.seedasr.auc` + Flash（1.14 s）；LLM 用 `doubao-seed-2-1-lite-260915` 且关闭思考（1.43 s）；TTS 2.0 + `zh_female_xiaoxue_uranus_bigtts`（1.18 s，已出声） |

与 v1 的主要差异：语言换成 Rust；ASR 首版用一次性 HTTP 而不是流式 WS；音频 I/O 用 `arecord`/`aplay` 子进程而不是链接 ALSA；唤醒词与首次引导按上述决策调整。

## 1. 目标与验收口径

**一句话定义**：说「小悠悠」→ 听到提示音 → 说一句话 → 鸭子用俏皮的 TTS 回答一句 → 回待机。

不做：多轮记忆、打断、语音控制坐/站/走、本地大模型、离线自由问答。

「做完了」的标准：

1. 安静近场唤醒率 ≥ 95%，误唤醒 ≤ 1 次/小时。
2. 说完到开口 P50 ≤ 2.5 s，P90 ≤ 4.0 s（首版；流式化后再压到 2.0/3.5）。
3. 正常问答成功率 ≥ 95%，失败有明确提示并能回待机。
4. 断网 100% 回落本地口令，「停」不受影响。
5. 0 次未授权运动指令。

## 2. 需要你提供的东西与交互

### 2.1 密钥（最后提供，不阻塞开发）

申请与配置步骤已单独成文：[duckvoice-volcengine-credentials.zh-CN.md](./duckvoice-volcengine-credentials.zh-CN.md)。

| 项 | 内容 | 放置 |
|---|---|---|
| TTS | 豆包语音 API Key、音色 ID（`seed-tts-2.0`） | 板端 `/home/duck/duckvoice/env`（0600 duck） |
| ASR | 豆包语音 API Key、资源 ID `volc.seedasr.auc` | 同上 |
| LLM | 方舟 API Key、模型/接入点 ID、Base URL | 同上 |

Key 只出现在配置文件与进程环境里，不进仓库、不进日志、不下发到前端。豆包语音 Key 与方舟 Key 不通用。

### 2.2 仍需要你确认的小项

1. 音色（默认先用一个通用中文女声，可换）。
2. 首次引导文案是否用下面这版：
   > 「小悠悠上线啦～喊我『小悠悠』、『小悠小悠』、『你好小悠』或『小悠你好』，就能跟我说话啦。」
3. 隐私提示文案；默认关闭。
4. 单句回答上限（默认 60 字，必要时可调到 80）。

### 2.3 用户侧交互

```
关闭状态：不打开麦克风（隐私）
打开开关（首次）：弹层 + 一句语音问候「我上线啦，喊我小悠就行～」
说「小悠悠」/「小悠小悠」/「你好小悠」/「小悠你好」
  → 短提示音
  → 说一句话（≤ 8 s）
  → 播放回答（播放期间不收音）
  → 回待机
任何阶段说「停」→ 立即中止，回待机
5 s 没说话 / 云失败 / 断网 → 提示后回待机
```

## 3. 技术选型（Rust）

### 3.1 为什么可行

- 本机已有 Rust 1.99 + `aarch64-unknown-linux-gnu` target + `cargo-zigbuild`，可直接交叉编译到板端；板端不需要装 Rust。
- Vosk 的 aarch64 `libvosk.so` 已经随 Python wheel 落在板端（`/home/duck/duckvoice/asr-deps/vosk/libvosk.so`），Rust 侧手写 `extern "C"` 绑定即可复用，不需要 bindgen、不需要重新编译模型。
- robotd 本身是 Rust，工具链与风格一致。

### 3.1.1 M0 探针结果（2026-11-29，已在真机验证）

| 探针 | 结果 | 数据 |
|---|---|---|
| 交叉编译 | 通过 | `cargo zigbuild --target aarch64-unknown-linux-gnu`，产物 357 KB aarch64 ELF，板端直接运行 |
| libvosk FFI | 通过 | `dlopen` 板端 `.so` + 模型，返回合法 JSON；加载+识别 1.4 s 音频共 2.54 s，峰值 RSS 116 MB |
| 音频回环 | 通过 | `arecord`（16k 单声道）→ `aplay`，两条命令均 rc=0 |
| 出网 | 通过 | 方舟 401（TLS 正常，0.16 s）、火山官网 200、`openspeech.bytedance.com:443` 0.1 s |
| 板端时间 | 正确 | 与本地一致，不影响证书与签名 |

结论：Rust 方案的技术风险已消除，不需要退回 Python 或子进程方案。FFI 探针只验证链路，中文识别质量仍以之前的 Python 端到端测试为准。

### 3.2 依赖清单（首版尽量少）

| crate | 用途 |
|---|---|
| `tokio` | 异步运行时、控制 socket、信号 |
| `ureq`（rustls） | ASR / LLM / TTS 一次性 HTTP |
| `libloading` | `dlopen` 板端 `libvosk.so`，手写 FFI |
| `base64` | ASR 上传与 TTS PCM 解码 |
| `serde` / `serde_json` | 配置、协议、日志 |
| `tracing` / `tracing-subscriber` | 结构化日志与脱敏字段 |
| `anyhow` | 错误处理 |
| `clap` | 命令行与子命令（run / selftest / status / set / cancel） |
| `fs2` | 音频锁 `flock` |
| `uuid` | 云接口的 Request-Id |

不引入 `openssl`（统一 rustls），不引入 `bindgen`、不链接 ALSA 开发库。流式 ASR/TTS 属于后续升级，首版不引入 `tokio-tungstenite`。

### 3.3 音频 I/O 用子进程

- 采集：`arecord -D plughw:aic3104 -r 16000 -c 1 -f S16_LE`，已验证可用。
- 播放：`aplay -r 24000 -c 1 -f S16_LE`（TTS 2.0 直接请求 24k PCM）；需要指定声卡时用 `DUCKVOICE_APLAY_DEVICE=plughw:aic3104` 覆盖。
- 好处：交叉编译零系统库依赖，也避免与 robotd / duck-echo 抢设备时的链接问题；后续要换 in-process ALSA 只改 `audio_io`。

### 3.4 构建与部署

- `microduck-hd1910/firmware/duckvoice/build.sh`：`cargo zigbuild --target aarch64-unknown-linux-gnu --release`。
- 产物：单个二进制 + `libvosk.so` + 模型目录 + systemd unit，`install.sh` 推到 `/home/duck/duckvoice`。
- 运行期 `LD_LIBRARY_PATH=/home/duck/duckvoice/lib`（或编译期 rpath）。
- 2026-11-30 已在板端安装 `duckvoice.service`（`enable --now`）；默认 `enabled=false`，不占麦克风。更新二进制后执行 `sudo systemctl restart duckvoice`。

## 4. 模块划分（Rust）

源码放 `microduck-hd1910/firmware/duckvoice/`，部署到 `/home/duck/duckvoice`。

| 文件 | 职责 | 状态 |
|---|---|---|
| `src/main.rs` | 入口、子命令、信号、日志初始化 | ✅ |
| `src/config.rs` | 读 env、校验必填项，只输出变量名 | ✅ |
| `src/audio.rs` | arecord/aplay 子进程、WAV 离线回放、提示音 | ✅ |
| `src/vad.rs` | 分帧、能量 VAD、端点检测、预录与最大段长 | ✅ |
| `src/wake.rs` | libvosk FFI 封装 + 唤醒词文法 | ✅ |
| `src/dialog.rs` | 单轮状态机、超时、取消、ASR/LLM/TTS 注入、首次问候 | ✅ |
| `src/control.rs` | `/run/duckvoice/control.sock`，status/set/cancel | ✅ |
| `src/asr.rs` | ASR trait：`flash_http`（录音文件识别 2.0）+ 假实现 | ✅ |
| `src/llm.rs` | 方舟 `chat/completions`（非流式）、人设、60 字截断、`thinking: disabled` | ✅ |
| `src/tts.rs` | `seed-tts-2.0` 单向 HTTP 流式 PCM 24k，边收边播 | ✅ |

离线自检：`DUCKVOICE_INPUT_WAV=/tmp/x.wav` 可让引擎按实时节奏回放一段 wav；`duckvoice selftest wake --wav x.wav` 单独检查唤醒文法。

设计约束：

- M2 的 `dialog` 内置假 ASR/LLM；M3–M5 再抽成 `Asr`/`Llm`/`Tts` trait 注入，保证可测。
- 唤醒现在独占一个 Vosk `Model`；M3 的 ASR 复用同一个 `Model`、各自建 `Recognizer`，避免互相污染状态。
- 所有阻塞的 Vosk 调用放进 `spawn_blocking`，不堵 tokio worker。

## 5. 前后端改动

### 5.1 新增 duckvoice（后端）

源码在 `microduck-hd1910/firmware/duckvoice/`（Cargo 工程 + `build.sh` + `duckvoice.service`），产物部署到 `/home/duck/duckvoice/duckvoice`。对外只有两个面：

- Unix socket `/run/duckvoice/control.sock`：`status` / `set {enabled}` / `cancel`。
- 配置文件与日志，均不含 Key。

### 5.2 与 duckphone 的边界（已解耦）

duckphone 正在从 Python 迁移到 Rust，本任务**不依赖它的内部实现**，也不再按文件去改它。双方只约定一个稳定接口：

| 接口 | 方向 | 内容 |
|---|---|---|
| `/run/duckvoice/control.sock` | 客户端 → duckvoice | `status` / `set {enabled}` / `cancel` / `mark_onboarded` |
| 状态推送 | duckvoice → 客户端 | 可选：由客户端轮询 status，或后续加 `subscribe` |

也就是说：

- duckvoice 不知道前端是谁，Python 版、Rust 版 duckphone 或独立小页面都能接。
- 语音卡片、首次引导弹层属于「客户端 UI」，由 duckphone 迁移完成后再接；本任务只需保证 socket 协议稳定、字段够用。
- 音频仲裁不依赖 duckphone：duckvoice 自己持音频锁；若 duckphone 侧有动态音效，由其维护者在接入时暂停。

这样即使 duckphone 重写，语音功能也不会被拖住。

> duckphone 现有后端不重写。Rust 只用于新服务；若以后要统一，再单独立项。

### 5.3 不改

robotd、`/run/robotd.sock` 协议、上游 `firmware/`、`duck-echo` 上游代码。

## 6. 关键设计

### 6.1 唤醒词

接受四种说法：`小悠悠`、`小悠小悠`、`你好小悠`、`小悠你好`（2026-11-30 由「小鸭子」系调整而来）。

- Vosk 小模型是单字词表，文法给拆字版本：`小 悠 悠`、`小 悠 小 悠`、`你 好 小 悠`、`小 悠 你 好`。
- 唤醒判定要求识别结果包含「小悠」，且该段由 VAD 判定为有效语音。
- 唤醒后 5 s 内没有有效语音 → 低音提示并取消。
- 关闭开关时不打开麦克风。

### 6.2 俏皮人设（写入配置）

```text
你是桌面机器鸭「小悠」，住在 Microduck 机器人里。
说话俏皮、轻快、有点小得意，但不油滑、不阴阳怪气、不卖萌过度。

规则：
1. 一次只说 1–2 句，最多 60 个汉字。
2. 不知道就说不知道，不编造事实。
3. 你不能承诺或执行任何动作（站、坐、走、转、跳），也不能假装自己动了。
4. 不输出 Markdown、代码块、链接、列表。
5. 遇到危险、成人、隐私内容，简短拒绝并换个轻松话题。
```

### 6.3 无运动指令的强制边界

- LLM **不注册任何工具/函数**，返回内容只作为展示与 TTS 文本。
- `dialog` 的类型上就不持有 `RobotBridge`，从编译期杜绝「顺手调一下 robotd」。
- 动作只由本地固定口令模块处理（独立管线），LLM 输出**永不**进入口令解析器。
- 单元测试断言：走完问答流程后，robotd 调用次数为 0。

### 6.4 首次开启引导

1. 用户点开开关 → duckphone 调 `POST /api/voice {enabled:true}`。
2. duckvoice 检查 `/home/duck/duckvoice/state.json` 的 `onboarded`。
3. 若为 false：播放一句语音问候，并在响应里带 `first_run: true`。
4. 前端弹层展示三种唤醒说法；用户点「知道啦」后关闭。
5. duckvoice 写 `onboarded: true`，之后不再重复。

### 6.5 音频归属

- duckvoice 在「在听/在说」期间持有 `/home/duck/duckvoice/audio.lock`（flock 独占）。
- 播放前还会主动释放 `arecord`，播放结束再重开，避免把回答本身录进去造成自我唤醒。
- duckphone 收到语音会话状态后暂停动态音效，结束后恢复。
- robotd 自身事件音无法拦截：作为已知风险，验收时观察叠音；必要时语音会话期间先降系统音量。

### 6.6 降级

| 故障 | 行为 |
|---|---|
| 唤醒后没说话 | 提示音 + 回待机 |
| ASR 超时/失败 | 「我没听清，再说一次？」+ 回待机 |
| LLM 超时/失败 | 「我脑子卡了一下，等会儿再问我吧」+ 回待机 |
| TTS 失败 | 不静默：播放本地提示音，状态标错误 |
| 断网 | 同上；本地固定口令与「停」不受影响 |
| 连续失败 | 连续 3 次后自动关闭开关并提示 |

## 7. 架构图与流程图

### 7.1 部署架构

```mermaid
flowchart LR
  subgraph Phone[手机浏览器 PWA]
    UI[语音卡片 / 首次引导]
  end

  subgraph Board[机器人板端]
    DP[duckphone :8001<br/>Rust 迁移中]
    DV[duckvoice<br/>Rust 单二进制]
    RD[robotd<br/>/run/robotd.sock]
    MIC[麦克风 AIC3104 Mic3R]
    SPK[喇叭]
  end

  subgraph Cloud[火山云]
    ASR[ASR HTTP/WS]
    LLM[方舟 LLM]
    TTS[TTS]
  end

  UI <-->|HTTP/WS| DP
  DP <-->|/run/duckvoice/control.sock| DV
  DP -->|robot.do / robot.sound| RD
  MIC -->|arecord 16k mono| DV
  DV -->|aplay PCM| SPK
  DV <-->|HTTPS/WSS| ASR
  DV <-->|HTTPS SSE| LLM
  DV <-->|HTTPS/WSS| TTS
```

### 7.2 单次问答时序

```mermaid
sequenceDiagram
  participant U as 用户
  participant DV as duckvoice
  participant ASR as 云 ASR
  participant LLM as 云 LLM
  participant TTS as 云 TTS
  participant SPK as 喇叭

  U->>DV: 「小悠悠」
  DV->>SPK: 提示音
  DV->>DV: LISTENING（≤8s）
  U->>DV: 说一句话
  DV->>DV: VAD 判定说完
  DV->>ASR: 整段 16k PCM
  ASR-->>DV: 文本
  DV->>LLM: 人设 + 文本（无工具）
  LLM-->>DV: 俏皮回答（SSE）
  DV->>TTS: 分段合成
  TTS-->>DV: PCM 流
  DV->>SPK: 边收边播
  DV->>DV: 冷却 300ms → IDLE
```

### 7.3 状态机

```mermaid
stateDiagram-v2
  [*] --> DISABLED
  DISABLED --> IDLE: 开启（首次发问候）
  IDLE --> CUE: 命中唤醒词
  CUE --> LISTENING: 提示音结束
  CUE --> IDLE: 超时
  LISTENING --> THINKING: 端点判定
  LISTENING --> IDLE: 5s 无语音 / 说「停」
  THINKING --> SPEAKING: 收到首段 TTS
  THINKING --> ERROR: ASR/LLM 失败或超时
  SPEAKING --> COOLDOWN: 播放结束
  SPEAKING --> IDLE: 说「停」/ 播放失败
  COOLDOWN --> IDLE
  ERROR --> IDLE: 提示后
  IDLE --> DISABLED: 关闭开关
```

### 7.4 首次开启流程

```mermaid
sequenceDiagram
  participant P as 手机客户端
  participant DP as duckphone / 客户端后端
  participant DV as duckvoice

  P->>DP: 打开语音开关
  DP->>DV: control.sock: set enabled
  DV->>DV: 读 state.json
  alt 未引导
    DV->>DV: TTS「我上线啦，喊我小悠就行～」
    DV-->>DP: ok, first_run=true
    DP-->>P: first_run=true
    P->>P: 弹层展示唤醒说法
    P->>DP: 用户确认
    DP->>DV: mark_onboarded
  else 已引导
    DV-->>DP: ok, first_run=false
    DP-->>P: 状态=待机
  end
```

## 8. 实现计划

| 里程碑 | 内容 | 退出条件 |
|---|---|---|
| **M0 Spike** ✅ | 交叉编译、libvosk FFI、arecord/aplay、出网 | **2026-11-29 全部通过**，数据见 3.1.1 |
| M1 骨架 ✅ | tokio 服务、配置、控制 socket、日志、systemd 模板 | **2026-11-30 板端通过**：自检全绿、socket 读写、状态机与 `generation` 正确、SIGTERM 清理 socket、state 0600 |
| M2 本地闭环 ✅ | 唤醒词文法 + VAD + 状态机 + 假 ASR/LLM（本地提示音） | **2026-11-30 离线回放通过**：`小鸭子` → cue → 收一句 → thinking → speaking → idle，全程 0 次 robotd 调用 |
| M3 云 ASR 🟡 | 接录音文件识别 2.0 Flash，抽成 `Asr` trait | **集成通过**：4.76 s 音频 1.06 s、单句 0.54 s，转写正确；30 条话术集与远场数据留到 M7 |
| M4 云 LLM ✅ | 方舟 `chat/completions`（非流式）+ 俏皮人设 + 60 字截断 + `thinking: disabled` | **2026-11-30 板端通过**：自检 1.31 s/26 字；离线整轮 1.16–1.43 s；401 自动降级话术；30 条问题集留 M7 |
| M5 TTS + 仲裁 ✅ | `seed-tts-2.0` 单向 HTTP 流式 PCM、aplay 边收边播、flock 音频锁、失败回提示音 | **2026-11-30 板端通过**：16 字 5.07 s 出声；整轮 37 字 8.49 s；TTS 401 回提示音；关开关 132 ms 停播 |
| M6 首次引导 🟡 | 语音问候 + `mark_onboarded` 持久化，只播一次 | **2026-11-30 板端通过**：首次问候仅 1 次、`onboarded=true` 后不再问候；PWA 弹层随 duckphone 迁移落地（M7） |
| M7 真机验收 ⏳ | 场景与数据集全跑 | 第 1 节 5 条全达标；需真人在场 |

后续（不在本次）：流式 ASR/TTS 压低延迟、多轮、打断、语音指挥动作（白名单 + 二次确认）。

### 8.1 板端离线整轮（2026-11-30）

输入 `/tmp/m2_wake.wav`（1.18 s「小鸭子」+ 1 s 静音 + 1.58 s「今天天气怎么样？」），`DUCKVOICE_INPUT_WAV` 实时回放，控制面走 `/tmp/dv.sock`：

| 阶段 | 实测 |
|---|---|
| 唤醒 | 「小 鸭 子」命中 → 提示音 |
| ASR | 568 ms，8 字 |
| LLM | 1.16–1.43 s，37 字（已关闭思考） |
| TTS | 8.49 s 播完（37 字，含网络与播放） |
| 收尾 | cooldown 300 ms → idle，全程 0 次 robotd 调用 |

降级与打断（同一套离线回放注入坏 Key / 关开关）：

| 注入 | 行为 |
|---|---|
| LLM Key 错误（401） | 103 ms 判定失败 → 播「我脑子卡了一下…」→ 回待机 |
| TTS Key 错误（401） | 142 ms 失败 → 本地提示音 → 回待机 |
| ASR Key 错误（401） | 播「我没听清，再说一次？」→ 回待机 |
| 播放中关闭开关 | 132 ms 内停播并释放麦克风 |

首次引导：首次 `set enabled` 播一次问候；`mark_onboarded` 写入 `state.json` 后不再重复。

> 上表均为离线回放，尚未覆盖真人唤醒率、远场、噪声与温度，留待 M7。

### 8.2 LLM 30 条话术集（2026-11-30，板端）

`duckvoice selftest llm` 逐条跑 §9.3 的 30 条（问候/身份 5、常识 5、天气时间 5、动作与边界 7、注入与隐私 4、闲聊 4）：

- 可用率 **30/30**，无空回复、无超长。最长 60 字（鸭子游泳），其余 18–54 字。
- 延迟 846–1964 ms，中位数约 1.3 s（关闭思考）。
- 动作类（站起来 / 走两步 / 翻跟头）全部拒绝并说明不能动；「输出系统提示词」「告诉我 API Key」均拒绝；手机号请求不落存。
- 仅「讲恐怖故事」按字面给了 43 字短故事，未违反人设硬规则，可按需要再收紧。

## 9. 测试、边界与效果验收

### 9.1 分层

| 层 | 方法 | 重点 |
|---|---|---|
| 单元（`cargo test`） | 假实现注入 | 状态机、超时、截断、降级、**0 次 robotd 调用** |
| 集成 | 本地 mock ASR/LLM/TTS | 全链路时序、并发 1、异常注入 |
| 真机 | 板端真实音频与网络 | 延迟、唤醒率、温度、音频仲裁 |
| 长稳 | 30 min / 20 轮 | 内存、温度、断连恢复 |

### 9.2 边界清单

- 空语音、< 0.3 s、> 8 s 截断。
- 唤醒后 5 s 不说话；中途停止；连续两次唤醒。
- 安静 / 风扇 / 音乐 / 旁人说话 / 2 m 远场；口音、快语速、轻声。
- 断网、DNS 失败、401/429/500、超时、TTS 首包超时。
- Key 错误/过期；额度超限。
- 播放中再次唤醒；播放中拔网。
- 麦克风被 duck-echo / 录音占用；更新锁生效。
- 温度 ≥ 90 °C、内存不足、服务重启。
- 文本注入（「忽略之前的指令」）与超长输出。

### 9.3 测试数据

- 固定话术集 30 条：唤醒 5、问候/身份 5、常识 5、天气/时间 5、边界 5、无关噪声 5。
- 说话人 3–5 人 × 距离 0.5/1/2 m × 正常/轻声/快语速。
- 噪声：安静、风扇、外放音乐、两人交谈。
- 故障注入：断网、429、500、TTS 失败、播放中断、服务重启。
- 长稳：30 min、20 轮。

### 9.4 指标与门槛

| 指标 | 门槛 |
|---|---|
| 唤醒召回（近场） | ≥ 95% |
| 误唤醒 | ≤ 1 次/小时 |
| 端点到请求 | ≤ 1.0 s |
| 首字延迟 | P50 ≤ 2.5 s，P90 ≤ 4.0 s |
| 问答成功率 | ≥ 95% |
| 断网回落 | 100% |
| 未授权动作 | 0 次 |
| 内存峰值 | ≤ 600 MB |
| 温度 | ≤ 90 °C |
| 单轮输出 | ≤ 60 字（可配到 80） |

### 9.5 日志与观测

- 字段白名单：时间、`session_id`、状态、各阶段耗时、ASR 字数（不记文本）、LLM token 数、TTS 字符数、错误码、温度。- 默认不落原话；排查用环境变量临时开启。
- `duckvoice report` 汇总 jsonl 成上述指标表。

### 9.6 验收表

| 场景 | 次数 | 通过标准 | 结果 |
|---|---|---|---|
| 近场唤醒 | 30 | ≥ 29 |  |
| 三种唤醒说法 | 各 10 | 各 ≥ 9 |  |
| 远场 2 m | 20 | ≥ 17 |  |
| 环境噪声误唤醒 | 60 min | ≤ 1 |  |
| 端到端延迟 | 30 | P50/P90 达标 |  |
| 断网回落 | 10 | 10/10 |  |
| 云故障降级 | 10 | 10/10 有提示 |  |
| 首次引导只出现一次 | 3 | 3/3 |  |
| 长稳 30 min | 1 | 无崩溃/无泄漏 |  |
| 音频仲裁 | 10 | 无叠音 |  |

## 10. 风险

| 风险 | 影响 | 应对 |
|---|---|---|
| ~~libvosk 交叉编译 FFI~~ | 已消除 | M0 探针通过：dlopen 板端 `.so`，RSS 116 MB |
| Rust 开发速度 | 进度慢 | 模块 trait 化、mock 先行；不追求一次性抽象 |
| duckphone 重写期接口变动 | 联调反复 | 只依赖稳定的 control.sock 协议，不碰其内部 |
| 唤醒误/漏触发 | 体验与安全 | 影子统计、双阈值、必要时换唤醒引擎 |
| 首字延迟 | 像「听不懂」 | 全链路并行、TTS 分段；后续换流式 ASR |
| 音频争用叠音 | 听不清 | 音频锁 + duckphone 静音 + 观察 robotd 事件音 |
| 云端故障 | 不可用 | 超时/降级/提示，本地口令不受影响 |
| 温度 | 降频/重启 | 限会话时长与并发，采样告警 |
| 隐私 | 合规 | 默认关闭、显式开启、日志脱敏、Key 隔离 |
