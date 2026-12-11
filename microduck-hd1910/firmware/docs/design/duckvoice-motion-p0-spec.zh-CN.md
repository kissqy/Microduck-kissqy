# duckvoice 语音控制行走与动作：P0 实现规格

> 依据：`duckvoice-motion-commands.zh-CN.md`（调研结论）与用户已确认的四项决策。
> 分支：`Microduck-kissqy` `dev`。只改 `microduck-hd1910/firmware/duckvoice/` 与 `duckvoice.service`。
> 不改 robotd、不改 JSON-RPC 协议、不改网页/手机端。**不提交、不推送；部署/重启按用户明确指令执行。**

## 1. 目标与范围

P0 交付：在现有 duckvoice 上增加「说固定口令 → 机器人走/停/坐/站/技能」的确定性执行链路，且原有唤醒、问答、TTS、插话、再见、空闲挂断行为不变。

纳入 P0：

- 单步：走一步 / 退一步 / 左横移 / 右横移 / 左转 / 右转（有界脉冲）。
- 连续：「往前走 / 向前走 / 前进」持续到「停」、8 s 上限、会话结束、跌倒、策略停止或被新口令抢占。
- 「停 / 停下 / 停下来 / 停住 / 站住 / 别动」：partial ASR 即触发 `robot.stop`，最高优先。
- 坐 / 站（`robot.do sit_toggle` 与 `robot.init`）。
- 预留技能口令：原地踏步 `march`、深蹲 `crouch`；运行时按 `robot.policies.skills` 判断，未安装则拒绝并放失败提示音。
- 失败提示音 `prompts/motion-deny.wav`。
- realtime 链路与单轮降级链路都生效。
- 权限（`SupplementaryGroups=robot`）与更新锁预检。

不纳入 P0：头动作、声音、`robot.action` 手势、连续后退/转向、ToF 近障、手机端开关、结果回注对话。
（2026-12-03 已按用户要求完成 P1 扩展：头动作/声音/手势/全部技能与近似词，见设计文档 §4.0；连续后退/转向、ToF 仍未做。）

## 2. 架构

```
ASR 451 partial ──► commands::is_stop() ──► Motion::stop()
ASR 459 final   ──► commands::parse()  ──► Motion::handle()
                                              │
                                              ├─ 未命中：返回 None，对话原样走 LLM/TTS
                                              └─ 命中：worker 线程
                                                    ├─ 预检（更新锁 / 会话 / policies / phone）
                                                    ├─ 单步：20 Hz robot.move × pulse_ms → robot.stop
                                                    ├─ 连续：20 Hz 直到取消/上限/异常 → robot.stop
                                                    └─ 失败：本地播 motion-deny.wav（避开 TTS）
LLM：无 socket、无 tool，类型上拿不到 Motion。
```

硬边界：

1. 动作只来自 `commands::parse()` 的固定文法，LLM 无执行通路。
2. 只在 ASR 文本上执行，且必须 `!is_echo()`。
3. 所有出口都发 `robot.stop`；停发时 robotd 的 500 ms deadman 兜底。

## 3. 文件与函数级改动

### 3.1 `Cargo.toml`

新增依赖：

```toml
duck-ipc-proto = { path = "../duck-ipc-proto" }
```

### 3.2 `src/config.rs`

新增：

```rust
#[derive(Debug, Clone)]
pub struct MotionConfig {
    pub enabled: bool,
    pub socket_path: PathBuf,
    pub vx: f64,
    pub vy: f64,
    pub vyaw: f64,
    pub pulse_ms: u64,
    pub max_ms: u64,
    pub continuous_max_ms: u64,
    pub deny_wav: String,
}
```

`Config` 增加 `pub motion: MotionConfig`；`ConfigView` 增加 `pub motion: bool`。

环境变量（缺省值）：

| 键 | 缺省 |
|---|---|
| `DUCKVOICE_MOTION` | `on`（`off` = 完全旧行为） |
| `DUCKVOICE_WALK_VX` | `0.12` |
| `DUCKVOICE_WALK_VY` | `0.08` |
| `DUCKVOICE_WALK_VYAW` | `0.5` |
| `DUCKVOICE_WALK_PULSE_MS` | `1000` |
| `DUCKVOICE_WALK_MAX_MS` | `1500` |
| `DUCKVOICE_WALK_CONTINUOUS_MAX_MS` | `8000` |
| `DUCKVOICE_ROBOT_SOCKET` | `/run/robotd.sock` |
| `DUCKVOICE_MOTION_DENY_WAV` | `/home/duck/duckvoice/prompts/motion-deny.wav` |

