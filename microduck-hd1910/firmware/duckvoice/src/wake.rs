use anyhow::{bail, Result};
use libloading::Library;
use serde_json::Value;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;
use std::sync::Arc;

const GRAMMAR: &str =
    r#"["小 悠 悠","小 悠 小 悠","你 好 小 悠","小 悠 你 好","[unk]"]"#;

type ModelNew = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type ModelFree = unsafe extern "C" fn(*mut c_void);
type RecNewGrm = unsafe extern "C" fn(*mut c_void, f32, *const c_char) -> *mut c_void;
type RecAccept = unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int;
type RecFinal = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type RecPartial = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type RecFree = unsafe extern "C" fn(*mut c_void);
type SetLog = unsafe extern "C" fn(c_int);

/// 复用板端 Vosk：只做唤醒词，不做自由听写。
pub struct WakeWord {
    _lib: Library,
    model: *mut c_void,
    new_grm: RecNewGrm,
    accept: RecAccept,
    final_result: RecFinal,
    partial_result: RecPartial,
    free_rec: RecFree,
    model_free: ModelFree,
    grammar: CString,
}

unsafe impl Send for WakeWord {}

impl WakeWord {
    pub fn load() -> Result<Self> {
        let lib_path = std::env::var("DUCKVOICE_LIBVOSK")
            .unwrap_or_else(|_| "/home/duck/duckvoice/asr-deps/vosk/libvosk.so".to_string());
        let model_path = std::env::var("DUCKVOICE_VOSK_MODEL")
            .unwrap_or_else(|_| "/home/duck/duckvoice/models/vosk-model-small-cn-0.22".to_string());
        if !Path::new(&model_path).join("am/final.mdl").is_file() {
            bail!("vosk model not found at {model_path}");
        }
        unsafe {
            let lib = Library::new(&lib_path)?;
            let set_log: SetLog = *lib.get(b"vosk_set_log_level\0")?;
            let model_new: ModelNew = *lib.get(b"vosk_model_new\0")?;
            let model_free: ModelFree = *lib.get(b"vosk_model_free\0")?;
            let new_grm: RecNewGrm = *lib.get(b"vosk_recognizer_new_grm\0")?;
            let accept: RecAccept = *lib.get(b"vosk_recognizer_accept_waveform\0")?;
            let final_result: RecFinal = *lib.get(b"vosk_recognizer_final_result\0")?;
            let partial_result: RecPartial = *lib.get(b"vosk_recognizer_partial_result\0")?;
            let free_rec: RecFree = *lib.get(b"vosk_recognizer_free\0")?;
            set_log(-1);
            let model_c = CString::new(model_path)?;
            let model = model_new(model_c.as_ptr());
            if model.is_null() {
                bail!("vosk_model_new returned null");
            }
            Ok(Self {
                _lib: lib,
                model,
                new_grm,
                accept,
                final_result,
                partial_result,
                free_rec,
                model_free,
                grammar: CString::new(GRAMMAR)?,
            })
        }
    }

    /// 用唤醒文法转写一段语音；是否命中由 `is_wake_text` 判断。
    pub fn recognize_text(&self, pcm: &[i16]) -> Option<String> {
        unsafe {
            let rec = (self.new_grm)(self.model, 16_000.0, self.grammar.as_ptr());
            if rec.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(
                pcm.as_ptr() as *const u8,
                pcm.len() * std::mem::size_of::<i16>(),
            );
            for chunk in bytes.chunks(8000) {
                (self.accept)(rec, chunk.as_ptr() as *const c_char, chunk.len() as c_int);
            }
            let raw = (self.final_result)(rec);
            let text = if raw.is_null() {
                String::new()
            } else {
                CStr::from_ptr(raw).to_string_lossy().into_owned()
            };
            (self.free_rec)(rec);
            let value: Value = serde_json::from_str(&text).ok()?;
            value.get("text")?.as_str().map(|text| text.to_string())
        }
    }
}

impl Drop for WakeWord {
    fn drop(&mut self) {
        unsafe {
            (self.model_free)(self.model);
        }
    }
}

/// 常开唤醒流：持续喂帧、定期取 partial，不依赖 VAD 分段。
/// 实测整帧喂 Vosk 会占到半核 CPU，且有底噪误识别，因此暂不启用；
/// 保留实现供后续换更轻量的唤醒引擎时参考。
#[allow(dead_code)]
pub struct WakeStream {
    wake: Arc<WakeWord>,
    rec: *mut c_void,
    frames: u32,
}

unsafe impl Send for WakeStream {}

#[allow(dead_code)]
impl WakeWord {
    pub fn stream(self: &Arc<Self>) -> Option<WakeStream> {
        let rec = unsafe { (self.new_grm)(self.model, 16_000.0, self.grammar.as_ptr()) };
        if rec.is_null() {
            return None;
        }
        Some(WakeStream {
            wake: Arc::clone(self),
            rec,
            frames: 0,
        })
    }
}

#[allow(dead_code)]
impl WakeStream {
    /// 喂一帧 16k/16bit 单声道；每 15 帧（约 300 ms）取一次 partial。
    pub fn feed(&mut self, pcm: &[i16]) -> Option<String> {
        unsafe {
            let bytes = std::slice::from_raw_parts(
                pcm.as_ptr() as *const u8,
                pcm.len() * std::mem::size_of::<i16>(),
            );
            (self.wake.accept)(
                self.rec,
                bytes.as_ptr() as *const c_char,
                bytes.len() as c_int,
            );
            self.frames += 1;
            if self.frames % 15 != 0 {
                return None;
            }
            let raw = (self.wake.partial_result)(self.rec);
            if raw.is_null() {
                return None;
            }
            let text = CStr::from_ptr(raw).to_string_lossy().into_owned();
            let value: Value = serde_json::from_str(&text).ok()?;
            let partial = value.get("partial")?.as_str()?.to_string();
            if partial.is_empty() {
                None
            } else {
                Some(partial)
            }
        }
    }

    /// 命中后立刻重置，避免同一句话重复触发。
    pub fn reset(&mut self) {
        unsafe {
            let fresh =
                (self.wake.new_grm)(self.wake.model, 16_000.0, self.wake.grammar.as_ptr());
            if !fresh.is_null() {
                (self.wake.free_rec)(self.rec);
                self.rec = fresh;
            }
            self.frames = 0;
        }
    }
}

impl Drop for WakeStream {
    fn drop(&mut self) {
        unsafe {
            (self.wake.free_rec)(self.rec);
        }
    }
}

pub fn is_wake_text(text: &str) -> bool {
    let compact: String = text
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '[' && *ch != ']')
        .collect();
    let compact = compact.replace("unk", "");
    compact.contains("小悠")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_wake_variants() {
        assert!(is_wake_text("小 悠 悠"));
        assert!(is_wake_text("小 悠 小 悠"));
        assert!(is_wake_text("你 好 小 悠"));
        assert!(is_wake_text("小 悠 你 好"));
    }

    #[test]
    fn rejects_other_speech() {
        assert!(!is_wake_text("今天 天气 怎么样"));
        assert!(!is_wake_text("小 鸭 子"));
        assert!(!is_wake_text("[unk]"));
        assert!(!is_wake_text(""));
    }
}
