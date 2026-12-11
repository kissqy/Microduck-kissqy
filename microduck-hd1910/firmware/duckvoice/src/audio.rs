use anyhow::{bail, Context, Result};
use fs2::FileExt;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

pub const RATE: u32 = 16_000;
pub const FRAME_SAMPLES: usize = 320; // 20 ms

/// 播放设备：板端默认声卡 0 是 HDMI，必须显式选 aic3104 才能从机身喇叭出声。
pub fn playback_device() -> String {
    std::env::var("DUCKVOICE_APLAY_DEVICE").unwrap_or_else(|_| "plughw:aic3104".to_string())
}

/// 统一创建音频子进程：父进程退出时子进程一并被 `SIGKILL`。
/// 否则服务重启/异常退出会留下孤儿 arecord/parec 占着声卡，之后再也采不到音。
pub fn command(program: &str) -> Command {
    let mut command = Command::new(program);
    #[cfg(target_os = "linux")]
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
    command
}

#[derive(Clone, Copy, Debug)]
pub enum MicKind {
    Alsa,
    Pulse,
}

pub enum Source {
    Mic {
        child: Child,
        out: ChildStdout,
        kind: MicKind,
        channels: usize,
    },
    Wav {
        samples: Vec<i16>,
        pos: usize,
        hold: bool,
    },
}

impl Source {
    /// `DUCKVOICE_INPUT_WAV` 指向文件时走离线回放，方便没有人在场时验证。
    /// `DUCKVOICE_WAV_HOLD=1` 时文件放完后继续输出静音，模拟常开麦克风。
    pub fn open() -> Result<Self> {
        if let Ok(path) = std::env::var("DUCKVOICE_INPUT_WAV") {
            let samples = decode_wav(&path)
                .with_context(|| format!("decode input wav {path}"))?;
            let hold = std::env::var("DUCKVOICE_WAV_HOLD").as_deref() == Ok("1");
            return Ok(Self::Wav {
                samples,
                pos: 0,
                hold,
            });
        }
        Self::spawn_mic(MicKind::Alsa)
    }

    /// 待机监听用的采集源：优先走 PipeWire 的 `aec_source`。
    /// 直连 ALSA 的 `plughw:aic3104` 在 PipeWire 用过声卡之后会被留在异常状态
    /// （实测出现约 4000 的直流偏置和持续高分贝底噪，唤醒词直接识别不出来）。
    pub fn open_standby() -> Result<Self> {
        if std::env::var("DUCKVOICE_INPUT_WAV").is_ok() {
            return Self::open();
        }
        if pulse_available() {
            Self::open_pulse()
        } else {
            Self::open()
        }
    }

    pub fn is_offline(&self) -> bool {
        matches!(self, Self::Wav { .. })
    }

    /// 实时会话用 AEC 之后的虚拟麦克风（PipeWire `aec_source`）。
    /// 自测时可用 `DUCKVOICE_PULSE_SOURCE` 指向可注入的虚拟源。
    pub fn open_pulse() -> Result<Self> {
        Self::spawn_mic(MicKind::Pulse)
    }

    fn spawn_mic(kind: MicKind) -> Result<Self> {
        let mut child = match kind {
            MicKind::Alsa => {
                // 板载麦只接在右声道（Mic3R），单声道采集会拿到静音左声道；改录立体声再合成。
                command("arecord")
                    .args([
                        "-q",
                        "-D",
                        "plughw:aic3104",
                        "-f",
                        "S16_LE",
                        "-r",
                        "16000",
                        "-c",
                        "2",
                        "-t",
                        "raw",
                    ])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .context("spawn arecord")?
            }
            MicKind::Pulse => {
                // 空字符串表示用系统默认输入（PC 演示）；板端默认 aec_source。
                let device = std::env::var("DUCKVOICE_PULSE_SOURCE")
                    .unwrap_or_else(|_| "aec_source".to_string());
                let mut command = command("parec");
                if !device.is_empty() {
                    command.arg(format!("--device={device}"));
                }
                command
                    .args([
                        "--format=s16le".to_string(),
                        "--rate=16000".to_string(),
                        "--channels=1".to_string(),
                        "--latency-msec=20".to_string(),
                    ])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .context("spawn parec")?
            }
        };
        let out = child.stdout.take().context("microphone stdout")?;
        // 每帧字节数必须按实际声道数算：parec 给的是单声道，按双声道读会把语音读成半速失真。
        let channels = match kind {
            MicKind::Alsa => 2,
            MicKind::Pulse => 1,
        };
        Ok(Self::Mic {
            child,
            out,
            kind,
            channels,
        })
    }

    /// 采集进程退出或读失败时重建，避免悄悄停止推流被服务端判空闲。
    pub fn reopen(&mut self) -> Result<()> {
        if let Self::Mic { child, kind, .. } = self {
            let kind = *kind;
            let _ = child.kill();
            let _ = child.wait();
            *self = Self::spawn_mic(kind)?;
        }
        Ok(())
    }