同步更新 `control.rs` 测试里的 `Config` 字面量。

### 3.3 `src/commands.rs`（新增，纯函数）

```rust
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction { Forward, Back, Left, Right, TurnLeft, TurnRight }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Walk { direction: Direction, continuous: bool },
    Stop,
    Sit,
    Stand,
    Skill(&'static str),
}

pub fn parse(text: &str) -> Option<Command>;
pub fn is_stop(text: &str) -> bool;
pub fn confirmation(command: Command) -> &'static str;
```

规则（移植 `duck-echo/voice_commands.py`，Apache-2.0 署名保留在文件头）：

- 归一化：去空白与 `，。！、,.!?？`；含引号/`unk`/否定词（不/别/甭/勿）/顺序词（再/然后/接着/之后）整句拒绝。
- 称呼（小鸭子/鸭子/鸭鸭）作分隔符；任一段认不出整句不执行；空段拒绝。
- 每段去前缀「请」、后缀「吧」「一下」，重复整段 squash，再查精确表。
- 一句最多识别 3 个动作；出现 `Stop` 只返回 `Stop`。P0 执行器一次只做一个动作，多动作整句拒绝（不排队）。
- 裸「走」「动」「来」不执行；「停」单字允许。
- 精确表（P0）：
  - 走一步：`走一步/走一小步/向前一步/前进一步`
  - 连续：`往前走/向前走/前进`
  - 后退：`退一步/后退/往后退`
  - 左移：`向左走一步/往左/左移/向左`
  - 右移：`向右走一步/往右/右移/向右`
  - 左转：`左转/向左转/往左转`
  - 右转：`右转/向右转/往右转`
  - 停：`停/停下/停下来/停住/站住/别动/停止/停一下`
  - 坐：`坐下/坐下来/坐`
  - 站：`站起来/站起/起立/起来/站`
  - 预留：`原地踏步/踏两步/踏步` → `Skill("march")`；`蹲一下/深蹲/蹲下` → `Skill("crouch")`
- `is_stop()` 是**整句严格匹配**（归一化后完全等于停词），不复用 `session::is_stop_request()`（那是 `contains`，不能用于动作）。
- `confirmation()` 返回一句 10 字内确认语，单轮降级链路用它跳过 LLM。

单元测试：每条口令/同义词、否定、引用、顺序词、多动作、「停」优先、裸「走」拒绝、称呼分隔、`is_stop` 不匹配长句。

### 3.4 `src/motion.rs`（新增）

对外：

```rust
pub struct Motion { /* config + cancel flag + generator + job channel + audible flag */ }

impl Motion {
    pub fn start(config: MotionConfig) -> std::io::Result<Arc<Self>>;
    /// 解析并派发；返回命中的命令（未命中返回 None）。
    pub fn handle(&self, text: &str) -> Option<Command>;
    /// 立即作废当前动作并异步发 robot.stop。
    pub fn stop(&self);
    /// 供会话/单轮链路标记「正在播 TTS」，失败音据此避让。
    pub fn set_audible(&self, audible: bool);
}
```

内部与可测试性：

```rust
pub(crate) trait Robot: Send + 'static {
    fn call(&mut self, call: &Call, timeout: Duration) -> Result<serde_json::Value, String>;
    fn notify(&mut self, call: &Call) -> Result<(), String>;
    fn phone_state(&self) -> Option<PhoneState>;
}
```

