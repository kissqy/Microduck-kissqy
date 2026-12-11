#!/usr/bin/env python3
"""分析实时会话的播放录音与日志，给出 PASS/FAIL。

录音来源：`parec --device=aec_sink.monitor --format=s16le --rate=24000 --channels=1`
（s16le / 24k / 单声道，即 TTS 下行格式）。
日志来源：`duckvoice selftest session` 的 stdout（tracing JSON）。

用法：
    analyze_playback.py --scenario long-answer --playback playback.raw --log session.log
"""

import argparse
import array
import json
import re
import sys

RATE = 24_000
WINDOW_MS = 20
WINDOW = RATE * WINDOW_MS // 1000
GAP_MS = 200


def load_rms(path):
    with open(path, "rb") as handle:
        raw = handle.read()
    samples = array.array("h")
    samples.frombytes(raw[: len(raw) - len(raw) % 2])
    rms = []
    for start in range(0, len(samples) - WINDOW + 1, WINDOW):
        chunk = samples[start : start + WINDOW]
        energy = sum(value * value for value in chunk) / WINDOW
        rms.append(energy ** 0.5)
    return rms


def playback_metrics(path):
    rms = load_rms(path)
    if not rms:
        return {"duration_ms": 0, "error": "empty recording"}
    peak = max(rms)
    # 相对峰值取门限，避免不同音量下门限失真；绝对下限 100 防止把底噪当语音。
    threshold = max(100.0, peak * 0.03)
    loud = [value >= threshold for value in rms]
    if not any(loud):
        return {
            "duration_ms": len(rms) * WINDOW_MS,
            "peak_rms": round(peak, 1),
            "speech_ms": 0,
            "longest_gap_ms": len(rms) * WINDOW_MS,
            "gaps": [],
            "error": "no audible speech",
        }
    first = loud.index(True)
    last = len(loud) - 1 - loud[::-1].index(True)
    gaps = []
    run = 0
    for index in range(first, last + 1):
        if loud[index]:
            if run:
                gaps.append({"start_ms": (index - run) * WINDOW_MS, "gap_ms": run * WINDOW_MS})
                run = 0
        else:
            run += 1
    if run:
        gaps.append({"start_ms": (last + 1 - run) * WINDOW_MS, "gap_ms": run * WINDOW_MS})
    speech_ms = sum(loud[first : last + 1]) * WINDOW_MS
    return {
        "duration_ms": len(rms) * WINDOW_MS,
        "peak_rms": round(peak, 1),
        "threshold": round(threshold, 1),
        "speech_start_ms": first * WINDOW_MS,
        "speech_end_ms": last * WINDOW_MS,
        "speech_ms": speech_ms,
        "longest_gap_ms": max((gap["gap_ms"] for gap in gaps), default=0),
        "gaps": [gap for gap in gaps if gap["gap_ms"] >= GAP_MS],
        "barge_gap": next((gap for gap in gaps if gap["gap_ms"] >= GAP_MS), None),
    }


def log_facts(path):
    with open(path, "r", encoding="utf-8", errors="replace") as handle:
        text = handle.read()
    reason = None
    summary = None
    for line in text.splitlines():
        if "realtime session summary" not in line:
            continue
        summary = line
        match = re.search(r'"reason":"?([A-Za-z]+)', line)
        if match:
            reason = match.group(1)
    counts = {}
    if summary:
        for key in ("asr_frames", "asr_with_score", "barge_count", "tts_bytes", "written"):
            match = re.search(r'"%s":(\d+)' % key, summary)
            if match:
                counts[key] = int(match.group(1))
    return {
        "reason": reason,
        "counts": counts,
        "barge_in": '"barge-in detected"' in text,
        "player_write_failed": "player write failed" in text,
        "player_exited": "player exited early" in text,
        "muted_too_long": "muted too long" in text,
        "session_started": "realtime session started" in text,
    }


def evaluate(scenario, metrics, facts):
    problems = []
    if not facts["session_started"]:
        problems.append("会话没有启动（日志里没有 realtime session started）")
    if facts["player_write_failed"]:
        problems.append("播放器写入失败")
    if facts["player_exited"]:
        problems.append("播放器提前退出")
    if metrics.get("error") and scenario != "barge-in":
        problems.append("录音异常：%s" % metrics["error"])
    reason = facts["reason"]
    counts = facts.get("counts") or {}
    tts_bytes = counts.get("tts_bytes", 0)
    written = counts.get("written", 0)
    if scenario == "long-answer":
        # 服务端音色本身句间就有几百毫秒停顿，所以不看空洞，看「下行音频是否全部播完」。
        if tts_bytes <= 0:
            problems.append("没有收到任何 TTS 音频")
        elif written < tts_bytes * 0.98:
            problems.append(
                "下行音频没播完：写入 %d / 下行 %d 字节" % (written, tts_bytes)
            )
        if metrics.get("speech_ms", 0) < 15_000:
            problems.append("发声不足 15s（实际 %.1fs）" % (metrics.get("speech_ms", 0) / 1000))
        if reason == "Failed":
            problems.append("会话异常结束：%s" % reason)
        if reason == "Goodbye":
            problems.append("会话被误判为再见而结束")
    elif scenario == "barge-in":
        if not facts["barge_in"]:
            problems.append("没有触发打断（日志无 barge-in detected）")
        if counts.get("barge_count", 0) < 1:
            problems.append("打断计数为 0")
        if not metrics.get("barge_gap"):
            problems.append("播放没有在插话后停住（没有 >=200ms 空洞）")
        if reason == "Failed":
            problems.append("会话失败：%s" % reason)
    elif scenario == "idle":
        if reason != "Idle":
            problems.append("空闲挂断未生效，结束原因=%s" % reason)
    elif scenario == "goodbye":
        if reason != "Goodbye":
            problems.append("再见挂断未生效，结束原因=%s" % reason)
    else:
        problems.append("未知场景 %s" % scenario)
    return problems


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--scenario", required=True)
    parser.add_argument("--playback", required=True)
    parser.add_argument("--log", required=True)
    parser.add_argument("--json-out")
    args = parser.parse_args()

    metrics = playback_metrics(args.playback)
    facts = log_facts(args.log)
    problems = evaluate(args.scenario, metrics, facts)
    report = {
        "scenario": args.scenario,
        "pass": not problems,
        "problems": problems,
        "playback": metrics,
        "log": facts,
    }
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json_out:
        with open(args.json_out, "w", encoding="utf-8") as handle:
            handle.write(text + "\n")
    print(text)
    return 0 if not problems else 1


if __name__ == "__main__":
    sys.exit(main())
