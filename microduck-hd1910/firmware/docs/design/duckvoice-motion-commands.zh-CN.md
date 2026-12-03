# 语音控制行走与动作：技术方案调研

> 记录时间：2026-12-03　状态：**调研结论，未实现**
> 范围：在现有 `duckvoice`（本地唤醒 + 火山端到端实时语音 2.0）上增加「说一句话让鸭子走/停/做动作」。
> 相关代码：`duckvoice/`、`robotd/`、`duck-ipc-proto/`、`duckwebd/`；参考 `microduck-replica/software/duck-echo/`。
> 本文不写死机器人地址；连接前以 `ops/scripts/robot-ip.sh` 实时输出为准。

## 0. 结论速览

| 问题 | 结论 |
|---|---|
| 能不能做 | 能，且 **不用改 robotd、不改 JSON-RPC 协议**。robotd 已有 `robot.move / stop / enable / do / action / head / sound`，网页手柄和 BLE 都走这条路 |
| 走路由谁执行 | 由 `duckvoice` 新增的**确定性口令解析器 + 动作执行器**执行；云端 LLM 仍然**没有任何运动通路**（不违反「LLM 不得下发运动指令」） |
| 怎么走 | `robot.move` 是 20–50 Hz 连续通知 + 500 ms deadman。首版：「走一步」= 一次有界脉冲（0.8–1.5 s）；「往前走 / 前进」= **连续走到「停」/ 8 s 上限 / 会话结束** |
| 复用哪套现成方案 | 移植 `duck-echo/voice_commands.py` 的口令表、否定/引用/多动作过滤、`停` 优先、头动作回正，并沿用它的更新锁检查对象；补上它明确拒绝的 `walk` |
| 最大的两个坑 | ① `duckvoice.service` 是 `User=duck Group=duck`，连不上 0660 root:robot 的 `/run/robotd.sock`，要加 `SupplementaryGroups=robot`；② 必须用 `is_echo` 挡住「机器人自己说的话被 ASR 识别成口令」，否则会自触发 |
| 风险控制 | 误触发不动、停最高优先、每句动作有硬上限、500 ms deadman 兜底、有别的操作者在驾驶时拒绝、更新期间拒绝 |

## 1. 现状盘点：kissqy 里已经有哪些「语音」

现有三套东西，职责不同，不能混为一谈：

| 组件 | 位置 | 已有什么 | 缺什么 |
|---|---|---|---|
| duck-echo（上游参考实现，Apache-2.0） | `microduck-replica/software/duck-echo/` | Vosk 固定文法、精确口令解析、否定/引用/混合动作过滤、robotd 客户端、更新锁、点头/摇头/歪头、`robot.do` 技能 | 没有唤醒词、没有 TTS、没有自由对话；**明确拒绝行走**：`execute` 里 `walk` 直接返回「板载语音不能控制步进，请用手机麦克风或手柄」（`voice_commands.py:484-486`） |
| duckvoice（本项目 dev 分支） | `microduck-hd1910/firmware/duckvoice/` | 本地 Vosk 唤醒、火山端到端实时语音 2.0（云 ASR + LLM + TTS）、回声过滤、插话打断、会话状态机 | **刻意不接触 robotd**（`dialog.rs:53` 注释），没有任何动作执行 |
| robotd | `microduck-hd1910/firmware/robotd/` | 运动权威：连续意图 `robot.move / head / pose / mouth`、离散 `stop / enable / init / relax`、技能 `robot.do`、手势 `robot.action`、`robot.sound`；500 ms deadman；输入源仲裁 | 不负责识别语音 |
| 上游 main 的 `console/voice_preferences.py`、`sounds/src/voices.rs` | `Microduck-kissqy` main | 音色/语音偏好设置、语音库 | 不是指令通道，与本题无关 |

结论：**duck-echo 的口令层 + duckvoice 的耳朵/嘴 + robotd 的手脚**，三者拼起来就是完整方案。duck-echo 拒绝 walk 是当时板载语音没有「驾驶租约」；现在 robotd 的输入仲裁器就是为多个来源共驾设计的，duckvoice 用自己的 socket 连接即可拿到独立输入源。

## 2. 总体架构

```
麦克风 ──► 本地 Vosk 唤醒（wake.rs）
     │
     └─► 端到端实时会话（session.rs）
            ├─ 上行音频 ──► 火山云 ASR/LLM/TTS
            ├─ 451 ASRResponse（partial）──► 「停」立即执行 + 打断判定
            ├─ 459 ASREnded（本句结束）──► 确定性口令解析器（新 commands.rs）
            │                                   │
            │                                   └─► 动作执行器（新 motion.rs）
            │                                         └─► /run/robotd.sock
            │                                              robot.move / stop / enable /
            │                                              do / action / head / sound
            └─ 550 ChatResponse / 352 TTS ──► 只播放，不触发任何动作

LLM（llm.rs / 云端）：只有文本，没有任何 socket / 动作句柄。
```

