//! 语音动作执行器：确定性口令 → robotd JSON-RPC。
//!
//! 与 LLM 类型隔离：这里只接受 [`commands::parse`] 的结果。所有 robotd 调用都有超时，
//! 失败只记日志/放失败音，绝不阻塞语音会话。`DUCKVOICE_MOTION=off` 时这个模块不会被创建。

use crate::audio;
use crate::commands::{self, Command, Direction, HeadMove};
use crate::config::MotionConfig;
use duck_ipc_proto as proto;
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tracing::{info, warn};

const TICK: Duration = Duration::from_millis(20);
const CALL_TIMEOUT: Duration = Duration::from_millis(300);
const STOP_TIMEOUT: Duration = Duration::from_millis(1000);
const ENSURE_POLICY: Duration = Duration::from_secs(3);
const STATE_RECHECK: Duration = Duration::from_millis(200);
const DENY_WAIT: Duration = Duration::from_secs(3);
const HEAD_TICK: Duration = Duration::from_millis(40);
const NOD_DURATION: f64 = 1.4;
const SHAKE_DURATION: f64 = 1.6;
const TILT_DURATION: f64 = 1.2;

#[derive(Default)]
struct Shared {
    /// 当前有效任务的代号；新口令/停止都会递增，旧任务据此作废。
    cancel: AtomicU64,
    /// 正在播 TTS；失败提示音要等它结束（最多 3 s）。
    audible: AtomicBool,
}

struct Job {
    generation: u64,
    command: Command,
}

/// 会话层持有的句柄。`handle` 只解析并派发，执行在独立线程。
pub struct Motion {
    config: MotionConfig,
    shared: Arc<Shared>,
    jobs: Sender<Job>,
}

impl Motion {
    pub fn start(config: MotionConfig) -> std::io::Result<Arc<Self>> {
        let shared = Arc::new(Shared::default());
        let (jobs, rx) = mpsc::channel();
        let worker = Worker {
            config: config.clone(),
            shared: shared.clone(),
            robot: Box::new(SocketRobot::new(&config.socket_path)),
        };
        std::thread::Builder::new()
            .name("duckvoice-motion".into())
            .spawn(move || worker.run(rx))?;
        Ok(Arc::new(Self {
            config,
            shared,
            jobs,
        }))
    }

    /// 解析并派发；返回命中的命令（未命中、否定、多动作都返回 None）。
    pub fn handle(&self, text: &str) -> Option<Command> {
        let command = commands::parse(text)?;
        if command == Command::Stop {
            self.stop();
            return Some(command);
        }
        let generation = self.shared.cancel.fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.jobs.send(Job { generation, command });
        Some(command)
    }

    /// 立即作废当前动作并发 `robot.stop`；不阻塞调用线程。
    pub fn stop(&self) {
        self.shared.cancel.fetch_add(1, Ordering::SeqCst);
        let socket = self.config.socket_path.clone();
        std::thread::spawn(move || {
            if let Err(error) = one_shot(&socket, &proto::Call::RobotStop, STOP_TIMEOUT) {
                tracing::debug!(%error, "robot.stop failed");
            }
        });
    }

    /// 由会话/单轮链路标记是否正在播 TTS。
    pub fn set_audible(&self, audible: bool) {
        self.shared.audible.store(audible, Ordering::Relaxed);
    }
}

/// robotd 客户端最小的可测试接口；单元测试用假实现，生产用 Unix socket。
pub(crate) trait Robot: Send + 'static {
    fn call(&mut self, call: &proto::Call, timeout: Duration) -> Result<Value, String>;
    fn notify(&mut self, call: &proto::Call) -> Result<(), String>;
    fn phone_state(&self) -> Option<proto::PhoneState>;
}

struct Worker {
    config: MotionConfig,
    shared: Arc<Shared>,
    robot: Box<dyn Robot>,
}

impl Worker {
    fn run(mut self, rx: Receiver<Job>) {
        for job in rx {
            if self.shared.cancel.load(Ordering::SeqCst) != job.generation {
                continue;
            }
            if let Err(reason) = self.execute(job.generation, job.command) {
                info!(action = ?job.command, %reason, "motion denied or failed");
                self.deny();
            }
        }
    }

    fn execute(&mut self, generation: u64, command: Command) -> Result<(), String> {
        preflight(self.robot.as_mut(), command, &self.config)?;
        match command {
            Command::Stop => self.robot.call(&proto::Call::RobotStop, CALL_TIMEOUT).map(|_| ()),
            Command::Walk {
                direction,
                continuous,
            } => self.walk(generation, direction, continuous),
            Command::Sit => self.posture(true),
            Command::Stand => self.posture(false),
            Command::Head(kind) => self.head(generation, kind),
            Command::Sound(tag) => self.sound(tag),
            Command::Gesture(name) => self.gesture(name),
            Command::Skill(name) => {
                let value = self
                    .robot
                    .call(
                        &proto::Call::RobotDo(proto::DoParams {
                            skill: name.to_string(),
                        }),
                        4 * CALL_TIMEOUT,
                    )?;
                accepted(&value, name)
            }
        }
    }

