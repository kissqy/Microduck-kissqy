mod asr;
mod audio;
mod commands;
mod config;
mod control;
mod dialog;
mod errors;
mod llm;
mod motion;
mod protocol;
mod realtime;
mod session;
mod state;
mod tts;
mod vad;
mod wake;

use anyhow::{Context, Result};
use asr::Asr;
use clap::{ArgAction, Parser, Subcommand};
use config::Config;
use control::{Control, Request};
use llm::Llm;
use std::path::PathBuf;
use tts::Tts;
use std::sync::Arc;
use tokio::sync::watch;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

const DEFAULT_SOCKET: &str = "/run/duckvoice/control.sock";

#[derive(Parser)]
#[command(name = "duckvoice", version, about = "本地唤醒 + 云端问答服务")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 启动服务
    Run,
    /// 自检
    Selftest {
        #[command(subcommand)]
        target: SelftestTarget,
    },
    /// 读状态
    Status,
    /// 打开/关闭语音
    Set {
        #[arg(long, action = ArgAction::Set)]
        enabled: bool,
    },
    /// 取消当前一轮
    Cancel,
    /// 标记首次引导已完成
    #[command(name = "mark_onboarded", alias = "mark-onboarded")]
    MarkOnboarded,
}

#[derive(Subcommand)]
enum SelftestTarget {
    /// 检查配置是否齐全（不打印 Key）
    Config,
    /// 用唤醒文法转写一段 wav，排查唤醒问题
    Wake {
        #[arg(long)]
        wav: PathBuf,
    },
    /// 走真实云 ASR 转写一段 wav
    Asr {
        #[arg(long)]
        wav: PathBuf,
    },
    /// 走真实云 LLM 回答一句
    Llm {
        #[arg(long)]
        text: String,
    },
    /// 走真实云 TTS 合成并播放一句
    Tts {
        #[arg(long)]
        text: String,
    },
    /// 端到端实时语音：握手 + 建会话，打印服务端事件
    Realtime {
        /// 可选：推一段 16k wav，验证上行与下行音频
        #[arg(long)]
        pcm: Option<PathBuf>,
    },
    /// 实时会话自测：用 wav 当麦克风跑一整段真实会话（含真实播放）
    Session {
        #[arg(long)]
        wav: PathBuf,
        /// 临时替换 system_role，让模型说长内容
        #[arg(long)]
        system_role: Option<String>,
        /// 空闲挂断秒数
        #[arg(long, default_value_t = 20)]
        idle_seconds: u64,
        /// 单次会话上限秒数
        #[arg(long, default_value_t = 180)]
        max_seconds: u64,
    },
    /// 播放某类错误的本地提示音（network/auth/audio/time/cloud）
    Error {
        #[arg(long, default_value = "network")]
        kind: String,
    },
    /// 把一句话合成成 16k 单声道 wav，作自测注入语料
    #[command(name = "tts-file")]
    TtsFile {
        #[arg(long)]
        text: String,
        #[arg(long)]
        out: PathBuf,
        /// 末尾补静音毫秒数
        #[arg(long, default_value_t = 0)]
        pad_tail_ms: u64,
    },
    /// 只读检查动作链路（不发送任何运动/使能/技能命令）
    Motion,
    /// PC 端实时语音通话演示：直接说话，重点验证本地 VAD 打断
    Pcdemo {
        #[arg(long, default_value_t = 20)]
        idle_seconds: u64,
        #[arg(long, default_value_t = 300)]
        max_seconds: u64,
        /// 本地打断门限（RMS），0 表示关闭
        #[arg(long, default_value_t = 600)]
        local_barge: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    // 所有子命令都初始化日志：自测时也需要看到会话内部事件。
    init_logging();
    match Cli::parse().command {
        Command::Run => run().await,
        Command::Selftest {
            target: SelftestTarget::Config,
        } => selftest_config(),
        Command::Selftest {
            target: SelftestTarget::Wake { wav },
        } => selftest_wake(&wav),
        Command::Selftest {
            target: SelftestTarget::Asr { wav },
        } => selftest_asr(&wav),
        Command::Selftest {
            target: SelftestTarget::Llm { text },
        } => selftest_llm(&text),
        Command::Selftest {
            target: SelftestTarget::Tts { text },
        } => selftest_tts(&text),
        Command::Selftest {
            target: SelftestTarget::Realtime { pcm },
        } => selftest_realtime(pcm).await,
        Command::Selftest {
            target:
                SelftestTarget::Session {
                    wav,
                    system_role,
                    idle_seconds,
                    max_seconds,
                },
        } => selftest_session(&wav, system_role, idle_seconds, max_seconds),
        Command::Selftest {
            target: SelftestTarget::Motion,
        } => selftest_motion(),
        Command::Selftest {
            target: SelftestTarget::Error { kind },
        } => selftest_error(&kind),
        Command::Selftest {
            target:
                SelftestTarget::TtsFile {
                    text,
                    out,
                    pad_tail_ms,
                },
        } => selftest_tts_file(&text, &out, pad_tail_ms),
        Command::Selftest {
            target:
                SelftestTarget::Pcdemo {
                    idle_seconds,
                    max_seconds,
                    local_barge,
                },
        } => selftest_pcdemo(idle_seconds, max_seconds, local_barge),
        Command::Status => query(Request::Status).await,
        Command::Set { enabled } => query(Request::Set { enabled: Some(enabled) }).await,
        Command::Cancel => query(Request::Cancel).await,
        Command::MarkOnboarded => query(Request::MarkOnboarded).await,
    }
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("duckvoice=info"));
    // 板端服务用 JSON（journald 好检索）；PC 演示用 plain，人眼直接读。
    if std::env::var("DUCKVOICE_LOG_FORMAT").as_deref() == Ok("plain") {
        let _ = tracing_subscriber::fmt()
            .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
            .with_env_filter(filter)
            .try_init();
    } else {
        let _ = tracing_subscriber::fmt()
            .json()
            .with_ansi(false)
            .with_env_filter(filter)
            .try_init();
    }
}

