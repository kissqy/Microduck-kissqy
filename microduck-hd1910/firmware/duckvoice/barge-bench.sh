#!/usr/bin/env bash
# 打断效果实测台：机器人在讲长故事，人在「叮」之后说「等一下」，
# 统计「提示音 -> 停声」的体感时延与成功率，用于对比音量和判定阈值。
#
# 用法（PC 上运行，需要人在机器人旁边）：
#   bash microduck-hd1910/firmware/duckvoice/barge-bench.sh                 # 100% 和 85% 音量各 3 轮
#   bash microduck-hd1910/firmware/duckvoice/barge-bench.sh --rounds 5 --volumes "100 85"
#
# 每轮开始约 6 秒后会「叮」一声，请在叮声后立刻说「等一下」。
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../../../.." && pwd)"
REMOTE_DIR=/home/duck/duckvoice
STAMP="$(date +%Y%m%d-%H%M%S)"
OUT="${DUCKVOICE_BENCH_OUT:-/tmp/duckvoice-bench/$STAMP}"
REMOTE_OUT="/tmp/duckvoice-bench/$STAMP"

ROUNDS=3
VOLUMES="100 85"
DELAY=6

while [[ $# -gt 0 ]]; do
  case "$1" in
    --rounds) ROUNDS="$2"; shift 2 ;;
    --volumes) VOLUMES="$2"; shift 2 ;;
    --delay) DELAY="$2"; shift 2 ;;
    *) echo "未知参数 $1" >&2; exit 2 ;;
  esac
done

IP="${DUCKVOICE_ROBOT_IP:-}"
if [[ -z "$IP" ]]; then
  IP="$(bash "$REPO/ops/scripts/robot-ip.sh" | tail -n 1)"
fi
[[ -n "$IP" ]] || { echo "找不到机器人 IP" >&2; exit 2; }

SSH=(ssh -o ConnectTimeout=8 -o StrictHostKeyChecking=no "duck@$IP")
rsh() { "${SSH[@]}" bash -s; }
log() { printf '%s\n' "$*" >&2; }

mkdir -p "$OUT"

service_active=0
cleanup() {
  if [[ "$service_active" == 1 ]]; then
    rsh >/dev/null 2>&1 <<'EOF' || true
sudo -n systemctl start duckvoice
EOF
  fi
}
trap cleanup EXIT

# ---- 准备：停服务、造语料和提示音 ----
state="$(rsh <<'EOF'
systemctl is-active duckvoice 2>/dev/null || true
EOF
)"
if [[ "$state" == "active" ]]; then
  service_active=1
  rsh >/dev/null <<'EOF'
set -e
sudo -n systemctl stop duckvoice
EOF
fi