    fn walk(
        &mut self,
        generation: u64,
        direction: Direction,
        continuous: bool,
    ) -> Result<(), String> {
        let twist = twist_for(&self.config, direction);
        let duration = if continuous {
            self.config.continuous_max_ms
        } else {
            self.config.pulse_ms.min(self.config.max_ms)
        };
        let started = Instant::now();
        let mut next = Instant::now();
        let mut last_check = Instant::now();
        let mut frames = 0u32;
        let mut failure = None;

        loop {
            if self.shared.cancel.load(Ordering::SeqCst) != generation {
                break;
            }
            if started.elapsed() >= Duration::from_millis(duration) {
                break;
            }
            if last_check.elapsed() >= STATE_RECHECK {
                last_check = Instant::now();
                if let Some(state) = self.robot.phone_state() {
                    if state.safety.fallen || state.sitting || !state.enabled {
                        break;
                    }
                }
            }
            if let Err(error) = self.robot.notify(&proto::Call::RobotMove(twist)) {
                failure = Some(error);
                break;
            }
            frames += 1;
            next += TICK;
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                next = now;
            }
        }

        // 所有出口都归零并清 owner；停发时 robotd 的 deadman 也会兜底。
        let _ = self.robot.notify(&proto::Call::RobotMove(proto::MoveParams {
            vx: 0.0,
            vy: 0.0,
            vyaw: 0.0,
        }));
        let _ = self.robot.call(&proto::Call::RobotStop, CALL_TIMEOUT);
        info!(
            ?direction,
            continuous,
            frames,
            ms = started.elapsed().as_millis() as u64,
            "motion finished"
        );
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn posture(&mut self, sit: bool) -> Result<(), String> {
        let state = self.robot.phone_state().ok_or("robot state not ready")?;
        if state.sitting == sit {
            return Ok(());
        }
        if sit || state.sitting {
            let value = self.robot.call(
                &proto::Call::RobotDo(proto::DoParams {
                    skill: "sit_toggle".to_string(),
                }),
                4 * CALL_TIMEOUT,
            )?;
            accepted(&value, "sit_toggle")
        } else {
            let value = self.robot.call(&proto::Call::RobotInit, 6 * CALL_TIMEOUT)?;
            accepted(&value, "robot.init")?;
            let _ = self.robot.call(
                &proto::Call::RobotEnable(proto::EnableParams {
                    on: true,
                    toggle: false,
                }),
                CALL_TIMEOUT,
            );
            Ok(())
        }
    }

    fn head(&mut self, generation: u64, kind: HeadMove) -> Result<(), String> {
        let duration = head_duration(kind);
        let started = Instant::now();
        let mut next = Instant::now();
        let mut failure = None;
        loop {
            if self.shared.cancel.load(Ordering::SeqCst) != generation {
                break;
            }
            let elapsed = started.elapsed().as_secs_f64();
            if elapsed >= duration {
                break;
            }
            if let Err(error) = self
                .robot
                .notify(&proto::Call::RobotHead(head_frame(kind, elapsed)))
            {
                failure = Some(error);
                break;
            }
            next += HEAD_TICK;
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                next = now;
            }
        }
        // 头是锁存的：成功、打断、出错都要补一次全 0，否则会一直歪着。
        let _ = self
            .robot
            .notify(&proto::Call::RobotHead(proto::HeadParams::default()));
        info!(
            ?kind,
            ms = started.elapsed().as_millis() as u64,
            "head gesture finished"
        );
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn sound(&mut self, tag: &'static str) -> Result<(), String> {
        let tag = match tag {
            "greet" => proto::SoundTag::Greet,
            _ => proto::SoundTag::Chirp,
        };
        let value = self.robot.call(
            &proto::Call::RobotSound(proto::SoundParams { tag, hold: None }),
            CALL_TIMEOUT,
        )?;
        accepted(&value, "robot.sound")
    }

    fn gesture(&mut self, name: &'static str) -> Result<(), String> {
        let value = self.robot.call(
            &proto::Call::RobotAction(proto::ActionParams {
                action: Some(name.to_string()),
                idle: false,
                sound: true,
            }),
            4 * CALL_TIMEOUT,
        )?;
        accepted(&value, name)
    }

    fn deny(&self) {
        let path = &self.config.deny_wav;
        if path.is_empty() || !Path::new(path).is_file() {
            return;
        }
        let deadline = Instant::now() + DENY_WAIT;
        while self.shared.audible.load(Ordering::Relaxed) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        if self.shared.audible.load(Ordering::Relaxed) {
            return;
        }
        if let Err(error) = audio::play_file(path) {
            warn!(%error, "motion deny wav failed");
        }
    }
}

