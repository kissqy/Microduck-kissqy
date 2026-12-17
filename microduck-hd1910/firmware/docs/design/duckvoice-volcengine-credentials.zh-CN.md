# 火山引擎语音 Key 申请与配置

> 配套方案：[duckvoice-minimal-loop.zh-CN.md](./duckvoice-minimal-loop.zh-CN.md)。
> 目标：把 TTS、ASR、LLM 三组凭证拿到手，并按本项目的变量名落到板端。
> 控制台菜单名可能随版本变化，找不到时以控制台搜索为准。

## 0. 需要哪三组凭证

| 用途 | 凭证 | 控制台 | 本项目变量 |
|---|---|---|---|
| TTS 说话 | API Key（`X-Api-Key`）+ 音色 ID | 豆包语音 | `VOLC_TTS_API_KEY`、`VOLC_TTS_SPEAKER` |
| ASR 听写 | API Key（`X-Api-Key`）+ 资源 ID | 豆包语音 | `VOLC_ASR_API_KEY`、`VOLC_ASR_RESOURCE_ID` |
| LLM 回答 | ARK API Key + 模型/接入点 ID | 火山方舟 | `ARK_API_KEY`、`ARK_MODEL` |

**两个 API Key 不通用**：豆包语音的 Key 只能调语音，方舟的 Key 只能调大模型。不要把方舟 Key 填到语音变量里。

## 1. 账号准备

1. 打开 <https://console.volcengine.com/> 注册并登录。
2. 完成**实名认证**（个人或企业）。未认证无法开通语音/大模型服务。
3. 三个产品分别开通：豆包语音（TTS/ASR）、火山方舟（LLM）。开通时选「按量后付费」即可。

## 2. TTS + ASR（豆包语音）

### Step 1 进入控制台

打开豆包语音控制台：<https://console.volcengine.com/speech/new/>（顶部产品名可能是「豆包语音」或「智能语音交互」）。

### Step 2 先选版本（控制台里 TTS 有 2.0/3.0，ASR 有流式/录音文件）

**语音合成：选「语音合成 2.0」。**

| 项 | 语音合成 2.0 | 语音合成 3.0 |
|---|---|---|
| 接口 | `seed-tts-2.0`，单向流式 HTTP，成熟稳定 | 3.0 独立接口与音色体系，较新 |
| 音色 | 丰富，2.0 音色通用 | **只能用 3.0 音色**，与 2.0 不互通 |
| 特点 | 自然、够用 | 高表现力、情感标签、100+ 语种 |
| 适合本任务 | ✅ 短句、俏皮文案，成本低 | 首版不必要，后续想要更强表现力再评估 |

我们的回答只有 1–2 句，俏皮主要靠 LLM 文案，2.0 完全够用，接口也最省事。3.0 等首版跑通后再单独评估升级。

**语音识别：选「录音文件识别 2.0」。**

| 项 | 流式语音识别 2.0 | 录音文件识别 2.0 |
|---|---|---|
| 交互 | 边说边出字，WebSocket 长连接 | 整段音频一次提交，返回文本 |
| 延迟 | 最低 | 略高，但一句 3–5 s 的语音影响不大 |
| 接入难度 | 高（二进制流协议） | 低（HTTP） |
| 适合本任务 | 后续用来压延迟 | ✅ 首版最小闭环 |

首版就是「说完再识别」，录音文件识别 2.0 的接口和我们的架构一致。若控制台在该服务下能看到「极速版/Flash」，优先用极速版（`volc.bigasr.auc_turbo`，一次请求直接返回）；看不到就先用标准版，等 M7 再决定是否换流式。

### Step 3 开通服务（新版控制台没有「应用管理」）

**新版控制台不需要创建应用，也不需要 AppID/Token/Cluster。** 你截图那一页直接点「开通」即可：

1. 在「语音合成」列表里点 **语音合成 2.0** 右侧的「开通」。
2. 在「语音识别」列表里点 **录音文件识别 2.0** 右侧的「开通」。
3. 计费方式选「按量后付费」；新用户可能有赠送额度，可在左侧「开通管理」看余量。
4. 不需要再建应用，直接去 Step 4 创建 API Key。

> 「应用管理」在**旧版控制台**里（左上角「新旧版切换」可进入）。我们走新版 API Key 鉴权，不用旧版，所以找不到应用管理是正常的。

### Step 4 创建 API Key（新版鉴权，推荐）

1. 左侧「API Key 管理」（或直接打开 <https://console.volcengine.com/speech/new/setting/apikeys?projectName=default>）。
2. 「创建 API Key」，命名 `duckvoice`。
3. **复制并保存**。Key 通常只完整显示一次。

