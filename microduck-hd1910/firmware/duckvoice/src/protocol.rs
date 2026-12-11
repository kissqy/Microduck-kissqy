use anyhow::{bail, Result};

// 消息类型（高 4 位）；服务端类型（0b1001/0b1011）不需要常量，解码后直接用数值判断。
pub const MSG_FULL_CLIENT: u8 = 0b0001;
pub const MSG_AUDIO_CLIENT: u8 = 0b0010;
pub const MSG_ERROR: u8 = 0b1111;

// 客户端事件
pub const EV_START_CONNECTION: u32 = 1;
pub const EV_FINISH_CONNECTION: u32 = 2;
pub const EV_START_SESSION: u32 = 100;
pub const EV_FINISH_SESSION: u32 = 102;
pub const EV_TASK_REQUEST: u32 = 200;

// 服务端事件（350/351 句级起止、559 会话级结束当前不单独处理，会走未知事件日志）
pub const EV_CONNECTION_STARTED: u32 = 50;
pub const EV_CONNECTION_FAILED: u32 = 51;
pub const EV_CONNECTION_FINISHED: u32 = 52;
pub const EV_SESSION_STARTED: u32 = 150;
pub const EV_SESSION_FINISHED: u32 = 152;
pub const EV_SESSION_FAILED: u32 = 153;
/// 154：本轮用量（token 统计），只做调试日志。
pub const EV_USAGE: u32 = 154;
/// 350/351：TTS 句级起止，带 question_id 与句时长；不参与播放控制。
pub const EV_TTS_SENTENCE_START: u32 = 350;
pub const EV_TTS_SENTENCE_END: u32 = 351;
pub const EV_TTS_RESPONSE: u32 = 352;
pub const EV_TTS_ENDED: u32 = 359;
/// 450：ASR 轮次信息，`is_duplex_interrupted` 就在顶层字段里。
pub const EV_ASR_INFO: u32 = 450;
pub const EV_ASR_RESPONSE: u32 = 451;
pub const EV_ASR_ENDED: u32 = 459;
pub const EV_CHAT_RESPONSE: u32 = 550;
/// 559：本轮回复文本结束，带 question_id。
pub const EV_CHAT_ENDED: u32 = 559;

#[derive(Debug, PartialEq)]
pub struct Frame {
    pub msg_type: u8,
    pub event: Option<u32>,
    pub sequence: Option<i32>,
    pub connect_id: Option<String>,
    pub session_id: Option<String>,
    pub error_code: Option<u32>,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn payload_json(&self) -> Option<serde_json::Value> {
        serde_json::from_slice(&self.payload).ok()
    }

    pub fn payload_text(&self) -> String {
        String::from_utf8_lossy(&self.payload).into_owned()
    }
}

