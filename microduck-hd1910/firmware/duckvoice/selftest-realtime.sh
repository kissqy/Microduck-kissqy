#!/usr/bin/env bash
# duckvoice 实时会话自测：长回答完整性 / 插话打断 / 空闲挂断 / 再见挂断。
#
# 在 PC 上运行，脚本自己查机器人 IP（不写死）。会临时停掉 duckvoice.service，
# 跑完自动拉起；产物落在 /tmp/duckvoice-selftest/<时间戳>/。
#
# 用法：
#   bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh            # 跑全部场景
#   bash microduck-hd1910/firmware/duckvoice/selftest-realtime.sh long-answer barge-in
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../../../.." && pwd)"
REMOTE_DIR=/home/duck/duckvoice
REMOTE_BIN="$REMOTE_DIR/duckvoice"
STAMP="$(date +%Y%m%d-%H%M%S)"
OUT="${DUCKVOICE_SELFTEST_OUT:-/tmp/duckvoice-selftest/$STAMP}"
REMOTE_OUT="/tmp/duckvoice-selftest/$STAMP"

IP="${DUCKVOICE_ROBOT_IP:-}"
if [[ -z "$IP" ]]; then
  IP="$(bash "$REPO/ops/scripts/robot-ip.sh" | tail -n 1)"
fi
[[ -n "$IP" ]] || { echo "找不到机器人 IP" >&2; exit 2; }

SSH=(ssh -o ConnectTimeout=8 -o StrictHostKeyChecking=no "duck@$IP")
rsh() { "${SSH[@]}" bash -s; }

