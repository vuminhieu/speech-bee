//! Notes in `logs/app.log` what went wrong, because a closed app leaves no other trace. It stays on this computer.
//! Whatever fails here is ignored: the log must never be the reason that the app stops.

use std::{
    fs::{self, OpenOptions},
    io::Write,
    panic,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

const MAX_BYTES: u64 = 1_000_000;
const MAX_CHARS: usize = 2_000;
const STARTED: &str = "started";
const CLOSED: &str = "closed";

static LOG: OnceLock<PathBuf> = OnceLock::new();

/// Called once, before anything that can fail.
pub fn start(logs: &Path) {
    let path = logs.join("app.log");
    begin(&path);
    if LOG.set(path).is_err() {
        return;
    }
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        note("panic", &info.to_string());
        usual(info);
    }));
}

pub fn close() {
    note(CLOSED, "");
}

pub fn note(kind: &str, message: &str) {
    if let Some(path) = LOG.get() {
        write(path, kind, message);
    }
}

/// An error in the page.
#[tauri::command]
pub fn log_page_error(message: String) {
    note("page", &message);
}

fn begin(path: &Path) {
    // A crash inside one of the native libraries ends the app at once, so only the next start can tell.
    let cut_off = fs::read_to_string(path).is_ok_and(|text| text.lines().last().is_some_and(|line| kind_of(line) != Some(CLOSED)));
    if fs::metadata(path).is_ok_and(|file| file.len() > MAX_BYTES) {
        let _ = fs::rename(path, path.with_file_name("app.old.log"));
    }
    if cut_off {
        write(path, "cut-off", "the last run ended without closing: a crash, the task manager or a shutdown");
    }
    write(path, STARTED, env!("CARGO_PKG_VERSION"));
}

fn kind_of(line: &str) -> Option<&str> {
    line.split(' ').nth(1)
}

/// One line for each: time, kind, message.
fn write(path: &Path, kind: &str, message: &str) {
    let now = OffsetDateTime::now_utc().replace_nanosecond(0).ok().and_then(|now| now.format(&Rfc3339).ok()).unwrap_or_default();
    let message: String = message.lines().collect::<Vec<_>>().join(" | ").chars().take(MAX_CHARS).collect();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(format!("{now} {kind} {message}\n").as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(path: &Path) -> Vec<String> {
        fs::read_to_string(path).unwrap().lines().map(|line| kind_of(line).unwrap().to_owned()).collect()
    }

    fn with_log(work: impl FnOnce(&Path)) {
        let folder = std::env::temp_dir().join(format!("speech-bee-log-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        work(&folder.join("app.log"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_run_that_did_not_close_is_noticed_by_the_next_one() {
        with_log(|path| {
            begin(path);
            write(path, CLOSED, "");
            begin(path);
            assert_eq!(kinds(path), [STARTED, CLOSED, STARTED]);
            begin(path);
            assert_eq!(kinds(path)[3..], ["cut-off", STARTED]);
        });
    }

    #[test]
    fn a_message_is_one_short_line() {
        with_log(|path| {
            write(path, "page", &format!("đầu\nsau {}", "ư".repeat(5_000)));
            let text = fs::read_to_string(path).unwrap();
            assert!(text.lines().count() == 1 && text.contains(" page đầu | sau ư") && text.chars().count() < 2_100);
        });
    }

    #[test]
    fn a_long_log_starts_anew_and_is_kept_once() {
        with_log(|path| {
            fs::write(path, "2026-01-01T00:00:00Z page x\n".repeat(40_000)).unwrap();
            begin(path);
            assert_eq!(kinds(path), ["cut-off", STARTED]);
            assert!(path.with_file_name("app.old.log").is_file());
        });
    }

    #[test]
    fn a_log_that_cannot_be_written_is_no_problem() {
        begin(Path::new("Z:\\no\\such\\folder\\app.log"));
    }
}