两条硬边界：

1. **LLM 与动作执行器在类型上隔离。** `llm.rs` 不持有 `Motion`，也不注册任何 tool/function；动作只可能来自 `commands::parse()` 的固定文法。
2. **执行只在 ASR 文本上发生，且必须过回声过滤。** 机器人自己说的话（`bot_text`）被识别回来时，`is_echo`（`session.rs:903`）会拦掉；否则「我走一步」这句回答会让它真的走一步。

## 3. 行走怎么做（核心）

### 3.1 robotd 的连续意图语义（代码确认）

- `robot.move` 是 **notification**（无 `id`、无回包），`MoveParams { vx, vy, vyaw }`（`duck-ipc-proto/src/lib.rs:2239`），单位 m/s、m/s、rad/s，`vyaw` 正为左转。
- 20–50 Hz 发送，last-writer-wins；deadman 默认 **500 ms**（`deploy/robotd.toml:215`），停发半秒就归零。
- 每个连接是一个独立输入源，有 owner 仲裁（`robotd/src/input.rs:1-155`）：新来源的「新按压」可以接管；别人正握着摇杆时，非 owner 的帧会被丢弃。
- `robot.stop` 是请求，会**清空所有输入 owner 并归零**（`robotd/src/main.rs:5939`），这正是「停」需要的语义。
- 行走需要：`enabled`（策略在跑）、`homed`、`!sitting`、`!fallen`、模式为 `walk`，且 walk 策略已加载。`robot.enable` 在未回 HOME 时会拒绝并给出原因（`robotd/src/main.rs:5946-6046`）。

### 3.2 三种「走」的语义

| 方案 | 行为 | 首版用途 |
|---|---|---|
| A. 有界脉冲 | 以固定速度发 0.8–1.5 s，到点自动 `robot.stop` | 「走一步」「退一步」「左/右转」「左/右横移」 |
| C. 连续行走 | 持续发 20 Hz，直到「停」/ 8 s 上限 / 会话结束 | 「往前走 / 向前走 / 前进」 |
| B. 固定短程 | 固定 2–3 s 后停 | 首版不单独使用，可视为 C 的简化别名 |

**已确认的首版语义**：

- 「走一步」= A，一次 1 s 左右的脉冲（0.12 m/s，约 12 cm）；「左转/右转」= 0.5 rad/s × 0.9 s ≈ 26°。
- 「往前走 / 向前走 / 前进」= C，**不会自己停**，靠「停」、8 s 上限或会话结束收尾；因此连续模式的停止链路要单独做测试（§3.4、§10）。
- 「后退 / 左横移 / 右横移」首版仍是单步脉冲；以后想「一直退/一直转」，在命令表里把它们标成 continuous 即可，不改执行器。

首版速度/时长全部走配置，默认值刻意保守：

| 键 | 默认 | 说明 |
|---|---|---|
| `DUCKVOICE_MOTION` | `on` | 总开关；`off` 时解析器仍记日志但不连 robotd |
| `DUCKVOICE_WALK_VX` | `0.12` | 前进/后退线速度，m/s |
| `DUCKVOICE_WALK_VY` | `0.08` | 横移，m/s |
| `DUCKVOICE_WALK_VYAW` | `0.5` | 转向角速度，rad/s |
| `DUCKVOICE_WALK_PULSE_MS` | `1000` | 单步脉冲；上限 `DUCKVOICE_WALK_MAX_MS=1500` |
| `DUCKVOICE_WALK_CONTINUOUS_MAX_MS` | `8000` | 连续行走硬上限；桌面场景建议 3000–4000 |
| `DUCKVOICE_ROBOT_SOCKET` | `/run/robotd.sock` | robotd socket |

### 3.3 一条动作指令的执行时序

1. **解析**：`commands::parse(text)` 得到 `Move { twist, duration }` 或 `Move { twist, continuous: true }`；如果有动作正在执行，先把旧动作作废（generation + 1）并停一次。
2. **预检**（读缓存，不阻塞语音）：
   - 更新锁：`/run/microduck-updater/installing` 或原生更新 journal active、或手柄改键中 → 拒绝；
   - `robot.remoteSessionActive` 为 true（有人在做 WebRTC 遥操作）→ 拒绝；
   - `robot.policies`：`mode == "walk"`、`sitting == false`、`homed == true`、walk 槽有文件；
   - phone 状态帧：`enabled == true`、`safety.fallen == false`、`move.requested ≈ 0`（没有别人在驾驶）；
   - 不满足就**拒绝并说明原因**，不发任何 motion。
