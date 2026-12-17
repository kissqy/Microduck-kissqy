# duckphone 服务 Rust 化迁移方案

> 2026-11-28 · 状态：待评审，未动代码
> 范围：只迁 `firmware/duckphone/`（网页版手机控制，:8001），并抽取与 `btd` 共用的 IPC 连接层。
> 不在范围：`microduck-studio`、`ducknet`、`console`、`ops/scripts` 下的诊断脚本。

## 0. 结论摘要

1. 控制主链路（robotd / btd / configd / tofd）已经是 Rust，**只有 duckphone 这一个常驻服务是 Python**。迁移目标是把最后这一块补齐，不是"把整个后端改成 Rust"。
2. 迁移后**对外协议零变化**：HTTP 路由、WebSocket 消息、静态资源路径、`/etc/duckphone/*` 配置全部保持。前端 `static/` 一行不改，`duckphone-ble/tools/sync-web.sh` 继续可用。
3. 复用方式不是"让 duckphone 调用 btd"，而是**把 `btd/src/upstream.rs` 的连接池抽成共享 crate**，`btd` 与新服务各自保留自己的权限表。这符合 `btd/src/route.rs` 已经写下的分工：*"Which service answers a call"* 是共享的，*"may this transport make it"* 是每个传输自己的。
4. 分 7 个阶段，每阶段可独立验收、可回滚；Python 版保留到真机验收全部通过为止。

## 1. 目标与非目标

### 目标

- 用 Rust 实现与现有 duckphone 行为等价的 `duckwebd`，替换 `duckphone.service` 的 ExecStart。
- 消除板子上唯一的 Python 常驻 Web 服务依赖（纯标准库、无需 pip，但仍有 ~28 MB RSS 与解释器启动成本）。
- 与 `btd` 共用：`duck-ipc-proto` 的 `Call`/`Lane`/参数类型、连接池与超时重连策略、JSON-RPC 行转发语义。
- 保留回滚路径，且回滚不需要重新部署 Python（目录原样保留）。

### 非目标

- 不改 robotd、btd、configd 的行为（只把 `upstream` 模块搬位置）。
- 不改前端页面、不改 WS 消息字段、不改端口。
- 不把 Studio 迁 Rust（它是调试台，ROI 低、风险高）。
- 不引入新的业务能力（例如不顺手把 `robot.pose`/`robot.mouth` 的权限放开到 BLE）。
- 不做"手机端配对"重新设计；沿用现有 token/配对码机制（默认关闭，`--auth` 才开）。

## 2. 现状

### 2.1 运行时（真机实测，2026-11-28）

| 服务 | 进程 | CPU | RSS |
|---|---|---|---|
| `duckphone.service` | `python3 /opt/duckphone/server.py` | ~7.7% | ~28 MB |
| `microduck-studio.service` | `python3 run.py`（starlette+uvicorn） | ~6.4% | ~39 MB |
| `robotd.service` | Rust | ~21.6% | ~39 MB |

duckphone 是**纯标准库**实现（`http.server` + 手写 WebSocket 分帧），没有第三方依赖。这意味着迁移不能靠"换个运行时"省依赖，收益主要是内存、启动时间和与 Rust 生态的类型一致性。

### 2.2 对外接口

**HTTP**

| Method | Path | 鉴权 | 说明 |
|---|---|---|---|
| GET | `/healthz` | 无 | `ok` / `read-only` / `robotd-unreachable`（503） |
| GET | `/ws` | WS `hello` 内 token | 唯一控制通道 |
| GET | `/api/status` | 无 | `{online, sessions, dynamicSound}` |
| GET/POST | `/api/dynamic-sound` | 无 | `{enabled}` / `{toggle}` |
| GET/POST | `/api/audio-config` | 无 | 读取 / 更新 / `reset` |
| POST | `/stop` | 无 | `sendBeacon` 急停，必须无鉴权可用 |
| GET | 其余路径 | 无 | `static/` 静态文件 + PWA |

**WebSocket 上行（页面 → 服务）**

