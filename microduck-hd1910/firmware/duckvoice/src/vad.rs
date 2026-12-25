use std::collections::VecDeque;

const MIN_FLOOR: f32 = 32768.0 * 0.0079; // 约 -42 dBFS
const CALIB_FRAMES: usize = 12; // 约 240 ms 底噪校准

/// 极简能量 VAD：先校准底噪，再按相对阈值切句。
/// 预录 100 ms、最短语音 250 ms、静音 600 ms、最长 8 s。
pub struct Vad {
    floor: f32,
    calib_left: usize,
    calib_sum: f32,
    pre: VecDeque<Vec<i16>>,
    current: Vec<i16>,
    voiced: usize,
    quiet: usize,
    pre_frames: usize,
    min_voiced: usize,
    silence: usize,
    maximum: usize,
    startup: usize,
}

impl Vad {
    pub fn new() -> Self {
        Self {
            floor: MIN_FLOOR,
            calib_left: CALIB_FRAMES,
            calib_sum: 0.0,
            pre: VecDeque::new(),
            current: Vec::new(),
            voiced: 0,
            quiet: 0,
            pre_frames: 5,
            min_voiced: 4000,   // 250 ms
            silence: 9600,      // 600 ms
            maximum: 128_000,   // 8 s
            startup: 3,         // 丢弃开头 60 ms 的模拟瞬态
        }
    }

    pub fn reset(&mut self) {
        // 保留已校准的底噪，避免每次唤醒后重新适应。
        self.pre.clear();
        self.current.clear();
        self.voiced = 0;
        self.quiet = 0;
    }

    /// 是否已经进入「这句正在说」的状态；用于区分「等待开口」与「说完」。
    pub fn is_speaking(&self) -> bool {
        !self.current.is_empty()
    }

    pub fn feed(&mut self, frame: &[i16]) -> Option<Vec<i16>> {
        if self.startup > 0 {
            self.startup -= 1;
            return None;
        }
        let rms = (frame.iter().map(|value| (*value as f32) * (*value as f32)).sum::<f32>()
            / frame.len().max(1) as f32)
            .sqrt();

        if self.calib_left > 0 {
            self.calib_sum += rms;
            self.calib_left -= 1;
            if self.calib_left == 0 {
                self.floor = (self.calib_sum / CALIB_FRAMES as f32).max(MIN_FLOOR);
            }
            return None;
        }

        if self.current.is_empty() {
            // 静音时快速跟随，语音时几乎不动，防止把说话当底噪。
            let rate = if rms < self.floor { 0.10 } else { 0.0005 };
            self.floor = (self.floor * (1.0 - rate) + rms * rate).max(MIN_FLOOR);
        }

        let voiced = rms >= self.floor * 1.8 && rms >= 300.0;

        if self.current.is_empty() && !voiced {
            self.pre.push_back(frame.to_vec());
            if self.pre.len() > self.pre_frames {
                self.pre.pop_front();
            }
            return None;
        }

        if self.current.is_empty() {
            for buffered in self.pre.drain(..) {
                self.current.extend_from_slice(&buffered);
            }
        }
        self.current.extend_from_slice(frame);
        if voiced {
            self.voiced += frame.len();
            self.quiet = 0;
        } else {
            self.quiet += frame.len();
        }

        if self.current.len() >= self.maximum || self.quiet >= self.silence {
            let utterance = if self.voiced >= self.min_voiced {
                Some(std::mem::take(&mut self.current))
            } else {
                None
            };
            self.reset();
            return utterance;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loud(frames: usize) -> Vec<Vec<i16>> {
        (0..frames).map(|_| vec![3000i16; 320]).collect()
    }

    /// 走完 startup + 底噪校准，模拟真实开机后的前 300 ms。
    fn calibrated(level: i16) -> Vad {
        let mut vad = Vad::new();
        for _ in 0..20 {
            vad.feed(&vec![level; 320]);
        }
        vad
    }

    #[test]
    fn emits_only_after_silence() {
        let mut vad = calibrated(0);
        for frame in loud(20) {
            assert!(vad.feed(&frame).is_none());
        }
        let mut done = None;
        for _ in 0..40 {
            if let Some(utterance) = vad.feed(&vec![0i16; 320]) {
                done = Some(utterance);
                break;
            }
        }
        let utterance = done.expect("utterance after silence");
        assert!(utterance.len() >= 20 * 320);
    }

    #[test]
    fn drops_short_blip() {
        let mut vad = calibrated(0);
        for frame in loud(3) {
            vad.feed(&frame);
        }
        let mut anything = None;
        for _ in 0..40 {
            if let Some(utterance) = vad.feed(&vec![0i16; 320]) {
                anything = Some(utterance);
                break;
            }
        }
        assert!(anything.is_none());
    }

    #[test]
    fn high_noise_floor_is_not_treated_as_speech() {
        // 底噪 1000（约 -30 dBFS）时，1100 的波动不应起句，3000 才算说话。
        let mut vad = calibrated(1000);
        for _ in 0..40 {
            assert!(vad.feed(&vec![1100i16; 320]).is_none());
        }
        for _ in 0..20 {
            vad.feed(&vec![3000i16; 320]);
        }
        let mut done = None;
        for _ in 0..40 {
            if let Some(utterance) = vad.feed(&vec![1000i16; 320]) {
                done = Some(utterance);
                break;
            }
        }
        assert!(done.is_some(), "speech over noise should still切句");
    }
}
