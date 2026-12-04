use crate::asr::{Asr, FakeAsr, FlashAsr};
use crate::audio::{self, AudioLock, Source};
use crate::commands;
use crate::control::Control;
use crate::errors;
use crate::llm::{ArkLlm, FakeLlm, Llm};
use crate::motion::Motion;
use crate::realtime::RealtimeConfig;
use crate::session::{self, SessionOptions};
use crate::tts::{Tts, UnidirectionalTts};
use crate::vad::Vad;
use crate::wake::WakeWord;
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{info, warn};

const GREETING: &str =
    "小悠悠上线啦～喊我『小悠悠』、『小悠小悠』、『你好小悠』或『小悠你好』，就能跟我说话啦。";
const DEFAULT_CUE: &str = "/home/duck/duckvoice/prompts/wake.wav";
const DEFAULT_BYE: &str = "/home/duck/duckvoice/prompts/bye.wav";

/// 服务模式的会话参数。默认关闭本地能量打断；真机调参时可用
/// `DUCKVOICE_LOCAL_BARGE_RMS` / `DUCKVOICE_LOCAL_BARGE_FRAMES` 临时打开。
fn session_options_from_env() -> SessionOptions {
    let mut options = SessionOptions::default();
    let Ok(value) = std::env::var("DUCKVOICE_LOCAL_BARGE_RMS") else {
        return options;
    };
    let Ok(rms) = value.trim().parse::<f32>() else {
        return options;
    };
    if rms <= 0.0 {
        return options;
    }
    options.local_barge_rms = rms;
    options.local_barge_frames = std::env::var("DUCKVOICE_LOCAL_BARGE_FRAMES")
        .ok()
        .and_then(|value| value.trim().parse::<u8>().ok())
        .unwrap_or(3);
    options.local_barge_vad = true;
    options
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Idle,
    Listening,
}

/// 最小闭环：唤醒 -> 收一句 -> 云 ASR/LLM/TTS -> 回待机。
/// 不接触 robotd，也不发任何运动指令。
pub struct Engine {
    control: Arc<Control>,
    source: Option<Source>,
    asr: Box<dyn Asr>,
    llm: Box<dyn Llm>,
    tts: Option<Box<dyn Tts>>,
    error_prompts: errors::ErrorPrompts,
    wake: Option<Arc<WakeWord>>,
    realtime: Option<RealtimeConfig>,
    motion: Option<Arc<Motion>>,
    session_options: SessionOptions,
    vad: Vad,
    phase: Phase,
    generation: u64,
    listen_started: Option<Instant>,
    suppress_until: Option<Instant>,
    audio_lock: Option<AudioLock>,
    greeted: bool,
    /// 开机时是否还要补播一次唤醒提示音；只在进程启动后播一次。
    startup_cue_pending: bool,
    level_peak: u16,
    level_frames: usize,
}