fn preflight(robot: &mut dyn Robot, command: Command, config: &MotionConfig) -> Result<(), String> {
    // 停和安全提示音不碰关节，任何状态都要能用。
    if matches!(command, Command::Stop | Command::Sound(_)) {
        return Ok(());
    }
    check_updates(config)?;

    let remote = robot.call(&proto::Call::RobotRemoteSessionActive, CALL_TIMEOUT)?;
    if remote.get("active").and_then(|value| value.as_bool()) == Some(true) {
        return Err("remote session active".into());
    }

    let policies_value = robot.call(&proto::Call::RobotPolicies, CALL_TIMEOUT)?;
    let policies: proto::PoliciesResult = serde_json::from_value(policies_value)
        .map_err(|error| format!("policies: {error}"))?;
    if policies.homed == Some(false) {
        return Err("not homed".into());
    }

    let state = robot.phone_state().ok_or("robot state not ready")?;
    if state.safety.fallen {
        return Err("fallen".into());
    }
    if !state.homed {
        return Err("not homed".into());
    }

    match command {
        Command::Walk { .. } => {
            if policies.mode != "walk" {
                return Err(format!("mode is {}", policies.mode));
            }
            if state.sitting || policies.sitting == Some(true) {
                return Err("sitting; stand up first".into());
            }
            if !has_slot(&policies, "walk") {
                return Err("walk policy is not loaded".into());
            }
            if state.movement.requested.iter().any(|value| value.abs() > 0.02) {
                return Err("someone else is driving".into());
            }
            ensure_enabled(robot)?;
        }
        Command::Skill(name) => {
            if !skill_available(&policies, name) {
                return Err(format!("skill {name} is not installed"));
            }
            if state.sitting || policies.sitting == Some(true) {
                return Err("sitting; stand up first".into());
            }
            ensure_enabled(robot)?;
        }
        Command::Sit => {
            if state.sitting {
                return Ok(());
            }
            if !has_slot(&policies, "sitstand") {
                return Err("sit/stand policy is not installed".into());
            }
            ensure_enabled(robot)?;
        }
        Command::Stand => {
            if state.sitting {
                if !has_slot(&policies, "sitstand") {
                    return Err("sit/stand policy is not installed".into());
                }
                ensure_enabled(robot)?;
            }
        }
        Command::Head(_) | Command::Gesture(_) => {
            if state.sitting || policies.sitting == Some(true) {
                return Err("sitting; stand up first".into());
            }
            ensure_enabled(robot)?;
        }
        Command::Sound(_) => {}
        Command::Stop => {}
    }
    Ok(())
}

fn ensure_enabled(robot: &mut dyn Robot) -> Result<(), String> {
    if robot.phone_state().map(|state| state.enabled).unwrap_or(false) {
        return Ok(());
    }
    let _ = robot.call(
        &proto::Call::RobotEnable(proto::EnableParams {
            on: true,
            toggle: false,
        }),
        CALL_TIMEOUT,
    );
    let deadline = Instant::now() + ENSURE_POLICY;
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        if robot.phone_state().map(|state| state.enabled).unwrap_or(false) {
            return Ok(());
        }
    }
    Err("walking policy did not start".into())
}

fn has_slot(policies: &proto::PoliciesResult, name: &str) -> bool {
    policies
        .slots
        .iter()
        .any(|slot| slot.slot == name && slot.path.is_some() && slot.error.is_none())
}

/// robotd 的 `queue_skill` 对 `ground_pick` / `sit_toggle` 走专用槽，其余查技能表。
fn skill_available(policies: &proto::PoliciesResult, name: &str) -> bool {
    match name {
        "ground_pick" => {
            has_slot(policies, "ground_pick")
                || policies.skills.iter().any(|skill| skill == name)
        }
        "sit_toggle" => {
            has_slot(policies, "sitstand") || policies.skills.iter().any(|skill| skill == name)
        }
        _ => policies.skills.iter().any(|skill| skill == name),
    }
}

fn check_updates(config: &MotionConfig) -> Result<(), String> {
    if config.update_marker.exists() {
        return Err("software update in progress".into());
    }
    if native_update_active(&config.native_journal) {
        return Err("native update in progress".into());
    }
    if pad_mapping_blocked(&config.pad_mapping) {
        return Err("controller mapping in progress".into());
    }
    Ok(())
}

fn native_update_active(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    if bytes.len() > 65536 {
        return true;
    }
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return true;
    };
    ["active", "restore_pending", "cleanup_pending"]
        .iter()
        .any(|key| value.get(key).and_then(|flag| flag.as_bool()) == Some(true))
}

fn pad_mapping_blocked(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    match std::fs::read(path) {
        Ok(bytes) if bytes.len() <= 65536 => {
            match serde_json::from_slice::<Value>(&bytes) {
                Ok(value) => value
                    .get("output_blocked")
                    .and_then(|flag| flag.as_bool())
                    .unwrap_or(true),
                Err(_) => true,
            }
        }
        _ => true,
    }
}

fn head_duration(kind: HeadMove) -> f64 {
    match kind {
        HeadMove::Nod => NOD_DURATION,
        HeadMove::Shake => SHAKE_DURATION,
        HeadMove::Tilt => TILT_DURATION,
    }
}

/// 与 duck-echo `head_frame()` 同一套幅度与周期。
fn head_frame(kind: HeadMove, t: f64) -> proto::HeadParams {
    use std::f64::consts::TAU;
    match kind {
        HeadMove::Nod => proto::HeadParams {
            head_pitch: 0.5 * (TAU * t / 0.7).sin(),
            ..Default::default()
        },
        HeadMove::Shake => proto::HeadParams {
            head_yaw: 0.6 * (TAU * t / 0.8).sin(),
            ..Default::default()
        },
        HeadMove::Tilt => {
            let ramp = 0.25_f64;
            let k = if t < TILT_DURATION - ramp {
                (t / ramp).min(1.0)
            } else {
                ((TILT_DURATION - t) / ramp).max(0.0)
            };
            proto::HeadParams {
                head_roll: 0.4 * k,
                ..Default::default()
            }
        }
    }
}