- `SocketRobot`：`UnixStream` 阻塞 JSON-RPC；`notify` 用常驻连接（断线重连一次），`call` 每次新连接、300 ms 读写超时；后台线程用 `robot.subscribe {hz:10, profile:phone}` 维护最新 `PhoneState`（失败 500 ms 重连）。
- 预检（纯函数 `preflight(&mut dyn Robot, Command) -> Result<(), String>`）：
  1. `/run/microduck-updater/installing` 存在 → 拒绝。
  2. `/var/lib/microduck-helper/native-update/journal.json` 的 `active/restore_pending/cleanup_pending` 任一为真，或 native 排除标记存在 → 拒绝。
  3. `/run/padd/mapping-state.json` 存在且 `output_blocked == true`（或解析失败）→ 拒绝。
  4. `robot.remoteSessionActive` 为 `active` → 拒绝。
  5. `robot.policies`：`mode == "walk"`、`sitting != Some(true)`、`homed != Some(false)`、`walk` 槽有 `path` 且无 `error`。
  6. 缓存的 `PhoneState`（无则拒绝「状态未就绪」）：`safety.fallen == false`、`sitting == false`、`move.requested` 绝对值均 ≤ 0.02。
  7. `enabled == false`：`robot.enable {on:true,toggle:false}`，在 3 s 内每 100 ms 回读 `PhoneState`，仍 false → 拒绝。
  8. `Skill(name)`：`policies.skills` 不含该名 → 拒绝「技能未安装」。
- 执行：
  - `Walk`：20 ms 一帧 `robot.move`；单步时长 `min(pulse_ms, max_ms)`；连续时长 `continuous_max_ms`，每 200 ms 检查跌倒/停止/坐着/`enabled=false`，取消则退出。
  - `Sit` / `Stand`：按 `PhoneState.sitting` 选 `sit_toggle` 或 `robot.init`，再尝试 ensure enable；不走进度脉冲。
  - `Stop`：只 `robot.stop`，不做预检。
  - 所有 walk 出口：`robot.stop` 请求 + 一帧零速度 `robot.move`。
  - 新口令：`handle` 递增 generation 并 cancel 旧任务；worker 每 20 ms 比对。
- 失败音：预检失败时，若 deny wav 存在，最多等 3 s 直到 `audible == false`，再 `audio::play_file`；每句命令最多一次。成功不播。
- 不记原话；只记 `action`、`ms`、`result`、`reason`。

单元测试（不依赖真实 socket）：
- 用 `FakeRobot` 实现 `Robot`：记录 `robot.move` 帧数与 `robot.stop` 次数/时刻。
- 单步：`pulse_ms=60` 时帧数 ≥ 2 且以 stop 收尾。
- 连续：`continuous_max_ms=120` 到时自动停；`stop()` 后 50 ms 内收到 stop。
- 预检：更新锁、跌倒、sitting、别人 `move.requested`、技能未安装各自拒绝且不产生 `robot.move`。
- 失败音只触发一次（用可注入的播放回调计数）。

### 3.5 `src/session.rs`

- `pub fn run(config, source, options, motion: Option<Arc<Motion>>, stale)` 与 `run_async` 增加 `motion` 参数。
- `451 EV_ASR_RESPONSE`：在算出 `echo` 后，若 `motion.is_some() && !echo && !spoken.is_empty() && commands::is_stop(&spoken)` → `motion.stop()`。
- 各 barge-in 分支（local vad / server flag / asr text / new question）在置 `barge` 的同时调用 `motion.stop()`。
- `459 EV_ASR_ENDED`：取 `last_asr_text`；若 `motion.is_some() && !last_asr_text.is_empty()` 且**不在出声**（`!recently_audible`）或 `!is_echo(...)` → `motion.handle(&last_asr_text)`；随后清空。回声过滤只在正在出声时生效，避免机器人上一轮说过「好，走一步」把用户重复口令误吞。
- 循环退出后统一 `motion.stop()`。
- `start_session_payload(config, session_id, motion_enabled)`：`motion_enabled` 为真时用新的人设（允许动作、只做简短确认、不编造动作结果、不碰电源），否则保持 `DEFAULT_ROLE`；`DUCKVOICE_SYSTEM_ROLE` 仍优先。
- 不改 `is_stop_request`（仍用于打断），避免回归。

### 3.6 `src/dialog.rs`

- `Engine` 增加 `motion: Option<Arc<Motion>>`；`Engine::new` 在 `config.motion.enabled` 时 `Motion::start(config.motion.clone())`。
- `run_realtime`：`session::run(..., self.motion.clone(), stale)`。
- 单轮 `answer()`：ASR 成功且未 stale 后，若 `self.motion` 命中 `commands::parse()`：
  - `self.pause_input()`；`motion.set_audible(true)`；本地 TTS 播 `commands::confirmation(cmd)`（无 TTS 退提示音）；`motion.set_audible(false)`；
  - 调用 `motion.handle(&question)` 派发执行；**跳过 LLM**，直接返回。