/// 编码客户端事件帧。`json` 为 true 时 payload 按 JSON 文本序列化。
pub fn encode(
    msg_type: u8,
    event: Option<u32>,
    connect_id: Option<&str>,
    session_id: Option<&str>,
    json: bool,
    payload: &[u8],
) -> Vec<u8> {
    let flags = if event.is_some() { 0b0100 } else { 0b0000 };
    let mut out = Vec::with_capacity(16 + payload.len());
    out.push(0b0001_0001); // protocol v1, header 4 字节
    out.push((msg_type << 4) | flags);
    out.push((if json { 0b0001 } else { 0b0000 }) << 4);
    out.push(0x00);
    if let Some(event) = event {
        out.extend_from_slice(&event.to_be_bytes());
    }
    if let Some(id) = connect_id {
        out.extend_from_slice(&(id.len() as u32).to_be_bytes());
        out.extend_from_slice(id.as_bytes());
    }
    if let Some(id) = session_id {
        out.extend_from_slice(&(id.len() as u32).to_be_bytes());
        out.extend_from_slice(id.as_bytes());
    }
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

/// 解码服务端帧；connect id / session id 是否存在由事件类型决定。
pub fn decode(bytes: &[u8]) -> Result<Frame> {
    if bytes.len() < 4 {
        bail!("frame too short");
    }
    let header_bytes = ((bytes[0] & 0x0f) as usize) * 4;
    if header_bytes < 4 || bytes.len() < header_bytes {
        bail!("bad header size");
    }
    let msg_type = bytes[1] >> 4;
    let flags = bytes[1] & 0x0f;
    let mut pos = header_bytes;

    let mut frame = Frame {
        msg_type,
        event: None,
        sequence: None,
        connect_id: None,
        session_id: None,
        error_code: None,
        payload: Vec::new(),
    };

    match flags {
        0b0001 | 0b0011 => frame.sequence = Some(read_i32(bytes, &mut pos)?),
        0b0010 => frame.sequence = Some(-1),
        0b0100 => {}
        _ => {}
    }

    // 错误帧固定带 4 字节错误码，与 flags 无关。
    if msg_type == MSG_ERROR {
        frame.error_code = Some(read_u32(bytes, &mut pos)?);
    }

    if flags == 0b0100 {
        frame.event = Some(read_u32(bytes, &mut pos)?);
    }

    if let Some(event) = frame.event {
        match event {
            EV_CONNECTION_STARTED | EV_CONNECTION_FAILED | EV_CONNECTION_FINISHED => {
                frame.connect_id = Some(read_string(bytes, &mut pos)?);
            }
            _ => {
                if event >= EV_SESSION_STARTED {
                    frame.session_id = Some(read_string(bytes, &mut pos)?);
                }
            }
        }
    }

    if pos + 4 > bytes.len() {
        bail!("missing payload size");
    }
    let size = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    if pos + size > bytes.len() {
        bail!("payload size {size} exceeds frame");
    }
    frame.payload = bytes[pos..pos + size].to_vec();
    Ok(frame)
}

fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32> {
    if *pos + 4 > bytes.len() {
        bail!("truncated u32");
    }
    let value = u32::from_be_bytes(bytes[*pos..*pos + 4].try_into().unwrap());
    *pos += 4;
    Ok(value)
}

fn read_i32(bytes: &[u8], pos: &mut usize) -> Result<i32> {
    Ok(read_u32(bytes, pos)? as i32)
}

fn read_string(bytes: &[u8], pos: &mut usize) -> Result<String> {
    let len = read_u32(bytes, pos)? as usize;
    if *pos + len > bytes.len() {
        bail!("truncated string");
    }
    let text = String::from_utf8_lossy(&bytes[*pos..*pos + len]).into_owned();
    *pos += len;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_start_connection() {
        let frame = encode(
            MSG_FULL_CLIENT,
            Some(EV_START_CONNECTION),
            Some("conn-1"),
            None,
            true,
            b"{}",
        );
        assert_eq!(frame[0], 0x11);
        assert_eq!(frame[1], 0x14); // full client + event flag
        assert_eq!(frame[2], 0x10); // JSON, no compression
        assert_eq!(u32::from_be_bytes(frame[4..8].try_into().unwrap()), 1);
        assert_eq!(u32::from_be_bytes(frame[8..12].try_into().unwrap()), 6);
        assert_eq!(&frame[12..18], b"conn-1");
    }

    #[test]
    fn encodes_audio_request_without_event() {
        let frame = encode(
            MSG_AUDIO_CLIENT,
            Some(EV_TASK_REQUEST),
            None,
            Some("sess-1"),
            false,
            &[1, 2, 3, 4],
        );
        assert_eq!(frame[1], 0x24);
        assert_eq!(u32::from_be_bytes(frame[4..8].try_into().unwrap()), 200);
    }

    #[test]
    fn decodes_session_started() {
        // 手工构造：full server + event 150 + session id + payload
        let mut bytes = vec![0x11, 0x94, 0x10, 0x00];
        bytes.extend_from_slice(&150u32.to_be_bytes());
        bytes.extend_from_slice(&6u32.to_be_bytes());
        bytes.extend_from_slice(b"sess-1");
        let payload = br#"{"event":150}"#;
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(payload);
        let frame = decode(&bytes).unwrap();
        assert_eq!(frame.event, Some(EV_SESSION_STARTED));
        assert_eq!(frame.session_id.as_deref(), Some("sess-1"));
        assert_eq!(frame.payload, payload);
    }

    #[test]
    fn decodes_connection_started() {
        let mut bytes = vec![0x11, 0x94, 0x10, 0x00];
        bytes.extend_from_slice(&50u32.to_be_bytes());
        bytes.extend_from_slice(&6u32.to_be_bytes());
        bytes.extend_from_slice(b"conn-1");
        bytes.extend_from_slice(&2u32.to_be_bytes());
        bytes.extend_from_slice(b"{}");
        let frame = decode(&bytes).unwrap();
        assert_eq!(frame.connect_id.as_deref(), Some("conn-1"));
        assert!(frame.session_id.is_none());
    }

    #[test]
    fn decodes_error_frame() {
        let mut bytes = vec![0x11, 0xf0, 0x00, 0x00];
        bytes.extend_from_slice(&45000030u32.to_be_bytes());
        let payload = br#"{"error":"forbidden"}"#;
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(payload);
        let frame = decode(&bytes).unwrap();
        assert_eq!(frame.msg_type, MSG_ERROR);
        assert_eq!(frame.error_code, Some(45_000_030));
    }

    #[test]
    fn rejects_truncated_frames() {
        assert!(decode(&[0x11]).is_err());
        let mut bytes = vec![0x11, 0x94, 0x10, 0x00];
        bytes.extend_from_slice(&150u32.to_be_bytes());
        bytes.extend_from_slice(&10u32.to_be_bytes());
        bytes.extend_from_slice(b"abc");
        assert!(decode(&bytes).is_err());
    }
}
