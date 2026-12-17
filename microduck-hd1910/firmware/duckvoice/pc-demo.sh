#!/usr/bin/env bash
# PC 端实时语音通话演示：直接说话，重点验证「本地 VAD 打断」。
#
# 默认会临时加载一个 PipeWire 回声消除（pc_aec_source / pc_aec_sink），
# 和机器人、以及浏览器 Web 端用 AEC 的条件保持一致；退出时自动卸载。
#
# 凭证不随仓库分发，需要自己准备（与板端同格式，权限 0600）：
#   scp duck@<机器人IP>:/home/duck/duckvoice/env ~/.config/duckvoice/env
#   chmod 600 ~/.config/duckvoice/env
#
# 用法：
#   bash microduck-hd1910/firmware/duckvoice/pc-demo.sh                   # 外放 + AEC
#   PC_AEC=0 bash microduck-hd1910/firmware/duckvoice/pc-demo.sh          # 关闭 AEC（戴耳机时用）
#   LOCAL_BARGE=800 bash microduck-hd1910/firmware/duckvoice/pc-demo.sh   # 环境吵时调高门限
#   PC_DEMO_WAV=/tmp/barge.wav bash microduck-hd1910/firmware/duckvoice/pc-demo.sh   # wav 当麦克风自测
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENV_FILE="${DUCKVOICE_ENV:-$HOME/.config/duckvoice/env}"
BIN="$HERE/../target/release/duckvoice"

# PC 演示用人类可读日志（板端服务仍然输出 JSON）。
export DUCKVOICE_LOG_FORMAT=plain

for tool in parec paplay; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "缺少 $tool：PC 端演示依赖 PipeWire/PulseAudio 客户端工具" >&2
    exit 2
  }
done

if [[ ! -x "$BIN" ]]; then
  echo "编译 PC 版（cargo build --release）…" >&2
  (cd "$HERE" && cargo build --release)
fi

if [[ ! -f "$ENV_FILE" ]]; then
  cat >&2 <<'EOF'
缺少凭证文件，请先准备（不要提交到仓库、不要贴到聊天里）：

  A. 从机器人拷一份（这条命令你自己执行）：
     scp duck@<机器人IP>:/home/duck/duckvoice/env ~/.config/duckvoice/env
     chmod 600 ~/.config/duckvoice/env

  B. 或手动创建，至少包含：
     VOLC_REALTIME_API_KEY=<你的 Key>
     VOLC_REALTIME_SPEAKER=zh_female_xiaoxue_uranus_bigtts
     VOLC_REALTIME_RESOURCE_ID=volc.speech.dialog
     VOLC_REALTIME_ENDPOINT=wss://openspeech.bytedance.com/api/v3/realtime/dialogue
EOF
  exit 2
fi

aec_module=""
cleanup() {
  if [[ -n "$aec_module" ]]; then
    pactl unload-module "$aec_module" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT

if [[ "${PC_AEC:-1}" == "1" ]] && command -v pactl >/dev/null 2>&1; then
  src="$(pactl get-default-source 2>/dev/null || true)"
  snk="$(pactl get-default-sink 2>/dev/null || true)"
  if [[ -n "$src" && -n "$snk" ]]; then
    aec_module="$(pactl load-module module-echo-cancel \
      source_name=pc_aec_source sink_name=pc_aec_sink \
      source_master="$src" sink_master="$snk" \
      aec_method=webrtc use_master_format=1 \
      aec_args="extended_filter=1 delay_agnostic=1 analog_gain_control=0 digital_gain_control=0 noise_suppression=1 voice_detection=0" 2>/dev/null || true)"
  fi
  if [[ -n "$aec_module" ]]; then
    sleep 1
    pactl set-sink-volume pc_aec_sink 100% >/dev/null 2>&1 || true
    export DUCKVOICE_SINK=pc_aec_sink
    export DUCKVOICE_PULSE_SOURCE=pc_aec_source
    echo "已启用临时 AEC（pc_aec_source / pc_aec_sink），退出时自动卸载" >&2
  else
    echo "未能加载 AEC，改用系统默认设备（外放时容易把回声当成插话，建议戴耳机）" >&2
  fi
elif [[ "${PC_AEC:-1}" != "1" ]]; then
  echo "PC_AEC=0：不做回声消除，建议戴耳机再演示打断" >&2
fi

ARGS=(--local-barge "${LOCAL_BARGE:-600}" --idle-seconds "${IDLE_SECONDS:-20}")
EXTRA_ENV=()
if [[ -n "${PC_DEMO_WAV:-}" ]]; then
  EXTRA_ENV+=("DUCKVOICE_INPUT_WAV=$PC_DEMO_WAV" "DUCKVOICE_WAV_HOLD=1")
elif [[ "${DEMO_COUNTDOWN:-3}" != "0" ]]; then
  for remaining in $(seq "${DEMO_COUNTDOWN:-3}" -1 1); do
    printf '\r%d 秒后开始，准备说话…' "$remaining" >&2
    sleep 1
  done
  printf '\r开始。讲一句长话，等它开口几秒后说「等一下」试试打断。\n' >&2
fi

set +e
env DUCKVOICE_ENV="$ENV_FILE" "${EXTRA_ENV[@]}" "$BIN" selftest pcdemo "${ARGS[@]}" "$@"
status=$?
set -e
cleanup
trap - EXIT
if [[ "$status" -eq 0 ]]; then
  echo "实景判读：日志里 barge-in detected → playback stopped 的 stopped_after_ms 就是停声时延。" >&2
fi
exit "$status"