impl Engine {
    pub fn new(control: Arc<Control>) -> Result<Self> {
        let wake = match WakeWord::load() {
            Ok(wake) => Some(Arc::new(wake)),
            Err(error) => {
                warn!(%error, "wake word unavailable; engine stays idle");
                None
            }
        };
        let fake = std::env::var("DUCKVOICE_FAKE_ASR").as_deref() == Ok("1")
            || control.config().missing().contains(&"VOLC_ASR_API_KEY");
        let asr: Box<dyn Asr> = if fake {
            Box::new(FakeAsr)
        } else {
            Box::new(FlashAsr::new(control.config().asr.clone()))
        };
        info!(fake, "asr backend selected");
        let fake_llm = std::env::var("DUCKVOICE_FAKE_LLM").as_deref() == Ok("1")
            || control.config().missing().contains(&"ARK_API_KEY")
            || control.config().missing().contains(&"ARK_MODEL");
        let llm: Box<dyn Llm> = if fake_llm {
            Box::new(FakeLlm)
        } else {
            Box::new(ArkLlm::new(control.config().llm.clone()))
        };
        info!(fake = fake_llm, "llm backend selected");
        let tts_ready = !control.config().tts.api_key.is_empty()
            && !control.config().tts.speaker.is_empty();
        let tts: Option<Box<dyn Tts>> = if tts_ready {
            Some(Box::new(UnidirectionalTts::new(control.config().tts.clone())))
        } else {
            None
        };
        info!(ready = tts_ready, "tts backend selected");
        // 2.0 实时语音：配置了 resource id 才启用，否则回退单轮流程。
        let realtime = if !control.config().realtime.resource_id.is_empty()
            && !control.config().realtime.api_key.is_empty()
            && !control.config().realtime.speaker.is_empty()
        {
            Some(RealtimeConfig::new(
                control.config().realtime.api_key.clone(),
                control.config().realtime.speaker.clone(),
                control.config().realtime.endpoint.clone(),
                control.config().realtime.resource_id.clone(),
            ))
        } else {
            None
        };
        info!(realtime = realtime.is_some(), "dialog mode selected");
        // 运动执行器只在开关打开时创建；关闭时完全不接触 robotd，等价旧行为。
        let motion = if control.config().motion.enabled {
            match Motion::start(control.config().motion.clone()) {
                Ok(motion) => Some(motion),
                Err(error) => {
                    warn!(%error, "motion unavailable");
                    None
                }
            }
        } else {
            None
        };
        info!(motion = motion.is_some(), "motion backend selected");
        // 开机即交互：偏好开启且引擎在监听时才播唤醒提示音并直接开始对话；
        // 偏好关闭时只开麦等唤醒词，由 robotd 播旧的启动音。
        let startup_cue_pending = control.startup_interactive() && control.status().enabled;
        Ok(Self {
            control,
            source: None,
            asr,
            llm,
            tts,
            error_prompts: errors::ErrorPrompts::new(),
            wake,
            realtime,
            motion,
            session_options: session_options_from_env(),
            vad: Vad::new(),
            phase: Phase::Idle,
            generation: 0,
            listen_started: None,
            suppress_until: None,
            audio_lock: None,
            greeted: false,
            startup_cue_pending,
            level_peak: 0,
            level_frames: 0,
        })
    }

