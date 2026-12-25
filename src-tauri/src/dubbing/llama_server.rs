//! The translation model, run by llama.cpp's server as a separate process.

use super::translate::Translator;
use crate::{
    http,
    paths::DataRoot,
    sidecar::{Launch, Sidecar},
};
use reqwest::Client;
use serde_json::{json, Value};
use std::{path::PathBuf, time::Duration};
use tokio::sync::Mutex;

/// Reading 13 GB takes a while when Windows does not have them in memory.
const START_TIMEOUT: Duration = Duration::from_secs(180);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(180);

/// Starts when it is first asked something. It fills most of the graphics card, so stop it when it is no longer needed.
pub struct LlamaServer {
    program: PathBuf,
    model: PathBuf,
    log: PathBuf,
    http: Client,
    running: Mutex<Option<Sidecar>>,
}

impl LlamaServer {
    pub fn new(root: &DataRoot, log: PathBuf) -> Self {
        Self {
            program: root.path().join("engines").join("llama").join("llama-server").with_extension(std::env::consts::EXE_EXTENSION),
            model: root.path().join("models").join("translate").join("Hy-MT3-30B-A3B-IQ2.gguf"),
            log,
            // Never send localhost traffic through a system proxy.
            http: http::client().no_proxy().build().expect("HTTP client"),
            running: Mutex::new(None),
        }
    }

    pub async fn stop(&self) {
        self.running.lock().await.take();
    }

    async fn ensure_running(&self) -> Result<(String, String), String> {
        let mut slot = self.running.lock().await;
        if let Some(running) = slot.as_mut() {
            if running.is_running() {
                return Ok((running.url.clone(), running.key.clone()));
            }
        }
        *slot = None;
        if !self.model.is_file() {
            return Err(format!("Chưa có mô hình dịch tại {}.", self.model.display()));
        }
        let launch = Launch {
            name: "bộ dịch",
            program: &self.program,
            args: &|port| {
                let port = port.to_string();
                // Without `--load-mode none` a second copy of the model stays in RAM.
                // Without `--cache-ram 0` it keeps old prompts, which never come back, in up to 8 GB of RAM.
                let options =
                    ["-c", "6144", "-np", "1", "-t", "6", "--load-mode", "none", "--cache-ram", "0", "--host", "127.0.0.1", "--port", &port];
                ["-m".into(), self.model.clone().into()].into_iter().chain(options.into_iter().map(Into::into)).collect()
            },
            key_variable: "LLAMA_API_KEY",
            log: &self.log,
            timeout: START_TIMEOUT,
        };
        let started = Sidecar::start(&self.http, launch).await?;
        let address = (started.url.clone(), started.key.clone());
        *slot = Some(started);
        Ok(address)
    }
}

impl Translator for LlamaServer {
    async fn ask(&self, prompt: &str, max_tokens: u32) -> Result<String, String> {
        let (url, key) = self.ensure_running().await?;
        let body = json!({
            "messages": [{ "role": "user", "content": prompt }],
            "max_tokens": max_tokens,
            // Values the authors of the model recommend, with a lower temperature for steady wording.
            "temperature": 0.2, "top_p": 0.6, "top_k": 20, "repeat_penalty": 1.05, "seed": 1,
        });
        let request = self.http.post(format!("{url}/v1/chat/completions")).bearer_auth(key).timeout(ANSWER_TIMEOUT).json(&body);
        let response = request.send().await.map_err(|e| format!("Mất kết nối với bộ dịch, hãy thử lại. ({e})"))?;
        let status = response.status();
        let answer: Value = response.json().await.map_err(|e| format!("Bộ dịch trả về dữ liệu không hợp lệ: {e}"))?;
        if !status.is_success() {
            return Err(format!("Bộ dịch báo lỗi {status}: {}", answer["error"]["message"].as_str().unwrap_or_default()));
        }
        answer["choices"][0]["message"]["content"].as_str().map(|text| text.trim().to_owned()).ok_or_else(|| "Bộ dịch không trả lời.".into())
    }
}
