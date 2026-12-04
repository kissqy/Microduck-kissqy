use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

const DEFAULT_URL: &str = "wss://openspeech.bytedance.com/api/v3/duplex/realtime/dialogue";
const MODEL: &str = "1.2.6.1";
const PCM_FRAME_SAMPLES: usize = 320; // 20 ms @ 16k

/// 端到端实时语音：3.0 用纯 JSON 文本帧；2.0 用二进制帧 + resource id。
#[derive(Clone)]
pub struct RealtimeConfig {
    pub api_key: String,
    pub endpoint: String,
    pub voice: String,
    pub resource_id: String,
}

impl RealtimeConfig {
    pub fn new(api_key: String, voice: String, endpoint: String, resource_id: String) -> Self {
        Self {
            api_key,
            endpoint: if endpoint.is_empty() {
                DEFAULT_URL.to_string()
            } else {
                endpoint
            },
            voice,
            resource_id,
        }
    }

    fn is_v2(&self) -> bool {
        !self.resource_id.is_empty()
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// 探针：握手并打印服务端事件；2.0 模式可选推一段音频验证整条链路。
pub async fn probe(config: &RealtimeConfig, pcm: Option<Vec<i16>>) -> Result<()> {
    let mut request = config
        .endpoint
        .clone()
        .into_client_request()
        .context("build realtime request")?;
    request
        .headers_mut()
        .insert("X-Api-Key", config.api_key.parse().context("api key header")?);
    let connect_id = uuid::Uuid::new_v4().to_string();
    if config.is_v2() {
        request.headers_mut().insert(
            "X-Api-Resource-Id",
            config.resource_id.parse().context("resource id header")?,
        );
        // 2.0 的 connect id 通过 HTTP 头传递，帧里不再重复携带。
        request.headers_mut().insert(
            "X-Api-Connect-Id",
            connect_id.parse().context("connect id header")?,
        );
    }

    let (mut socket, response) = match tokio::time::timeout(
        Duration::from_secs(10),
        tokio_tungstenite::connect_async(request),
    )
    .await
    .context("realtime connect timeout")?
    {
        Ok(pair) => pair,
        Err(tokio_tungstenite::tungstenite::Error::Http(response)) => {
            let status = response.status();
            let body = response.into_body().unwrap_or_default();
            let text = String::from_utf8_lossy(&body);
            anyhow::bail!("realtime http {status}: {}", text.trim());
        }
        Err(error) => return Err(error).context("realtime connect"),
    };
    println!("connected status={}", response.status());
    if let Some(logid) = response.headers().get("X-Tt-Logid") {
        println!("logid={logid:?}");
    }

    if config.is_v2() {
        probe_v2(&mut socket, config, &connect_id, pcm).await
    } else {
        probe_v3(&mut socket, config).await
    }
}

async fn probe_v3(socket: &mut Socket, config: &RealtimeConfig) -> Result<()> {
    let session = json!({
        "type": "session.create",
        "session": {
            "model": MODEL,
            "instructions": "你是桌面机器鸭「小悠」，说话俏皮、轻快，一次只说 1–2 句。你不能执行任何动作。",
            "audio": {
                "input": {"format": {"type": "pcm", "rate": 16000}},
                "output": {"format": {"type": "pcm_s16le", "rate": 24000}, "voice": config.voice}
            }
        }
    });
    socket
        .send(Message::Text(session.to_string()))
        .await
        .context("send session.create")?;
    println!("-> session.create voice={}", config.voice);

    let deadline = tokio::time::sleep(Duration::from_secs(10));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            _ = &mut deadline => {
                println!("(timeout waiting for events)");
                break;
            }
            message = socket.next() => {
                let Some(message) = message else { break };
                match message? {
                    Message::Text(text) => {
                        println!("<- {text}");
                        if text.contains("session.created") { break; }
                    }
                    Message::Binary(bytes) => println!("<- binary {} bytes", bytes.len()),
                    Message::Close(frame) => {
                        println!("<- close {frame:?}");
                        break;
                    }
                    other => println!("<- {other:?}"),
                }
            }
        }
    }
    let _ = socket.close(None).await;
    Ok(())
}

