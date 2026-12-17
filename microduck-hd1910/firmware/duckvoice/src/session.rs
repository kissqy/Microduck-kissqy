use crate::audio::{self, Source};
use crate::commands;
use crate::motion::Motion;
use crate::protocol::*;
use crate::realtime::RealtimeConfig;
use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::io::Write;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use webrtc_vad::{SampleRate, Vad, VadMode};

/// 一段实时语音会话的结束原因。
#[derive(Debug, Clone, PartialEq)]
pub enum EndReason {
    Goodbye,
    Idle,
    MaxDuration,
    Disabled,
    Failed(String),
}

impl EndReason {
    /// 正常结束（需要播告别提示）还是异常结束。
    pub fn is_normal(&self) -> bool {
        matches!(
            self,
            Self::Goodbye | Self::Idle | Self::MaxDuration | Self::Disabled
        )
    }
}

pub struct SessionOptions {
    pub idle_timeout: Duration,
    pub max_duration: Duration,
    /// 本地能量打断门限（RMS）；0 表示关闭。
    /// PC 等回声很小的环境用它可以在 100 ms 级别打断；机器人上回声太大，默认关闭。
    pub local_barge_rms: f32,
    /// 连续多少帧超过门限才认定（20 ms/帧）。
    pub local_barge_frames: u8,
    /// 本地打断是否要求 WebRTC VAD 判定为「人声」。
    /// PC 演示打开后，拍桌/关门这类杂音不会再误触发。
    pub local_barge_vad: bool,
}

impl Default for SessionOptions {
    fn default() -> Self {
        Self {
            idle_timeout: Duration::from_secs(30),
            max_duration: Duration::from_secs(300),
            local_barge_rms: 0.0,
            local_barge_frames: 0,
            local_barge_vad: false,
        }
    }
}

const GOODBYE_WORDS: [&str; 6] = ["再见", "拜拜", "挂断", "不聊了", "下次聊", "结束聊天"];
// 本地能量判断不可行：AEC 残余回声峰值（7000–11000）与用户语音同量级，
// 会造成自打断，因此打断证据优先用「播放期收到的非回声 ASR 文本」。
/// 服务端给的打断置信度阈值。
const SERVER_BARGE_SCORE: f64 = 0.85;
/// 高置信度单帧即可打断：实测回声残差多在 0.28，真实语音 0.90–0.96，
/// 先走 0.93 单帧可以比两帧快约 80–160 ms。
const SERVER_BARGE_FAST_SCORE: f64 = 0.93;
/// 服务端连续多少次高置信度才认定插话（约 160 ms）。
const SERVER_BARGE_HITS: u8 = 2;
/// 与机器人自己近期文本重合超过这个比例，判定为回声。
const ECHO_OVERLAP: f32 = 0.6;
/// 被 `muted` 卡住的最长时间，超过就自动解除，避免永久静音。
const MUTED_LIMIT: Duration = Duration::from_secs(30);
/// 本地打断后等不到服务端新一轮，就认为刚才是噪音并恢复播放。
const LOCAL_RESUME: Duration = Duration::from_millis(1500);
/// 服务端 TTS 是分句下发的，句间可能有几百毫秒甚至更长的空档。
/// 只看 `playing` 会把「句间空档里用户说停」漏掉，所以最近有过 TTS 也算正在出声。
const AUDIBLE_TAIL: Duration = Duration::from_millis(2000);
/// 机器人自己的话只保留最后这么多字用于回声比对（约最近 10–15 秒）。
const BOT_TEXT_LIMIT: usize = 300;

/// 播放线程共享的计数器，供空闲判定与结束日志使用。
#[derive(Default)]
struct PlayerStats {
    /// 已投递但还没写进播放器的分片数；大于 0 表示还在排空。
    pending: AtomicUsize,
    written: AtomicUsize,
    write_errors: AtomicUsize,
    restarts: AtomicUsize,
}

/// 运行一段实时语音会话；返回时音频资源已被释放。
pub fn run(
    config: &RealtimeConfig,
    source: Source,
    options: &SessionOptions,
    motion: Option<Arc<Motion>>,
    stale: impl Fn() -> bool + Send + 'static,
) -> Result<EndReason> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .context("build session runtime")?;
    runtime.block_on(run_async(config, source, options, motion, stale))
}