fn socket_path() -> PathBuf {
    PathBuf::from(std::env::var("DUCKVOICE_SOCKET").unwrap_or_else(|_| DEFAULT_SOCKET.to_string()))
}

async fn run() -> Result<()> {
    let config = Config::load()?;
    let missing = config.missing();
    if !missing.is_empty() {
        warn!(
            missing = ?missing,
            "configuration incomplete; control socket still starts"
        );
    }
    info!(
        socket = %config.socket_path.display(),
        env = %config.env_path.display(),
        state = %config.state_path.display(),
        "duckvoice starting"
    );

    let control = Arc::new(Control::new(config.clone()));
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = shutdown_tx.send(true);
    });

    let engine_control = control.clone();
    let engine_shutdown = shutdown_rx.clone();
    tokio::task::spawn_blocking(move || match dialog::Engine::new(engine_control) {
        Ok(engine) => {
            if let Err(error) = engine.run(engine_shutdown) {
                warn!(%error, "dialog engine stopped with error");
            }
        }
        Err(error) => warn!(%error, "dialog engine unavailable; control socket only"),
    });

    let result = control::serve(control, config.socket_path.clone(), shutdown_rx).await;
    // 采集线程可能永远阻塞在一次 read 上，运行时析构会一直等它，导致收到 SIGTERM 也不退出，
    // 进而留下孤儿采集进程占着声卡。这里直接退出；子进程由 PDEATHSIG 一并回收。
    info!("duckvoice exiting");
    std::process::exit(if result.is_ok() { 0 } else { 1 });
}