fn twist_for(config: &MotionConfig, direction: Direction) -> proto::MoveParams {
    match direction {
        Direction::Forward => proto::MoveParams {
            vx: config.vx,
            vy: 0.0,
            vyaw: 0.0,
        },
        Direction::Back => proto::MoveParams {
            vx: -config.vx,
            vy: 0.0,
            vyaw: 0.0,
        },
        Direction::Left => proto::MoveParams {
            vx: 0.0,
            vy: config.vy,
            vyaw: 0.0,
        },
        Direction::Right => proto::MoveParams {
            vx: 0.0,
            vy: -config.vy,
            vyaw: 0.0,
        },
        Direction::TurnLeft => proto::MoveParams {
            vx: 0.0,
            vy: 0.0,
            vyaw: config.vyaw,
        },
        Direction::TurnRight => proto::MoveParams {
            vx: 0.0,
            vy: 0.0,
            vyaw: -config.vyaw,
        },
    }
}

fn accepted(value: &Value, what: &str) -> Result<(), String> {
    if value.get("accepted").and_then(|flag| flag.as_bool()) == Some(false) {
        let reason = value
            .get("reason")
            .and_then(|reason| reason.as_str())
            .unwrap_or("refused");
        return Err(format!("{what} refused: {reason}"));
    }
    Ok(())
}

fn one_shot(socket: &Path, call: &proto::Call, timeout: Duration) -> Result<Value, String> {
    let stream = UnixStream::connect(socket)
        .map_err(|error| format!("cannot reach robotd at {}: {error}", socket.display()))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let mut writer = stream.try_clone().map_err(|error| error.to_string())?;
    let mut line = serde_json::to_string(&proto::Request::call(proto::Id::Number(1), call))
        .map_err(|error| error.to_string())?;
    line.push('\n');
    writer
        .write_all(line.as_bytes())
        .map_err(|error| error.to_string())?;

    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(|error| error.to_string())?;
    if reply.is_empty() {
        return Err("robotd closed without answering".into());
    }
    let response: proto::Response =
        serde_json::from_str(&reply).map_err(|error| error.to_string())?;
    if let Some(error) = response.error {
        return Err(error.message);
    }
    Ok(response.result.unwrap_or(Value::Null))
}

struct SocketRobot {
    socket: PathBuf,
    notify: Option<UnixStream>,
    state: Arc<RwLock<Option<proto::PhoneState>>>,
    sub_stop: Arc<AtomicBool>,
}

impl SocketRobot {
    fn new(socket: &Path) -> Self {
        let state = Arc::new(RwLock::new(None));
        let sub_stop = Arc::new(AtomicBool::new(false));
        let thread_state = state.clone();
        let thread_stop = sub_stop.clone();
        let path = socket.to_path_buf();
        let _ = std::thread::Builder::new()
            .name("duckvoice-robot-state".into())
            .spawn(move || subscribe_loop(path, thread_state, thread_stop));
        Self {
            socket: socket.to_path_buf(),
            notify: None,
            state,
            sub_stop,
        }
    }
}

impl Robot for SocketRobot {
    fn call(&mut self, call: &proto::Call, timeout: Duration) -> Result<Value, String> {
        one_shot(&self.socket, call, timeout)
    }

    fn notify(&mut self, call: &proto::Call) -> Result<(), String> {
        let mut line = serde_json::to_string(&proto::Request::notify(call))
            .map_err(|error| error.to_string())?;
        line.push('\n');
        for attempt in 0..2 {
            if self.notify.is_none() {
                match UnixStream::connect(&self.socket) {
                    Ok(stream) => {
                        let _ = stream.set_write_timeout(Some(CALL_TIMEOUT));
                        self.notify = Some(stream);
                    }
                    Err(error) if attempt == 0 => {
                        tracing::debug!(%error, "robot notify connect failed; retrying");
                        continue;
                    }
                    Err(error) => return Err(format!("connect robotd: {error}")),
                }
            }
            let Some(stream) = self.notify.as_mut() else {
                continue;
            };
            match stream.write_all(line.as_bytes()) {
                Ok(()) => return Ok(()),
                Err(error) if attempt == 0 => {
                    self.notify = None;
                    tracing::debug!(%error, "robot notify write failed; retrying");
                }
                Err(error) => return Err(error.to_string()),
            }
        }
        Err("robot notify failed".into())
    }

    fn phone_state(&self) -> Option<proto::PhoneState> {
        self.state.read().ok().and_then(|state| state.clone())
    }
}

impl Drop for SocketRobot {
    fn drop(&mut self) {
        self.sub_stop.store(true, Ordering::Relaxed);
    }
}

