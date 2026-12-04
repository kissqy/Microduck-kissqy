#!/bin/sh
# 等 PipeWire 设备就绪，把默认设备指向 aic3104，并加载 AEC 虚拟设备。
# 幂等：重复执行不会重复加载模块。
set -eu

# 音量放在最前面：即使 PipeWire 没起来也要保证 codec 不是静音，
# 否则会出现「唤醒其实成功了，但提示语/回答全都没声音」。
amixer -c 1 sset 'PCM' 100% >/dev/null 2>&1 || true
amixer -c 1 sset 'Line' 100% on >/dev/null 2>&1 || true
amixer -c 1 sset 'PGA' 75% >/dev/null 2>&1 || true

: "${XDG_RUNTIME_DIR:=/run/duckvoice-pipewire}"
export XDG_RUNTIME_DIR
export PULSE_RUNTIME_PATH="${PULSE_RUNTIME_PATH:-$XDG_RUNTIME_DIR/pulse}"

i=0
while [ "$i" -lt 40 ]; do
    if pactl info >/dev/null 2>&1; then
        break
    fi
    sleep 0.5
    i=$((i + 1))
done
pactl info >/dev/null

sink=$(pactl list short sinks | awk '/aic3104/ {print $2; exit}')
source=$(pactl list short sources | awk '/aic3104/ && !/monitor/ {print $2; exit}')
if [ -n "${sink:-}" ]; then
    pactl set-default-sink "$sink"
    # 默认 100%；实测 85% 时播放期残差 p95 从 1052 降到 544，
    # 需要更稳的打断测试可临时设 DUCKVOICE_SINK_VOLUME=85%。
    pactl set-sink-mute "$sink" 0 || true
    pactl set-sink-volume "$sink" "${DUCKVOICE_SINK_VOLUME:-100%}" || true
fi
if [ -n "${source:-}" ]; then
    pactl set-default-source "$source"
fi

if pactl list short sources | awk '{print $2}' | grep -qx 'aec_source'; then
    exit 0
fi

# extended_filter + delay_agnostic 是实测对比后加的：默认参数残差中位约 125，
# 加上这两个参数后降到个位数（峰值抑制 13.8 -> 16.8 dB）。
masters=""
if [ -n "${source:-}" ]; then
    masters="source_master=$source"
fi
if [ -n "${sink:-}" ]; then
    masters="$masters sink_master=$sink"
fi

pactl load-module module-echo-cancel \
    source_name=aec_source \
    sink_name=aec_sink \
    $masters \
    aec_method=webrtc \
    use_master_format=1 \
    aec_args="extended_filter=1 delay_agnostic=1 analog_gain_control=0 digital_gain_control=0 noise_suppression=1 voice_detection=0"