fn selftest_config() -> Result<()> {
    let config = Config::load()?;
    let view = config.view();
    println!("env     : {}", config.env_path.display());
    println!("socket  : {}", config.socket_path.display());
    println!("state   : {}", config.state_path.display());
    println!(
        "tts     : speaker={} configured={}",
        if view.speaker.is_empty() {
            "-"
        } else {
            &view.speaker
        },
        view.tts
    );
    println!("asr     : resource={} configured={}", config.asr.resource_id, view.asr);
    println!("llm     : model={} configured={}", view.model, view.llm);
    println!(
        "realtime: configured={} endpoint={}",
        view.realtime,
        config.realtime.endpoint
    );
    if !view.missing.is_empty() {
        eprintln!("missing : {}", view.missing.join(", "));
        std::process::exit(2);
    }
    println!("config ok");
    Ok(())
}

fn selftest_motion() -> Result<()> {
    let config = Config::load()?;
    let report = motion::probe(&config.motion);
    println!(
        "motion  : enabled={} socket={} deny_wav={}",
        report.motion_enabled,
        report.socket,
        if report.deny_wav { "present" } else { "missing" }
    );
    println!(
        "updates : {}",
        report.update_block.as_deref().unwrap_or("ok")
    );
    println!(
        "remote  : {}",
        match report.remote_session {
            Some(active) => active.to_string(),
            None => "unknown".to_string(),
        }
    );
    println!(
        "policies: mode={} slots={} skills={}",
        report.mode.as_deref().unwrap_or("-"),
        join(&report.slots),
        join(&report.skills)
    );
    match &report.phone {
        Some(phone) => println!(
            "phone   : enabled={} homed={} sitting={} fallen={} move=[{:.2},{:.2},{:.2}]",
            phone.enabled,
            phone.homed,
            phone.sitting,
            phone.safety.fallen,
            phone.movement.requested[0],
            phone.movement.requested[1],
            phone.movement.requested[2]
        ),
        None => println!("phone   : unavailable"),
    }
    println!("--- read-only checks (no robot.move/stop/enable/do) ---");
    for (label, status) in &report.commands {
        println!("{label:<20}: {status}");
    }
    Ok(())
}

fn join(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(",")
    }
}

fn selftest_error(kind: &str) -> Result<()> {
    let kind = match kind {
        "network" => errors::ErrorKind::Network,
        "auth" => errors::ErrorKind::Auth,
        "audio" => errors::ErrorKind::Audio,
        "time" => errors::ErrorKind::Time,
        "cloud" => errors::ErrorKind::Cloud,
        other => anyhow::bail!(
            "unknown error kind {other}; expected network|auth|audio|time|cloud"
        ),
    };
    println!("playing {kind:?} ...");
    let played = errors::ErrorPrompts::new().play(kind);
    println!("played={played}");
    Ok(())
}

fn selftest_wake(path: &std::path::Path) -> Result<()> {
    let wake = wake::WakeWord::load()?;
    let wav = path.to_str().context("wav path is not UTF-8")?;
    let samples = audio::read_wav(wav)?;
    println!(
        "samples={} seconds={:.2}",
        samples.len(),
        samples.len() as f32 / audio::RATE as f32
    );
    match wake.recognize_text(&samples) {
        Some(text) => {
            println!("text={text}");
            println!("wake={}", wake::is_wake_text(&text));
        }
        None => println!("text=<none> wake=false"),
    }
    Ok(())
}

fn selftest_asr(path: &std::path::Path) -> Result<()> {
    let config = Config::load()?;
    if config.missing().contains(&"VOLC_ASR_API_KEY") {
        anyhow::bail!("missing VOLC_ASR_API_KEY");
    }
    let wav = path.to_str().context("wav path is not UTF-8")?;
    let samples = audio::read_wav(wav)?;
    let recognizer = asr::FlashAsr::new(config.asr.clone());
    let started = std::time::Instant::now();
    let text = recognizer.transcribe(&samples)?;
    println!(
        "seconds={:.2} ms={} chars={} text={text}",
        samples.len() as f32 / audio::RATE as f32,
        started.elapsed().as_millis(),
        text.chars().count()
    );
    Ok(())
}