| `t` | 字段 | 语义 |
|---|---|---|
| `hello` | `token`, `name` | token 校验，返回 role/clamp/audio |
| `ping` | — | 回 `pong` |
| `drive` | `vx`, `vyaw` | 50 Hz 上限，clamp 到 `vx∈[-0.25,0.35]`、`vyaw∈[-0.8,0.8]` |
| `head` | `neck_pitch`, `head_pitch`, `head_yaw`, `head_roll` | 上限 1.2 rad |
| `takeover` | — | 抢驾驶权 |
| `cmd` | `id`, `name`, … | 见下表 |

`cmd.name` 取值：`policies`、`audioConfig`、`setAudioConfig`、`resetAudioConfig`、`dynamicSound`、`action`、`cancelAction`、`init`、`enable`、`stop`、`relax`（需 `confirm:"RELAX"`）、`rebootMotors`、`shutdown`（需 `confirm:"SHUTDOWN"`）、`sound`、`volume`、`policyDo`、`padd`。

**WebSocket 下行（服务 → 页面）**

`hello`、`pong`、`state`（20 Hz）、`state_owner`、`session`、`policies`、`audioConfig`、`ack`、`error`。

### 2.3 内部模块与行数

| 文件 | 行数 | 职责 |
|---|---|---|
| `duckphone/server.py` | 1702 | HTTP、WS、会话、看门狗、robotd 桥、音量、静态服务 |
| `duckphone/rpc.py` | 347 | robotd JSON-RPC 客户端（单连接、自动重连、状态流） |
| `duckphone/ws.py` | 244 | 手写 WebSocket 分帧 |
| `duckphone/audio_director.py` | 413 | 动态声音调度（idle/fall/tilt/action 事件） |
| `duckphone/audio_settings.py` | 214 | `/etc/duckphone/audio.json` 读写与默认值 |
| `duckphone/actions.py` | 44 | 预设动作元数据 |
| `duckphone/static/*` | ~2900 | 页面、PWA、Service Worker（**不迁**） |
| `duckphone/verification/*` | 5 个测试文件 | 行为基线（**保留，作为对照**） |

### 2.4 关键行为基线（迁移必须逐条对齐）

- 唯一驾驶者；其他会话只读；`takeover` 抢权并通知原驾驶者。
- 看门狗 20 ms tick：摇杆 250 ms、头部 250 ms、会话 5 s。
- `/stop` beacon 无鉴权、立即归零。
- `robotd` 断开自动重连并重新订阅；标定模式（`robot.subscribe` 被拒）必须区分"socket 通"与"能流状态"。
- 动态声音默认在首次接管时打开。
- 版本号从 `/opt/robot/feetech-ft5-r5/BUILD.json` 等候选路径读取。
- `padd` 冲突检测走 `/proc/*/comm`，停止走 `sudo -n systemctl stop padd`。
- 音量走 `amixer` + `alsactl store`，不经过 robotd。

## 3. 架构设计

### 3.1 crate 划分

```text
duck-ipc-proto        已有：Call / Lane / 参数类型 / Clamp / Response
duck-bridge           新增：从 btd/src/upstream.rs 抽出的连接层
  ├─ Sockets          服务 socket 路径
  ├─ Pool             按 (service, lane) 懒连接、超时、重连、行转发
  └─ ask              一次性问询（btd 读 PIN/名称用）
btd                   改为依赖 duck-bridge，行为不变
duckwebd              新增：HTTP + WS + 会话 + 看门狗 + 音频 + 配对
```

`duck-bridge` 不依赖 `bluer`/`dbus`，因此可以在任何目标上编译，`btd` 的 Linux 专属依赖仍留在 `btd/Cargo.toml`。

### 3.2 复用与不复用的边界