SCENARIOS=("$@")
if [[ ${#SCENARIOS[@]} -eq 0 ]]; then
  SCENARIOS=(long-answer barge-in idle goodbye)
fi

# 让模型说长内容的人设，只用于长回答 / 插话两个场景（两分钟左右，够触发长播放问题）。
STORY_ROLE="你是桌面机器鸭「小悠」，很会讲故事。用户让你讲故事时，不要反问也不要寒暄，直接开讲，讲一个完整的长故事，大约两分钟，中途不要停，讲完再收尾。"

service_active=0
declare -a RESULTS=()

log() { printf '%s\n' "$*" >&2; }

stop_monitor() {
  local name="$1"
  rsh >/dev/null 2>&1 <<EOF || true
cd $REMOTE_OUT/$name 2>/dev/null || exit 0
[ -f monitor.pid ] && kill "\$(cat monitor.pid)" 2>/dev/null || true
sleep 0.3
exit 0
EOF
}

cleanup() {
  for name in "${SCENARIOS[@]}"; do
    stop_monitor "$name"
  done
  if [[ "$service_active" == 1 ]]; then
    log "重新拉起 duckvoice.service"
    rsh >/dev/null 2>&1 <<'EOF' || true
sudo -n systemctl start duckvoice
EOF
  fi
}
trap cleanup EXIT

preflight() {
  log "机器人 $IP，产物目录 $OUT"
  rsh <<EOF
set -e
test -x "$REMOTE_BIN" || { echo "缺少 $REMOTE_BIN" >&2; exit 2; }
EOF
  local state
  state="$(rsh <<'EOF'
systemctl is-active duckvoice 2>/dev/null || true
EOF
)"
  if [[ "$state" == "active" ]]; then
    service_active=1
    log "停掉 duckvoice.service（独占声卡）"
    rsh <<'EOF'
set -e
sudo -n systemctl stop duckvoice
EOF
  fi
}

prepare_fixtures() {
  log "生成注入语料（Volc TTS）"
  rsh <<'EOF'
set -e
cd /home/duck/duckvoice
gen() { ./duckvoice selftest tts-file --text "$1" --out "$2" >/dev/null; }
gen "请给我讲一个完整的长故事，大约两分钟。" /tmp/sv-ask.wav
gen "你好呀。" /tmp/sv-hi.wav
gen "等一下，先停一下。" /tmp/sv-stop.wav
gen "再见。" /tmp/sv-bye.wav
python3 - <<'PY'
import wave

def read(path):
    with wave.open(path, "rb") as handle:
        return handle.getparams(), handle.readframes(handle.getnframes())

def silence(params, ms):
    frames = int(params.framerate * ms / 1000)
    return b"\x00" * frames * params.sampwidth * params.nchannels

def write(path, params, parts):
    with wave.open(path, "wb") as handle:
        handle.setparams(params)
        for part in parts:
            handle.writeframes(part)

params, ask = read("/tmp/sv-ask.wav")
_, hi = read("/tmp/sv-hi.wav")
_, stop = read("/tmp/sv-stop.wav")
_, bye = read("/tmp/sv-bye.wav")

# 每段语料末尾都要留静音：服务端靠 end_smooth_window_ms(800) 的停顿判句，
# 文件放完不再有帧，不给停顿就永远不会出 ASR 终稿，也就不会回答。
write("/tmp/sv-long.wav", params, [ask, silence(params, 2000)])
write("/tmp/sv-barge.wav", params, [ask, silence(params, 5000), stop, silence(params, 2000)])
write("/tmp/sv-idle.wav", params, [hi, silence(params, 2000)])
write("/tmp/sv-goodbye.wav", params, [hi, silence(params, 4000), bye, silence(params, 2000)])
print("fixtures ready")
PY
EOF
}

start_monitor() {
  local name="$1"
  rsh <<EOF
set -e
mkdir -p $REMOTE_OUT/$name
cd $REMOTE_OUT/$name
export XDG_RUNTIME_DIR=/run/duckvoice-pipewire
export PULSE_RUNTIME_PATH=/run/duckvoice-pipewire/pulse
dev=\$(pactl list short sources 2>/dev/null | awk '/aec_sink.monitor/ {print \$2; exit}')
[ -n "\$dev" ] || dev=\$(pactl list short sources 2>/dev/null | awk '/monitor/ {print \$2; exit}')
[ -n "\$dev" ] || { echo "没有可用的 monitor 源" >&2; exit 1; }
echo "\$dev" > monitor.dev
setsid parec --device="\$dev" --format=s16le --rate=24000 --channels=1 \\
  < /dev/null > playback.raw 2> monitor.err &
echo \$! > monitor.pid
EOF
}

run_session() {
  local name="$1" wav="$2" idle="$3" max="$4" role="$5"
  local dir="$OUT/$name"
  local role_arg=""
  [[ -n "$role" ]] && role_arg="--system-role $(printf '%q' "$role")"
  set +e
  rsh >"$dir/session.log" 2>&1 <<EOF
set -e
export XDG_RUNTIME_DIR=/run/duckvoice-pipewire
export PULSE_RUNTIME_PATH=/run/duckvoice-pipewire/pulse
export DUCKVOICE_ENV=/home/duck/duckvoice/env
export RUST_LOG=${RUST_LOG:-duckvoice=info}
cd $REMOTE_DIR
exec ./duckvoice selftest session --wav $wav --idle-seconds $idle --max-seconds $max $role_arg
EOF
  local rc=$?
  set -e
  return $rc
}

scenario() {
  local name="$1" wav="$2" idle="$3" max="$4" role="$5"
  local dir="$OUT/$name"
  mkdir -p "$dir"
  log "=== $name ==="
  start_monitor "$name"
  sleep 1
  local rc=0
  run_session "$name" "$wav" "$idle" "$max" "$role" || rc=$?
  stop_monitor "$name"
  sleep 0.5
  scp -q "duck@$IP:$REMOTE_OUT/$name/playback.raw" "$dir/" 2>/dev/null || true
  scp -q "duck@$IP:$REMOTE_OUT/$name/monitor.err" "$dir/" 2>/dev/null || true
  if python3 "$HERE/tools/analyze_playback.py" \
      --scenario "$name" --playback "$dir/playback.raw" --log "$dir/session.log" \
      --json-out "$dir/report.json" >"$dir/report.txt" 2>&1; then
    log "PASS $name"
    return 0
  fi
  if [[ $rc -ne 0 && ! -s "$dir/session.log" ]]; then
    log "会话进程异常退出（rc=$rc）"
  fi
  log "FAIL $name（见 $dir/report.txt）"
  return 1
}

# 模型说话长度不稳定，长回答类场景失败后重试，避免把模型随机性当成产品缺陷。
run_with_retry() {
  local name="$1" wav="$2" idle="$3" max="$4" role="$5" tries="${6:-1}"
  local attempt=1
  while :; do
    if scenario "$name" "$wav" "$idle" "$max" "$role"; then
      RESULTS+=("PASS  $name")
      return 0
    fi
    if (( attempt >= tries )); then
      RESULTS+=("FAIL  $name")
      return 1
    fi
    attempt=$((attempt + 1))
    log "重试 $name（第 $attempt/$tries 次）"
  done
}

preflight
prepare_fixtures

for name in "${SCENARIOS[@]}"; do
  case "$name" in
    long-answer) run_with_retry long-answer /tmp/sv-long.wav 45 300 "$STORY_ROLE" 3 ;;
    barge-in) run_with_retry barge-in /tmp/sv-barge.wav 45 300 "$STORY_ROLE" 2 ;;
    idle) run_with_retry idle /tmp/sv-idle.wav 8 120 "" 1 ;;
    goodbye) run_with_retry goodbye /tmp/sv-goodbye.wav 30 120 "" 1 ;;
    *) log "跳过未知场景 $name" ;;
  esac
done

printf '\n==== 汇总 ====\n' >&2
printf '产物：%s\n' "$OUT" >&2
failed=0
if [[ ${#RESULTS[@]} -gt 0 ]]; then
  printf '%s\n' "${RESULTS[@]}" >&2
  for line in "${RESULTS[@]}"; do
    [[ "$line" == PASS* ]] || failed=1
  done
fi
exit "$failed"