python3 - "$OUT/beep.wav" <<'PY'
import math, struct, sys, wave
rate = 16000
samples = int(rate * 0.25)
with wave.open(sys.argv[1], "wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate)
    w.writeframes(b"".join(
        struct.pack("<h", int(12000 * math.sin(2 * math.pi * 2000 * i / rate)))
        for i in range(samples)
    ))
PY
scp -q "$OUT/beep.wav" "duck@$IP:/tmp/duckvoice-bench-beep.wav"

log "机器人 $IP，产物 $OUT，轮次 $ROUNDS，音量 [$VOLUMES]"
rsh <<EOF
set -e
mkdir -p $REMOTE_OUT
cd $REMOTE_DIR
[ -f /tmp/sv-ask.wav ] || ./duckvoice selftest tts-file --text "请给我讲一个完整的长故事，大约两分钟。" --out /tmp/sv-ask.wav >/dev/null
python3 - <<'PY'
import wave
def read(p):
    with wave.open(p, "rb") as h:
        return h.getparams(), h.readframes(h.getnframes())
p, ask = read("/tmp/sv-ask.wav")
with wave.open("/tmp/sv-bench-ask.wav", "wb") as w:
    w.setparams(p); w.writeframes(ask)
    w.writeframes(b"\x00" * int(p.framerate * 2.0) * p.sampwidth * p.nchannels)
PY
EOF

# ---- 逐轮执行 ----
for vol in $VOLUMES; do
  for i in $(seq 1 "$ROUNDS"); do
    log "=== 音量 ${vol}% 第 $i/$ROUNDS 轮：听到提示音后请说「等一下」 ==="
    rsh >"$OUT/vol${vol}-r${i}.log" 2>&1 <<EOF
set -e
export XDG_RUNTIME_DIR=/run/duckvoice-pipewire
export PULSE_RUNTIME_PATH=/run/duckvoice-pipewire/pulse
export DUCKVOICE_ENV=/home/duck/duckvoice/env
export DUCKVOICE_INPUT_WAV=/tmp/sv-bench-ask.wav
export DUCKVOICE_WAV_HOLD=1
export RUST_LOG=duckvoice=debug
export DUCKVOICE_SYSTEM_ROLE="你是桌面机器鸭「小悠」，很会讲故事。用户让你讲故事时，不要反问也不要寒暄，直接开讲，讲一个完整的长故事，大约两分钟，中途不要停。"
pactl set-sink-volume aec_sink ${vol}% || true
cd $REMOTE_DIR
./duckvoice selftest session --wav /tmp/sv-bench-ask.wav --idle-seconds 8 --max-seconds 60 > $REMOTE_OUT/vol${vol}-r${i}.session.log 2>&1 &
spid=\$!
sleep $DELAY
date +%s%3N > $REMOTE_OUT/vol${vol}-r${i}.beep
paplay --device=aec_sink /tmp/duckvoice-bench-beep.wav >/dev/null 2>&1 || true
wait \$spid || true
pactl set-sink-volume aec_sink 100% || true
EOF
    scp -q "duck@$IP:$REMOTE_OUT/vol${vol}-r${i}.session.log" "$OUT/" 2>/dev/null || true
    scp -q "duck@$IP:$REMOTE_OUT/vol${vol}-r${i}.beep" "$OUT/" 2>/dev/null || true
    log "第 $i 轮结束"
  done
done

# ---- 汇总 ----
python3 - "$OUT" "$VOLUMES" "$ROUNDS" <<'PY'
import glob, json, os, re, statistics, sys
from datetime import datetime, timezone

out, volumes, rounds = sys.argv[1], sys.argv[2].split(), int(sys.argv[3])

def parse_ts(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp() * 1000

report = {}
for vol in volumes:
    lat, ok = [], 0
    for i in range(1, rounds + 1):
        log_path = os.path.join(out, f"vol{vol}-r{i}.session.log")
        beep_path = os.path.join(out, f"vol{vol}-r{i}.beep")
        if not os.path.exists(log_path) or not os.path.exists(beep_path):
            continue
        beep = int(open(beep_path).read().strip())
        detected = None
        for line in open(log_path, encoding="utf-8", errors="replace"):
            if '"barge-in detected"' not in line:
                continue
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            detected = parse_ts(event["timestamp"])
            break
        if detected is None:
            lat.append(None)
        else:
            ok += 1
            lat.append(detected - beep)
    good = [x for x in lat if x is not None]
    report[vol] = {
        "rounds": len(lat),
        "ok": ok,
        "rate": round(ok / len(lat) * 100, 1) if lat else 0.0,
        "median_ms": round(statistics.median(good)) if good else None,
        "max_ms": round(max(good)) if good else None,
        "samples_ms": [round(x) if x is not None else None for x in lat],
    }

with open(os.path.join(out, "report.json"), "w", encoding="utf-8") as handle:
    json.dump(report, handle, ensure_ascii=False, indent=2)

print("\n==== 打断实测（时延含人的反应时间，约 200–300 ms）====")
print(f"{'音量':>6} {'成功':>6} {'成功率':>8} {'中位时延':>10} {'最大':>8}")
for vol in volumes:
    item = report[vol]
    median = f"{item['median_ms']} ms" if item["median_ms"] is not None else "-"
    maxv = f"{item['max_ms']} ms" if item["max_ms"] is not None else "-"
    print(f"{vol + '%':>6} {item['ok']}/{item['rounds']:>3} {str(item['rate']) + '%':>8} {median:>10} {maxv:>8}")
print("明细：", json.dumps({v: report[v]["samples_ms"] for v in volumes}, ensure_ascii=False))
print(f"产物：{out}")
PY