| 能力 | 复用 | 说明 |
|---|---|---|
| JSON-RPC 类型、方法名、参数、clamp | ✅ `duck-ipc-proto` | 单一事实源 |
| 服务 socket 路径、`Pool`、超时重连 | ✅ `duck-bridge` | 从 btd 抽出，btd 回归测试保证不变 |
| "哪个服务回答哪个调用" | ✅ `Call::destination()` | btd 与 duckwebd 各自调用 |
| "本传输允不允许" | ❌ 各自实现 | duckwebd 是完整 UI，权限面比 BLE 宽；不能共用一个表 |
| WebSocket 分帧 | ❌ 用 `axum` 内置 | 不再手写 `ws.py` |
| BLE GATT / 分帧 / PIN 配对 | ❌ 不相关 | 保持 `btd` 专属 |
| 认证 | ❌ 各自实现 | BLE 是 6 位 PIN + bond；网页是 token/配对码 + 失败锁定 |
| 静态资源 | ❌ 保留目录 | 便于 `sync-web.sh` 与热替换 |

### 3.3 依赖选型

- `axum`（HTTP + WebSocket 一体化，避免再引 warp/actix）
- `tower-http`（`ServeDir`、CORS、trace）
- `tokio`（多线程运行时；与 btd 的 `current_thread` 不同，网页并发多）
- `serde` / `serde_json` / `tracing` / `clap`（已在 workspace）
- 不引入 `rust-embed`：静态资源继续放 `/opt/duckphone/static`
- 不引入 `reqwest`：不访问外网

交叉编译风险低：axum/tower 纯 Rust，无 C 依赖；`build-firmware.sh` 只需把 `duckwebd` 加入产物列表。

### 3.4 权限边界

`duckwebd` 是局域网内网页面，权限面接近当前的 duckphone（完整驾驶 + 维护），不是 BLE 的子集。建议的 `permits` 基线：

- 允许：`robot.move/head/pose/mouth/sound/action/volume/stop/init/enable/relax/rebootMotors/shutdown/do/policies/skills/setSkill/removeSkill/loadPolicy/reloadPolicies/subscribe`，`system.reboot`，`system.serviceAction{unit:"padd"}`，`pad.*` 只读。
- 继续拒绝：`system.pairingPin`/`setPairingPin`、`resetToGolden`、`update.pin`、`robot.theremin`/`chorale`、`pad.input`、`tof.stream`、`head.imuStream`。
- 与 btd 的差异用**编译期穷举 match** 固定，新增 `Call` 变体必须在这里显式表态（沿用 `btd/src/route.rs` 的做法）。

## 4. Python → Rust 模块映射

| Python | Rust 模块（`duckwebd/src/`） | 说明 |
|---|---|---|
| `server.py` HTTP 路由/静态 | `http.rs` | axum Router + `ServeDir` |
| `server.py` WS 会话与调度 | `ws.rs` | `hello/ping/drive/head/takeover/cmd` |
| `server.py` `SessionManager` | `session.rs` | driver 唯一、广播、takeover |
| `server.py` `Watchdog` | `watchdog.rs` | `tokio::time::interval(20ms)` |
| `server.py` `RobotBridge` | `bridge.rs` | 封装 `Pool`，暴露 `move/head/...` |
| `server.py` `Pairing` | `pairing.rs` | token、失败计数、锁定 |
| `server.py` 音量 | `volume.rs` | `amixer`/`alsactl` 子进程（阶段 4 再决定是否改走 `robot.volume`） |
| `rpc.py` | `duck-bridge` + `bridge.rs` | 连接/订阅/重连由 `Pool` + 订阅任务负责 |
| `ws.py` | 删除 | `axum::extract::ws` |
| `audio_director.py` | `audio/director.rs` | 纯状态机，可单测 |
| `audio_settings.py` | `audio/settings.rs` | JSON 文件读写 + 默认值 |
| `actions.py` | `actions.rs` | 静态元数据 |
| `static/*` | 原样保留 | 不编译、不嵌入 |

## 5. 协议兼容要求（硬约束）

1. `/ws` 的 JSON 字段名、可选性、`t` 值、`ack` 语义与现状**逐字段一致**。
2. `hello.ok=false` 的三种 `reason`（`need_token`/`bad_token`/`locked`）及其 `remaining`/`retryAfter` 保持一致。
3. `/api/*` 的响应结构与 CORS 头保持一致。
4. 20 Hz `state` 帧的字段裁剪沿用现有 `snapshot()` 逻辑；不能把 robotd 全量帧直接透传（页面只认子集）。
5. 静态文件的 `Cache-Control: public, max-age=0, must-revalidate` 与 `Content-Type` 映射沿用。
6. `/stop` 必须无鉴权且不等待 robotd 回复。