async fn run_async(
    config: &RealtimeConfig,
    source: Source,
    options: &SessionOptions,
    motion: Option<Arc<Motion>>,
    stale: impl Fn() -> bool + Send + 'static,
) -> Result<EndReason> {
    let mut socket = connect(config).await?;
    let motion_enabled = motion.is_some();

    // 麦克风线程：持续把 20 ms 帧送进通道；采集进程死了就重建，并上报给主循环。
    let stop = Arc::new(AtomicBool::new(false));
    let (mic_tx, mut mic_rx) = mpsc::channel::<Vec<i16>>(64);
    let mic_stop = stop.clone();
    let mic_dead = Arc::new(AtomicBool::new(false));
    let mic_dead_flag = mic_dead.clone();
    std::thread::spawn(move || {
        let mut source = source;
        let mut failures = 0u32;
        while !mic_stop.load(Ordering::Relaxed) {
            match source.next_frame() {
                Ok(Some(frame)) => {
                    failures = 0;
                    if mic_tx.blocking_send(frame).is_err() {
                        break;
                    }
                }
                Ok(None) => {
                    failures += 1;
                    tracing::warn!(failures, "microphone stream ended; reopening");
                    std::thread::sleep(Duration::from_millis(200));
                    if let Err(error) = source.reopen() {
                        tracing::warn!(%error, "microphone reopen failed");
                    }
                }
                Err(error) => {
                    failures += 1;
                    tracing::warn!(failures, %error, "microphone read failed; reopening");
                    std::thread::sleep(Duration::from_millis(200));
                    if let Err(error) = source.reopen() {
                        tracing::warn!(%error, "microphone reopen failed");
                    }
                }
            }
            if failures >= 5 {
                tracing::error!("microphone lost; ending session");
                mic_dead_flag.store(true, Ordering::Relaxed);
                break;
            }
        }
    });

    // 播放线程：边收边播 24k PCM，收到打断信号立刻丢弃缓冲。
    let stats = Arc::new(PlayerStats::default());
    let (play_tx, play_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let player_stop = stop.clone();
    // 本地记录「判定打断」的时间点，播放线程据此打印真正的停声时延。
    let begin = Instant::now();
    let barge = Arc::new(AtomicBool::new(false));
    let barge_at_ms = Arc::new(AtomicU64::new(u64::MAX));
    // 独立的「立刻停声」监听：播放线程可能正卡在管道写入里，
    // 由一个 5 ms 轮询的小线程直接 SIGKILL 播放进程，才能把停声压到几十毫秒。
    let player_pid = Arc::new(AtomicU32::new(0));
    let player_barge = barge.clone();
    let player_pid_writer = player_pid.clone();
    let player_stats = stats.clone();
    let player = std::thread::spawn(move || {
        let mut aplay: Option<Aplay> = None;
        loop {
            if player_stop.load(Ordering::Relaxed) {
                break;
            }
            if player_barge.swap(false, Ordering::Relaxed) {
                while play_rx.try_recv().is_ok() {
                    player_stats.pending.fetch_sub(1, Ordering::Relaxed);
                }
                if let Some(mut aplay) = aplay.take() {
                    player_pid_writer.store(0, Ordering::Relaxed);
                    aplay.kill();
                }
                continue;
            }
            match play_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(chunk) => {
                    if !chunk.is_empty() {
                        if aplay.is_none() {
                            match Aplay::start() {
                                Ok(started) => {
                                    player_pid_writer.store(started.child.id(), Ordering::Relaxed);
                                    aplay = Some(started);
                                }
                                Err(error) => {
                                    tracing::warn!(%error, "cannot start player");
                                    player_stats.restarts.fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }
                        if let Some(player) = aplay.as_mut() {
                            if let Err(error) = player.write(&chunk) {
                                // 打断监听线程会直接杀掉播放进程，此时写管道失败是预期行为。
                                if player_barge.load(Ordering::Relaxed) {
                                    player_pid_writer.store(0, Ordering::Relaxed);
                                    player.kill();
                                    aplay = None;
                                } else {
                                    // 管道断了说明 paplay 已经死了，必须重建，否则后面全是静音。
                                    tracing::warn!(%error, "player write failed; restarting");
                                    player_stats.write_errors.fetch_add(1, Ordering::Relaxed);
                                    player_pid_writer.store(0, Ordering::Relaxed);
                                    player.kill();
                                    aplay = None;
                                }
                            } else {
                                player_stats.written.fetch_add(chunk.len(), Ordering::Relaxed);
                            }
                        }
                    }
                    player_stats.pending.fetch_sub(1, Ordering::Relaxed);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // 空转时检查播放器是否意外退出：进程没了但状态还停在「播放中」是最隐蔽的故障。
                    if let Some(player) = aplay.as_mut() {
                        if let Ok(Some(status)) = player.child.try_wait() {
                            tracing::warn!(%status, "player exited early; restarting on next chunk");
                            player_stats.restarts.fetch_add(1, Ordering::Relaxed);
                            aplay = None;
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        if let Some(mut aplay) = aplay {
            aplay.finish();
        }
    });

    // 打断监听：barge_at_ms 一变就立刻杀掉播放进程，不等播放线程从阻塞写入里出来。
    let watcher_stop = stop.clone();
    let watcher_at = barge_at_ms.clone();
    let watcher_pid = player_pid.clone();
    let watcher = std::thread::spawn(move || {
        let mut seen = u64::MAX;
        while !watcher_stop.load(Ordering::Relaxed) {
            let at = watcher_at.load(Ordering::Relaxed);
            if at != seen {
                seen = at;
                let pid = watcher_pid.swap(0, Ordering::Relaxed);
                if pid != 0 {
                    // SAFETY: pid 是本进程刚启动的播放子进程；若已被回收，kill 只返回 ESRCH。
                    unsafe {
                        libc::kill(pid as i32, libc::SIGKILL);
                    }
                }
                tracing::info!(
                    stopped_after_ms = (begin.elapsed().as_millis() as u64).saturating_sub(at),
                    "playback stopped"
                );
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    });

    let mut session_id = String::new();
    let mut started = false;
    let mut playing = false;
    let mut muted = false;
    let mut muted_since: Option<Instant> = None;
    let mut peak_rms = 0f32;
    let mut peak_frames = 0u32;
    let mut voice_frames = 0u32;
    let mut local_barge_muted = false;
    let mut server_hits = 0u8;
    let mut barge_text_hits = 0u8;
    let mut local_hits = 0u8;
    // WebRTC VAD：和浏览器同一套算法，用来区分人声与杂音（能量阈值单独容易被拍桌/关门触发）。
    let mut speech_vad = if options.local_barge_vad {
        Some(Vad::new_with_rate_and_mode(
            SampleRate::Rate16kHz,
            VadMode::Aggressive,
        ))
    } else {
        None
    };
    // 打断后服务端仍会把当前回答推完，这段时间不能一直静音：
    // 一旦看到新的 question_id（服务端开始新一轮），立刻恢复播放。
    let mut current_question = String::new();
    let mut interrupted_question = String::new();
    // 机器人自己最近说过的话，用于把回声从「用户插话」里剔除。
    let mut bot_text = String::new();
    let mut tts_bytes = 0usize;
    let mut barge_count = 0u32;
    let mut asr_frames = 0u32;
    let mut asr_with_score = 0u32;
    let mut last_asr_text = String::new();
    let mut last_voice = Instant::now();
    let mut last_tts: Option<Instant> = None;
    let mut ticker = tokio::time::interval(Duration::from_millis(20));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let reason = loop {
        if stale() {
            break EndReason::Disabled;
        }
        if mic_dead.load(Ordering::Relaxed) {
            break EndReason::Failed("microphone lost".into());
        }
        if begin.elapsed() > options.max_duration {
            break EndReason::MaxDuration;
        }
        // 只有「没有新事件、也没有音频在排空」才算空闲；否则长回答尾部会被误挂断。
        if started
            && last_voice.elapsed() > options.idle_timeout
            && stats.pending.load(Ordering::Relaxed) == 0
        {
            break EndReason::Idle;
        }
        if muted {
            if muted_since.map(|since| since.elapsed() > MUTED_LIMIT) == Some(true) {
                tracing::warn!("muted too long without tts end; releasing");
                muted = false;
                muted_since = None;
                local_barge_muted = false;
                server_hits = 0;
                barge_text_hits = 0;
                interrupted_question.clear();
            }
        }
        // 本地打断后若服务端始终没开新一轮，说明刚才多半是环境噪音，恢复播放。
        if muted && local_barge_muted {
            if muted_since.map(|since| since.elapsed() > LOCAL_RESUME) == Some(true) {
                muted = false;
                muted_since = None;
                local_barge_muted = false;
                server_hits = 0;
                barge_text_hits = 0;
                interrupted_question.clear();
                tracing::info!("local barge unconfirmed; resume playback");
            }
        }

        tokio::select! {
            _ = ticker.tick() => {
                if !started {
                    continue;
                }
                while let Ok(frame) = mic_rx.try_recv() {
                    // 播放期间持续推流，让服务端能听到插话；本地再用能量判断是否打断。
                    let audible = recently_audible(
                        playing,
                        stats.pending.load(Ordering::Relaxed),
                        last_tts,
                    );
                    if audible && !muted {
                        let rms = (frame
                            .iter()
                            .map(|value| (*value as f32) * (*value as f32))
                            .sum::<f32>()
                            / frame.len().max(1) as f32)
                            .sqrt();
                        peak_rms = peak_rms.max(rms);
                        peak_frames += 1;
                        // 本地能量打断：只在回声足够小的环境（如 PC）启用。
                        // 三层判据：能量过门限 + WebRTC VAD 认为是语音 + 有基频（排除白噪声）。
                        let voice_like = match speech_vad.as_mut() {
                            Some(vad) => {
                                vad.is_voice_segment(&frame).unwrap_or(false)
                                    && voicing_score(&frame) >= 0.25
                            }
                            None => true,
                        };
                        if voice_like {
                            voice_frames += 1;
                        }
                        if peak_frames >= 25 {
                            // 每 500 ms 一行：峰值 + 被判为语音的帧数，用于定位「为什么没打断」。
                            if peak_rms > 0.0 {
                                tracing::info!(
                                    peak = peak_rms as u32,
                                    voice_frames,
                                    frames = peak_frames,
                                    "playback mic"
                                );
                            } else {
                                tracing::debug!(frames = peak_frames, "playback mic silent");
                            }
                            peak_rms = 0.0;
                            peak_frames = 0;
                            voice_frames = 0;
                        }
                        if options.local_barge_rms > 0.0
                            && voice_like
                            && local_barge_hit(
                                rms,
                                options.local_barge_rms,
                                options.local_barge_frames,
                                &mut local_hits,
                            )
                        {
                            playing = false;
                            muted = true;
                            muted_since = Some(Instant::now());
                            local_barge_muted = true;
                            server_hits = 0;
                            barge_text_hits = 0;
                            interrupted_question = current_question.clone();
                            barge_count += 1;
                            barge_at_ms.store(begin.elapsed().as_millis() as u64, Ordering::Relaxed);
                            barge.store(true, Ordering::Relaxed);
                            if let Some(motion) = &motion {
                                motion.stop();
                            }
                            tracing::info!(
                                kind = "local vad",
                                rms = rms as u32,
                                "barge-in detected"
                            );
                        }
                    }
                    let bytes: Vec<u8> = frame
                        .iter()
                        .flat_map(|sample| sample.to_le_bytes())
                        .collect();
                    let out = encode(
                        MSG_AUDIO_CLIENT,
                        Some(EV_TASK_REQUEST),
                        None,
                        Some(&session_id),
                        false,
                        &bytes,
                    );
                    let _ = socket.send(Message::Binary(out)).await;
                }
            }
            message = socket.next() => {
                let Some(message) = message else {
                    break EndReason::Failed("connection closed".into());
                };
                match message {
                    Ok(Message::Binary(bytes)) => {
                        let Ok(mut frame) = decode(&bytes) else { continue };
                        match frame.event {
                            Some(EV_CONNECTION_STARTED) if !started => {
                                session_id = uuid::Uuid::new_v4().to_string();
                                let payload = start_session_payload(config, &session_id, motion_enabled);
                                let out = encode(
                                    MSG_FULL_CLIENT,
                                    Some(EV_START_SESSION),
                                    None,
                                    Some(&session_id),
                                    true,
                                    payload.as_bytes(),
                                );
                                if socket.send(Message::Binary(out)).await.is_err() {
                                    break EndReason::Failed("send session".into());
                                }
                                last_voice = Instant::now();
                            }
                            Some(EV_SESSION_STARTED) => {
                                started = true;
                                last_voice = Instant::now();
                                tracing::info!(session = %session_id, "realtime session started");
                            }
                            Some(EV_TTS_RESPONSE) => {
                                // 模型自己在说话也算活动，避免长回答被空闲超时误挂断。
                                last_voice = Instant::now();
                                if !muted && !frame.payload.is_empty() {
                                    playing = true;
                                    last_tts = Some(Instant::now());
                                    tts_bytes += frame.payload.len();
                                    stats.pending.fetch_add(1, Ordering::Relaxed);
                                    tracing::debug!(
                                        bytes = frame.payload.len(),
                                        pending = stats.pending.load(Ordering::Relaxed),
                                        "tts chunk"
                                    );
                                    if play_tx
                                        .send(std::mem::take(&mut frame.payload))
                                        .is_err()
                                    {
                                        stats.pending.fetch_sub(1, Ordering::Relaxed);
                                    }
                                }
                            }
                            Some(EV_TTS_ENDED) => {
                                playing = false;
                                muted = false;
                                muted_since = None;
                                local_barge_muted = false;
                                server_hits = 0;
                                barge_text_hits = 0;
                                interrupted_question.clear();
                                last_voice = Instant::now();
                                tracing::debug!(
                                    pending = stats.pending.load(Ordering::Relaxed),
                                    "tts ended"
                                );
                            }
                            Some(EV_ASR_INFO) => {
                                // 450 顶层带 is_duplex_interrupted：服务端认定用户插话时直接置 true。
                                last_voice = Instant::now();
                                let interrupted = frame
                                    .payload_json()
                                    .and_then(|value| {
                                        value
                                            .get("is_duplex_interrupted")
                                            .and_then(|flag| flag.as_bool())
                                    })
                                    == Some(true);
                                if interrupted && !muted
                                    && recently_audible(
                                        playing,
                                        stats.pending.load(Ordering::Relaxed),
                                        last_tts,
                                    )
                                {
                                    playing = false;
                                    muted = true;
                                    muted_since = Some(Instant::now());
                                    server_hits = 0;
                                    barge_text_hits = 0;
                                    interrupted_question = current_question.clone();
                                    barge_count += 1;
                                    barge_at_ms.store(begin.elapsed().as_millis() as u64, Ordering::Relaxed);
                                    barge.store(true, Ordering::Relaxed);
                                    if let Some(motion) = &motion {
                                        motion.stop();
                                    }
                                    tracing::info!(kind = "server flag", "barge-in detected");
                                }
                            }
                            Some(EV_ASR_RESPONSE) => {
                                last_voice = Instant::now();
                                asr_frames += 1;
                                let text = asr_text(&frame);
                                let mut interrupted = None;
                                let mut score = None;
                                if let Some(value) = frame.payload_json() {
                                    if let Some(extra) = value.get("extra") {
                                        interrupted = extra
                                            .get("is_duplex_interrupted")
                                            .and_then(|v| v.as_bool());
                                        score = extra
                                            .get("interrupt_score")
                                            .and_then(|v| v.as_f64());
                                    }
                                }
                                if score.is_some() {
                                    asr_with_score += 1;
                                }
                                let spoken = text.as_deref().unwrap_or("").trim().to_string();
                                let echo = !spoken.is_empty() && is_echo(&spoken, &bot_text);
                                // 停是安全方向：partial 就执行，不等本句结束。
                                if let Some(motion) = &motion {
                                    if !spoken.is_empty() && !echo && commands::is_stop(&spoken) {
                                        tracing::info!("motion stop requested");
                                        motion.stop();
                                    }
                                }
                                let audible = recently_audible(
                                    playing,
                                    stats.pending.load(Ordering::Relaxed),
                                    last_tts,
                                );
                                let stop_requested =
                                    !muted && !spoken.is_empty() && !echo && is_stop_request(&spoken);
                                if echo {
                                    tracing::debug!(text = %spoken, "echo ignored");
                                } else if !spoken.is_empty() {
                                    tracing::debug!(
                                        text = %spoken,
                                        playing,
                                        audible,
                                        score = ?score,
                                        interrupted = ?interrupted,
                                        "asr partial"
                                    );
                                } else if score.is_some() {
                                    // 无文本但有分数：用于统计回声/语音的分数分布，调阈值用。
                                    tracing::debug!(
                                        playing,
                                        audible,
                                        score = ?score,
                                        interrupted = ?interrupted,
                                        "asr score"
                                    );
                                }
                                if !spoken.is_empty() {
                                    last_asr_text = spoken.clone();
                                }
                                if !muted
                                    && !spoken.is_empty()
                                    && !echo
                                    && (audible || stop_requested)
                                {
                                    let kind = if stop_requested {
                                        Some("stop word")
                                    } else {
                                        barge_evidence(
                                            &spoken,
                                            interrupted,
                                            score,
                                            &mut server_hits,
                                            &mut barge_text_hits,
                                        )
                                    };
                                    if let Some(kind) = kind {
                                        playing = false;
                                        muted = true;
                                        muted_since = Some(Instant::now());
                                        server_hits = 0;
                                        barge_text_hits = 0;
                                        interrupted_question = current_question.clone();
                                        barge_count += 1;
                                        barge_at_ms.store(begin.elapsed().as_millis() as u64, Ordering::Relaxed);
                                        barge.store(true, Ordering::Relaxed);
                                        if let Some(motion) = &motion {
                                            motion.stop();
                                        }
                                        tracing::info!(
                                            kind,
                                            score = score.map(|value| value as f32),
                                            text = %spoken,
                                            "barge-in detected"
                                        );
                                    }
                                } else if !playing {
                                    server_hits = 0;
                                    barge_text_hits = 0;
                                }
                                if let Some(text) = text {
                                    tracing::debug!(text = %text, "asr");
                                    // 播放期间收到的「再见」多半是 AEC 残差被识别成回声，交给回声过滤兜住。
                                    if !playing
                                        && !echo
                                        && text.chars().count() <= 12
                                        && is_goodbye(&text)
                                    {
                                        break EndReason::Goodbye;
                                    }
                                }
                            }
                            Some(EV_ASR_ENDED) => {
                                last_voice = Instant::now();
                                // 一句话结束，短词计数不跨句累计。
                                barge_text_hits = 0;
                                if !last_asr_text.is_empty() {
                                    tracing::info!(text = %last_asr_text, "asr final");
                                    // 只在本句最终文本上执行一次。只在「正在出声」时做回声过滤：
                                    // 否则机器人上一轮说过「好，走一步」会让用户重复同一口令被误吞。
                                    if let Some(motion) = &motion {
                                        let audible = recently_audible(
                                            playing,
                                            stats.pending.load(Ordering::Relaxed),
                                            last_tts,
                                        );
                                        if !(audible && is_echo(&last_asr_text, &bot_text)) {
                                            motion.handle(&last_asr_text);
                                        }
                                    }
                                    last_asr_text.clear();
                                }
                            }
                            Some(EV_CHAT_RESPONSE) => {
                                last_voice = Instant::now();
                                if let Some(text) = chat_text(&frame) {
                                    tracing::debug!(text = %text, "chat");
                                    bot_text.push_str(&text);
                                    trim_bot_text(&mut bot_text);
                                }
                            }
                            Some(EV_SESSION_FINISHED) => {
                                let head: String =
                                    frame.payload_text().chars().take(200).collect();
                                tracing::info!(payload = %head, "server finished session");
                                break EndReason::Goodbye;
                            }
                            Some(EV_SESSION_FAILED) | Some(EV_CONNECTION_FAILED) => {
                                let head: String =
                                    frame.payload_text().chars().take(200).collect();
                                break EndReason::Failed(format!("session failed: {head}"));
                            }
                            Some(EV_CONNECTION_FINISHED) => {
                                break EndReason::Failed("connection finished".into());
                            }
                            Some(EV_TTS_SENTENCE_START)
                            | Some(EV_TTS_SENTENCE_END)
                            | Some(EV_CHAT_ENDED)
                            | Some(EV_USAGE) => {
                                // 句级/轮级信息，不参与播放控制，仅调试时看。
                                tracing::debug!(event = ?frame.event, "server turn event");
                            }
                            _ => {
                                // 未知事件必须留痕，否则「会话自己结束」这类问题永远查不到原因。
                                let head: String =
                                    frame.payload_text().chars().take(200).collect();
                                tracing::info!(
                                    msg_type = frame.msg_type,
                                    event = ?frame.event,
                                    len = frame.payload.len(),
                                    payload = %head,
                                    "unhandled server event"
                                );
                            }
                        }
                        // 打断后服务端会继续把旧回答推完；看到新的 question_id
                        // 说明它已开始新一轮，立刻解除静音，否则后面的话都被吞掉。
                        if let Some(question) = frame_question(&frame) {
                            let is_new =
                                !current_question.is_empty() && question != current_question;
                            if is_new
                                && !muted
                                && recently_audible(
                                    playing,
                                    stats.pending.load(Ordering::Relaxed),
                                    last_tts,
                                )
                            {
                                // 服务端都为用户开了新一轮，说明用户确实在说话：
                                // 不必等本地 VAD 或 ASR 文本，立刻停播旧回答。
                                playing = false;
                                server_hits = 0;
                                barge_text_hits = 0;
                                barge_count += 1;
                                barge_at_ms.store(begin.elapsed().as_millis() as u64, Ordering::Relaxed);
                                barge.store(true, Ordering::Relaxed);
                                if let Some(motion) = &motion {
                                    motion.stop();
                                }
                                tracing::info!(
                                    kind = "new question",
                                    question = %question,
                                    "barge-in detected"
                                );
                            } else if muted
                                && !interrupted_question.is_empty()
                                && question != interrupted_question
                            {
                                muted = false;
                                muted_since = None;
                                local_barge_muted = false;
                                server_hits = 0;
                                barge_text_hits = 0;
                                interrupted_question.clear();
                                tracing::info!(
                                    question = %question,
                                    "new turn after barge; unmute"
                                );
                            }
                            current_question = question;
                        }
                        if frame.msg_type == MSG_ERROR {
                            let text: String = frame.payload_text().chars().take(160).collect();
                            break EndReason::Failed(format!("server error: {text}"));
                        }
                    }
                    Ok(Message::Close(_)) => {
                        break EndReason::Failed("server closed".into());
                    }
                    Ok(_) => {}
                    Err(error) => {
                        break EndReason::Failed(format!("socket error: {error}"));
                    }
                }
            }
        }
    };

    // 收尾：所有出口都确保机器人先停住。
    if let Some(motion) = &motion {
        motion.stop();
    }
    stop.store(true, Ordering::Relaxed);
    let _ = play_tx.send(Vec::new());
    let _ = player.join();
    let _ = watcher.join();
    tracing::info!(
        ?reason,
        asr_frames,
        asr_with_score,
        barge_count,
        tts_bytes,
        written = stats.written.load(Ordering::Relaxed),
        write_errors = stats.write_errors.load(Ordering::Relaxed),
        player_restarts = stats.restarts.load(Ordering::Relaxed),
        "realtime session summary"
    );
    let _ = close_session(&mut socket, &session_id).await;
    Ok(reason)
}

async fn connect(
    config: &RealtimeConfig,
) -> Result<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>>
{
    let mut request = config
        .endpoint
        .clone()
        .into_client_request()
        .context("build realtime request")?;
    request
        .headers_mut()
        .insert("X-Api-Key", config.api_key.parse().context("api key")?);
    request.headers_mut().insert(
        "X-Api-Resource-Id",
        config.resource_id.parse().context("resource id")?,
    );
    request.headers_mut().insert(
        "X-Api-Connect-Id",
        uuid::Uuid::new_v4()
            .to_string()
            .parse()
            .context("connect id")?,
    );
    let (mut socket, _) = tokio::time::timeout(Duration::from_secs(10), tokio_tungstenite::connect_async(request))
        .await
        .context("connect timeout")?
        .context("connect")?;
    let frame = encode(
        MSG_FULL_CLIENT,
        Some(EV_START_CONNECTION),
        None,
        None,
        true,
        b"{}",
    );
    socket.send(Message::Binary(frame)).await?;
    Ok(socket)
}

async fn close_session(
    socket: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    session_id: &str,
) {
    if !session_id.is_empty() {
        let frame = encode(
            MSG_FULL_CLIENT,
            Some(EV_FINISH_SESSION),
            None,
            Some(session_id),
            true,
            br#"{"event":102}"#,
        );
        let _ = socket.send(Message::Binary(frame)).await;
        // 最多等 1 秒会话收尾，避免阻塞关服务。
        let _ = tokio::time::timeout(Duration::from_secs(1), async {
            while let Some(Ok(message)) = socket.next().await {
                if let Message::Binary(bytes) = message {
                    if let Ok(frame) = decode(&bytes) {
                        if frame.event == Some(EV_SESSION_FINISHED) {
                            break;
                        }
                    }
                }
            }
        })
        .await;
    }
    let frame = encode(
        MSG_FULL_CLIENT,
        Some(EV_FINISH_CONNECTION),
        None,
        None,
        true,
        b"{}",
    );
    let _ = socket.send(Message::Binary(frame)).await;
    let _ = socket.close(None).await;
}

const DEFAULT_ROLE: &str = "你是桌面机器鸭「小悠」，说话俏皮轻快，每次最多 1-2 句、20 字左右。不知道就说不知道，不编造天气、新闻等实时信息。不能执行任何动作。";
/// 打开动作执行后的人设：身体会动，但 LLM 仍然没有任何运动通路，只负责说话。
const MOTION_ROLE: &str = "你是桌面机器鸭「小悠」，说话俏皮轻快，每次最多 1-2 句、20 字左右。用户用固定口令让你做动作（走一步、往前走、后退、左转、右转、停、坐下、站起、点头、摇头、歪头、抬头、东张西望、转圈、叫一声、打招呼、前滚翻、捡东西、踢球、蹲一下、原地踏步等）时，动作由身体执行，你只回一句简短确认，不要说「我不能动」，也不要编造动作结果。不知道就说不知道，不编造天气、新闻等实时信息；关机、卸力、重启这类电源操作你不能执行。";

fn start_session_payload(
    config: &RealtimeConfig,
    _session_id: &str,
    motion_enabled: bool,
) -> String {
    // 自测需要让模型说长内容，允许用环境变量临时替换人设（生产不设置）。
    let system_role = std::env::var("DUCKVOICE_SYSTEM_ROLE").unwrap_or_else(|_| {
        if motion_enabled {
            MOTION_ROLE.to_string()
        } else {
            DEFAULT_ROLE.to_string()
        }
    });
    json!({
        "event": EV_START_SESSION,
        "namespace": "BidirectionalDialog",
        "dialog": {
            "bot_name": "小悠",
            "system_role": system_role,
            "speaking_style": "俏皮、轻快"
        },
        "asr": {
            "audio_info": {"format": "pcm", "sample_rate": 16000, "channel": 1},
            // 判停窗口：从 800ms 收到 500ms，缩短每一轮的等待；再短容易把话切断。
            "end_smooth_window_ms": 500
        },
        "tts": {
            "audio_config": {"channel": 1, "format": "pcm_s16le", "sample_rate": 24000},
            "speaker": config.voice
        }
    })
    .to_string()
}

fn asr_text(frame: &Frame) -> Option<String> {
    let value = frame.payload_json()?;
    value
        .pointer("/extra/origin_text")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("text").and_then(|v| v.as_str()))
        .map(|text| text.to_string())
}

fn chat_text(frame: &Frame) -> Option<String> {
    let value = frame.payload_json()?;
    value
        .get("content")
        .and_then(|v| v.as_str())
        .map(|text| text.to_string())
}

pub fn is_goodbye(text: &str) -> bool {
    GOODBYE_WORDS.iter().any(|word| text.contains(word))
}

/// 机器人自己的话只保留尾部一段，避免回声比对缓冲区无限增长。
fn trim_bot_text(bot_text: &mut String) {
    if bot_text.chars().count() <= BOT_TEXT_LIMIT {
        return;
    }
    let skip = bot_text.chars().count() - BOT_TEXT_LIMIT;
    *bot_text = bot_text.chars().skip(skip).collect();
}

/// ASR 文本与机器人自己说过的话重合度足够高时判为回声。
fn is_echo(text: &str, bot_text: &str) -> bool {
    let spoken: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if spoken.len() < 2 || bot_text.is_empty() {
        return false;
    }
    let bot: Vec<char> = bot_text.chars().collect();
    let common = longest_common_substring(&spoken, &bot);
    common as f32 >= spoken.len() as f32 * ECHO_OVERLAP
}

fn frame_question(frame: &Frame) -> Option<String> {
    frame
        .payload_json()?
        .get("question_id")?
        .as_str()
        .map(|value| value.to_string())
}

/// 归一化自相关在基频范围内的最大值，用来区分「有声语音」和「宽带噪声」。
/// 白噪声接近 0（约 1/√N），人声通常 0.3 以上。
fn voicing_score(frame: &[i16]) -> f32 {
    let n = frame.len();
    if n < 200 {
        return 0.0;
    }
    let energy: f32 = frame.iter().map(|value| (*value as f32) * (*value as f32)).sum();
    if energy <= 0.0 {
        return 0.0;
    }
    let min_lag = 40; // 400 Hz
    let max_lag = (n / 2).min(266); // 60 Hz
    let mut best = 0.0f32;
    let mut lag = min_lag;
    while lag <= max_lag {
        let mut acc = 0.0f32;
        for index in 0..n - lag {
            acc += frame[index] as f32 * frame[index + lag] as f32;
        }
        let score = acc / energy;
        if score > best {
            best = score;
        }
        lag += 2;
    }
    best
}

/// 本地能量打断判定：连续 `frames` 帧 RMS ≥ 门限才算命中。门限 ≤0 表示关闭。
fn local_barge_hit(rms: f32, threshold: f32, frames: u8, hits: &mut u8) -> bool {
    if threshold <= 0.0 {
        return false;
    }
    if rms >= threshold {
        *hits += 1;
        if *hits >= frames.max(1) {
            *hits = 0;
            return true;
        }
    } else {
        *hits = 0;
    }
    false
}

/// 判定这一帧 ASR 是否构成插话。
/// 主证据是「播放期听到的非回声用户文本」：像「等一下」这种三个字以上的插话立刻打断，
/// 两个字的短片段要求连续两帧（约 160 ms）确认，避免把回声残片当成用户。
/// 服务端 score 只作加速。
/// 最近是否真的在出声：`playing` 只反映「服务端还在推 TTS」，
/// 句间空档会短暂变成 false，但播放器队列/刚写出的音频仍在响。
fn recently_audible(playing: bool, pending: usize, last_tts: Option<Instant>) -> bool {
    playing
        || pending > 0
        || last_tts
            .map(|at| at.elapsed() < AUDIBLE_TAIL)
            .unwrap_or(false)
}

/// 明确的停止指令：不依赖 `playing`，即使用户在句间空档里说也要停。
fn is_stop_request(text: &str) -> bool {
    const WORDS: [&str; 8] = [
        "暂停", "停一下", "停下", "别说了", "等一下", "等一等", "先停", "停止",
    ];
    WORDS.iter().any(|word| text.contains(word))
}

fn barge_evidence(
    spoken: &str,
    interrupted: Option<bool>,
    score: Option<f64>,
    server_hits: &mut u8,
    text_hits: &mut u8,
) -> Option<&'static str> {    if interrupted == Some(true) {
        return Some("server flag");
    }
    if score.map(|value| value >= SERVER_BARGE_FAST_SCORE).unwrap_or(false) {
        return Some("server score fast");
    }
    if score.map(|value| value > SERVER_BARGE_SCORE).unwrap_or(false) {
        *server_hits += 1;
        if *server_hits >= SERVER_BARGE_HITS {
            return Some("server score");
        }
        return None;
    }
    *server_hits = 0;
    let chars = spoken.chars().count();
    if chars >= 3 {
        return Some("asr text");
    }
    if chars == 2 {
        *text_hits += 1;
        if *text_hits >= 2 {
            return Some("asr text");
        }
    }
    None
}

fn longest_common_substring(a: &[char], b: &[char]) -> usize {
    let mut best = 0usize;
    let mut prev = vec![0usize; b.len() + 1];
    let mut cur = vec![0usize; b.len() + 1];
    for &ca in a {
        for (index, &cb) in b.iter().enumerate() {
            if ca == cb {
                cur[index + 1] = prev[index] + 1;
                best = best.max(cur[index + 1]);
            }
        }
        std::mem::swap(&mut prev, &mut cur);
        cur.iter_mut().for_each(|value| *value = 0);
    }
    best
}

struct Aplay {
    child: Child,
}

impl Aplay {
    fn start() -> Result<Self> {
        let device = audio::playback_device();
        let mut command = if audio::pulse_available() {
            let mut command = audio::command("paplay");
            if let Some(sink) = audio::duckvoice_sink() {
                command.arg(format!("--device={sink}"));
            }
            command.args(["--raw", "--format=s16le", "--rate=24000", "--channels=1"]);
            command
        } else {
            let mut command = audio::command("aplay");
            command.args([
                "-q",
                "-D",
                &device,
                "-t",
                "raw",
                "-f",
                "S16_LE",
                "-r",
                "24000",
                "-c",
                "1",
            ]);
            command
        };
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("spawn player")?;
        Ok(Self { child })
    }

    fn write(&mut self, pcm: &[u8]) -> Result<()> {
        let stdin = self.child.stdin.as_mut().context("aplay stdin")?;
        stdin.write_all(pcm).context("write pcm")
    }

    fn finish(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Aplay {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_goodbye() {
        assert!(is_goodbye("好的，再见"));
        assert!(is_goodbye("拜拜啦小悠"));
        assert!(is_goodbye("挂断"));
        assert!(!is_goodbye("今天天气怎么样"));
    }

    #[test]
    fn default_timeouts() {
        let options = SessionOptions::default();
        assert_eq!(options.idle_timeout, Duration::from_secs(30));
        assert_eq!(options.max_duration, Duration::from_secs(300));
    }

    #[test]
    fn echo_text_is_ignored() {
        let bot = "今天天气不错，下次聊点别的吧";
        assert!(is_echo("下次聊点别的吧", bot));
        assert!(is_echo("下次聊点别的", bot));
        assert!(!is_echo("等一下", bot));
    }

    #[test]
    fn echo_needs_at_least_two_chars() {
        assert!(!is_echo("嗯", "嗯嗯嗯嗯"));
    }

    #[test]
    fn bot_text_is_trimmed_to_limit() {
        let mut bot: String = "字".repeat(BOT_TEXT_LIMIT + 200);
        trim_bot_text(&mut bot);
        assert_eq!(bot.chars().count(), BOT_TEXT_LIMIT);
    }

    #[test]
    fn voicing_separates_tone_from_noise() {
        let tone: Vec<i16> = (0..320)
            .map(|index| {
                (8000.0 * (2.0 * std::f32::consts::PI * 220.0 * index as f32 / 16000.0).sin()) as i16
            })
            .collect();
        assert!(voicing_score(&tone) > 0.5, "tone={}", voicing_score(&tone));
        let mut seed = 12345u32;
        let noise: Vec<i16> = (0..320)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((seed >> 16) as i16) / 2
            })
            .collect();
        assert!(voicing_score(&noise) < 0.25, "noise={}", voicing_score(&noise));
    }

    #[test]
    fn local_barge_needs_consecutive_frames() {
        let mut hits = 0u8;
        assert!(!local_barge_hit(700.0, 600.0, 3, &mut hits));
        assert!(!local_barge_hit(700.0, 600.0, 3, &mut hits));
        assert!(local_barge_hit(700.0, 600.0, 3, &mut hits));
    }

    #[test]
    fn local_barge_resets_on_quiet_frame() {
        let mut hits = 0u8;
        assert!(!local_barge_hit(700.0, 600.0, 2, &mut hits));
        assert!(!local_barge_hit(100.0, 600.0, 2, &mut hits));
        assert_eq!(hits, 0);
        assert!(!local_barge_hit(700.0, 600.0, 2, &mut hits));
        assert!(local_barge_hit(700.0, 600.0, 2, &mut hits));
    }

    #[test]
    fn local_barge_disabled_by_zero_threshold() {
        let mut hits = 0u8;
        for _ in 0..10 {
            assert!(!local_barge_hit(30000.0, 0.0, 1, &mut hits));
        }
    }

    #[test]
    fn three_chars_barge_in_one_frame() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert_eq!(
            barge_evidence("等一下", None, None, &mut server, &mut text),
            Some("asr text")
        );
    }

    #[test]
    fn two_chars_need_two_frames() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert!(barge_evidence("等等", None, None, &mut server, &mut text).is_none());
        assert_eq!(
            barge_evidence("等等", None, None, &mut server, &mut text),
            Some("asr text")
        );
    }

    #[test]
    fn single_char_does_not_barge() {
        let mut server = 0u8;
        let mut text = 0u8;
        for _ in 0..5 {
            assert!(barge_evidence("等", None, None, &mut server, &mut text).is_none());
        }
    }

    #[test]
    fn barge_flag_wins_immediately() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert_eq!(
            barge_evidence("等", Some(true), None, &mut server, &mut text),
            Some("server flag")
        );
    }

    #[test]
    fn barge_score_needs_two_hits() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert!(barge_evidence("等", None, Some(0.9), &mut server, &mut text).is_none());
        assert_eq!(
            barge_evidence("等", None, Some(0.9), &mut server, &mut text),
            Some("server score")
        );
    }

    #[test]
    fn very_high_score_barges_in_one_frame() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert_eq!(
            barge_evidence("等", None, Some(0.95), &mut server, &mut text),
            Some("server score fast")
        );
    }

    #[test]
    fn stop_words_are_recognized() {
        for text in ["暂停", "暂停一下", "先停一下", "别说了", "等一下"] {
            assert!(is_stop_request(text), "{text}");
        }
        assert!(!is_stop_request("再讲一个故事"));
    }

    #[test]
    fn audible_covers_tts_gaps_and_queue() {
        assert!(!recently_audible(false, 0, None));
        assert!(recently_audible(false, 1, None));
        assert!(recently_audible(false, 0, Some(Instant::now())));
        let old = Instant::now()
            .checked_sub(AUDIBLE_TAIL + Duration::from_secs(1))
            .unwrap();
        assert!(!recently_audible(false, 0, Some(old)));
    }

    #[test]
    fn low_score_resets_server_hits() {
        let mut server = 0u8;
        let mut text = 0u8;
        assert!(barge_evidence("等", None, Some(0.9), &mut server, &mut text).is_none());
        assert!(barge_evidence("等", None, Some(0.1), &mut server, &mut text).is_none());
        assert_eq!(server, 0);
        // 低分帧没有文本证据（单字），同样不能打断。
        assert!(barge_evidence("等", None, Some(0.1), &mut server, &mut text).is_none());
    }
}