async fn probe_v2(
    socket: &mut Socket,
    config: &RealtimeConfig,
    connect_id: &str,
    pcm: Option<Vec<i16>>,
) -> Result<()> {
    use crate::protocol::*;

    let frame = encode(
        MSG_FULL_CLIENT,
        Some(EV_START_CONNECTION),
        None,
        None,
        true,
        b"{}",
    );
    socket.send(Message::Binary(frame)).await?;
    println!("-> StartConnection {connect_id}");

    let mut audio = pcm.unwrap_or_default();
    if !audio.is_empty() {
        // 真实麦克风是常开推流；探针补 1.5 s 静音，让服务端 VAD 判停并回复。
        audio.extend(std::iter::repeat(0i16).take(24_000));
    }
    let mut offset = 0usize;
    let mut sent = 0usize;
    let mut session_id = String::new();
    let mut started = false;
    let mut out = Vec::new();
    let mut ticker = tokio::time::interval(Duration::from_millis(20));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let deadline = tokio::time::sleep(Duration::from_secs(30));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            _ = &mut deadline => {
                println!("(timeout)");
                break;
            }
            _ = ticker.tick(), if started && offset < audio.len() => {
                let end = (offset + PCM_FRAME_SAMPLES).min(audio.len());
                let bytes: Vec<u8> = audio[offset..end]
                    .iter()
                    .flat_map(|sample| sample.to_le_bytes())
                    .collect();
                let frame = encode(
                    MSG_AUDIO_CLIENT,
                    Some(EV_TASK_REQUEST),
                    None,
                    Some(&session_id),
                    false,
                    &bytes,
                );
                socket.send(Message::Binary(frame)).await?;
                offset = end;
                sent += 1;
                if offset >= audio.len() {
                    println!("-> audio finished ({sent} frames, {:.2}s)", audio.len() as f32 / 16_000.0);
                }
            }
            message = socket.next() => {
                let Some(message) = message else { break };
                match message? {
                    Message::Binary(bytes) => match decode(&bytes) {
                        Ok(frame) => {
                            match frame.event {
                                Some(EV_TTS_RESPONSE) => {
                                    out.extend_from_slice(&frame.payload);
                                }
                                Some(EV_CONNECTION_STARTED) if !started => {
                                    started = true;
                                    session_id = uuid::Uuid::new_v4().to_string();
                                    let payload = json!({
                                        "event": EV_START_SESSION,
                                        "namespace": "BidirectionalDialog",
                                        "dialog": {
                                            "bot_name": "小悠",
                                            "system_role": "你是桌面机器鸭「小悠」，说话俏皮轻快，一次只说 1-2 句。",
                                            "speaking_style": "俏皮、轻快"
                                        },
                                        "asr": {
                                            "audio_info": {"format": "pcm", "sample_rate": 16000, "channel": 1},
                                            "end_smooth_window_ms": 800
                                        },
                                        "tts": {
                                            "audio_config": {"channel": 1, "format": "pcm_s16le", "sample_rate": 24000},
                                            "speaker": config.voice
                                        }
                                    })
                                    .to_string();
                                    let frame = encode(
                                        MSG_FULL_CLIENT,
                                        Some(EV_START_SESSION),
                                        None,
                                        Some(&session_id),
                                        true,
                                        payload.as_bytes(),
                                    );
                                    socket.send(Message::Binary(frame)).await?;
                                    println!("-> StartSession {session_id}");
                                    continue;
                                }
                                Some(EV_SESSION_STARTED) => {
                                    println!("<- SessionStarted dialog={}", frame.payload_text());
                                    continue;
                                }
                                _ => {}
                            }
                            let text: String = frame.payload_text().chars().take(240).collect();
                            if frame.event == Some(EV_TTS_RESPONSE) {
                                println!("<- TTSResponse {} bytes", frame.payload.len());
                            } else {
                                println!(
                                    "<- type={} event={:?} session={:?} payload={text}",
                                    frame.msg_type, frame.event, frame.session_id
                                );
                            }
                            if frame.msg_type == MSG_ERROR
                                || frame.event == Some(EV_SESSION_FAILED)
                                || frame.event == Some(EV_CONNECTION_FAILED)
                                || frame.event == Some(EV_TTS_ENDED)
                            {
                                break;
                            }
                        }
                        Err(error) => {
                            let head: String = bytes
                                .iter()
                                .take(48)
                                .map(|b| format!("{b:02x}"))
                                .collect::<Vec<_>>()
                                .join(" ");
                            println!("<- undecodable {} bytes ({error}): {head}", bytes.len());
                        }
                    },
                    Message::Text(text) => println!("<- text {text}"),
                    Message::Close(frame) => {
                        println!("<- close {frame:?}");
                        break;
                    }
                    other => println!("<- {other:?}"),
                }
            }
        }
    }

    if !out.is_empty() {
        let path = "/tmp/duckvoice-realtime-out.pcm";
        std::fs::write(path, &out)?;
        println!(
            "downlink pcm {} bytes ({:.2}s) -> {path}",
            out.len(),
            out.len() as f32 / 2.0 / 24_000.0
        );
    }
    let _ = socket.close(None).await;
    audio.clear();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_endpoint_is_duplex() {
        let config = RealtimeConfig::new("k".into(), "v".into(), String::new(), String::new());
        assert!(config.endpoint.contains("/duplex/realtime/dialogue"));
        assert!(!config.is_v2());
    }

    #[test]
    fn resource_id_switches_to_v2() {
        let config =
            RealtimeConfig::new("k".into(), "v".into(), String::new(), "volc.speech.dialog".into());
        assert!(config.is_v2());
    }

    #[test]
    fn session_payload_shape() {
        let value = json!({
            "type": "session.create",
            "session": {
                "model": MODEL,
                "audio": {
                    "input": {"format": {"type": "pcm", "rate": 16000}},
                    "output": {"format": {"type": "pcm_s16le", "rate": 24000}, "voice": "v"}
                }
            }
        });
        assert_eq!(value["session"]["model"], "1.2.6.1");
        assert_eq!(
            value["session"]["audio"]["output"]["format"]["type"],
            "pcm_s16le"
        );
    }
}