- `reset()` 与 generation 变化时调用 `motion.stop()`；关闭语音时也停。
- 单轮 TTS 播放期间同样 `set_audible(true/false)`，让失败音避让。

### 3.7 `src/main.rs`

- `mod commands; mod motion;`。
- `selftest_session` / `selftest_pcdemo` 调 `session::run(..., None, ...)`。

### 3.8 `duckvoice.service`

`[Service]` 增加：

```ini
SupplementaryGroups=robot
```

（`/run/robotd.sock` 为 `0660 root:robot`；与 `btd.service` 同一做法。）

## 4. 关键行为决策（已定，不再讨论）

| 场景 | 决策 |
|---|---|
| 「走一步」 | 单步脉冲，默认 1.0 s、0.12 m/s；上限 1.5 s |
| 「往前走」 | 连续 20 Hz，直到「停」/8 s/会话结束/跌倒/策略停/新口令 |
| 其他方向 | P0 单步 |
| 「停」 | partial 即停；整句严格匹配；`robot.stop` 清 owner |
| 失败反馈 | 本地 `motion-deny.wav`，避开 TTS，超 3 s 丢弃 |
| 原地踏步/深蹲 | 口令保留；技能未安装则拒绝并放失败音 |
| motion=off | 不构造 Motion、不解析、不连 robotd，完全旧行为 |
| LLM | 无运动通路；realtime 人设改为「知情播音员」 |

## 5. 回归与安全约束

- 关键路径不阻塞：所有 robotd 调用 300 ms 超时；worker 独立线程；异常只记日志。
- 未命中口令：459 原样走 LLM/TTS。
- 不改唤醒/ASR/TTS/LLM 接口。
- `is_echo` 拦截机器人自说自话；机器人回答含口令时不执行。
- 更新/改键/遥操作/跌倒/坐着/别人驾驶：预检拒绝。
- 停止链路：partial 停、连续上限、会话结束、barge-in、关闭开关、`cancel`、worker 退出、deadman。

## 6. 验证

PC：

```bash
cd microduck-hd1910/firmware
cargo test -p duckvoice
cargo build -p duckvoice
```

覆盖：parser 全部规则；motion 单步节奏/连续上限/50 ms 内停/预检拒绝/失败音一次；`DUCKVOICE_MOTION=off` 时无 robotd 调用。

真机（2026-12-03 已部署，待人工口令验收）：

1. `DUCKVOICE_MOTION=off` 部署，回归唤醒/问答/打断/再见/空闲/关闭。
2. 打开 motion：`走一步`、`往前走`→`停`、`往前走` 不说停等 8 s、坐着说 `走一步`、手柄驾驶时说 `走一步`、回声句、robotd 不可达。
3. `robotctl policy list` 确认 `march`/`crouch` 是否存在；不存在时口令应拒绝并放提示音。

## 7. 交付物

- 代码：`Cargo.toml`、`config.rs`、`commands.rs`、`motion.rs`、`session.rs`、`dialog.rs`、`main.rs`、`duckvoice.service`。
- 素材：`prompts/motion-deny.wav`（用 `duckvoice selftest tts-file` 生成；仓库内只记录命令，不生成二进制）。
- 文档：本规格与 `duckvoice-motion-p0-tasks.zh-CN.md`；设计结论仍以 `duckvoice-motion-commands.zh-CN.md` 为准。
- **不提交、不推送**；部署与重启已按用户指令于 2026-12-03 执行（见 tasks 的部署记录）。

## 8. 需要审批的点

1. 上述文件级改动与 P0 边界是否认可。
2. `DUCKVOICE_MOTION` 默认 `on`（部署时可先设 `off` 回归）是否认可。
3. 单轮降级链路命中动作时跳过 LLM、只播本地确认语是否认可。
4. 预留 `march`/`crouch`（未安装则拒绝 + 失败音）是否认可。

审批后按 `duckvoice-motion-p0-tasks.zh-CN.md` 顺序实施。