    pub fn next_frame(&mut self) -> Result<Option<Vec<i16>>> {
        match self {
            Self::Mic { out, channels, .. } => {
                let mut raw = vec![0u8; FRAME_SAMPLES * 2 * *channels];
                match out.read_exact(&mut raw) {
                    Ok(()) => {
                        let mut frame = to_mono(&raw, *channels);
                        remove_dc(&mut frame);
                        Ok(Some(frame))
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
                    Err(error) => Err(error).context("read microphone"),
                }
            }
            Self::Wav { samples, pos, hold } => {
                if *pos >= samples.len() {
                    std::thread::sleep(Duration::from_millis(20));
                    if *hold {
                        return Ok(Some(vec![0i16; FRAME_SAMPLES]));
                    }
                    return Ok(None);
                }
                let end = (*pos + FRAME_SAMPLES).min(samples.len());
                let frame = samples[*pos..end].to_vec();
                *pos = end;
                std::thread::sleep(Duration::from_millis(20));
                Ok(Some(frame))
            }
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Self::Mic { child, .. } = self {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn play_tone(freq: f32, millis: u64) -> Result<()> {
    let samples = ((RATE as u64 * millis) / 1000) as usize;
    let mut pcm = Vec::with_capacity(samples * 2);
    for index in 0..samples {
        let t = index as f32 / RATE as f32;
        let value = (2.0 * std::f32::consts::PI * freq * t).sin() * 0.18;
        pcm.extend_from_slice(&((value * i16::MAX as f32) as i16).to_le_bytes());
    }
    let device = playback_device();
    let mut child = command("aplay")
        .args(["-q", "-D", &device, "-f", "S16_LE", "-r", "16000", "-c", "1"])
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("spawn aplay")?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(&pcm)?;
    }
    drop(child.stdin.take());
    let _ = child.wait();
    Ok(())
}

pub fn play_cue() -> Result<()> {
    play_tone(880.0, 120)
}

/// 播放本地 wav（aplay 直接读文件头）；用于唤醒提示语这类固定素材。
pub fn play_file(path: &str) -> Result<()> {
    // 优先走 AEC 的虚拟输出，避免和 PipeWire 抢声卡；失败再回退直连。
    if pulse_available() {
        if let Ok(()) = play_pulse_file(path) {
            return Ok(());
        }
    }
    let device = playback_device();
    let status = command("aplay")
        .args(["-q", "-D", &device, path])
        .stderr(Stdio::null())
        .status()
        .with_context(|| format!("spawn aplay {path}"))?;
    if !status.success() {
        bail!("aplay exited with {status} for {path}");
    }
    Ok(())
}

pub fn pulse_available() -> bool {
    // 板端由 systemd 注入 PULSE_RUNTIME_PATH；PC 上通常只有 XDG_RUNTIME_DIR。
    std::env::var("PULSE_RUNTIME_PATH").is_ok() || std::env::var("XDG_RUNTIME_DIR").is_ok()
}

/// 播放目标设备。
/// - 未设置 `DUCKVOICE_SINK`：板端默认走 AEC 的 `aec_sink`（必须，否则 AEC 拿不到参考）；
/// - `DUCKVOICE_SINK=""`：走系统默认输出（PC 演示）；
/// - 其他值：指定的 Pulse sink 名。
pub fn duckvoice_sink() -> Option<String> {
    match std::env::var("DUCKVOICE_SINK") {
        Ok(value) if value.is_empty() => None,
        Ok(value) => Some(value),
        Err(_) => Some("aec_sink".to_string()),
    }
}

fn play_pulse_file(path: &str) -> Result<()> {
    let status = command("paplay")
        .args(["--device=aec_sink", path])
        .stderr(Stdio::null())
        .status()
        .context("spawn paplay")?;
    if !status.success() {
        bail!("paplay exited with {status}");
    }
    Ok(())
}

pub fn play_reply_cue() -> Result<()> {
    play_tone(660.0, 90)?;
    play_tone(990.0, 90)
}

fn to_samples(raw: &[u8]) -> Vec<i16> {
    raw.chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect()
}

/// 立体声交错采样合成单声道：左右相加并饱和，单边接麦时不会丢一半音量。
/// 单声道输入直接透传（parec 走的就是这条）。
fn to_mono(raw: &[u8], channels: usize) -> Vec<i16> {
    let channels = channels.max(1);
    raw.chunks_exact(2 * channels)
        .map(|chunk| {
            if channels == 1 {
                i16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                let sum: i32 = chunk
                    .chunks_exact(2)
                    .map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as i32)
                    .sum();
                sum.clamp(i16::MIN as i32, i16::MAX as i32) as i16
            }
        })
        .collect()
}

/// 去掉直流偏置。板载麦实测有约 4000 的 DC，直接算能量会让 VAD 一直认为「很响」，
/// 相对阈值再也比不过，表现就是唤醒词怎么喊都没反应。
fn remove_dc(frame: &mut [i16]) {
    if frame.is_empty() {
        return;
    }
    let mean = frame.iter().map(|value| *value as i64).sum::<i64>() / frame.len() as i64;
    if mean == 0 {
        return;
    }
    for value in frame.iter_mut() {
        *value = (*value as i64 - mean).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    }
}

/// 语音会话期间独占 `audio.lock`，避免与 duckphone 的动态音效叠音。
pub struct AudioLock {
    file: fs::File,
}

impl AudioLock {
    pub fn acquire(timeout: Duration) -> Result<Self> {
        let path = PathBuf::from(
            std::env::var("DUCKVOICE_AUDIO_LOCK")
                .unwrap_or_else(|_| "/home/duck/duckvoice/audio.lock".to_string()),
        );
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create {}", parent.display()))?;
        }
        let file = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("open {}", path.display()))?;
        let deadline = Instant::now() + timeout;
        loop {
            match file.try_lock_exclusive() {
                Ok(()) => return Ok(Self { file }),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        bail!("audio lock busy: {}", path.display());
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(error) => {
                    return Err(error).with_context(|| format!("lock {}", path.display()))
                }
            }
        }
    }
}

impl Drop for AudioLock {
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(&self.file);
    }
}