验收方式：用现有 `duckphone/verification/` 的 5 组测试作为行为对照；迁移后新增一组 Rust 集成测试，用假 robotd（unix socket）回放同样的消息序列。

## 6. 分阶段计划

> 进度（2026-11-29）：P0、P1 已完成。P1 已在板上以 `--port 8002` 与 Python 版并行验证，页面 `state` 帧的 23 个字段与 Python 版完全一致；`role` 暂为 `readonly`，P2 接管驾驶。

| 阶段 | 内容 | 交付物 | 验收 | 回滚 |
|---|---|---|---|---|
| **P0** | 抽 `duck-bridge`：把 `btd/src/upstream.rs` 的 `Sockets/Pool/ask/peer_is_gone` 移入新 crate，`btd` 改为 `use duck_bridge::*` | 新 crate + btd 全量测试通过 | `cargo test -p btd` 全部通过，行为零 diff | 还原两个文件 |
| **P1** | `duckwebd` 骨架：HTTP 静态、`/healthz`、`/ws` 的 `hello`/`ping`、robotd 状态订阅与 `state` 广播（只读） | 可访问页面、能看状态、不能驾驶 | 与 Python 版同页面并排对比：状态字段一致 | 不切换服务，不影响线上 |
| **P2** | 驾驶链路：`drive`/`head`、driver 唯一、`takeover`、20 ms 看门狗、`/stop` | 可驾驶 | 看门狗 ≤ 350 ms 归零；抢权行为一致 | 同上 |
| **P3** | 命令面：`init/enable/stop/relax/rebootMotors/shutdown/sound/volume/policyDo/padd/action`、`policies` 缓存 | 功能对齐 | 逐条过 `docs/robot/duckphone-deployment.zh-CN.md` §6 的 A/B 项 | 同上 |
| **P4** | 音频：`audio_settings` 文件、`audio_director` 事件调度、动态声音开关 | 动态声音与页面一致 | 与 Python 版对同一 `robot.state` 序列产生相同 `robot.sound` 序列 | 关闭动态声音 |
| **P5** | 配对/token、`--auth`、失败锁定、CORS/日志收口 | 安全行为一致 | 空 token 不扣次数、错码锁定、`/stop` 不受影响 | 加 `--no-auth` |
| **P6** | 部署切换：`duckphone.service` ExecStart 改为 `duckwebd`，`install.sh`、`build-firmware.sh` 更新；Python 目录保留 | 一条命令部署/回滚 | 真机验收表全过 + 30 min 稳定性 | 改回 Python ExecStart |

**阶段顺序的理由**：P0 先做，因为它同时降低 btd 与新服务的重复；P1/P2 先只读后写，能在不接管 :8001 的情况下与线上并行（临时端口 8002）验证；音频与配对整个链路影响小，放在功能稳定之后。

## 7. 测试策略

- **单元**：协议解析/校验、clamp、看门狗计时、会话角色状态机、音频状态机、JSON 配置默认值与迁移。
- **集成**：假 `robotd`/`configd` unix socket（复用 btd 测试里的 `serve_once` 模式），驱动完整 WS 会话。
- **对照**：把 `duckphone/verification/` 的用例逐条移植或在 Python 上跑同一序列，比较输出。
- **真机**：沿用 `duckphone-deployment.zh-CN.md` §6（A1–A5、B1–B7、C1–C8），全部通过前不提交。
- **资源**：迁移后记录 RSS/CPU，目标 RSS ≤ 15 MB、空闲 CPU ≤ 2%。

## 8. 部署与回滚