    pub fn run(mut self, shutdown: watch::Receiver<bool>) -> Result<()> {
        info!(wake = self.wake.is_some(), "dialog engine started");
        loop {
            if *shutdown.borrow() {
                break;
            }
            let status = self.control.status();
            if !status.enabled {
                if self.source.take().is_some() {
                    info!("audio released while disabled");
                }
                if self.phase != Phase::Idle {
                    self.reset();
                }
                self.audio_lock = None;
                self.greeted = false;
                self.startup_cue_pending = false;
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            if status.first_run && !self.greeted {
                self.greeted = true;
                // 首次开机的问候已经报了“我上线了”，不要再补唤醒提示音。
                self.startup_cue_pending = false;
                self.greet();
            }
            if self.source.is_none() {
                match Source::open_standby() {
                    Ok(source) => {
                        info!(offline = source.is_offline(), "audio opened");
                        self.source = Some(source);
                    }
                    Err(error) => {
                        warn!(%error, "cannot open audio; retrying");
                        self.play_error(errors::ErrorKind::Audio);
                        std::thread::sleep(Duration::from_secs(1));
                        continue;
                    }
                }
            }
            if status.generation != self.generation {
                self.generation = status.generation;
                self.reset();
                info!(generation = status.generation, state = "idle", "round reset");
            }
            // 开机提示音：一次，音频打开之后。`play_wake_prompt` 会先放掉麦克风，下一轮再打开。
            // 播完要和真唤醒一样进入会话，否则用户听到提示音后说话只会被当成非唤醒词丢掉。
            if self.startup_cue_pending {
                self.startup_cue_pending = false;
                info!("interactive boot; playing the wake cue");
                self.ensure_audio_lock();
                self.play_wake_prompt();
                if self.realtime.is_some() {
                    self.run_realtime();
                    self.reset();
                    self.audio_lock = None;
                    continue;
                }
                self.phase = Phase::Listening;
                self.listen_started = Some(Instant::now());
                self.vad.reset();
                self.suppress_until = Some(Instant::now() + Duration::from_millis(200));
                continue;
            }
            if self.phase == Phase::Listening && !self.vad.is_speaking() {
                if let Some(started) = self.listen_started {
                    if started.elapsed() > Duration::from_secs(5) {
                        warn!(state = "idle", "no speech after wake");
                        // 给一声低音，用户才知道刚才那一下没被接住。
                        let _ = audio::play_tone(360.0, 160);
                        self.reset();
                        self.audio_lock = None;
                        continue;
                    }
                }
            }
            if let Some(until) = self.suppress_until {
                if Instant::now() < until {
                    // 丢掉提示音期间的采集，而不是空等，避免后续 VAD 滞后。
                    if let Some(source) = self.source.as_mut() {
                        let _ = source.next_frame();
                    }
                    continue;
                }
                self.suppress_until = None;
            }

            let offline = self
                .source
                .as_ref()
                .map(Source::is_offline)
                .unwrap_or(false);
            let frame = match self.source.as_mut().expect("source opened").next_frame() {
                Ok(Some(frame)) => {
                    // 采集电平诊断：区分「根本没读到音频」和「读到了但识别不到唤醒词」。
                    let peak = frame
                        .iter()
                        .map(|value| value.unsigned_abs())
                        .max()
                        .unwrap_or(0);
                    self.level_peak = self.level_peak.max(peak);
                    self.level_frames += 1;
                    if self.level_frames >= 100 {
                        tracing::debug!(
                            peak = self.level_peak,
                            frames = self.level_frames,
                            "mic level"
                        );
                        self.level_peak = 0;
                        self.level_frames = 0;
                    }
                    frame
                }
                Ok(None) => {
                    if offline {
                        info!("offline input finished");
                        break;
                    }
                    // 采集进程退出：丢掉旧音源重建，不要让主循环空转而没有声音。
                    warn!("microphone stream ended; reopening");
                    self.source = None;
                    self.play_error(errors::ErrorKind::Audio);
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
                Err(error) => {
                    warn!(%error, "audio read failed; reopening");
                    self.source = None;
                    self.play_error(errors::ErrorKind::Audio);
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
            };

            match self.phase {
                Phase::Idle => {
                    let Some(utterance) = self.vad.feed(&frame) else {
                        continue;
                    };
                    tracing::debug!(
                        samples = utterance.len(),
                        peak = utterance
                            .iter()
                            .map(|value| value.unsigned_abs())
                            .max()
                            .unwrap_or(0),
                        "utterance"
                    );
                    let Some(wake) = self.wake.as_ref() else {
                        continue;
                    };
                    let Some(text) = wake.recognize_text(&utterance) else {
                        continue;
                    };
                    if !crate::wake::is_wake_text(&text) {
                        tracing::debug!(text = %text, "ignored speech");
                        continue;
                    }
                    info!(heard = %text, state = "cue", "wake word");
                    self.ensure_audio_lock();
                    self.play_wake_prompt();
                    if self.realtime.is_some() {
                        self.run_realtime();
                        self.reset();
                        self.audio_lock = None;
                        continue;
                    }
                    self.phase = Phase::Listening;
                    self.listen_started = Some(Instant::now());
                    self.vad.reset();
                    self.suppress_until = Some(Instant::now() + Duration::from_millis(200));
                }
                Phase::Listening => {
                    let Some(utterance) = self.vad.feed(&frame) else {
                        continue;
                    };
                    tracing::debug!(
                        samples = utterance.len(),
                        peak = utterance
                            .iter()
                            .map(|value| value.unsigned_abs())
                            .max()
                            .unwrap_or(0),
                        "utterance"
                    );
                    self.answer(&utterance)?;
                    self.reset();
                    self.audio_lock = None;
                }
            }
        }
        info!("dialog engine stopped");
        Ok(())
    }

    fn answer(&mut self, utterance: &[i16]) -> Result<()> {
        let generation = self.control.status().generation;
        info!(state = "thinking", "asr");
        let started = Instant::now();
        let question = match self.asr.transcribe(utterance) {
            Ok(text) => text,
            Err(error) => {
                warn!(%error, "asr failed");
                let kind = errors::classify(&error);
                self.play_error(kind);
                return Ok(());
            }
        };
        let ms = started.elapsed().as_millis() as u64;
        if std::env::var("DUCKVOICE_DEBUG_TEXT").as_deref() == Ok("1") {
            info!(state = "thinking", ms, text = %question, "asr ok");
        } else {
            info!(state = "thinking", ms, chars = question.chars().count(), "asr ok");
        }
        if self.stale(generation) {
            info!(state = "idle", "cancelled after asr");
            return Ok(());
        }
        // 单轮降级链路同样支持动作口令：命中就本地确认并执行，跳过 LLM，
        // 避免模型回答「我不能动」与真实动作自相矛盾。
        if let Some(motion) = self.motion.clone() {
            if let Some(command) = commands::parse(&question) {
                info!(state = "speaking", action = ?command, "motion command");
                self.pause_input();
                motion.set_audible(true);
                motion.handle(&question);
                let control = self.control.clone();
                let cancel = || {
                    let status = control.status();
                    status.generation != generation || !status.enabled
                };
                let spoke = self.speak(commands::confirmation(command), &cancel);
                motion.set_audible(false);
                if !spoke {
                    let _ = audio::play_tone(330.0, 160);
                }
                info!(state = "cooldown");
                std::thread::sleep(Duration::from_millis(200));
                if !self.stale(generation) {
                    info!(state = "idle");
                }
                return Ok(());
            }
        }
        info!(state = "thinking", "llm");
        let started = Instant::now();
        let reply = match self.llm.reply(&question) {
            Ok(reply) => reply,
            Err(error) => {
                warn!(%error, "llm failed");
                let kind = errors::classify(&error);
                self.play_error(kind);
                return Ok(());
            }
        };
        let llm_ms = started.elapsed().as_millis() as u64;
        if std::env::var("DUCKVOICE_DEBUG_TEXT").as_deref() == Ok("1") {
            info!(state = "thinking", ms = llm_ms, %reply, "llm ok");
        } else {
            info!(
                state = "thinking",
                ms = llm_ms,
                chars = reply.chars().count(),
                "llm ok"
            );
        }
        if self.stale(generation) {
            info!(state = "idle", "cancelled before speaking");
            return Ok(());
        }
        info!(state = "speaking");
        // 播放前释放麦克风：板端声卡不能稳定全双工，也避免把自己的声音再唤醒。
        self.pause_input();
        let started = Instant::now();
        let control = self.control.clone();
        let cancel = || {
            let status = control.status();
            status.generation != generation || !status.enabled
        };
        if let Some(motion) = &self.motion {
            motion.set_audible(true);
        }
        let spoke = self.speak(&reply, &cancel);
        if let Some(motion) = &self.motion {
            motion.set_audible(false);
        }
        let speak_ms = started.elapsed().as_millis() as u64;
        if !spoke {
            // TTS 失败不静默：退化成提示音，保证用户知道这一轮结束了。
            warn!(state = "speaking", "tts failed; falling back to cue");
            let _ = audio::play_tone(330.0, 160);
        }
        info!(state = "speaking", ms = speak_ms, tts = spoke);
        info!(state = "cooldown");
        std::thread::sleep(Duration::from_millis(300));
        if !self.stale(generation) {
            info!(state = "idle");
        }
        Ok(())
    }

    /// 唤醒后进入 2.0 实时会话：多轮对话，直到再见/空闲/超时/关闭开关。
    fn run_realtime(&mut self) {
        let Some(config) = self.realtime.clone() else {
            return;
        };
        let source = if std::env::var("DUCKVOICE_INPUT_WAV").is_ok() {
            Source::open()
        } else if audio::pulse_available() {
            Source::open_pulse()
        } else {
            Source::open()
        };
        let source = match source {
            Ok(source) => source,
            Err(error) => {
                warn!(%error, "cannot open audio for realtime");
                self.play_error(errors::ErrorKind::Audio);
                return;
            }
        };
        info!(
            offline = source.is_offline(),
            state = "dialog",
            "realtime session starting"
        );
        let generation = self.control.status().generation;
        let control = self.control.clone();
        let stale = move || {
            let status = control.status();
            status.generation != generation || !status.enabled
        };
        match session::run(
            &config,
            source,
            &self.session_options,
            self.motion.clone(),
            stale,
        ) {
            Ok(reason) => {
                info!(?reason, state = "idle", "realtime session ended");
                if reason.is_normal() {
                    self.play_bye();
                } else if let session::EndReason::Failed(message) = &reason {
                    let kind = errors::classify_text(message);
                    self.play_error(kind);
                }
            }
            Err(error) => {
                warn!(%error, "realtime session failed");
                let kind = errors::classify(&error);
                self.play_error(kind);
            }
        }
        // 不再 suspend 声卡：待机监听也走 aec_source，挂起后反而采不到音。
    }

    /// 语音不可用时播一段本地错误提示；同类错误由 ErrorPrompts 限流。
    fn play_error(&mut self, kind: errors::ErrorKind) {
        self.pause_input();
        self.error_prompts.play(kind);
    }

    /// 会话结束时的告别提示，本地播放、不走云端。
    fn play_bye(&mut self) {
        let path = std::env::var("DUCKVOICE_BYE_WAV").unwrap_or_else(|_| DEFAULT_BYE.to_string());
        if !Path::new(&path).is_file() {
            return;
        }
        self.pause_input();
        if let Err(error) = audio::play_file(&path) {
            warn!(%error, "bye wav failed");
        }
    }

    /// 唤醒提示：优先播本地固定语音（零网络延迟），没有素材再退回短提示音。
    fn play_wake_prompt(&mut self) {
        let path = std::env::var("DUCKVOICE_CUE_WAV").unwrap_or_else(|_| DEFAULT_CUE.to_string());
        if Path::new(&path).is_file() {
            // 先放麦克风，避免把自己的提示语当成用户说话。
            self.pause_input();
            match audio::play_file(&path) {
                Ok(()) => return,
                Err(error) => warn!(%error, "wake prompt wav failed; falling back to tone"),
            }
        }
        if let Err(error) = audio::play_cue() {
            warn!(%error, "cue failed");
        }
    }

    /// 首次开启时播一次问候；没有 TTS 就静默跳过，不阻塞主循环。
    fn greet(&mut self) {
        if self.tts.is_none() {
            info!(state = "idle", "greeting skipped (tts unavailable)");
            return;
        }
        info!(state = "speaking", "onboarding greeting");
        self.pause_input();
        let control = self.control.clone();
        let cancel = || !control.status().enabled;
        if !self.speak(GREETING, &cancel) {
            warn!("greeting tts failed");
        }
    }

    /// 播放期间释放麦克风；离线回放保留内存音源，避免重播。
    fn pause_input(&mut self) {
        if let Some(source) = self.source.as_ref() {
            if !source.is_offline() {
                self.source = None;
                info!("microphone released for playback");
            }
        }
    }

    fn ensure_audio_lock(&mut self) {
        if self.audio_lock.is_some() {
            return;
        }
        match AudioLock::acquire(Duration::from_millis(800)) {
            Ok(lock) => self.audio_lock = Some(lock),
            Err(error) => warn!(%error, "audio lock unavailable; continuing without it"),
        }
    }

    /// 用真实 TTS 播放；没有 TTS 或失败时回退到提示音并返回 false。
    fn speak(&self, text: &str, cancel: &dyn Fn() -> bool) -> bool {
        let Some(tts) = self.tts.as_ref() else {
            let _ = audio::play_reply_cue();
            return false;
        };
        match tts.speak(text, cancel) {
            Ok(()) => true,
            Err(error) => {
                warn!(%error, "tts speak failed");
                false
            }
        }
    }

    fn stale(&self, generation: u64) -> bool {
        let status = self.control.status();
        status.generation != generation || !status.enabled
    }

    fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.listen_started = None;
        self.vad.reset();
        // 任何轮次结束/关闭都先停住机器人；多停一次比漏停安全。
        if let Some(motion) = &self.motion {
            motion.stop();
        }
    }
}