3. **补启动**（沿用 duck-echo 的 `_ensure_policy` 语义，`voice_commands.py:422`）：`enabled` 为 false 时发 `robot.enable {on:true,toggle:false}`，在 3 s 窗口内反复回读 phone 状态；仍起不来就把 robotd 的 `reason` 原样回报。
4. **执行**：一条常驻写连接（参考 `duckwebd/src/bridge.rs:138-154` 的 `Pool + Lane::Stream`），每 20 ms 发一帧 `robot.move`，每帧检查取消标志与缓存的 phone 状态：
   - 单步：持续 `DUCKVOICE_WALK_PULSE_MS` 后结束；
   - 连续：持续到「停」、`CONTINUOUS_MAX_MS` 上限、会话结束、`safety.fallen`、`enabled=false`，或被新口令抢占；
   - 写连接断开：立即进入第 5 步，同时依赖 500 ms deadman 兜底。
5. **收尾**：发 `robot.stop`（请求）并再补一帧零速度；记录动作名、时长、结果（不记原话）。`robot.stop` 同时清掉输入 owner，避免下一次按压被旧 owner 挡住。

### 3.4 兜底与竞态

- **duckvoice 崩了**：停发即 deadman，最多 500 ms 机器人自己停住。
- **会话结束 / 关闭开关 / `cancel`**：所有出口都调用 `motion.stop()`。
- **用户在机器人说话时插话**：`barge-in` 已经会停播；`motion.stop()` 一并调用（宁可多停一次）。
- **手柄/网页正在驾驶**：预检读 `move.requested`，非零就拒绝；如果对方只是连着但没动，允许语音接管（这正是仲裁器「新按压接管」的设计）。
- **新口令覆盖旧口令**：动作是「当前动作」而不是队列；后一句直接取消前一句（例如连续走时说「左转」= 先停再转）。
- **连续走的所有停法**：严格停判定 / 8 s 上限 / 会话结束（再见、空闲、超时、关闭开关、`cancel`）/ 新口令抢占 / `safety.fallen` / `enabled=false` / robotd 断连（deadman 500 ms）。任何一条都走 `robot.stop`。
- **走路中「停」**：新增一个**严格整句**的停判定（去掉标点后等于 `停/停下/停下来/停住/站住/别动`），在 451 partial 上就调用 `motion.stop()`，不等本句结束。不要直接复用 `is_stop_request`（`session.rs:982`）：它用的是 `contains`，且词表里没有单字「停」，扩进去容易把「停机」之类的话误判成打断。
- **连续走但 ASR 没听清「停」**：8 s 上限是最后兜底；若实测识别率不够，P1 再加「待机 Vosk 常听『小悠悠停』」，不依赖云端 ASR。

## 4. 动作指令映射

| 说法（示例） | robotd 调用 | 前置/说明 |
|---|---|---|
| 走一步 / 向前一步 / 走一小步 | `robot.move` 单步脉冲 vx>0 | 见 §3.2；裸「走」**不执行**，避免把「我们走吧」当命令 |
| 往前走 / 向前走 / 前进 | `robot.move` 连续 vx>0 | 直到「停」/ 8 s / 会话结束；见 §3.4 |
| 退一步 / 后退 / 往后退 | `robot.move` 单步脉冲 vx<0 | 首版单步；倒走是否被策略支持需真机确认 |
| 向左走一步 / 往左 | `robot.move` vy>0 | 横移；速度更保守 |
| 向右走一步 / 往右 | `robot.move` vy<0 | 同上 |
| 左转 / 向左转 / 往左转 | `robot.move` vyaw>0 | 原地转向 |
| 右转 / 向右转 / 往右转 | `robot.move` vyaw<0 | 原地转向 |
| 停 / 停下 / 停下来 / 停住 / 站住 / 别动 | `robot.stop` | 最高优先，partial 即触发，同时结束单步与连续行走 |
| 坐下 | `robot.do {skill:"sit_toggle"}` | 站着→坐；需要 sitstand 技能与策略在跑（沿用 duck-echo 逻辑） |
| 站起来 / 起立 | `robot.init`（已在站姿且没上劲）或 `sit_toggle` | 坐着起来必须用 `sit_toggle`，`init` 会和座椅闩锁打架 |
| 原地踏步 / 踏两步 | `robot.do {skill:"march"}` | robotd 新加的 phase 调度技能（`policies/march/`）；**原地**不走 |
| 蹲一下 / 深蹲 | `robot.do {skill:"crouch"}` | 控制台十字左同款，约 3 s 蹲 + 1.5 s 回站 |
| 前滚翻 / 翻跟头 | `robot.do {skill:"roulade"}` | 需要站好、策略在跑 |
| 捡东西 / 低头捡 | `robot.do {skill:"ground_pick"}` | 同上 |
| 踢左脚 / 踢右脚 | `robot.do {skill:"kick_left"/"kick_right"}` | 技能存在才接受（`robot.policies.skills`） |
| 点头 / 摇头 / 歪头 | `robot.head` 通知序列，结束必回零 | 沿用 `head_frame()`（`voice_commands.py:209`）；头是锁存的，不回正就一直歪 |
| 叫一声 / 打招呼 | `robot.sound {tag:"chirp"/"greet"}` | 不动关节，卸力时也能叫 |
| 抬头 / 东张西望 / 转个圈 / 嘎一声 | `robot.action {action:"look_up"/"look_around"/"circle"/"quack"}` | v42 手势；要求站定、非行走中 |
| 关机 / 卸力 / 重启舵机 | **不接** | 语音不碰电源与卸力；这些继续由手柄/网页/命令行执行 |