fn selftest_llm(question: &str) -> Result<()> {
    let config = Config::load()?;
    if config.missing().contains(&"ARK_API_KEY") {
        anyhow::bail!("missing ARK_API_KEY");
    }
    let llm = llm::ArkLlm::new(config.llm.clone());
    let started = std::time::Instant::now();
    let reply = llm.reply(question)?;
    println!(
        "ms={} chars={} text={reply}",
        started.elapsed().as_millis(),
        reply.chars().count()
    );
    Ok(())
}

fn selftest_tts(text: &str) -> Result<()> {
    let config = Config::load()?;
    if config.missing().contains(&"VOLC_TTS_API_KEY")
        || config.missing().contains(&"VOLC_TTS_SPEAKER")
    {
        anyhow::bail!("missing VOLC_TTS_API_KEY or VOLC_TTS_SPEAKER");
    }
    let tts = tts::UnidirectionalTts::new(config.tts.clone());
    let started = std::time::Instant::now();
    tts.speak(text, &|| false)?;
    println!(
        "ms={} chars={} spoke",
        started.elapsed().as_millis(),
        text.chars().count()
    );
    Ok(())
}

async fn selftest_realtime(pcm: Option<PathBuf>) -> Result<()> {
    let config = Config::load()?;
    if config.realtime.api_key.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_API_KEY (or VOLC_TTS_API_KEY)");
    }
    if config.realtime.speaker.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_SPEAKER (or VOLC_TTS_SPEAKER)");
    }
    let realtime = realtime::RealtimeConfig::new(
        config.realtime.api_key.clone(),
        config.realtime.speaker.clone(),
        config.realtime.endpoint.clone(),
        config.realtime.resource_id.clone(),
    );
    println!("endpoint={}", config.realtime.endpoint);
    println!("resource={}", config.realtime.resource_id);
    println!("voice={}", config.realtime.speaker);
    let samples = match pcm {
        Some(path) => {
            let text = path.to_str().context("wav path is not UTF-8")?;
            let samples = audio::read_wav(text)?;
            println!(
                "input={} samples ({:.2}s)",
                samples.len(),
                samples.len() as f32 / audio::RATE as f32
            );
            Some(samples)
        }
        None => None,
    };
    realtime::probe(&realtime, samples).await
}

/// 用 wav 当麦克风跑一整段真实会话：验证长回答是否能完整播完、插话能否打断。
fn selftest_session(
    wav: &std::path::Path,
    system_role: Option<String>,
    idle_seconds: u64,
    max_seconds: u64,
) -> Result<()> {
    let config = Config::load()?;
    if config.realtime.api_key.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_API_KEY (or VOLC_TTS_API_KEY)");
    }
    if config.realtime.speaker.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_SPEAKER (or VOLC_TTS_SPEAKER)");
    }
    let realtime = realtime::RealtimeConfig::new(
        config.realtime.api_key.clone(),
        config.realtime.speaker.clone(),
        config.realtime.endpoint.clone(),
        config.realtime.resource_id.clone(),
    );
    let path = wav.to_str().context("wav path is not UTF-8")?.to_string();
    let options = session::SessionOptions {
        idle_timeout: std::time::Duration::from_secs(idle_seconds),
        max_duration: std::time::Duration::from_secs(max_seconds),
        ..Default::default()
    };
    println!("endpoint={}", config.realtime.endpoint);
    println!("voice={}", config.realtime.speaker);
    println!("input={path} idle={idle_seconds}s max={max_seconds}s");
    // session::run 内部自建运行时，必须放到独立线程，避免嵌套 runtime panic。
    let handle = std::thread::spawn(move || -> Result<session::EndReason> {
        std::env::set_var("DUCKVOICE_INPUT_WAV", &path);
        // 真实麦克风常开：文件放完后继续送静音，否则服务端会判音频空闲并掐断会话。
        std::env::set_var("DUCKVOICE_WAV_HOLD", "1");
        if let Some(role) = system_role {
            std::env::set_var("DUCKVOICE_SYSTEM_ROLE", role);
        }
        let source = audio::Source::open()?;
        session::run(&realtime, source, &options, None, || false)
    });
    let reason = handle
        .join()
        .map_err(|_| anyhow::anyhow!("session thread panicked"))??;
    println!("session end: {reason:?}");
    Ok(())
}

