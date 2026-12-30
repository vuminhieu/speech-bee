//! The translation model, run by llama.cpp's server as a separate process.

use super::{computer, translate::Translator};
use crate::{
    app_log,
    http,
    paths::DataRoot,
    sidecar::{Launch, Sidecar, StartError},
};
use reqwest::Client;
use serde_json::{json, Value};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::Mutex;

const GIB: u64 = 1 << 30;
/// Reading 13 GB takes a while when Windows does not have them in memory.
const START_TIMEOUT: Duration = Duration::from_secs(180);
const CARD_ANSWER_TIMEOUT: Duration = Duration::from_secs(180);
/// Long answers on CPU take a couple of minutes.
const PROCESSOR_ANSWER_TIMEOUT: Duration = Duration::from_secs(600);
/// Measured CPU inference uses about 12.7 GB of RAM; require headroom before switching.
const PROCESSOR_FREE_RAM: u64 = 14 * GIB;
/// Kept constant for GPU runs so NVIDIA behaviour never changes.
const CARD_THREADS: usize = 6;
const MIN_PROCESSOR_THREADS: usize = 2;
const MAX_PROCESSOR_THREADS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement {
    Card,
    Processor,
}

impl Placement {
    fn answer_timeout(self) -> Duration {
        match self {
            Self::Card => CARD_ANSWER_TIMEOUT,
            Self::Processor => PROCESSOR_ANSWER_TIMEOUT,
        }
    }
}

/// What went wrong while starting or querying the translator process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    /// The process exited before `/health` answered.
    ExitedOnStart,
    /// The process handling this request exited before completing it.
    ExitedWhileAnswering,
    /// Missing model or binary, spawn failure, or `/health` timed out while still running.
    StartOther,
    /// The app called `stop()` while the request was in flight.
    StoppedByApp,
    /// The request timed out or the server returned an error while still running.
    ServerErrorWhileRunning,
    /// The request was cancelled.
    #[cfg(test)]
    Cancelled,
}

struct State {
    placement: Placement,
    /// Identifies each started process so an in-flight request knows whether the same one is still active.
    generation: u64,
    sidecar: Option<Sidecar>,
}

impl Default for State {
    fn default() -> Self {
        Self { placement: Placement::Card, generation: 0, sidecar: None }
    }
}

struct Target {
    url: String,
    key: String,
    placement: Placement,
    generation: u64,
}

enum AskError {
    Transport { message: String, is_timeout: bool },
    Response(String),
}

/// Half of the machine's logical threads, clamped to 2..=6, for CPU inference.
fn processor_threads(logical_cpus: usize) -> usize {
    (logical_cpus / 2).clamp(MIN_PROCESSOR_THREADS, MAX_PROCESSOR_THREADS)
}

/// CLI arguments after `-m <model>`. `Card` always uses `-t 6` regardless of `threads`.
fn options(placement: Placement, port: u16, threads: usize) -> Vec<String> {
    let threads = match placement {
        Placement::Card => CARD_THREADS,
        Placement::Processor => threads,
    };
    let threads = threads.to_string();
    let port = port.to_string();
    // Without `--load-mode none` a second copy of the model stays in RAM.
    // Without `--cache-ram 0` it keeps old prompts, which never come back, in up to 8 GB of RAM.
    let mut args: Vec<String> =
        ["-c", "6144", "-np", "1", "-t", &threads, "--load-mode", "none", "--cache-ram", "0", "--host", "127.0.0.1", "--port", &port]
            .into_iter()
            .map(str::to_owned)
            .collect();
    if placement == Placement::Processor {
        args.extend(["-dev".to_owned(), "none".to_owned()]);
    }
    args
}

/// Uses a separate log file on CPU so a failed GPU run's log is not overwritten.
fn log_path(base: &Path, placement: Placement) -> PathBuf {
    match placement {
        Placement::Card => base.to_path_buf(),
        Placement::Processor => {
            let stem = base.file_stem().unwrap_or_default().to_string_lossy();
            let name = match base.extension() {
                Some(ext) => format!("{stem}-cpu.{}", ext.to_string_lossy()),
                None => format!("{stem}-cpu"),
            };
            base.with_file_name(name)
        }
    }
}