技能类命令一律先看 `robot.policies.skills` 是否包含该名字，没有就明确说「这台鸭子没装这个动作」，不能假装执行。

### 4.0 口令与近似词（已实装）

所有词都是**整句精确匹配**（去标点/空白后），同组内任意一个词触发同一动作；否定、引用、顺序词整句拒绝。

| 类别 | 口令与近似词 | 执行 |
|---|---|---|
| 走一步 | 走一步 / 走一小步 / 向前一步 / 前进一步 / 往前一步 / 迈一步 / 迈一小步 / 向前迈一步 | `robot.move` 单步 vx>0 |
| 连续前进 | 往前走 / 向前走 / 前进 / 往前 / 向前 / 一直往前走 | `robot.move` 连续 vx>0 |
| 后退 | 退一步 / 后退 / 往后退 / 向后退 / 退后 / 退一小步 / 往后走一步 | 单步 vx<0 |
| 左移 | 向左走一步 / 往左 / 左移 / 向左 / 往左边 / 左平移 / 左横移 / 往左走一步 / 向左平移 | 单步 vy>0 |
| 右移 | 向右走一步 / 往右 / 右移 / 向右 / 往右边 / 右平移 / 右横移 / 往右走一步 / 向右平移 | 单步 vy<0 |
| 左转 | 左转 / 向左转 / 往左转 / 左转弯 / 往左拐 / 左拐 | 单步 vyaw>0 |
| 右转 | 右转 / 向右转 / 往右转 / 右转弯 / 往右拐 / 右拐 | 单步 vyaw<0 |
| 停 | 停 / 停下 / 停下来 / 停住 / 站住 / 别动 / 停止 / 停一下 / 停一下吧 / 停步 / 暂停 / 不要动 / 别走了 / 别走 | `robot.stop` |
| 坐 | 坐下 / 坐下来 / 坐 / 坐一下 / 请坐 | `robot.do sit_toggle` |
| 站 | 站起来 / 站起 / 起立 / 起来 / 站 / 站起身 / 站立 / 站好 | `sit_toggle` 或 `robot.init` |
| 点头 | 点头 / 点点头 / 点一下头 / 点个头 / 点下头 / 点头示意 | `robot.head` 点头序列 |
| 摇头 | 摇头 / 摇摇头 / 摇一下头 / 摇个头 / 摇下头 / 晃头 | `robot.head` 摇头序列 |
| 歪头 | 歪头 / 歪歪头 / 歪一下头 / 歪个头 / 歪脑袋 / 偏头 | `robot.head` 歪头序列 |
| 叫一声 | 叫一声 / 叫一下 / 叫叫 / 叫唤 / 叫 / 嘎嘎 / 嘎嘎叫 / 啾一声 | `robot.sound chirp` |
| 打招呼 | 打招呼 / 打个招呼 / 问好 / 问个好 / 问候一下 / 跟人打招呼 | `robot.sound greet` |
| 抬头 | 抬头 / 抬起头 / 往上看 / 仰头 / 抬头看 | `robot.action look_up` |
| 东张西望 | 东张西望 / 四处看看 / 看看周围 / 环顾四周 / 四处张望 / 到处看看 | `robot.action look_around` |
| 转个圈 | 转个圈 / 转一圈 / 原地转圈 / 绕个圈 / 转圈 | `robot.action circle` |
| 嘎一声 | 嘎一声 / 嘎一下 / 学鸭叫 / 鸭叫 | `robot.action quack` |
| 前滚翻 | 前滚翻 / 翻跟头 / 翻个跟头 / 打个滚 / 滚一个 / 前翻 / 滚翻 / 翻身 / 打滚 / 前空翻 / 翻滚 | `robot.do roulade` |
| 捡东西 | 低头捡东西 / 捡东西 / 低头捡 / 捡个东西 / 捡一下东西 / 低头 / 捡起来 / 捡一下 | `robot.do ground_pick` |
| 踢左脚 | 踢左脚 / 左脚踢 / 踢左腿 / 左踢 / 踢一下左脚 | `robot.do kick_left` |
| 踢右脚 | 踢右脚 / 右脚踢 / 踢右腿 / 右踢 / 踢一下右脚 | `robot.do kick_right` |
| 蹲一下 | 蹲一下 / 深蹲 / 蹲下 / 蹲一蹲 / 下蹲 / 蹲蹲 | `robot.do crouch` |
| 原地踏步 | 原地踏步 / 踏两步 / 踏步 / 踏踏脚 / 原地踏两步 | `robot.do march` |

