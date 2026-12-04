# duckvoice 本地错误语音提示

> 记录时间：2026-12-04　状态：已实装并部署
> 代码：[errors.rs](../../duckvoice/src/errors.rs)、[dialog.rs](../../duckvoice/src/dialog.rs)
> 素材：`/home/duck/duckvoice/prompts/error-*.wav`

## 1. 目标

语音链路失败时不再只播一声提示音或保持沉默，而是用一段**本地 wav** 说明原因。
提示音不依赖云端 TTS，所以断网、鉴权失败、麦克风异常时仍然能播出来。

## 2. 错误分类与素材

| 类别 | 文件 | 文案 | 典型触发 |
|---|---|---|---|
| Network | `error-network.wav` | 网络好像不通啦，帮我检查一下无线网吧 | DNS 失败、连接超时、无默认路由、WebSocket 连不上 |
| Auth | `error-auth.wav` | 语音服务的密钥不对，帮我检查一下配置吧 | 401/403、API key 无效、无权限 |
| Audio | `error-audio.wav` | 我听不到声音啦，帮我检查一下麦克风吧 | 采集进程退出、音源打不开、aplay/arecord 设备错误 |
| Time | `error-time.wav` | 我的时间不对，连不上服务器啦 | TLS 证书未生效/过期、系统时间错误 |
| Cloud | `error-cloud.wav` | 云端服务暂时不可用，等一下再试试吧 | 其它服务端错误、限流、模型过载 |

分类在 `errors::classify_text()`：按 Auth → Time → Network → Audio → Cloud 的顺序做关键词匹配，
判断不了就归到 Cloud。关键词覆盖 DNS、`name or service`、`network is unreachable`、`connection refused`、
`timed out`、`failed to lookup`、`certificate`、`tls`、`401`、`403`、`invalid api key`、
`arecord`、`aplay`、`pulse` 等。

## 3. 触发点

| 位置 | 时机 |
|---|---|
| 实时会话 `run_realtime` | `session::run` 返回 `Err`，或返回 `EndReason::Failed(message)` |
| 单轮 `answer` | ASR 失败、LLM 失败 |
| 待机唤醒循环 | 待机音源打开失败、麦克风流结束、读取失败 |
| 实时会话启动 | 打开实时会话音源失败 |

播放前会 `pause_input()`，避免和麦克风采集重叠；不会改变原有会话状态机和动作执行逻辑。

## 4. 限流与降级

- 同类错误 **60 秒内只播一次**，避免断网时每秒循环播报。
- 对应 wav 不存在时退回 330 Hz / 240 ms 短提示音，并在日志里记 `error prompt missing`。
- wav 目录可用 `DUCKVOICE_PROMPT_DIR` 覆盖，默认 `/home/duck/duckvoice/prompts`。
- 错误提示只说明原因，不自动重试云端；下一轮唤醒仍按原流程尝试。

## 5. 素材生成

在机器人上（需要云端 TTS 可用）：

```bash
cd /home/duck/duckvoice
./duckvoice selftest tts-file --text "网络好像不通啦，帮我检查一下无线网吧" --out prompts/error-network.wav
./duckvoice selftest tts-file --text "语音服务的密钥不对，帮我检查一下配置吧" --out prompts/error-auth.wav
./duckvoice selftest tts-file --text "我听不到声音啦，帮我检查一下麦克风吧" --out prompts/error-audio.wav
./duckvoice selftest tts-file --text "我的时间不对，连不上服务器啦" --out prompts/error-time.wav
./duckvoice selftest tts-file --text "云端服务暂时不可用，等一下再试试吧" --out prompts/error-cloud.wav
```

## 6. 测试

```bash
cd microduck-hd1910/firmware
cargo test -p duckvoice errors::
```

覆盖：常见错误分类、anyhow 错误链包装。错误提示不影响动作/声音的原有单测。

## 7. 自测与真实触发

### 7.1 模拟播放（不触发故障）

```bash
ssh duck@<机器人IP>
export XDG_RUNTIME_DIR=/run/duckvoice-pipewire
export PULSE_RUNTIME_PATH=/run/duckvoice-pipewire/pulse
cd /home/duck/duckvoice
for k in network auth audio time cloud; do
  ./duckvoice selftest error --kind "$k"
done
```

每段应打印 `error prompt played` 和 `played=true`。这个命令走的就是引擎里的
`ErrorPrompts::play()`，验证的是真实素材 + 真实音频通路；2026-12-04 已在机器人上逐段跑通。

### 7.2 真实场景

| 类别 | 操作 | 预期 |
|---|---|---|
| Network | `sudo nmcli radio wifi off`，然后唤醒「小悠悠」 | 播 `error-network.wav`；测完 `sudo nmcli radio wifi on` |
| Auth | 备份 `/home/duck/duckvoice/env`，把实时语音的 API key 改错，`sudo systemctl restart duckvoice`，唤醒 | 播 `error-auth.wav`；测完恢复 env 并重启 |
| Audio | 拔掉/禁用麦克风（或停掉采集用的音频服务），重启 `duckvoice` | 播 `error-audio.wav`；注意扬声器若同一服务会一起失效 |
| Time | `sudo date -s '2020-01-01 00:00:00'`，唤醒 | 播 `error-time.wav`；测完 `sudo timedatectl set-ntp true` 恢复 |
| Cloud | 服务端 5xx/限流（或临时把实时 endpoint 指到会返回 500 的地址） | 播 `error-cloud.wav` |

Network / Time 测完务必恢复网络和时间；Auth 测完恢复 `/home/duck/duckvoice/env`。
错误提示同类 60 秒内只播一次，连续测试同类错误时等一分钟或重启服务。