新版控制台用单头鉴权：请求头 `X-Api-Key`。旧版的 AppID + Access Token + Cluster 我们**不用**，也不需要去旧版抄。

### Step 5 选音色（2.0 音色）

1. 左侧「体验中心」→「语音合成」，模型选 **TTS 2.0**。
2. 点音色切换，挑一个中文女声/男声，可先试听。
3. 在音色选择界面或音色详情里复制 **音色 ID / voice_type**，形如 `zh_female_gaolengyujie_uranus_bigtts`。
4. 记下来，填到 `VOLC_TTS_SPEAKER`。俏皮人设主要靠 LLM 提示词，音色先选清晰自然的即可。

### Step 6 记录 ASR 资源 ID

按控制台实际开通到哪一档填写：

| 开通到的能力 | 资源 ID |
|---|---|
| 录音文件识别 **2.0**（已开通） | `volc.seedasr.auc` |
| 录音文件识别极速版（未开通，不需要） | `volc.bigasr.auc_turbo` |

**实测结论**：控制台没有「极速版」不影响使用。用「录音文件识别 2.0」的 `volc.seedasr.auc` 调 Flash 接口（一次请求直接返回）已经跑通，不必再开极速版。

### 需要你交付的值

```text
TTS:  API Key
TTS:  speaker ID
ASR:  API Key（可与 TTS 同一个，若同应用同 Key）
ASR:  resource ID = volc.bigasr.auc_turbo（极速版）或 volc.seedasr.auc（标准版）
```

## 3. LLM（火山方舟）

### Step 1 开通方舟

打开 <https://console.volcengine.com/ark>，首次进入按提示开通「火山方舟」，并开通豆包大模型服务。

### Step 2 创建 API Key

左侧「API Key 管理」→「创建 API Key」→ 复制保存。

### Step 3 拿模型 ID

两种方式，选一种：

- **小流量测试（推荐先这样）**：左侧「模型列表」/「在线推理」，选一个豆包模型，复制 **Model ID**（形如 `doubao-seed-2.1-lite-xxxx`）。
- **生产**：左侧「推理接入点」→ 创建自定义接入点，复制 **Endpoint ID**（形如 `ep-xxxxxxxx`）。

我们的配置项 `ARK_MODEL` 两者都接受，客户端只是把它填进 `model` 字段。

### Step 4 记录 Base URL

```text
https://ark.cn-beijing.volces.com/api/v3
```

### 需要你交付的值

```text
ARK: API Key
ARK: Model ID 或 Endpoint ID
ARK: Base URL（默认上面这个，地域不同才需要改）
```

## 4. 配置到板端

### 4.1 写入环境文件

板端新建 `/etc/duckvoice/env`（**不要**放进仓库）：

```bash
sudo install -d -m 0755 /etc/duckvoice
sudo install -m 0640 -o root -g duck /dev/null /etc/duckvoice/env
sudo tee /etc/duckvoice/env >/dev/null <<'EOF'
# 豆包语音
VOLC_TTS_API_KEY=
VOLC_TTS_RESOURCE_ID=seed-tts-2.0
VOLC_TTS_SPEAKER=
VOLC_TTS_ENDPOINT=https://openspeech.bytedance.com/api/v3/plan/tts/unidirectional

VOLC_ASR_API_KEY=
# 极速版用 volc.bigasr.auc_turbo；标准版用 volc.seedasr.auc
VOLC_ASR_RESOURCE_ID=volc.bigasr.auc_turbo
VOLC_ASR_ENDPOINT=https://openspeech.bytedance.com/api/v3/auc/bigmodel/recognize/flash

# 火山方舟
ARK_API_KEY=
ARK_BASE_URL=https://ark.cn-beijing.volces.com/api/v3
ARK_MODEL=doubao-seed-2-1-lite-260915
EOF
```

> 没有 sudo 时可用等价路径 `/home/duck/duckvoice/env`（0600 duck:duck），当前板端就是这一份；systemd 里把 `EnvironmentFile` 指到实际路径即可。

### 4.2 systemd 读取

```ini
[Service]
EnvironmentFile=-/etc/duckvoice/env
User=duck
Group=duck
```

`duckvoice` 启动时校验必填项，缺哪个就在日志里报哪个变量名（**不打印值**）。

### 4.3 权限与轮换

- 文件 `0640 root:duck`，只有 duckvoice 进程能读。
- 前端、日志、`status` 接口都不返回 Key；只返回「已配置/未配置」。
- Key 泄露或轮换时：控制台删除旧 Key → 新建 → 改 `/etc/duckvoice/env` → `systemctl restart duckvoice`。