技能类仍按 `robot.policies.skills` 现场判断；未安装时拒绝并放失败提示音。

### 4.1 为什么 `march` / `crouch` 要现场确认

robotd 的「动作」分两类，来源完全不同：

- **槽（slot）**：默认一直在跑的策略，比如 `walk`（velstand）、`roller`、`sitstand`、`stand`。它们由 `robotctl policy list` 的第一张表列出。
- **技能（skill）**：只有 `robot.do` 点名时才跑，比如 `roulade`、`kick_left`、`kick_right`、`ground_pick`、`sit_toggle`。它们来自两部分：robotd-params 里的**内置兜底技能**，以及机器人本机 `/etc/robot/robotd.toml` + 已安装策略集里**额外挂上去**的技能。

`march` 和 `crouch` 都不在内置兜底列表里：

- `march` 在仓库里有完整策略包（`policies/march/`，`kind: perpetual`，原地踏步 7.8 s），但**不会随固件自动安装**；要在板子上用 `robotctl policy add march …`（或写进 `/etc/robot/robotd.toml`）才会出现在技能表里。
- `crouch` 是开发期手工加进板子配置的（验收文档里提到过 `robotd.toml.bak-crouch-20261127-112807` 这次配置编辑）；安装脚本对已存在的 `/etc/robot/robotd.toml` 是「保留不覆盖」，所以它大概率还在，但换板、恢复配置或重新配策略集后可能就没了。

因此这两条口令不能写死为「一定能用」。上线前在机器人上确认：

```bash
robotctl policy list          # 第二张表里找 march / crouch
sudo grep -nE 'march|crouch' /etc/robot/robotd.toml
```

如果不在，接口上仍然可以识别这两句话，但执行器会按「技能未安装」拒绝，并放失败提示音；其余动作（坐/站/滚翻/踢球/捡取/头部/声音/手势）不受影响。`sit_toggle` 和 `ground_pick` 是内置的，不依赖这份配置。

## 5. 口令解析与安全过滤

直接移植 `duck-echo/voice_commands.py` 的规则（Apache-2.0，保留署名），改成 Rust 的纯函数模块 `duckvoice/src/commands.rs`：

- `EXACT` 精确表（`voice_commands.py:228`），只做整句/分句精确匹配，不做模糊包含；
- 否定词（不/别/甭/勿）、引用前缀（复读/他说/她说/我说/你说）、顺序词（再/然后/接着/之后）整句拒绝；
- 称呼「小鸭子/鸭子/鸭鸭」可作分隔符；任何一段认不出，整句不执行；
- 一句最多 3 个动作；出现「停」时只保留「停」；
- `_squash` 处理「起立起立起立」这类重复。

针对云端 ASR 的差异：

- 云端 ASR 不返回置信度，改为**更严格的整句匹配**；标点、空格先剥掉；
- 只在 `EV_ASR_ENDED(459)` 用本句最终文本执行一次，避免 partial 抖动重复触发；「停」例外，partial 即执行；
- 必须 `!echo` 且（未在播放，或已判定插话）；机器人自己的回答不触发动作；
- 裸「走」「动」「来」不执行；「停」单字允许（安全方向）；
- 建议用 `duckvoice selftest tts-file` 造一批口令语料，统计云端 ASR 的转写结果，再把同音/漏字变体补进 `EXACT`。