/// 后台订阅 `robot.state`（手机精简帧），给预检提供 enabled/homed/sitting/fallen/move。
fn subscribe_loop(
    socket: PathBuf,
    state: Arc<RwLock<Option<proto::PhoneState>>>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Relaxed) {
        let Ok(stream) = UnixStream::connect(&socket) else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
        let mut writer = match stream.try_clone() {
            Ok(writer) => writer,
            Err(_) => continue,
        };
        let call = proto::Call::RobotSubscribe(proto::SubscribeParams {
            hz: Some(10),
            profile: Some(proto::StateProfile::Phone),
        });
        let Ok(mut line) = serde_json::to_string(&proto::Request::call(proto::Id::Number(1), &call))
        else {
            return;
        };
        line.push('\n');
        if writer.write_all(line.as_bytes()).is_err() {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }
        for reply in BufReader::new(stream).lines() {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let Ok(reply) = reply else {
                break;
            };
            let Ok(request) = serde_json::from_str::<proto::Request>(&reply) else {
                continue;
            };
            if let Some(phone) = request.as_phone_state() {
                if let Ok(mut slot) = state.write() {
                    *slot = Some(phone);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// 只读探测的单项结论。
#[derive(Debug, Clone)]
pub enum ProbeStatus {
    Ready,
    /// 策略没在跑，但真执行时会先发 robot.enable；自检不写，所以只提示。
    NeedsEnable,
    Blocked(String),
}

impl std::fmt::Display for ProbeStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ready => write!(f, "ready"),
            Self::NeedsEnable => write!(f, "needs robot.enable"),
            Self::Blocked(reason) => write!(f, "blocked: {reason}"),
        }
    }
}

/// `duckvoice selftest motion` 的结果。只读：不会发 robot.move/stop/enable/do。
#[derive(Debug, Clone)]
pub struct ProbeReport {
    pub socket: String,
    pub motion_enabled: bool,
    pub update_block: Option<String>,
    pub remote_session: Option<bool>,
    pub mode: Option<String>,
    pub slots: Vec<String>,
    pub skills: Vec<String>,
    pub phone: Option<proto::PhoneState>,
    pub deny_wav: bool,
    pub commands: Vec<(&'static str, ProbeStatus)>,
}

const PROBE_COMMANDS: [(&str, Command); 18] = [
    (
        "走一步",
        Command::Walk {
            direction: Direction::Forward,
            continuous: false,
        },
    ),
    (
        "往前走",
        Command::Walk {
            direction: Direction::Forward,
            continuous: true,
        },
    ),
    ("坐下", Command::Sit),
    ("站起来", Command::Stand),
    ("点头", Command::Head(HeadMove::Nod)),
    ("摇头", Command::Head(HeadMove::Shake)),
    ("歪头", Command::Head(HeadMove::Tilt)),
    ("叫一声", Command::Sound("chirp")),
    ("打招呼", Command::Sound("greet")),
    ("抬头", Command::Gesture("look_up")),
    ("东张西望", Command::Gesture("look_around")),
    ("转个圈", Command::Gesture("circle")),
    ("原地踏步 (march)", Command::Skill("march")),
    ("深蹲 (crouch)", Command::Skill("crouch")),
    ("前滚翻 (roulade)", Command::Skill("roulade")),
    ("捡东西 (ground_pick)", Command::Skill("ground_pick")),
    ("踢左脚 (kick_left)", Command::Skill("kick_left")),
    ("踢右脚 (kick_right)", Command::Skill("kick_right")),
];

/// 只读检查动作链路：socket、更新锁、遥操作、策略、手机状态与技能。
pub fn probe(config: &MotionConfig) -> ProbeReport {
    let mut robot = SocketRobot::new(&config.socket_path);
    let update_block = check_updates(config).err();
    let remote_session = robot
        .call(&proto::Call::RobotRemoteSessionActive, CALL_TIMEOUT)
        .ok()
        .and_then(|value| value.get("active").and_then(|flag| flag.as_bool()));
    let policies = robot
        .call(&proto::Call::RobotPolicies, CALL_TIMEOUT)
        .ok()
        .and_then(|value| serde_json::from_value::<proto::PoliciesResult>(value).ok());

    // 订阅线程在后台建立，状态帧最多等 2 s。
    let mut phone = robot.phone_state();
    if phone.is_none() {
        let deadline = Instant::now() + Duration::from_secs(2);
        while phone.is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
            phone = robot.phone_state();
        }
    }

    let commands = PROBE_COMMANDS
        .iter()
        .map(|(label, command)| {
            (
                *label,
                probe_command(
                    *command,
                    update_block.as_deref(),
                    remote_session,
                    policies.as_ref(),
                    phone.as_ref(),
                ),
            )
        })
        .collect();

    ProbeReport {
        socket: config.socket_path.display().to_string(),
        motion_enabled: config.enabled,
        update_block,
        remote_session,
        mode: policies.as_ref().map(|policies| policies.mode.clone()),
        slots: policies
            .as_ref()
            .map(|policies| {
                policies
                    .slots
                    .iter()
                    .filter(|slot| slot.path.is_some() && slot.error.is_none())
                    .map(|slot| slot.slot.clone())
                    .collect()
            })
            .unwrap_or_default(),
        skills: policies
            .as_ref()
            .map(|policies| policies.skills.clone())
            .unwrap_or_default(),
        phone,
        deny_wav: !config.deny_wav.is_empty() && Path::new(&config.deny_wav).is_file(),
        commands,
    }
}

fn probe_command(
    command: Command,
    update_block: Option<&str>,
    remote_session: Option<bool>,
    policies: Option<&proto::PoliciesResult>,
    phone: Option<&proto::PhoneState>,
) -> ProbeStatus {
    if matches!(command, Command::Stop | Command::Sound(_)) {
        return ProbeStatus::Ready;
    }
    if let Some(reason) = update_block {
        return ProbeStatus::Blocked(reason.to_string());
    }
    if remote_session == Some(true) {
        return ProbeStatus::Blocked("remote session active".into());
    }
    let Some(policies) = policies else {
        return ProbeStatus::Blocked("robot.policies unavailable".into());
    };
    let Some(state) = phone else {
        return ProbeStatus::Blocked("robot state not ready".into());
    };
    if policies.homed == Some(false) || !state.homed {
        return ProbeStatus::Blocked("not homed".into());
    }
    if state.safety.fallen {
        return ProbeStatus::Blocked("fallen".into());
    }

    match command {
        Command::Walk { .. } => {
            if policies.mode != "walk" {
                return ProbeStatus::Blocked(format!("mode is {}", policies.mode));
            }
            if state.sitting || policies.sitting == Some(true) {
                return ProbeStatus::Blocked("sitting".into());
            }
            if !has_slot(policies, "walk") {
                return ProbeStatus::Blocked("walk policy is not loaded".into());
            }
            if state.movement.requested.iter().any(|value| value.abs() > 0.02) {
                return ProbeStatus::Blocked("someone else is driving".into());
            }
            if !state.enabled {
                return ProbeStatus::NeedsEnable;
            }
        }
        Command::Skill(name) => {
            if !skill_available(policies, name) {
                return ProbeStatus::Blocked(format!("skill {name} is not installed"));
            }
            if state.sitting {
                return ProbeStatus::Blocked("sitting".into());
            }
            if !state.enabled {
                return ProbeStatus::NeedsEnable;
            }
        }
        Command::Sit => {
            if state.sitting {
                return ProbeStatus::Ready;
            }
            if !has_slot(policies, "sitstand") {
                return ProbeStatus::Blocked("sit/stand policy is not installed".into());
            }
            if !state.enabled {
                return ProbeStatus::NeedsEnable;
            }
        }
        Command::Stand => {
            if state.sitting {
                if !has_slot(policies, "sitstand") {
                    return ProbeStatus::Blocked("sit/stand policy is not installed".into());
                }
                if !state.enabled {
                    return ProbeStatus::NeedsEnable;
                }
            }
        }
        Command::Head(_) | Command::Gesture(_) => {
            if state.sitting {
                return ProbeStatus::Blocked("sitting".into());
            }
            if !state.enabled {
                return ProbeStatus::NeedsEnable;
            }
        }
        Command::Sound(_) => {}
        Command::Stop => {}
    }
    ProbeStatus::Ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder {
        moves: Mutex<Vec<Instant>>,
        stops: Mutex<Vec<Instant>>,
        skills: Mutex<Vec<String>>,
        heads: Mutex<Vec<proto::HeadParams>>,
        sounds: Mutex<Vec<String>>,
        actions: Mutex<Vec<String>>,
    }

    struct FakeRobot {
        policies: proto::PoliciesResult,
        phone: Option<proto::PhoneState>,
        remote_active: bool,
        recorder: Arc<Recorder>,
    }

    impl FakeRobot {
        fn ready(recorder: Arc<Recorder>) -> Self {
            Self {
                policies: policies("walk", true),
                phone: Some(phone(true, false, [0.0, 0.0, 0.0])),
                remote_active: false,
                recorder,
            }
        }
    }

    impl Robot for FakeRobot {
        fn call(&mut self, call: &proto::Call, _timeout: Duration) -> Result<Value, String> {
            match call {
                proto::Call::RobotPolicies => {
                    Ok(serde_json::to_value(&self.policies).unwrap())
                }
                proto::Call::RobotRemoteSessionActive => {
                    Ok(serde_json::json!({ "active": self.remote_active }))
                }
                proto::Call::RobotEnable(_) => {
                    if let Some(phone) = self.phone.as_mut() {
                        phone.enabled = true;
                    }
                    Ok(serde_json::json!({ "accepted": true }))
                }
                proto::Call::RobotInit => {
                    if let Some(phone) = self.phone.as_mut() {
                        phone.enabled = true;
                        phone.homed = true;
                    }
                    Ok(serde_json::json!({ "accepted": true }))
                }
                proto::Call::RobotDo(params) => {
                    self.recorder.skills.lock().unwrap().push(params.skill.clone());
                    Ok(serde_json::json!({ "accepted": true }))
                }
                proto::Call::RobotSound(params) => {
                    self.recorder
                        .sounds
                        .lock()
                        .unwrap()
                        .push(params.tag.as_str().to_string());
                    Ok(serde_json::json!({ "accepted": true }))
                }
                proto::Call::RobotAction(params) => {
                    if let Some(name) = &params.action {
                        self.recorder.actions.lock().unwrap().push(name.clone());
                    }
                    Ok(serde_json::json!({ "accepted": true }))
                }
                proto::Call::RobotStop => {
                    self.recorder.stops.lock().unwrap().push(Instant::now());
                    Ok(serde_json::json!({ "accepted": true }))
                }
                _ => Ok(Value::Null),
            }
        }

        fn notify(&mut self, call: &proto::Call) -> Result<(), String> {
            if matches!(call, proto::Call::RobotMove(_)) {
                self.recorder.moves.lock().unwrap().push(Instant::now());
            }
            if let proto::Call::RobotHead(params) = call {
                self.recorder.heads.lock().unwrap().push(*params);
            }
            Ok(())
        }

        fn phone_state(&self) -> Option<proto::PhoneState> {
            self.phone.clone()
        }
    }

    fn policies(mode: &str, with_walk: bool) -> proto::PoliciesResult {
        proto::PoliciesResult {
            mode: mode.to_string(),
            enabled: true,
            slots: vec![
                proto::PolicySlot {
                    slot: "walk".into(),
                    path: with_walk.then(|| "walk.onnx".to_string()),
                    ..Default::default()
                },
                proto::PolicySlot {
                    slot: "sitstand".into(),
                    path: Some("sitstand.onnx".into()),
                    ..Default::default()
                },
            ],
            skills: vec!["sit_toggle".into()],
            homed: Some(true),
            sitting: Some(false),
            change_error: None,
        }
    }

    fn phone(enabled: bool, sitting: bool, requested: [f64; 3]) -> proto::PhoneState {
        proto::PhoneState {
            t: 0.0,
            movement: proto::MoveState {
                requested,
                applied: [0.0; 3],
                limited_by: Vec::new(),
            },
            head: [0.0; 4],
            policy: "walk".into(),
            safety: proto::SafetyState {
                fallen: false,
                limp: false,
                gravity: [0.0, 0.0, -1.0],
                gain: None,
            },
            control_loop: proto::LoopState { hz: 50.0, missed: 0 },
            enabled,
            homed: true,
            sitting,
            act: None,
            act_idle: false,
        }
    }

    fn config(pulse_ms: u64, continuous_max_ms: u64) -> MotionConfig {
        MotionConfig {
            enabled: true,
            socket_path: std::env::temp_dir().join("duckvoice-motion-test.sock"),
            vx: 0.12,
            vy: 0.08,
            vyaw: 0.5,
            pulse_ms,
            max_ms: 1500,
            continuous_max_ms,
            deny_wav: String::new(),
            update_marker: std::env::temp_dir().join("duckvoice-motion-no-update"),
            native_journal: std::env::temp_dir().join("duckvoice-motion-no-journal.json"),
            pad_mapping: std::env::temp_dir().join("duckvoice-motion-no-pad.json"),
        }
    }

    fn run_job(
        config: MotionConfig,
        shared: Arc<Shared>,
        recorder: Arc<Recorder>,
        command: Command,
        generation: u64,
    ) -> std::thread::JoinHandle<()> {
        let (jobs, rx) = mpsc::channel();
        let worker = Worker {
            config: config.clone(),
            shared,
            robot: Box::new(FakeRobot::ready(recorder)),
        };
        let handle = std::thread::spawn(move || worker.run(rx));
        jobs.send(Job {
            generation,
            command,
        })
        .unwrap();
        drop(jobs);
        handle
    }

    #[test]
    fn single_step_pulses_then_stops() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        let handle = run_job(
            config(60, 8000),
            shared,
            recorder.clone(),
            Command::Walk {
                direction: Direction::Forward,
                continuous: false,
            },
            1,
        );
        handle.join().unwrap();
        let moves = recorder.moves.lock().unwrap().len();
        assert!(moves >= 2, "moves={moves}");
        assert!(!recorder.stops.lock().unwrap().is_empty());
    }

    #[test]
    fn continuous_stops_at_cap() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        let handle = run_job(
            config(1000, 120),
            shared,
            recorder.clone(),
            Command::Walk {
                direction: Direction::Forward,
                continuous: true,
            },
            1,
        );
        handle.join().unwrap();
        assert!(recorder.moves.lock().unwrap().len() >= 3);
        assert!(!recorder.stops.lock().unwrap().is_empty());
    }

    #[test]
    fn cancel_stops_within_50ms() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        let handle = run_job(
            config(1000, 5000),
            shared.clone(),
            recorder.clone(),
            Command::Walk {
                direction: Direction::Forward,
                continuous: true,
            },
            1,
        );
        std::thread::sleep(Duration::from_millis(60));
        shared.cancel.fetch_add(1, Ordering::SeqCst);
        let cancelled = Instant::now();
        handle.join().unwrap();
        let stops = recorder.stops.lock().unwrap();
        let first = stops.first().expect("stop must be sent");
        assert!(
            first.duration_since(cancelled) < Duration::from_millis(150),
            "stop was late"
        );
    }

    #[test]
    fn preflight_rejects_unsafe_states() {
        let recorder = Arc::new(Recorder::default());
        let config = config(1000, 8000);
        let mut robot = FakeRobot::ready(recorder);
        let walk = Command::Walk {
            direction: Direction::Forward,
            continuous: false,
        };
        assert!(preflight(&mut robot, walk, &config).is_ok());

        robot.phone = Some(phone(true, false, [0.3, 0.0, 0.0]));
        assert!(preflight(&mut robot, walk, &config).is_err());

        robot.phone = Some(proto::PhoneState {
            safety: proto::SafetyState {
                fallen: true,
                limp: false,
                gravity: [0.0, 0.0, -1.0],
                gain: None,
            },
            ..phone(true, false, [0.0; 3])
        });
        assert!(preflight(&mut robot, walk, &config).is_err());

        robot.phone = Some(phone(true, true, [0.0; 3]));
        assert!(preflight(&mut robot, walk, &config).is_err());

        robot.policies = policies("roller", true);
        robot.phone = Some(phone(true, false, [0.0; 3]));
        assert!(preflight(&mut robot, walk, &config).is_err());

        robot.policies = policies("walk", true);
        assert!(preflight(&mut robot, Command::Skill("march"), &config).is_err());
    }

    #[test]
    fn rejected_preflight_sends_no_motion() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        let mut ready = FakeRobot::ready(recorder.clone());
        ready.policies = policies("roller", true);
        let (jobs, rx) = mpsc::channel();
        let worker = Worker {
            config: config(60, 8000),
            shared,
            robot: Box::new(ready),
        };
        let handle = std::thread::spawn(move || worker.run(rx));
        jobs.send(Job {
            generation: 1,
            command: Command::Walk {
                direction: Direction::Forward,
                continuous: false,
            },
        })
        .unwrap();
        drop(jobs);
        handle.join().unwrap();
        assert!(recorder.moves.lock().unwrap().is_empty());
    }

    #[test]
    fn stop_command_needs_no_preflight() {
        let recorder = Arc::new(Recorder::default());
        let config = config(1000, 8000);
        let mut robot = FakeRobot::ready(recorder.clone());
        robot.policies = policies("roller", false);
        robot.phone = None;
        assert!(preflight(&mut robot, Command::Stop, &config).is_ok());
    }

    #[test]
    fn probe_marks_blocks_without_writing() {
        let policies = policies("walk", true);
        let ready = phone(true, false, [0.0; 3]);
        let walk = Command::Walk {
            direction: Direction::Forward,
            continuous: false,
        };
        assert!(matches!(
            probe_command(walk, None, Some(false), Some(&policies), Some(&ready)),
            ProbeStatus::Ready
        ));
        let off = phone(false, false, [0.0; 3]);
        assert!(matches!(
            probe_command(walk, None, Some(false), Some(&policies), Some(&off)),
            ProbeStatus::NeedsEnable
        ));
        assert!(matches!(
            probe_command(
                walk,
                Some("software update in progress"),
                Some(false),
                Some(&policies),
                Some(&ready)
            ),
            ProbeStatus::Blocked(_)
        ));
        assert!(matches!(
            probe_command(walk, None, Some(true), Some(&policies), Some(&ready)),
            ProbeStatus::Blocked(_)
        ));
        assert!(matches!(
            probe_command(
                Command::Skill("march"),
                None,
                Some(false),
                Some(&policies),
                Some(&ready)
            ),
            ProbeStatus::Blocked(_)
        ));
        assert!(matches!(
            probe_command(Command::Stop, Some("x"), Some(true), None, None),
            ProbeStatus::Ready
        ));
        assert!(matches!(
            probe_command(Command::Sound("chirp"), Some("x"), Some(true), None, None),
            ProbeStatus::Ready
        ));
        assert!(matches!(
            probe_command(
                Command::Gesture("look_up"),
                None,
                Some(false),
                Some(&policies),
                Some(&ready)
            ),
            ProbeStatus::Ready
        ));
        let mut with_pick = policies.clone();
        with_pick.slots.push(proto::PolicySlot {
            slot: "ground_pick".into(),
            path: Some("ground_pick.onnx".into()),
            ..Default::default()
        });
        let off = phone(false, false, [0.0; 3]);
        assert!(matches!(
            probe_command(
                Command::Skill("ground_pick"),
                None,
                Some(false),
                Some(&with_pick),
                Some(&off)
            ),
            ProbeStatus::NeedsEnable
        ));
    }

    #[test]
    fn head_cancel_returns_to_zero() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        let handle = run_job(
            config(1000, 8000),
            shared.clone(),
            recorder.clone(),
            Command::Head(HeadMove::Nod),
            1,
        );
        std::thread::sleep(Duration::from_millis(80));
        shared.cancel.fetch_add(1, Ordering::SeqCst);
        handle.join().unwrap();
        let heads = recorder.heads.lock().unwrap();
        assert!(heads.len() >= 2, "heads={}", heads.len());
        assert_eq!(*heads.last().unwrap(), proto::HeadParams::default());
    }

    #[test]
    fn sound_and_gesture_are_dispatched() {
        let recorder = Arc::new(Recorder::default());
        let shared = Arc::new(Shared::default());
        shared.cancel.store(1, Ordering::SeqCst);
        run_job(
            config(1000, 8000),
            shared.clone(),
            recorder.clone(),
            Command::Sound("chirp"),
            1,
        )
        .join()
        .unwrap();
        let sounds = recorder.sounds.lock().unwrap();
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0], "chirp");
        drop(sounds);

        shared.cancel.store(2, Ordering::SeqCst);
        run_job(
            config(1000, 8000),
            shared,
            recorder.clone(),
            Command::Gesture("look_up"),
            2,
        )
        .join()
        .unwrap();
        let actions = recorder.actions.lock().unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0], "look_up");
    }
}
