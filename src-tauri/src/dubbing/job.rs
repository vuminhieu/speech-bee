//! Lets a long task be cancelled from another thread.

use crate::sidecar::AppChild;
use std::{
    future::Future,
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError},
        Mutex,
    },
    thread,
    time::Duration,
};

/// How often waiting work looks whether it is cancelled.
const CHECK_EVERY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct Job {
    cancelled: AtomicBool,
    /// Set immediately after the final file rename milestone succeeds.
    placed: Mutex<Option<PathBuf>>,
    /// Non-fatal warning raised after the video was placed (for example, sidecar `.srt` could not be written).
    warning: Mutex<Option<String>>,
}

impl Job {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// Records the final path once the video has been placed on disk.
    pub fn mark_placed(&self, path: PathBuf) {
        *self.placed.lock().unwrap_or_else(|e| e.into_inner()) = Some(path);
    }

    /// Returns the placed video path if the rename milestone was already reached.
    pub fn placed(&self) -> Option<PathBuf> {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn note_warning(&self, message: impl Into<String>) {
        *self.warning.lock().unwrap_or_else(|e| e.into_inner()) = Some(message.into());
    }

    pub fn warning(&self) -> Option<String> {
        self.warning.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Fails once the job is cancelled. Call it with `?` wherever the work can stop.
    pub fn check(&self) -> Result<(), String> {
        if self.is_cancelled() {
            return Err("Đã hủy.".into());
        }
        Ok(())
    }

    /// Stops waiting for `work` as soon as the job is cancelled.
    pub async fn unless_cancelled<T>(&self, work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
        let cancelled = async {
            while !self.is_cancelled() {
                tokio::time::sleep(CHECK_EVERY).await;
            }
        };
        tokio::select! {
            biased;
            done = work => done,
            () = cancelled => Err(self.check().unwrap_err()),
        }
    }

    /// Runs a program to its end, or ends it when the job is cancelled. `share` finds the finished fraction in a line
    /// of its output.
    pub fn run(&self, command: &mut Command, share: impl Fn(&str) -> Option<f64> + Send + 'static, on_share: impl Fn(f64)) -> Result<(), String> {
        self.read(command, share, |share| on_share(share.clamp(0.0, 1.0)))?;
        on_share(1.0);
        Ok(())
    }

    /// Like `run`, for programs that tell more than a fraction. `find` makes something of a line of the output.
    /// The error is what the program wrote to the error output first and last:
    /// the first line usually names the cause, and the last one what became of it.
    pub fn read<T: Send + 'static>(
        &self,
        command: &mut Command,
        find: impl Fn(&str) -> Option<T> + Send + 'static,
        mut on_found: impl FnMut(T),
    ) -> Result<(), String> {
        let mut child = AppChild::spawn(command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))?;
        // Both outputs are read all the time, because a program stops when one of them is full.
        let output = lines(child.stdout.take().expect("stdout is piped"));
        let errors = lines(child.stderr.take().expect("stderr is piped"));
        let error = thread::spawn(move || {
            let mut errors = errors.map(|line| line.trim().to_owned()).filter(|line| !line.is_empty());
            let first = errors.next().unwrap_or_default();
            errors.last().map_or(first.clone(), |last| format!("{first} … {last}"))
        });
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            for found in output.filter_map(|line| find(&line)) {
                let _ = sender.send(found);
            }
        });
        loop {
            self.check()?;
            match receiver.recv_timeout(CHECK_EVERY) {
                Ok(found) => on_found(found),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err(error.join().unwrap_or_default());
        }
        Ok(())
    }
}

fn lines(output: impl Read) -> impl Iterator<Item = String> {
    BufReader::new(output).split(b'\n').map_while(Result::ok).map(|line| String::from_utf8_lossy(&line).into_owned())
}