## 6. 与 duckvoice 现有代码的接入点

| 位置 | 改动 |
|---|---|
| `duckvoice/src/commands.rs`（新增） | 纯解析 + 过滤，不依赖网络/robotd，单元测试覆盖口令表与过滤规则 |
| `duckvoice/src/motion.rs`（新增） | robotd 客户端 + 单步/连续脉冲执行器 + 预检 + 更新锁；对外只有 `handle(text)` / `stop()` / `state()` |
| `duckvoice/src/session.rs` | 451 里用严格停判定命中「停」→ `motion.stop()`；459 里用 `last_asr_text` 解析执行；打断、会话结束、失败出口都 `motion.stop()`；`DEFAULT_ROLE`（`session.rs:845`）改写，见 §7 |
| `duckvoice/src/dialog.rs` | 单轮降级分支在 `answer()` 的 ASR 文本后（`dialog.rs:318-347`）先解析；命中动作就本地 TTS 回一句确认并跳过 LLM |
| `duckvoice/src/config.rs` | 新增 `motion` 配置与 `DUCKVOICE_MOTION*` 环境变量；`ConfigView` 增加 `motion` 布尔供状态页显示 |
| `duckvoice/src/main.rs` | 启动时构造 `Arc<Motion>`，传入 `Engine`；`Status` 增加 `motion` 字段；可选新增 `duckvoice motion off/on` |
| `duckvoice/Cargo.toml` | 增加 workspace 依赖 `duck-ipc-proto`、`duck-bridge`（已有 tokio/serde，不引入新外部依赖） |
| `duckvoice/prompts/motion-deny.wav`（新增） | 动作口令被拒绝时播放的一句本地提示音；16k 单声道，由 `duckvoice selftest tts-file` 生成，部署到 `/home/duck/duckvoice/prompts/` |
| `duckvoice/duckvoice.service` | 增加 `SupplementaryGroups=robot`；其余不变 |
| `duckvoice/src/control.rs` | 可选新增 `motion` 开关；关闭时执行器立即 `robot.stop` 并拒绝新动作 |

`robotd` 侧**零改动**。前提是板上的 `robotd` 是这个 dev 分支构建（API 42，带 `robot.action`）；`march`/`crouch` 技能是否可用见 §4.1。

## 7. LLM 人设与「说」的一致性

当前 `DEFAULT_ROLE`（`session.rs:845`）明确写着「不能执行任何动作」。如果照着做，用户说「走一步」时 LLM 会回答「我只是只鸭子，不会走」，但身体其实走了，体验自相矛盾。

建议改成（仍然不给任何工具）：

> 你是桌面机器鸭「小悠」，说话俏皮轻快，每次最多 1-2 句、20 字左右。  
> 用户用固定口令让你做动作（走一步、前进、后退、左转、右转、停、坐下、站起、点头、摇头、原地踏步、蹲一下、前滚翻、捡东西、叫一声等）时，动作由身体执行，你只回一句简短确认，不要说「我不能动」，也不要编造动作结果。  
> 不知道就说不知道，不编造天气、新闻等实时信息；关机、卸力、重启这类电源操作你不能执行。

要点：

- LLM 仍然**没有**任何运动通路，它只是「知情的播音员」；
- 动作失败时 robotd 的原因进日志/状态页，同时放一句本地预录提示音（§7.1），不强行让 LLM 复述；
- 不给 LLM 加 tool，也不把执行结果回注成新的对话轮次（首版）。

### 7.1 失败反馈：一句本地提示音

- **文件**：`duckvoice/prompts/motion-deny.wav`，部署到 `/home/duck/duckvoice/prompts/motion-deny.wav`（与 `wake.wav`/`bye.wav` 同目录，见 `dialog.rs:21-22`）。
- **文案（建议，可换）**：「现在还不能动哦，等我一下下」。只录一句，覆盖坐着、没启用、别人在开、更新中、技能未安装等所有拒绝原因；具体原因进日志和 `duckvoice status`。
- **生成**：`duckvoice selftest tts-file --text "现在还不能动哦，等我一下下" --out prompts/motion-deny.wav`（16k 单声道；可在板上生成，也可 PC 生成后拷贝）。
- **播放时机**：只在「识别到动作口令且预检失败」时播；普通聊天、问答、打断、再见完全不受影响。若当前正在播 TTS，排队到本句播完再播；排队超过 3 s 或新会话开始就丢弃。
- **成功不额外加提示音**：LLM 的确认就是成功反馈。
- **已知局限**：LLM 仍会照常回一句「好嘞」，所以用户可能先听到确认、再听到拒绝。首版接受；要彻底消除得让执行器把结果回注给对话，留到 P2 评估（仍然不给 LLM 运动 tool）。