fn selftest_tts_file(text: &str, out: &std::path::Path, pad_tail_ms: u64) -> Result<()> {
    let config = Config::load()?;
    if config.missing().contains(&"VOLC_TTS_API_KEY")
        || config.missing().contains(&"VOLC_TTS_SPEAKER")
    {
        anyhow::bail!("missing VOLC_TTS_API_KEY or VOLC_TTS_SPEAKER");
    }
    let samples = tts::render_wav(
        &config.tts,
        text,
        out,
        std::time::Duration::from_millis(pad_tail_ms),
    )?;
    println!(
        "out={} seconds={:.2}",
        out.display(),
        samples as f32 / audio::RATE as f32
    );
    Ok(())
}

/// PC 端实时语音通话演示：系统默认输出 + 默认麦克风，重点验证本地 VAD 打断。
fn selftest_pcdemo(idle_seconds: u64, max_seconds: u64, local_barge: u32) -> Result<()> {
    let config = Config::load()?;
    if config.realtime.api_key.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_API_KEY（用 DUCKVOICE_ENV 指向含该变量的 env 文件）");
    }
    if config.realtime.speaker.is_empty() {
        anyhow::bail!("missing VOLC_REALTIME_SPEAKER（或 VOLC_TTS_SPEAKER）");
    }
    let realtime = realtime::RealtimeConfig::new(
        config.realtime.api_key.clone(),
        config.realtime.speaker.clone(),
        config.realtime.endpoint.clone(),
        config.realtime.resource_id.clone(),
    );
    // PC 上没有 aec_sink / aec_source；未显式指定时走系统默认设备
    // （pc-demo.sh 会按需加载一个临时 AEC 并显式传入设备名）。
    if std::env::var_os("DUCKVOICE_SINK").is_none() {
        std::env::set_var("DUCKVOICE_SINK", "");
    }
    if std::env::var_os("DUCKVOICE_PULSE_SOURCE").is_none() {
        std::env::set_var("DUCKVOICE_PULSE_SOURCE", "");
    }
    let options = session::SessionOptions {
        idle_timeout: std::time::Duration::from_secs(idle_seconds),
        max_duration: std::time::Duration::from_secs(max_seconds),
        local_barge_rms: local_barge as f32,
        local_barge_frames: 3,
        local_barge_vad: true,
    };
    let sink = audio::duckvoice_sink().unwrap_or_else(|| "系统默认输出".to_string());
    let source = std::env::var("DUCKVOICE_PULSE_SOURCE")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "系统默认输入".to_string());
    println!("endpoint={}", config.realtime.endpoint);
    println!("voice={}", config.realtime.speaker);
    println!("播放={sink}  采集={source}");
    println!(
        "本地打断门限 RMS={}（0=关闭），空闲 {}s 挂断",
        local_barge, idle_seconds
    );
    println!("直接开始说话；说「再见」结束，Ctrl-C 退出。");
    println!("判读：`barge-in detected` 后紧跟 `playback stopped`，两行时间差就是停声时延。");
    let handle = std::thread::spawn(move || -> Result<session::EndReason> {
        let source = audio::Source::open_standby()?;
        session::run(&realtime, source, &options, None, || false)
    });
    let reason = handle
        .join()
        .map_err(|_| anyhow::anyhow!("session thread panicked"))??;
    println!("session end: {reason:?}");
    Ok(())
}

async fn query(request: Request) -> Result<()> {
    let line = control::client(&socket_path(), &request).await?;
    println!("{line}");
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminate = match signal(SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(error) => {
                warn!(%error, "cannot listen for SIGTERM; only Ctrl-C works");
                let _ = tokio::signal::ctrl_c().await;
                return;
            }
        };
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
    info!("shutdown signal received");
}