- 二进制：`/opt/duckphone/duckwebd`（或 `/opt/robot/current/bin/duckwebd`，随固件包），静态目录仍为 `/opt/duckphone/static`。
- unit：`User=duck`、`Group=robot`、`Restart=always`、`ProtectSystem=full`、`ReadWritePaths=/etc/duckphone`，保留现有 `sudo -n systemctl stop padd` 所需权限。
- `build-firmware.sh`：产物列表加入 `duckwebd`，并纳入 `SHA256SUMS`。
- 回滚：保留 `duckphone.service.python.bak` 与 `/opt/duckphone/*.py`；一条 `systemctl` 切换即可。
- 灰度：P1–P5 期间用 `duckwebd --listen 127.0.0.1:8002` 与线上并存；P6 才改端口。

## 9. 风险

| 风险 | 影响 | 缓解 |
|---|---|---|
| WS 行为细节漂移（`acked`、错误 reason、超时） | 页面显示异常或按钮失效 | 以 `verification/` 为基线，逐条对照；P1/P2 阶段双跑对比 |
| 音频导演时序差异 | 声音重复/漏播 | 用录制好的 `robot.state` 序列做 golden test |
| 20 Hz 广播 + 多会话内存 | 板子内存压力 | 每会话有界 channel，慢客户端丢帧；订阅只在有会话时开启 |
| `amixer`/`sudo` 外部命令行为 | 音量/停手柄失效 | 保持与 Python 完全相同的命令与参数；失败路径一致 |
| 交叉编译失败 | 无法出包 | P0 阶段先跑一次 `cargo board --bins` 验证 axum 依赖链 |
| 与 BLE App 静态资源同步断裂 | App 页面不更新 | `sync-web.sh` 指向不变路径；P6 前后各跑一次 `--check` |
| 权限面写得比 BLE 宽或窄 | 功能缺失或安全越界 | 逐变体 match + 与 btd 的差异表评审 |

## 10. 待确认决策（评审时请逐条选择）

| # | 决策 | 建议 |
|---|---|---|
| 1 | 新 crate/二进制命名：`duckwebd` vs `duckphone-rs` | `duckwebd`（服务名仍叫 `duckphone.service`，端口仍 8001） |
| 2 | 是否保留 Python 版并行灰度 | 保留到 P6 验收通过，之后删除 |
| 3 | 音量通路：继续 `amixer` vs 改走 `robot.volume` | 先保持 `amixer`，保证行为零变化；后续单独评估统一 |
| 4 | 是否保留 `--auth` 配对码 | 保留（默认关闭，行为不变） |
| 5 | 静态资源：目录 vs 嵌入二进制 | 目录（便于同步与热替换） |
| 6 | `duck-bridge` 抽取范围 | 只抽 `upstream`；不抽 `session`/`route` |

## 11. 规模评估（相对量级，不含工期）

| 部分 | 规模 | 风险 |
|---|---|---|
| `duck-bridge` 抽取 | 小 | 低（机械搬移 + btd 测试兜底） |
| HTTP/WS/会话/看门狗 | 中 | 中（协议兼容） |
| 命令面 + 策略缓存 | 中 | 中（接口多、逐条对齐） |
| 音频导演 | 中 | 中高（时序状态机） |
| 配对/安全 | 小 | 低 |
| 部署/验收 | 小 | 中（真机） |

总体：**中等规模、可控**。最大不确定性是音频导演和 WS 行为细节，不是 Rust 本身。

## 12. 相关文档

- 当前部署与验收：[duckphone-deployment.zh-CN.md](../robot/duckphone-deployment.zh-CN.md)
- 会话/角色/看门狗设计：[lan-phone-remote.md](lan-phone-remote.md)
- 页面布局与原型：[duckphone-ui.zh-CN.md](duckphone-ui.zh-CN.md)
- 蓝牙版与传输分工：[duckphone-ble-plan.zh-CN.md](duckphone-ble-plan.zh-CN.md)
- 协议方法表：[`duck-ipc-proto/src/lib.rs`](../../duck-ipc-proto/src/lib.rs)
- 复用来源：[`btd/src/upstream.rs`](../../btd/src/upstream.rs)、[`btd/src/route.rs`](../../btd/src/route.rs)