## 8. 权限与部署

- `/run/robotd.sock` 是 `0660 root:robot`（`robotd/src/main.rs:78`、`robotd.service` 的 `Group=robot`）。
- `duckvoice.service` 目前 `User=duck Group=duck`，**连不上**。加 `SupplementaryGroups=robot` 即可；这和 `btd.service` 的 `SupplementaryGroups=robot bluetooth` 是同一做法，`duckphone.service` 更是直接 `Group=robot` 跑 `duckwebd`（它已经能驱动 robotd），说明文件权限这一层足够。
- 验证：板上用 duck 身份跑只读的 `sudo -u duck /usr/local/bin/robotctl health` 与 `robotctl policy list`；写权限可在机器人站稳、周围无人时用一次 `robotctl stop` 确认（它只归零速度，不动关节）。
- 部署内容是 `duckvoice` 单二进制、`duckvoice.service`、`prompts/motion-deny.wav`；不改 robotd、不改协议、不改网页/手机端。
- **回归上线顺序**：先以 `DUCKVOICE_MOTION=off` 部署，确认唤醒/问答/打断/再见/空闲挂断与原版一致；再打开 motion，先测「走一步」，最后测「往前走 + 停」。出问题可随时 `DUCKVOICE_MOTION=off` 回退，语音对话本身不受影响。
- 「不自动部署、不自动重启」的规则不变；真机验证通过并得到明确指令后才提交。

## 9. 安全性设计

| 风险 | 处理 |
|---|---|
| 误识别导致乱动 | 唤醒门控 + 精确文法 + 否定/引用过滤 + 裸「走」不执行 |
| 机器人听自己说话 | `is_echo`（最近 300 字内最长公共子串占整句 ≥60%）+ 播放态门控；回答案例写进测试 |
| 走着走着失控 | 单步硬上限 1.5 s；连续走 8 s 上限 + 每帧检查停/会话/fall/enabled；deadman 500 ms |
| 连续走时 ASR 没听清「停」 | 8 s 上限兜底；实测识别率不够再加待机 Vosk 常听「小悠悠停」 |
| 停不下来 | 「停」在 partial 就执行，直接 `robot.stop` 清 owner；会话结束/取消/关闭都停 |
| 失败提示音与 TTS 叠音 | 播放队列空闲时再播；正在播 TTS 则排队，超时丢弃 |
| 和手柄/网页抢控制 | 预检 `move.requested`；有活操作者就拒绝；`robot.stop` 清仲裁 |
| 坐着/倒地/没上劲时让走 | 预检 `sitting/homed/enabled/fallen`；不满足明确拒绝 |
| 更新/改键期间动作 | 沿用 duck-echo 的检查对象：`/run/microduck-updater/installing`、原生更新 journal、手柄改键标记 |
| LLM 被诱导下发动作 | 类型隔离：LLM 无 socket、无 tool；执行器只接受 `commands::parse` 的结果 |
| 语音关机/卸力 | 电源类口令不映射，明确不支持 |
| 日志泄露原话 | 只记动作名、时长、结果、失败原因，默认不记原话 |

### 9.1 不破坏原有语音交互的约束

- **不在关键路径上**：动作执行器独立线程/任务，所有 robotd 调用带 200–300 ms 超时；连不上、超时、解析异常都只记一次日志并吞掉，绝不阻塞、绝不 panic 会话。
- **没有口令时行为不变**：解析只在 `EV_ASR_ENDED(459)` 触发；未命中口令就原样走 LLM/TTS。
- **不改既有模块接口**：唤醒（wake.rs）、ASR、TTS、LLM 的调用方式不变；唯一的行为改动是 `DEFAULT_ROLE`（§7），且 `DUCKVOICE_MOTION=off` 时回退到原人设。
- **总开关 = 旧行为**：`DUCKVOICE_MOTION=off` 时不连 robotd、不解析、不播失败音，等价于现在的 duckvoice。
- **失败音不打扰对话**：只在命中动作口令且失败时播，且避开正在播放的 TTS。
- **回归清单**见 §10。

## 10. 测试与验收

**单元测试（PC）**

