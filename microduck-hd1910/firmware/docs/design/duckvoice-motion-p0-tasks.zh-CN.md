# duckvoice 语音控制 P0：任务清单

> 配套规格：`duckvoice-motion-p0-spec.zh-CN.md`。
> 全部改动在 `microduck-hd1910/firmware/duckvoice/`；不提交、不部署、不重启。

## 实施顺序

1. **依赖与配置**
   - [x] `Cargo.toml` 增加 `duck-ipc-proto = { path = "../duck-ipc-proto" }`。
   - [x] `config.rs` 增加 `MotionConfig`、`Config.motion`、`ConfigView.motion` 与 9 个环境变量解析。
   - [x] 更新 `control.rs` 测试里的 `Config` 字面量。
   - 验收：`cargo build -p duckvoice` 通过。

2. **口令解析器 `commands.rs`**
   - [x] 定义 `Direction`、`Command`、`parse`、`is_stop`、`confirmation`。
   - [x] 移植否定/引用/顺序词过滤、称呼分隔、squash、停优先、最多 3 动作。
   - [x] P0 精确表 + `march`/`crouch` 预留。
   - [x] 单测覆盖每条口令、反例、`is_stop` 严格整句。
   - 验收：`cargo test -p duckvoice commands` 全绿。

3. **动作执行器 `motion.rs`**
   - [x] `Robot` trait、`SocketRobot`（阻塞调用 + 常驻 notify + phone 订阅线程）。
   - [x] `Motion::start/handle/stop/set_audible` 与 worker 线程。
   - [x] 预检：更新锁、native journal、padd 改键、remoteSessionActive、policies、PhoneState、enable 重试、技能存在性。
   - [x] 单步/连续 20 Hz 执行；连续异常出口；统一 `robot.stop` + 零速度帧。
   - [x] 失败音避让 TTS、每句一次。
   - [x] 单测：`FakeRobot` 节奏、脉冲长度、连续上限、50 ms 内停、各预检拒绝、失败音一次。
   - 验收：`cargo test -p duckvoice motion` 全绿；无网络/robotd 也能跑。

4. **接入会话 `session.rs`**
   - [x] `run/run_async` 增加 `motion: Option<Arc<Motion>>` 参数。
   - [x] 451：严格停判定 → `motion.stop()`。
   - [x] 459：`!echo` 的最终文本 → `motion.handle()`。
   - [x] 各 barge-in 分支与会话退出 → `motion.stop()`。
   - [x] `start_session_payload` 增加 motion 感知人设；环境变量覆盖仍优先。
   - 验收：`cargo test -p duckvoice` 全绿；现有回声测试不回归。

5. **接入单轮链路 `dialog.rs` + `main.rs`**
   - [x] `Engine` 持有 `Option<Arc<Motion>>`，`Engine::new` 按开关创建。
   - [x] `run_realtime` 传入 motion。
   - [x] `answer()` 命中动作 → 本地确认语 + 执行 + 跳过 LLM。
   - [x] `reset`/generation/关闭语音 → `motion.stop()`；TTS 前后维护 `audible`。
   - [x] `main.rs` 注册模块；两个 selftest 传 `None`。
   - 验收：`cargo build -p duckvoice`；`DUCKVOICE_MOTION=off` 时行为与改动前一致。

6. **部署权限**
   - [x] `duckvoice.service` 增加 `SupplementaryGroups=robot`。
   - 验收：只读检查 `/run/robotd.sock` 权限说明一致（不实际部署）。

7. **回归与静态检查**
   - [x] `cargo test -p duckvoice`。
   - [x] `cargo build -p duckvoice`。
   - [x] 人工阅读 diff，确认未改 robotd / 协议 / 网页 / 手机端。
   - 验收：命令全绿；`git status` 只含预期文件。

## 明确不做

- 不生成 `motion-deny.wav` 二进制到仓库（板上已生成，仓库只记录命令）。
- 不 `git commit`/`push`（未得到提交指令）。
- 不实现连续后退/转向、ToF；头动作/声音/`robot.action` 已在 2026-12-03 的 P1 扩展中实装（见设计文档 §4.0）。

## 实施结果

- `cargo test -p duckvoice`：79 passed；`cargo build -p duckvoice` 无警告。
- 新增 `src/commands.rs`、`src/motion.rs`；未改 robotd / 协议 / 网页 / 手机端。
- 工作区里 `duckphone-ble/*` 的改动在本次任务之前就已存在，非本次改动。

## 部署记录（2026-12-03）

- 机器人（IP 以 `ops/scripts/robot-ip.sh` 实时输出为准）：`duckvoice` 已替换为新二进制；`duckvoice.service` 已加 `SupplementaryGroups=robot`；服务 `active`。
- 先以 `DUCKVOICE_MOTION=off` 启动确认原语音链路（ASR/LLM/TTS/realtime/audio 均正常），随后去掉该键重启，日志 `motion backend selected motion=true`。
- `prompts/motion-deny.wav` 已在板上生成（约 3.2 s，100 KB）。
- 板端技能现状：`crouch` 存在；`march` 未安装（「原地踏步」会被拒绝并放失败提示音）。
- 新增只读自检 `duckvoice selftest motion`：只查 socket/更新锁/遥操作/策略/手机状态/技能，不发 `robot.move/stop/enable/do`。
- 自检首跑（未 init）：`phone.enabled=false homed=false`，所有动作 `blocked: not homed`。
- 执行 `robotctl robot init` 后复跑：`homed=true`；走一步/往前走/坐下/深蹲为 `needs robot.enable`，站起来 `ready`，`原地踏步` 为 `blocked: skill march is not installed`。语音下第一条走/蹲口令会由执行器自动补 `robot.enable`。
- 2026-12-03 P1 扩展：补齐全部分类口令与近似词（走/停/坐站/头/声音/手势/技能），`commands.rs` 精确表已覆盖；`robot.sound` 在卸力时也可用。板端复跑：crouch/roulade/ground_pick/kick_left 可用（`ground_pick` 走专用槽），march/kick_right 未安装会被拒绝并放提示音。
- 尚未 commit / push。