/// Whether a failure in `placement` should fall back to `Placement::Processor` and retry once.
fn should_fallback(placement: Placement, failure: Failure, already_retried: bool) -> bool {
    placement == Placement::Card && !already_retried && matches!(failure, Failure::ExitedOnStart | Failure::ExitedWhileAnswering)
}

fn check_processor_ram(available: Option<u64>) -> Result<(), String> {
    if let Some(free) = available.filter(|&free| free < PROCESSOR_FREE_RAM) {
        let gb = free as f64 / GIB as f64;
        return Err(format!(
            "Bộ dịch không chạy được trên card đồ họa và máy chỉ còn {gb:.1} GB RAM trống (cần ít nhất 14 GB để chạy bằng CPU). Hãy đóng bớt ứng dụng khác rồi thử lại."
        ));
    }
    Ok(())
}

fn note_fallback(reason: &str) {
    app_log::note("translator", &format!("falling back to CPU ({reason})"));
}

async fn classify_in_flight_failure(state: &mut State, generation: u64) -> Failure {
    let Some(sidecar) = state.sidecar.as_mut().filter(|_| state.generation == generation) else {
        return Failure::StoppedByApp;
    };
    if !sidecar.is_running() {
        return Failure::ExitedWhileAnswering;
    }
    // Give the OS a brief moment in case the socket closed just ahead of process teardown.
    tokio::time::sleep(Duration::from_millis(50)).await;
    if !sidecar.is_running() {
        Failure::ExitedWhileAnswering
    } else {
        Failure::ServerErrorWhileRunning
    }
}

/// Starts when it is first asked something. It fills most of the graphics card, so stop it when it is no longer needed.
pub struct LlamaServer {
    program: PathBuf,
    model: PathBuf,
    log: PathBuf,
    http: Client,
    running: Mutex<State>,
}

impl LlamaServer {
    pub fn new(root: &DataRoot, log: PathBuf) -> Self {
        Self {
            program: root.path().join("engines").join("llama").join("llama-server").with_extension(std::env::consts::EXE_EXTENSION),
            model: root.path().join("models").join("translate").join("Hy-MT3-30B-A3B-IQ2.gguf"),
            log,
            // Never send localhost traffic through a system proxy.
            http: http::client().no_proxy().build().expect("HTTP client"),
            running: Mutex::new(State::default()),
        }
    }

    pub async fn stop(&self) {
        let mut state = self.running.lock().await;
        state.sidecar.take();
        state.placement = Placement::Card;
    }

    async fn start_sidecar(&self, placement: Placement) -> Result<Sidecar, StartError> {
        let log = log_path(&self.log, placement);
        let threads = processor_threads(std::thread::available_parallelism().map(usize::from).unwrap_or(CARD_THREADS));
        let launch = Launch {
            name: "bộ dịch",
            program: &self.program,
            args: &|port| -> Vec<OsString> {
                ["-m".into(), self.model.clone().into()].into_iter().chain(options(placement, port, threads).into_iter().map(Into::into)).collect()
            },
            key_variable: "LLAMA_API_KEY",
            log: &log,
            timeout: START_TIMEOUT,
        };
        Sidecar::start_checked(&self.http, launch).await
    }

    async fn start_locked(&self, state: &mut State, already_retried: bool) -> Result<Target, String> {
        if !self.model.is_file() {
            return Err(format!("Chưa có mô hình dịch tại {}.", self.model.display()));
        }
        loop {
            let placement = state.placement;
            if placement == Placement::Processor {
                check_processor_ram(computer::available_memory())?;
            }
            match self.start_sidecar(placement).await {
                Ok(started) => {
                    state.generation += 1;
                    let target = Target { url: started.url.clone(), key: started.key.clone(), placement, generation: state.generation };
                    state.sidecar = Some(started);
                    return Ok(target);
                }
                Err(error) => {
                    let failure = match error {
                        StartError::Exited(_) => Failure::ExitedOnStart,
                        StartError::TimedOut(_) | StartError::Other(_) => Failure::StartOther,
                    };
                    let message = error.into_message();
                    if should_fallback(placement, failure, already_retried) {
                        // `Sidecar::start_checked` has already dropped and reaped the exited process.
                        state.placement = Placement::Processor;
                        note_fallback(&message);
                    } else {
                        return Err(message);
                    }
                }
            }
        }
    }