- `commands.rs`：每条口令、同义词、否定/引用/顺序词、多动作、称呼分隔、「停」优先、裸「走」拒绝；「走一步」与「往前走」必须解析成不同语义；
- `motion.rs`：用假 robotd Unix socket 断言单步 20 Hz 节奏与脉冲长度；连续模式持续发帧，并在「停」/超时/会话结束/新口令抢占后 50 ms 内发 `robot.stop`；预检拒绝路径；失败音只触发一次；
- 回声：把 `is_echo` 的现有测试扩展到口令场景（机器人说「我走一步」→ 不执行）；
- 回归：`DUCKVOICE_MOTION=off` 时解析器不调用 motion，行为与现状一致。

**真机验收（按顺序）**

1. **基线回归**：唤醒、多轮问答、插话打断、再见、30 s 空闲挂断、关闭开关，与改动前一致；
2. `robotctl`/phone 页确认站好、HOME、策略可启用；
3. 语音「站起来」→ 状态确认；
4. 语音「走一步」→ 实测位移 10–20 cm，1.5 s 内停稳；
5. 语音「往前走」→ 连续走；说「停」→ ≤300 ms 停；不说「停」→ 8 s 自动停；
6. 连续走中说「左转」→ 先停、再转；
7. 坐着说「走一步」→ 拒绝 + 失败提示音；
8. 手柄按住摇杆时说「走一步」→ 拒绝（或至少不抢控），松开后再说可执行；
9. 让机器人回答一句包含「走一步」的话（回声）→ 不移动；
10. 会话空闲结束/关闭语音开关/`cancel` → 立即停；
11. 停掉 robotd 或让 socket 不可达 → 语音问答仍正常，动作口令只记日志/放失败音；
12. 连续 30 分钟「问答 + 偶尔走停」观察温度与 CPU。

**通过标准**：原有语音交互无回归；无误触发动作；连续走在任何异常出口 500 ms 内停；`停` 永远优先。

## 11. 阶段划分

| 阶段 | 范围 | 退出条件 |
|---|---|---|
| P0 | `commands.rs` + `motion.rs` + 单步走 / 连续「往前走」/ 停 / 坐 / 站；失败提示音；realtime 与单轮降级两条链路；权限与更新锁；`motion=off` 回归 | 真机「走一步/往前走/停/坐下/站起」通过；原语音问答无回归；回声、抢控、robotd 不可达测试通过 |
| P1 | 技能（原地踏步/深蹲/前滚翻/捡取/踢球）+ 头动作 + 声音 + `robot.action` 手势；按需加待机紧急停 | 每个动作有预检与失败音，头动作必回正 |
| P2 | ToF 近障停、连续后退/转向、手机端开关与状态、口令语料扩充、失败结果回注对话 | 连续运动都有近障/超时/停三条退路 |

## 12. 待确认 / 已确认

1. ~~「走一步」语义~~ **已确认**：单步走 A；「往前走」= 连续走到停。
2. ~~失败反馈~~ **已确认**：加一句本地预录提示音 `motion-deny.wav`。
3. 目标机器人上 `march` / `crouch` 技能是否存在（决定这两条口令是否上线）；检查方法见 §4.1，结果不影响 P0。
4. 连续走的默认上限 8 s 是否合适（桌面场景建议 3–4 s）；实测定。
5. 失败提示音的文案是否用「现在还不能动哦，等我一下下」，或换成更短的版本。
6. 是否要加「无唤醒词的紧急停」（Vosk 常听「小悠悠停」）：首版有 8 s 上限，先看实测识别率再定。

## 13. 参考

- 口令与安全过滤：`microduck-replica/software/duck-echo/voice_commands.py`（`EXACT` 228、`parse_commands` 294、`PostureCommands` 381、`_ensure_policy` 422、walk 拒绝 484）
- duckvoice 实时会话：`microduck-hd1910/firmware/duckvoice/src/session.rs`（ASR 532、ASR 结束 633、回声 903、停判定 982、人设 845）
- duckvoice 单轮降级：`microduck-hd1910/firmware/duckvoice/src/dialog.rs`（`answer` 314、`run_realtime` 399）
- 连续意图参考实现：`microduck-hd1910/firmware/duckwebd/src/bridge.rs`（`intent_loop` 138）
- 输入仲裁与 deadman：`microduck-hd1910/firmware/robotd/src/input.rs`、`robotd/src/intents.rs`、`deploy/robotd.toml:215`
- 协议：`microduck-hd1910/firmware/duck-ipc-proto/src/lib.rs`（`MoveParams` 2239、`PhoneState` 2985、`Request::notify` 1967）
- 需求背景：`microduck-hd1910/firmware/docs/design/duckvoice-requirements.zh-CN.md`