pub fn read_wav(path: &str) -> Result<Vec<i16>> {
    decode_wav(path)
}

fn decode_wav(path: &str) -> Result<Vec<i16>> {
    let bytes = fs::read(path)?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        bail!("not a RIFF/WAVE file");
    }
    let mut rate = 0u32;
    let mut channels = 0u16;
    let mut bits = 0u16;
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let body = pos + 8;
        if id == b"fmt " && body + 16 <= bytes.len() {
            channels = u16::from_le_bytes(bytes[body + 2..body + 4].try_into().unwrap());
            rate = u32::from_le_bytes(bytes[body + 4..body + 8].try_into().unwrap());
            bits = u16::from_le_bytes(bytes[body + 14..body + 16].try_into().unwrap());
        } else if id == b"data" {
            if bits != 16 || channels == 0 || rate == 0 {
                bail!("only 16-bit PCM wav is supported");
            }
            let end = (body + size).min(bytes.len());
            let all = to_samples(&bytes[body..end]);
            let mono: Vec<i16> = all
                .chunks(channels as usize)
                .map(|frame| {
                    let sum: i32 = frame.iter().map(|value| *value as i32).sum();
                    (sum / channels as i32) as i16
                })
                .collect();
            if rate == RATE {
                return Ok(mono);
            }
            let step = rate as f32 / RATE as f32;
            let count = (mono.len() as f32 / step) as usize;
            return Ok((0..count)
                .map(|index| mono[(index as f32 * step) as usize])
                .collect());
        }
        pos = body + size + (size & 1);
    }
    bail!("no data chunk")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_has_expected_shape() {
        let samples = ((RATE as u64 * 100) / 1000) as usize;
        assert_eq!(samples, 1600);
    }

    #[test]
    fn stereo_keeps_single_sided_signal() {
        let mut raw = Vec::new();
        for value in [0i16, 1000, 0, -1000] {
            raw.extend_from_slice(&value.to_le_bytes());
        }
        assert_eq!(to_mono(&raw, 2), vec![1000, -1000]);
    }

    #[test]
    fn stereo_saturates_instead_of_wrapping() {
        let mut raw = Vec::new();
        for value in [30000i16, 30000] {
            raw.extend_from_slice(&value.to_le_bytes());
        }
        assert_eq!(to_mono(&raw, 2), vec![i16::MAX]);
    }

    #[test]
    fn mono_input_passes_through() {
        let raw: Vec<u8> = [1000i16, -1000, 500]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        assert_eq!(to_mono(&raw, 1), vec![1000, -1000, 500]);
    }

    #[test]
    fn removes_dc_offset() {
        let mut frame: Vec<i16> = (0..320).map(|index| 4000 + (index % 20) as i16).collect();
        remove_dc(&mut frame);
        let mean = frame.iter().map(|value| *value as i64).sum::<i64>() / frame.len() as i64;
        assert_eq!(mean, 0);
        assert!(frame.iter().any(|value| *value < 0));
    }

    #[test]
    fn decodes_and_downmixes_wav() {
        let path = std::env::temp_dir().join(format!("duckvoice-wav-{}.wav", std::process::id()));
        let frames = 1600usize;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36u32 + (frames * 4) as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&48000u32.to_le_bytes());
        bytes.extend_from_slice(&(48000u32 * 4).to_le_bytes());
        bytes.extend_from_slice(&4u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&((frames * 4) as u32).to_le_bytes());
        for _ in 0..frames {
            bytes.extend_from_slice(&1000i16.to_le_bytes());
            bytes.extend_from_slice(&3000i16.to_le_bytes());
        }
        fs::write(&path, &bytes).unwrap();
        let samples = decode_wav(path.to_str().unwrap()).unwrap();
        assert!(!samples.is_empty());
        assert!((samples[0] as i32 - 2000).abs() <= 1);
        assert!(samples.len() < frames);
        let _ = fs::remove_file(path);
    }
}
