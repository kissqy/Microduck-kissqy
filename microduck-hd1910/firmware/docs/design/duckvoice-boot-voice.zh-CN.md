# duckvoice 开机语音：交互式开局与启动音

> 记录时间：2026-12-04　状态：已实装并部署（API 43）
> 代码：`duckvoice/src/{config,control,dialog}.rs`、`robotd/src/main.rs`、`configd/src/{store,main}.rs`
> 协议：`duck-ipc-proto` `system.voiceStartup` / `system.setVoiceStartup`
> App：`duckphone-ble/assets/ble-voice.html`

## 1. 目标

机器人每次启动时只有一种“开场”，**但唤醒词始终有效**：

- **交互式开局（默认）**：播放唤醒提示音（`prompts/wake.wav`）并直接开始对话。
- **只响启动音**：播放原来的 greet 启动音，然后回到待机等唤醒词；说唤醒词仍能唤起对话。

两种声音不同时出现；修改只影响下一次启动，不打断当前会话。

## 2. 存储与跨服务契约

偏好存在 `configd` 的配置文件 `/var/lib/robot/config/config.json`：

```json
{
  "name": "duck-dillon",
  "voice_startup_interactive": true
}
```

| 读取方 | 时机 | 用途 |
| --- | --- | --- |
| `configd` | RPC 读写 | 默认 `true`；`system.voiceStartup` 读，`system.setVoiceStartup` 写 |
| `robotd` | 进程启动 | `true` 时跳过 greet；`false` 时照旧播放 |
| `duckvoice` | 进程启动 | `true` 且引擎已启用时播一次唤醒提示音并直接开始对话；`false` 时不播提示音，照常开麦等唤醒词 |

`voice_startup_interactive` 是**跨服务契约**，键名同时硬编码在 `robotd` 与 `duckvoice` 的启动解析里，改名必须三处一起改。缺文件、坏 JSON、缺键一律按 `true`（交互式开局）处理。

`duckvoice` 可用 `DUCKVOICE_ROBOT_CONFIG` 覆盖文件路径（测试用）。

## 3. 启动顺序与声音

1. `robotd` 先启动：读偏好；`true` 不播 greet，`false` 播 greet。
2. `duckvoice` 后启动：读偏好；`true` 播一次 `wake.wav`，然后**走和真唤醒相同的路径**——配置了实时语音就立即进入 realtime 会话，否则进入 `Listening` 等一句话；`false` 不播提示音，直接待机监听唤醒词（麦克风照常打开，`enabled = 上次开关 || 偏好`）。
3. 首次开机（`onboarded=false`）仍播一次欢迎语；这时不再补唤醒提示音，避免连续两段。

“仅启动时播一次”由 `dialog::Engine::startup_cue_pending`（`control.startup_interactive() && enabled`）控制：音频成功打开后才播，播放前 `pause_input`，播完进入会话。**只播提示音而不进入会话是错的**：用户听到提示音后说话会落在 idle 唤醒词匹配里，被记为 `ignored speech`，表现为“有提示音但没反应”（2026-12-04 实机复现并修复）。

**偏好关闭不能把麦克风关掉**：早先实现把 `enabled` 直接绑在偏好上，导致“只播启动音”时唤醒词彻底失效（2026-12-04 实机复现并修复）。偏好只决定开局打招呼的方式，不决定是否监听。

## 4. RPC（API 43）

| 方法 | 参数 | 返回 |
| --- | --- | --- |
| `system.voiceStartup` | `{}` | `{"interactive": bool}` |
| `system.setVoiceStartup` | `{"interactive": bool}` | `{"interactive": bool}` |

路由：`btd`、`mediad` 允许；`configd` 处理。`setVoiceStartup` 属于 mutating，写入后日志记 `boot voice preference stored; takes effect at next start`。

命令行：

```bash
robotctl system voice-startup        # 读取
robotctl system voice-startup --off  # 下次启动只响启动音
robotctl system voice-startup --on   # 下次启动进入交互式语音
```

## 5. App 页面

驾驶页顶栏链路条新增「语音启动 ›」，打开 `ble-voice.html`：

- 开关读取 `system.voiceStartup`，写入 `system.setVoiceStartup`；
- 未连接时开关禁用并提示先连接；
- 旧固件返回 `method_not_found` 时提示需要 API 43 固件；
- 页面不建 WebSocket，切页后用 `duckBle.connect()` 复用已有 GATT 会话。

## 6. 实测（2026-12-04，radxa-zero3，`duck-dillon`）

| 场景 | 结果 |
| --- | --- |
| `robotctl system voice-startup` | `interactive (wake cue)`，默认值正确 |
| `--off` 后重启 `duckvoice` | `enabled=true`、`audio opened`、持续 `mic level`，无 `interactive boot`，唤醒词监听正常（修复前误关麦克风） |
| `--on` 后重启 `duckvoice` | 日志出现 `audio opened` → `interactive boot; playing the wake cue`，随后重新打开音频 |
| App 开关关闭 | 配置写入 `"voice_startup_interactive": false`，页面显示“已保存，下次启动生效” |
| App 开关恢复 | 配置回到 `true`，重启 `duckvoice` 复现唤醒提示音 |
| 整机重启（开启） | `14:29` 重启后 robotd 日志 `boot voice is interactive; skipping the greeting`；duckvoice `audio opened` → `interactive boot; playing the wake cue`，未播原启动音 |
| 修复后启动即会话 | `14:33` 重启 duckvoice：提示音后直接 `realtime session started`；实说“你叫什么名字”得到 `asr final` → 回复“我叫小悠，是你的桌面小伙伴～”并 TTS 播放 |

## 7. 兼容性

- 新 App（0.3.0）要求固件 API 43；旧 App（0.2.x，要求 42）仍可连接新固件。
- 旧固件没有这两个方法，App 页面会显示“需要更新的机器人固件（API 43）”，不影响驾驶。
