//! Text-to-speech through the VieNeu engine, which runs as a separate local
//! process so that a crash there cannot take the app down.

use crate::{
    http,
    paths::DataRoot,
    sidecar::{Launch, Sidecar},
};
use reqwest::{multipart, Client, RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use serde_json::{
    json,
    value::{to_raw_value, RawValue},
    Value,
};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::Mutex;

const START_TIMEOUT: Duration = Duration::from_secs(30);
/// The engine unloads its model after this many idle seconds to free RAM.
const IDLE_UNLOAD_SECONDS: &str = "600";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voice {
    pub id: String,
    pub name: String,
    /// What the engine calls it, when the user gave it another name.
    pub original_name: Option<String>,
    /// "male" or "female"; unknown for cloned voices.
    gender: Option<String>,
    /// "Bắc", "Trung" or "Nam"; unknown for cloned voices.
    region: Option<String>,
    /// "tu_nhien", "tin_tuc" or "doc_truyen"; unknown for cloned voices.
    style: Option<String>,
    /// Made by the user.
    pub custom: bool,
    pub favorite: bool,
    pub hidden: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceList {
    pub voices: Vec<Voice>,
    default_id: Option<String>,
}

#[derive(Deserialize)]
struct EngineVoice {
    id: String,
    name: String,
    gender: Option<String>,
    region: Option<String>,
    style: Option<String>,
    #[serde(default)]
    is_default: bool,
}

#[derive(Deserialize)]
pub(crate) struct EngineVoices {
    presets: Vec<EngineVoice>,
    custom: Vec<EngineVoice>,
}

pub struct TtsEngine {
    root: DataRoot,
    log: PathBuf,
    http: Client,
    running: Mutex<Option<Sidecar>>,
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
        self.request_speech(json!({ "voice": voice, "input": text, "speed": speed, "response_format": "wav" })).await
    }

    /// Reads one line of a dubbed video, always with the same expression. `emotion` is a word of the engine. Returns WAV bytes.
    pub async fn read_steadily(&self, text: &str, voice: &str, emotion: Option<&str>) -> Result<Vec<u8>, String> {
        let mut request = json!({
            "voice": voice, "input": text, "speed": 1.0, "response_format": "wav",
            // Chosen by ear for the channel's voice.
            "temperature": 0.68, "top_k": 22, "top_p": 0.92, "repetition_penalty": 1.12, "seed": 7,
            // Cloned voices are otherwise read four times to keep the best one, which takes five times as long.
            "clone_candidates": 1,
        });
        if let Some(emotion) = emotion {
            request["emotion"] = emotion.into();
        }
        self.request_speech(request).await
    }

    async fn request_speech(&self, body: Value) -> Result<Vec<u8>, String> {
        let (url, key) = self.ensure_running().await?;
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

    /// Whether the user made it.
    pub fn is_own(&self, id: &str) -> Result<bool, String> {
        check_voice_id(id)?;
        Ok(self.voice_file(id).is_file())
    }

    /// The engine keeps a file here for each voice the user made.
    pub fn own_voices(&self) -> PathBuf {
        self.root.path().join("engines").join("vieneu").join("voices")
    }

    fn voice_file(&self, id: &str) -> PathBuf {
        self.own_voices().join(format!("{id}.json"))
    }

    /// The engine has no command for it, but looks into the files of cloned voices whenever it lists them.
    pub fn rename_voice(&self, id: &str, name: &str) -> Result<(), String> {
        check_voice_id(id)?;
        rename_voice_file(&self.voice_file(id), name)
    }

    pub async fn delete_voice(&self, id: &str) -> Result<(), String> {
        check_voice_id(id)?;
        let (url, key) = self.ensure_running().await?;
        send(self.http.delete(format!("{url}/v1/voices/{id}")).bearer_auth(key)).await.map(drop)
    }

    /// Starts the engine if needed and returns its address and key.
    async fn ensure_running(&self) -> Result<(String, String), String> {
        let mut slot = self.running.lock().await;
        if let Some(running) = slot.as_mut() {
            if running.is_running() {
                return Ok((running.url.clone(), running.key.clone()));
            }
        }
        *slot = None;
        let engine = self.root.engine();
        let home = engine.parent().expect("engine has a folder").as_os_str();
        let launch = Launch {
            name: "bộ đọc giọng nói",
            program: &engine,
            args: &|port| {
                let port = port.to_string();
                let options = ["serve", "--host", "127.0.0.1", "--port", &port, "--idle-timeout", IDLE_UNLOAD_SECONDS, "--home"];
                options.into_iter().map(Into::into).chain([home.to_owned()]).collect()
            },
            key_variable: "VIENEU_API_KEY",
            log: &self.log,
            timeout: START_TIMEOUT,
        };
        let started = Sidecar::start(&self.http, launch).await?;
        let address = (started.url.clone(), started.key.clone());
        *slot = Some(started);
        Ok(address)
    }
}

fn to_voice(v: EngineVoice, custom: bool) -> Voice {
    Voice { id: v.id, name: v.name, original_name: None, gender: v.gender, region: v.region, style: v.style, custom, favorite: false, hidden: false }
}

pub(crate) fn to_voice_list(list: EngineVoices) -> VoiceList {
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

/// The id becomes part of a URL and of a file name; cloned ids only use these characters.
pub(crate) fn check_voice_id(id: &str) -> Result<(), String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err("Mã giọng không hợp lệ.".into());
    }
    Ok(())
}

/// Everything but the name is written back letter by letter: other numbers would be another voice.
fn rename_voice_file(file: &Path, name: &str) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("Không đổi được tên giọng: {e}");
    let saved = fs::read_to_string(file).map_err(|e| failed(&e))?;
    let mut voice: BTreeMap<String, Box<RawValue>> = serde_json::from_str(&saved).map_err(|e| failed(&e))?;
    voice.insert("name".into(), to_raw_value(name).map_err(|e| failed(&e))?);
    let contents = serde_json::to_vec(&voice).map_err(|e| failed(&e))?;
    write_voice_file(file, &contents).map_err(|e| failed(&e))
}