    async fn ensure_running(&self) -> Result<Target, String> {
        let mut state = self.running.lock().await;
        if let Some(running) = state.sidecar.as_mut() {
            if running.is_running() {
                return Ok(Target { url: running.url.clone(), key: running.key.clone(), placement: state.placement, generation: state.generation });
            }
            // Wait until the exited process is completely reaped before checking free RAM.
            drop(state.sidecar.take());
            if should_fallback(state.placement, Failure::ExitedWhileAnswering, false) {
                state.placement = Placement::Processor;
                note_fallback("process exited between requests");
            }
        }
        self.start_locked(&mut state, false).await
    }

    async fn ask_once(&self, target: &Target, prompt: &str, max_tokens: u32) -> Result<String, AskError> {
        let body = json!({
            "messages": [{ "role": "user", "content": prompt }],
            "max_tokens": max_tokens,
            // Values the authors of the model recommend, with a lower temperature for steady wording.
            "temperature": 0.2, "top_p": 0.6, "top_k": 20, "repeat_penalty": 1.05, "seed": 1,
        });
        let request = self
            .http
            .post(format!("{}/v1/chat/completions", target.url))
            .bearer_auth(&target.key)
            .timeout(target.placement.answer_timeout())
            .json(&body);
        let response = request.send().await.map_err(|e| AskError::Transport {
            is_timeout: e.is_timeout(),
            message: format!("Mất kết nối với bộ dịch, hãy thử lại. ({e})"),
        })?;
        let status = response.status();
        let answer: Value = response.json().await.map_err(|e| AskError::Transport {
            is_timeout: e.is_timeout(),
            message: format!("Bộ dịch trả về dữ liệu không hợp lệ: {e}"),
        })?;
        if !status.is_success() {
            return Err(AskError::Response(format!("Bộ dịch báo lỗi {status}: {}", answer["error"]["message"].as_str().unwrap_or_default())));
        }
        answer["choices"][0]["message"]["content"]
            .as_str()
            .map(|text| text.trim().to_owned())
            .ok_or_else(|| AskError::Response("Bộ dịch không trả lời.".into()))
    }
}