## 5. 验证清单（Key 到位后我执行）

| 项 | 方法 | 通过标准 |
|---|---|---|
| TTS | `duckvoice selftest tts --text 小鸭子上线啦` | 喇叭出声，日志有字符数与耗时 |
| ASR | `duckvoice selftest asr --wav /tmp/probe16k.wav` | 返回文本，无 401/403 |
| LLM | `duckvoice selftest llm --text 你好` | 返回一句俏皮回答，≤ 60 字 |
| 配置隔离 | `duckvoice status` | 只显示 configured=true，不含 Key |
| 网络 | 板端 curl | 已实测可达（见方案第 3 节） |

## 6. 常见坑

| 现象 | 原因 | 处理 |
|---|---|---|
| 401 / 鉴权失败 | 语音 Key 与方舟 Key 混用 | 按第 0 节对照重填 |
| 403 / 无权限 | 应用没勾选对应服务，或资源 ID 不对 | 回控制台勾选并开通 |
| 合成没声音 | 音色未开通 / speaker 拼错 | 音色列表重新复制 |
| ASR 返回空 | 音频格式不对（要求 16k/单声道/16bit） | 用 `arecord` 的原始参数 |
| 中文乱码 | 请求/响应未按 UTF-8 | 客户端固定 UTF-8 |
| 签名/证书错误 | 板端时间不对 | 已确认板端时间正确，换网后复查 |
| 额度不足 | 未开通按量付费 | 控制台补开通 |

## 7. 交付格式（你直接回我即可）

```text
TTS_API_KEY=...
TTS_SPEAKER=...
ASR_API_KEY=...
ARK_API_KEY=...
ARK_MODEL=...
```

`ASR_API_KEY` 如果和 `TTS_API_KEY` 是同一个，写一句「同 TTS」即可。

## 8. 实测结果

### 8.1 本机联网验证（2026-11-29）

| 项 | 请求 | 结果 |
|---|---|---|
| TTS 2.0 + 你给的音色 | `seed-tts-2.0` + `multi_female_xiaohe_taiwan_v3_uranus_bigtts` | ❌ `55000000`：resource ID 与 speaker 不匹配（这是 3.0 音色） |
| TTS 3.0 | `seed-tts-3.0` + 同一音色 | ❌ `403/45000030`：3.0 服务未开通 |
| TTS 2.0 + 2.0 音色 | `seed-tts-2.0` + `zh_female_gaolengyujie_uranus_bigtts` | ✅ `code=0`，返回 PCM base64 音频 |
| ASR 2.0 Flash | `volc.seedasr.auc` | ✅ `20000000`，识别出 `Front, center.` |
| ASR 极速版 | `volc.bigasr.auc_turbo` | ❌ `403` 未开通；**不需要**，2.0 的 Flash 已可用 |
| ASR 标准版 submit | `volc.seedasr.auc` + base64 直传 | ✅ 提交成功，但查询是异步，首版不用 |
| LLM 可用模型 | `doubao-seed-2-1-lite-260915` | ✅ 可用（其他猜的模型 ID 均 404） |
| LLM 延迟 | 开启思考 | 6.43 s，318 个 reasoning token，太慢 |
| LLM 延迟 | `thinking:{type:disabled}` | ✅ **1.70 s**，30 token，回答俏皮且 ≤60 字 |

### 8.2 板端全链路自检（2026-11-30，机器人在线）

配置：`/home/duck/duckvoice/env`（0600 duck），音色改为 `zh_female_xiaoxue_uranus_bigtts`。

| 项 | 耗时 | 结果 |
|---|---|---|
| TTS 2.0 合成「小鸭子上线啦，喊我小鸭子就行。」 | 1.18 s | `code=0`，163 588 字节 PCM / 3.41 s 音频 |
| 喇叭播放该 PCM | — | `aplay` rc=0，正常出声 |
| ASR 2.0 Flash 识别上一步音频 | 1.14 s | `20000000`，返回中文文本 |
| LLM `doubao-seed-2-1-lite-260915`（关闭思考） | 1.43 s | 33 tokens，回答正常 |
| 板端温度 / 可用内存 / 磁盘 | — | 68.75 °C / 1.76 GB / 53 GB |

**结论**：TTS、ASR、LLM 三条云链路在板端全部打通，2.0 音色 `zh_female_xiaoxue_uranus_bigtts` 可用。3.0 不需要开通。

实现注意：ASR 返回的 `result.text` 是**字符串**（不是数组），解析时按字符串取；音频时长在 `audio_info.duration`（毫秒）。