/// Either the whole file is written or the one before stays as it was.
pub(crate) fn write_voice_file(file: &Path, contents: &[u8]) -> std::io::Result<()> {
    let new = file.with_extension("json.new");
    let write = || {
        let mut out = fs::File::create(&new)?;
        out.write_all(contents)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&new, file)
    };
    write().inspect_err(|_| {
        let _ = fs::remove_file(&new);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpStream, path::Path};
    use tauri::async_runtime::block_on;

    #[test]
    fn renaming_a_voice_changes_nothing_else() {
        let file = std::env::temp_dir().join(format!("speech-bee-{}.json", uuid::Uuid::new_v4()));
        fs::write(&file, r#"{"format": 1, "name": "Cũ", "speaker_emb": [0.10000000149011612, -3.4e-7, 1e0], "new_field": {"a": null}}"#).unwrap();
        rename_voice_file(&file, "Tên “mới”").unwrap();
        let text = fs::read_to_string(&file).unwrap();
        let voice: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(voice["name"] == "Tên “mới”" && voice["format"] == 1 && voice["new_field"]["a"].is_null());
        assert!(text.contains("[0.10000000149011612, -3.4e-7, 1e0]"), "{text}");
        fs::write(&file, "{").unwrap();
        assert!(rename_voice_file(&file, "x").is_err() && fs::read_to_string(&file).unwrap() == "{");
        fs::remove_file(&file).unwrap();
        assert!(rename_voice_file(&file, "x").is_err() && !file.exists());
        assert!(check_voice_id("../a").is_err() && check_voice_id("giong_1-a").is_ok());
    }

    #[test]
    fn a_missing_engine_is_named_in_the_error() {
        let home = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        let engine = TtsEngine::new(DataRoot::at(&home), home.join("engine.log"));
        let error = block_on(engine.voices()).err().unwrap();
        assert_eq!(error, format!("Không tìm thấy bộ đọc giọng nói tại {}.", DataRoot::at(&home).engine().display()));
    }

    #[test]
    #[ignore = "needs the downloaded engine"]
    fn engine_starts_answers_and_stops() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let log = std::env::temp_dir().join(format!("speech-bee-{}.log", uuid::Uuid::new_v4()));
        let engine = TtsEngine::new(DataRoot::at(home), log.clone());
        let listening = |url: &str| TcpStream::connect(url.trim_start_matches("http://")).is_ok();
        block_on(async {
            assert!(!engine.voices().await.unwrap().voices.is_empty());
            let url = engine.running.lock().await.as_ref().unwrap().url.clone();
            assert!(listening(&url));
            engine.stop().await;
            assert!(!listening(&url));
            // Asking again starts it again.
            assert!(!engine.voices().await.unwrap().voices.is_empty());
        });
        engine.shutdown();
        std::fs::remove_file(log).unwrap();
    }

    /// Runs `ask` against a server that answers once, and returns the JSON it was sent.
    #[cfg(windows)]
    fn request_of(ask: impl AsyncFnOnce(&TtsEngine) -> Result<Vec<u8>, String>) -> Value {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            loop {
                let mut buffer = [0; 4096];
                let read = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                let body = text.split_once("\r\n\r\n").and_then(|(_, body)| serde_json::from_str::<Value>(body).ok());
                if let Some(body) = body {
                    assert!(text.starts_with("POST /v1/audio/speech ") && text.to_lowercase().contains("authorization: bearer key"));
                    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nRIFF").unwrap();
                    return body;
                }
            }
        });
        let engine = TtsEngine::new(DataRoot::at(Path::new("unused")), PathBuf::new());
        block_on(async {
            *engine.running.lock().await = Some(Sidecar::pretend(url));
            assert_eq!(ask(&engine).await.unwrap(), b"RIFF");
        });
        server.join().unwrap()
    }

    #[test]
    #[cfg(windows)]
    fn reading_aloud_sends_the_same_request_as_before() {
        let request = request_of(async |engine| engine.speak("Xin chào.", "mai_anh", 1.5).await);
        assert_eq!(request, json!({ "voice": "mai_anh", "input": "Xin chào.", "speed": 1.5, "response_format": "wav" }));
    }

    #[test]
    #[cfg(windows)]
    fn cloned_voices_are_read_once() {
        let request = request_of(async |engine| engine.read_steadily("Xin chào.", "giong_kenh_cu", None).await);
        assert_eq!((&request["clone_candidates"], &request["voice"], &request["input"]), (&json!(1), &json!("giong_kenh_cu"), &json!("Xin chào.")));
        assert!(request.get("emotion").is_none(), "without one it sounds as it always did");
        let request = request_of(async |engine| engine.read_steadily("Xin chào.", "giong_kenh_cu", Some("vui")).await);
        assert_eq!((&request["emotion"], &request["seed"]), (&json!("vui"), &json!(7)));
    }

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