impl Translator for LlamaServer {
    async fn ask(&self, prompt: &str, max_tokens: u32) -> Result<String, String> {
        let mut target = self.ensure_running().await?;
        let mut retried = false;
        loop {
            match self.ask_once(&target, prompt, max_tokens).await {
                Ok(answer) => return Ok(answer),
                Err(AskError::Response(error)) => return Err(error),
                Err(AskError::Transport { message, is_timeout }) => {
                    if is_timeout || retried || target.placement != Placement::Card {
                        return Err(message);
                    }
                    let mut state = self.running.lock().await;
                    let failure = classify_in_flight_failure(&mut state, target.generation).await;
                    if !should_fallback(target.placement, failure, retried) {
                        return Err(message);
                    }
                    // Wait until the old process is completely gone before checking free RAM.
                    drop(state.sidecar.take());
                    state.placement = Placement::Processor;
                    note_fallback(&message);
                    retried = true;
                    target = self.start_locked(&mut state, true).await?;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::async_runtime::block_on;

    #[test]
    fn card_options_match_the_existing_ones_on_every_machine() {
        for threads in [2, 4, 6] {
            assert_eq!(
                options(Placement::Card, 8080, threads).join(" "),
                "-c 6144 -np 1 -t 6 --load-mode none --cache-ram 0 --host 127.0.0.1 --port 8080"
            );
        }
    }

    #[test]
    fn processor_options_disable_gpu_and_use_given_threads() {
        assert_eq!(
            options(Placement::Processor, 9090, 4).join(" "),
            "-c 6144 -np 1 -t 4 --load-mode none --cache-ram 0 --host 127.0.0.1 --port 9090 -dev none"
        );
    }

    #[test]
    fn processor_threads_use_half_logical_cores_clamped_to_two_through_six() {
        assert_eq!(processor_threads(1), 2);
        assert_eq!(processor_threads(2), 2);
        assert_eq!(processor_threads(4), 2);
        assert_eq!(processor_threads(8), 4);
        assert_eq!(processor_threads(12), 6);
        assert_eq!(processor_threads(32), 6);
    }

    #[test]
    fn fallback_only_happens_once_for_card_process_exit() {
        assert!(should_fallback(Placement::Card, Failure::ExitedOnStart, false));
        assert!(should_fallback(Placement::Card, Failure::ExitedWhileAnswering, false));

        // Never retry a second time, and never fall back once already on CPU.
        assert!(!should_fallback(Placement::Card, Failure::ExitedOnStart, true));
        assert!(!should_fallback(Placement::Card, Failure::ExitedWhileAnswering, true));
        assert!(!should_fallback(Placement::Processor, Failure::ExitedOnStart, false));
        assert!(!should_fallback(Placement::Processor, Failure::ExitedWhileAnswering, false));

        // Never fall back for missing files, timeouts, app stop, live server errors, or cancellation.
        for failure in [Failure::StartOther, Failure::StoppedByApp, Failure::ServerErrorWhileRunning, Failure::Cancelled] {
            assert!(!should_fallback(Placement::Card, failure, false), "{failure:?}");
        }
    }

    #[test]
    fn processor_log_path_keeps_card_log_separate() {
        let base = Path::new("logs/translator.log");
        assert_eq!(log_path(base, Placement::Card), PathBuf::from("logs/translator.log"));
        assert_eq!(log_path(base, Placement::Processor), PathBuf::from("logs/translator-cpu.log"));
        assert_eq!(log_path(Path::new("logs/translator"), Placement::Processor), PathBuf::from("logs/translator-cpu"));
    }

    #[test]
    fn processor_ram_check_requires_14_gib_when_known() {
        assert!(check_processor_ram(None).is_ok());
        assert!(check_processor_ram(Some(14 * GIB)).is_ok());
        assert!(check_processor_ram(Some(16 * GIB)).is_ok());
        let error = check_processor_ram(Some(10 * GIB)).unwrap_err();
        assert!(error.contains("14 GB") && error.contains("đóng bớt ứng dụng"), "{error}");
    }

    #[test]
    fn timeouts_match_each_placement() {
        assert_eq!(Placement::Card.answer_timeout(), Duration::from_secs(180));
        assert_eq!(Placement::Processor.answer_timeout(), Duration::from_secs(600));
    }

    #[test]
    fn empty_or_replaced_slot_is_treated_as_stopped_by_app() {
        let mut empty = State { placement: Placement::Card, generation: 1, sidecar: None };
        assert_eq!(block_on(classify_in_flight_failure(&mut empty, 1)), Failure::StoppedByApp);

        #[cfg(windows)]
        {
            let mut running = State { placement: Placement::Card, generation: 2, sidecar: Some(Sidecar::pretend("http://127.0.0.1:1".into())) };
            assert_eq!(block_on(classify_in_flight_failure(&mut running, 1)), Failure::StoppedByApp);
            assert_eq!(block_on(classify_in_flight_failure(&mut running, 2)), Failure::ServerErrorWhileRunning);
        }

        let root = DataRoot::at(Path::new("."));
        let server = LlamaServer::new(&root, PathBuf::from("translator.log"));
        block_on(async {
            {
                let mut state = server.running.lock().await;
                state.placement = Placement::Processor;
            }
            server.stop().await;
            let state = server.running.lock().await;
            assert_eq!(state.placement, Placement::Card);
            assert!(state.sidecar.is_none());
        });
    }
}
