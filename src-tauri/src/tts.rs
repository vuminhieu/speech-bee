//! Text-to-speech through the VieNeu engine, which runs as a separate local
//! process so that a crash there cannot take the app down.

use crate::{http, paths::DataRoot};
use reqwest::{multipart, Client, RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::File,
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

const START_TIMEOUT: Duration = Duration::from_secs(30);
/// The engine unloads its model after this many idle seconds to free RAM.
const IDLE_UNLOAD_SECONDS: &str = "600";

#[derive(Serialize)]
pub struct Voice {
    id: String,
    name: String,
    /// "male" or "female"; unknown for cloned voices.
    gender: Option<String>,
    /// "Bắc", "Trung" or "Nam"; unknown for cloned voices.
    region: Option<String>,
    custom: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceList {
    voices: Vec<Voice>,
    default_id: Option<String>,
}

#[derive(Deserialize)]
struct EngineVoice {
    id: String,
    name: String,
    gender: Option<String>,
    region: Option<String>,
    #[serde(default)]
    is_default: bool,
}

#[derive(Deserialize)]
struct EngineVoices {
    presets: Vec<EngineVoice>,
    custom: Vec<EngineVoice>,
}

struct Running {
    child: Child,
    url: String,
    key: String,
    /// Closing this handle, even when the app crashes, ends the engine.
    #[cfg(windows)]
    _job: win32job::Job,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct TtsEngine {
    root: DataRoot,
    log: PathBuf,
    http: Client,
    running: Mutex<Option<Running>>,
}

impl TtsEngine {
    pub fn new(root: DataRoot, log: PathBuf) -> Self {
        // Never send localhost traffic through a system proxy.
        let http = http::client().no_proxy().build().expect("HTTP client");
        Self { root, log, http, running: Mutex::new(None) }
    }

    /// Stops the engine. Call when the app exits.
    pub fn shutdown(&self) {
        if let Ok(mut running) = self.running.try_lock() {
            running.take();
        }
    }

    /// Stops the engine and waits for it, so that its files can be replaced.
    pub async fn stop(&self) {
        self.running.lock().await.take();
    }

    /// Reads a short sentence, to find out whether the engine and its models work.
    pub async fn try_out(&self) -> Result<(), String> {
        let list = self.voices().await?;
        let voice = list.default_id.or_else(|| list.voices.into_iter().next().map(|v| v.id)).ok_or("Bộ đọc không có giọng nào.")?;
        self.speak("Xin chào.", &voice, 1.0).await.map(drop)
    }

    pub async fn voices(&self) -> Result<VoiceList, String> {
        let (url, key) = self.ensure_running().await?;
        let list: EngineVoices = send(self.http.get(format!("{url}/v1/voices")).bearer_auth(key)).await?.json().await.map_err(unexpected)?;
        Ok(to_voice_list(list))
    }

    /// Returns WAV bytes.
    pub async fn speak(&self, text: &str, voice: &str, speed: f32) -> Result<Vec<u8>, String> {
        let (url, key) = self.ensure_running().await?;
        let body = json!({ "voice": voice, "input": text, "speed": speed, "response_format": "wav" });
        let response = send(self.http.post(format!("{url}/v1/audio/speech")).bearer_auth(key).json(&body)).await?;
        Ok(response.bytes().await.map_err(unexpected)?.to_vec())
    }

    pub async fn clone_voice(&self, id: &str, name: &str, wav: Vec<u8>) -> Result<Voice, String> {
        let (url, key) = self.ensure_running().await?;
        let form = multipart::Form::new()
            .text("id", id.to_owned())
            .text("name", name.to_owned())
            .part("audio", multipart::Part::bytes(wav).file_name("reference.wav"));
        let created: EngineVoice =
            send(self.http.post(format!("{url}/v1/voices/clone")).bearer_auth(key).multipart(form)).await?.json().await.map_err(unexpected)?;
        Ok(to_voice(created, true))
    }

    pub async fn delete_voice(&self, id: &str) -> Result<(), String> {
        let (url, key) = self.ensure_running().await?;
        send(self.http.delete(format!("{url}/v1/voices/{id}")).bearer_auth(key)).await.map(drop)
    }

    /// Starts the engine if needed and returns its address and key.
    async fn ensure_running(&self) -> Result<(String, String), String> {
        let mut slot = self.running.lock().await;
        if let Some(running) = slot.as_mut() {
            if matches!(running.child.try_wait(), Ok(None)) {
                return Ok((running.url.clone(), running.key.clone()));
            }
        }
        *slot = None;
        let mut started = self.spawn()?;
        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            let health = self.http.get(format!("{}/health", started.url)).timeout(Duration::from_secs(1)).send().await;
            if health.is_ok_and(|r| r.status().is_success()) {
                break;
            }
            let exited = !matches!(started.child.try_wait(), Ok(None));
            if exited || Instant::now() > deadline {
                return Err(format!("Bộ đọc giọng nói không khởi động được. Xem chi tiết trong {}.", self.log.display()));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let address = (started.url.clone(), started.key.clone());
        *slot = Some(started);
        Ok(address)
    }

    fn spawn(&self) -> Result<Running, String> {
        let engine = self.root.engine();
        if !engine.is_file() {
            return Err(format!("Không tìm thấy bộ đọc giọng nói tại {}.", engine.display()));
        }
        let failed = |e: std::io::Error| format!("Không chạy được bộ đọc giọng nói: {e}");
        let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(failed)?.port();
        let key = uuid::Uuid::new_v4().simple().to_string();
        let log = File::create(&self.log).map_err(failed)?;

        let mut command = Command::new(&engine);
        command
            .args(["serve", "--host", "127.0.0.1", "--port", &port.to_string(), "--idle-timeout", IDLE_UNLOAD_SECONDS, "--home"])
            .arg(engine.parent().expect("engine has a folder"))
            // Through the environment, so the key is not visible in process lists.
            .env("VIENEU_API_KEY", &key)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(failed)?)
            .stderr(log);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        #[allow(unused_mut)]
        let mut child = command.spawn().map_err(failed)?;
        #[cfg(windows)]
        let job = match kill_with_app(&child) {
            Ok(job) => job,
            Err(e) => {
                let _ = child.kill();
                return Err(format!("Không chạy được bộ đọc giọng nói: {e}"));
            }
        };
        Ok(Running {
            child,
            url: format!("http://127.0.0.1:{port}"),
            key,
            #[cfg(windows)]
            _job: job,
        })
    }
}

#[cfg(windows)]
fn kill_with_app(child: &Child) -> Result<win32job::Job, win32job::JobError> {
    use std::os::windows::io::AsRawHandle;
    let mut limits = win32job::ExtendedLimitInfo::new();
    limits.limit_kill_on_job_close();
    let job = win32job::Job::create_with_limit_info(&limits)?;
    job.assign_process(child.as_raw_handle() as isize)?;
    Ok(job)
}

fn to_voice(v: EngineVoice, custom: bool) -> Voice {
    Voice { id: v.id, name: v.name, gender: v.gender, region: v.region, custom }
}

fn to_voice_list(list: EngineVoices) -> VoiceList {
    let default_id = list.presets.iter().find(|v| v.is_default).map(|v| v.id.clone());
    let custom = list.custom.into_iter().map(|v| to_voice(v, true));
    let presets = list.presets.into_iter().map(|v| to_voice(v, false));
    VoiceList { voices: custom.chain(presets).collect(), default_id }
}

fn unexpected(e: reqwest::Error) -> String {
    format!("Bộ đọc giọng nói trả về dữ liệu không hợp lệ: {e}")
}

/// Sends a request and turns the engine's error body into a message.
async fn send(request: RequestBuilder) -> Result<Response, String> {
    let response = request.send().await.map_err(|e| format!("Mất kết nối với bộ đọc giọng nói, hãy thử lại. ({e})"))?;
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status();
    let body: Value = response.json().await.unwrap_or_default();
    Err(body["error"]["message"].as_str().map_or_else(|| format!("Bộ đọc giọng nói báo lỗi {status}."), str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloned_voices_come_first_and_default_is_found() {
        let list: EngineVoices = serde_json::from_value(json!({
            "presets": [
                { "id": "mai_anh", "name": "Mai Anh", "gender": "female", "region": "Bắc", "is_default": false },
                { "id": "hai_dang", "name": "Hải Đăng", "gender": "male", "region": "Bắc", "is_default": true }
            ],
            "custom": [{ "id": "giong_1", "name": "Giọng của tôi" }]
        }))
        .unwrap();
        let list = to_voice_list(list);
        assert_eq!(list.default_id.as_deref(), Some("hai_dang"));
        assert_eq!(list.voices[0].id, "giong_1");
        assert!(list.voices[0].custom && !list.voices[1].custom);
    }
}
