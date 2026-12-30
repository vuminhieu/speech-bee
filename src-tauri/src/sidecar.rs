//! Programs that run next to the app. They end with it, even when it crashes.

use reqwest::Client;
use std::{
    ffi::OsString,
    fs::File,
    net::TcpListener,
    ops::{Deref, DerefMut},
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// A child process without a window, killed when this is dropped.
pub struct AppChild {
    child: Child,
    /// Closing this handle, even when the app crashes, ends the process.
    #[cfg(windows)]
    _job: win32job::Job,
}

impl AppChild {
    pub fn spawn(command: &mut Command) -> Result<Self, String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        #[allow(unused_mut)]
        let mut child = command.spawn().map_err(|e| e.to_string())?;
        #[cfg(windows)]
        let job = match kill_with_app(&child) {
            Ok(job) => job,
            Err(e) => {
                let _ = child.kill();
                return Err(e.to_string());
            }
        };
        Ok(Self {
            child,
            #[cfg(windows)]
            _job: job,
        })
    }
}

impl Deref for AppChild {
    type Target = Child;
    fn deref(&self) -> &Child {
        &self.child
    }
}

impl DerefMut for AppChild {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.child
    }
}

impl Drop for AppChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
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

/// How to start a program that answers over HTTP, on this computer only.
pub struct Launch<'a> {
    /// What messages call it, in lower case: "bộ đọc giọng nói".
    pub name: &'a str,
    pub program: &'a Path,
    /// Arguments that make it listen on 127.0.0.1 and the given port.
    pub args: &'a (dyn Fn(u16) -> Vec<OsString> + Sync),
    /// Environment variable for the access key. Not an argument, because process lists show those.
    pub key_variable: &'a str,
    /// Receives everything the program prints.
    pub log: &'a Path,
    /// How long it may take until `/health` answers.
    pub timeout: Duration,
}

/// Why starting a sidecar failed, so callers can tell a crashed process from a timeout or missing file.
#[derive(Debug)]
pub enum StartError {
    /// The process started and exited before `/health` answered.
    Exited(String),
    /// The process stayed alive but did not answer `/health` before the timeout.
    TimedOut(String),
    /// Could not be started (missing binary, log creation failure, spawn error, etc.).
    Other(String),
}

impl StartError {
    pub fn into_message(self) -> String {
        match self {
            Self::Exited(message) | Self::TimedOut(message) | Self::Other(message) => message,
        }
    }
}

pub struct Sidecar {
    child: AppChild,
    pub url: String,
    pub key: String,
}

impl Sidecar {
    /// Starts the program and waits until it is ready.
    pub async fn start(http: &Client, launch: Launch<'_>) -> Result<Self, String> {
        Self::start_checked(http, launch).await.map_err(StartError::into_message)
    }

    /// Like `start`, but tells callers whether the process exited before becoming ready.
    pub async fn start_checked(http: &Client, launch: Launch<'_>) -> Result<Self, StartError> {
        let Launch { name, program, log, .. } = launch;
        if !program.is_file() {
            return Err(StartError::Other(format!("Không tìm thấy {name} tại {}.", program.display())));
        }
        let failed = |e: String| StartError::Other(format!("Không chạy được {name}: {e}"));
        let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| failed(e.to_string()))?.port();
        let key = uuid::Uuid::new_v4().simple().to_string();
        let output = File::create(log).map_err(|e| failed(e.to_string()))?;
        let mut command = Command::new(program);
        command
            .args((launch.args)(port))
            .env(launch.key_variable, &key)
            .stdin(Stdio::null())
            .stdout(output.try_clone().map_err(|e| failed(e.to_string()))?)
            .stderr(output);
        let child = AppChild::spawn(&mut command).map_err(failed)?;
        let mut started = Self { child, url: format!("http://127.0.0.1:{port}"), key };

        let message = || format!("Không khởi động được {name}. Xem chi tiết trong {}.", log.display());
        let deadline = Instant::now() + launch.timeout;
        while Instant::now() < deadline {
            if !started.is_running() {
                return Err(StartError::Exited(message()));
            }
            let health = http.get(format!("{}/health", started.url)).timeout(Duration::from_secs(1)).send().await;
            if health.is_ok_and(|r| r.status().is_success()) {
                return Ok(started);
            }
            if !started.is_running() {
                return Err(StartError::Exited(message()));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        if !started.is_running() {
            Err(StartError::Exited(message()))
        } else {
            Err(StartError::TimedOut(message()))
        }
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Lets a test answer at `url` itself. The program behind it only waits.
    #[cfg(all(test, windows))]
    pub fn pretend(url: String) -> Self {
        let child = AppChild::spawn(Command::new("cmd").args(["/C", "pause"]).stdin(Stdio::piped()).stdout(Stdio::null())).unwrap();
        Self { child, url, key: "key".into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::async_runtime::block_on;

    #[test]
    fn a_program_that_exits_at_once_is_reported_quickly() {
        let log = std::env::temp_dir().join(format!("speech-bee-{}.log", uuid::Uuid::new_v4()));
        let http = crate::http::client().no_proxy().build().unwrap();
        let started = Instant::now();
        // This test program only lists its tests and exits.
        let launch = Launch {
            name: "chương trình thử",
            program: &std::env::current_exe().unwrap(),
            args: &|_| vec!["--list".into()],
            key_variable: "TEST_KEY",
            log: &log,
            timeout: Duration::from_secs(30),
        };
        let error = block_on(Sidecar::start(&http, launch)).err().unwrap();
        assert!(started.elapsed() < Duration::from_secs(2), "{:?}", started.elapsed());
        assert!(error.contains("chương trình thử") && error.contains(&log.display().to_string()), "{error}");
        assert!(std::fs::read_to_string(&log).unwrap().contains("a_program_that_exits_at_once"));
        std::fs::remove_file(log).unwrap();
    }

    #[test]
    fn start_checked_distinguishes_exit_timeout_and_missing_file() {
        let http = crate::http::client().no_proxy().build().unwrap();
        let log = std::env::temp_dir().join(format!("speech-bee-{}.log", uuid::Uuid::new_v4()));

        // Exits right away -> StartError::Exited.
        let exited = block_on(Sidecar::start_checked(
            &http,
            Launch {
                name: "chương trình thử",
                program: &std::env::current_exe().unwrap(),
                args: &|_| vec!["--list".into()],
                key_variable: "TEST_KEY",
                log: &log,
                timeout: Duration::from_secs(10),
            },
        ));
        assert!(matches!(exited, Err(StartError::Exited(_))));

        // Missing binary -> StartError::Other.
        let missing = block_on(Sidecar::start_checked(
            &http,
            Launch {
                name: "chương trình thử",
                program: Path::new("Z:\\no\\such\\program.exe"),
                args: &|_| Vec::new(),
                key_variable: "TEST_KEY",
                log: &log,
                timeout: Duration::from_secs(10),
            },
        ));
        assert!(matches!(missing, Err(StartError::Other(_))));

        // Stays alive without answering /health -> StartError::TimedOut.
        #[cfg(windows)]
        {
            let ping = Path::new(r"C:\Windows\System32\PING.EXE");
            let timed_out = block_on(Sidecar::start_checked(
                &http,
                Launch {
                    name: "chương trình thử",
                    program: ping,
                    args: &|_| vec!["-n".into(), "10".into(), "127.0.0.1".into()],
                    key_variable: "TEST_KEY",
                    log: &log,
                    timeout: Duration::from_millis(250),
                },
            ));
            assert!(matches!(timed_out, Err(StartError::TimedOut(_))));
        }

        let _ = std::fs::remove_file(log);
    }
}
