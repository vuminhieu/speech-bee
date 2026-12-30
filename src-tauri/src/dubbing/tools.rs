//! Installs the tools and models for dubbing from inside the app. They are 14 GB, far more than an installer can hold.

use super::{computer, project::Language};
use crate::{
    commands::blocking,
    paths::DataRoot,
    pinned_tools::{Progress, Status, Tools},
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        LazyLock,
    },
    time::Instant,
};
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tokio::sync::{watch, Mutex};

pub static TOOLS: LazyLock<Tools> = LazyLock::new(|| Tools::new(include_str!("../../../dubbing-components.json")));

/// What Chinese videos need on top. Kept apart, so that nobody has to download it for English ones.
pub static CHINESE_TOOLS: LazyLock<Tools> = LazyLock::new(|| Tools::new(include_str!("../../../dubbing-chinese-components.json")));

/// What Japanese videos need on top.
pub static JAPANESE_TOOLS: LazyLock<Tools> = LazyLock::new(|| Tools::new(include_str!("../../../dubbing-japanese-components.json")));

/// The part of the Chinese ones that reads subtitles in the picture, which other videos can have too.
pub static SCREEN_TOOLS: LazyLock<Tools> = LazyLock::new(|| CHINESE_TOOLS.only("screen-text"));

/// What the user can install at once.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolSet {
    /// What every dubbing needs.
    English,
    Chinese,
    Japanese,
    ScreenText,
}

impl ToolSet {
    fn tools(self) -> &'static Tools {
        match self {
            Self::English => &TOOLS,
            Self::Chinese => &CHINESE_TOOLS,
            Self::Japanese => &JAPANESE_TOOLS,
            Self::ScreenText => &SCREEN_TOOLS,
        }
    }
}

/// Fails when the models for this language are not all there, or those for subtitles `in_video`.
pub fn check_models(root: &DataRoot, language: Language, in_video: bool) -> Result<(), String> {
    let tools = match language {
        Language::English => None,
        Language::Chinese => Some(&CHINESE_TOOLS),
        Language::Japanese => Some(&JAPANESE_TOOLS),
    };
    if tools.is_some_and(|tools| !tools.status(root.path()).missing.is_empty()) {
        return Err(format!("Chưa tải mô hình cho video {}. Hãy tải trong màn VietSub và Thuyết Minh rồi thử lại.", language.label()));
    }
    if in_video { check_reader(root) } else { Ok(()) }
}

/// Fails when the models for subtitles in the picture are not there.
pub fn check_reader(root: &DataRoot) -> Result<(), String> {
    if SCREEN_TOOLS.status(root.path()).missing.is_empty() {
        return Ok(());
    }
    Err("Chưa tải mô hình đọc phụ đề trong video. Hãy tải trong màn VietSub và Thuyết Minh rồi thử lại.".into())
}

const REPORT_EVERY_MS: u64 = 500;

pub struct Installer {
    /// Held while installing.
    busy: Mutex<()>,
    cancelled: watch::Sender<bool>,
}

impl Default for Installer {
    fn default() -> Self {
        Self { busy: Mutex::default(), cancelled: watch::Sender::new(false) }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DubbingTools {
    #[serde(flatten)]
    status: Status,
    /// Why dubbing may not work well on this computer.
    shortcoming: Option<String>,
    /// True when the best GPU has less than 11 GiB VRAM, so translation takes longer.
    translates_slowly: bool,
}

#[tauri::command]
pub async fn dubbing_tools(app: AppHandle, set: ToolSet) -> Result<DubbingTools, String> {
    blocking(move || {
        let root = app.state::<DataRoot>();
        Ok(DubbingTools {
            status: set.tools().status(root.path()),
            shortcoming: computer::shortcoming(),
            translates_slowly: computer::translates_slowly(),
        })
    })
    .await
}

/// Returns false when cancelled. What has arrived is kept for the next time.
#[tauri::command]
pub async fn install_dubbing_tools(app: AppHandle, root: State<'_, DataRoot>, installer: State<'_, Installer>, set: ToolSet, on_progress: Channel<Progress>) -> Result<bool, String> {
    let _busy = installer.busy.try_lock().map_err(|_| "Phần lồng tiếng đang được cài rồi.")?;
    installer.cancelled.send_replace(false);
    let program = tauri::process::current_binary(&app.env()).map_err(|e| e.to_string())?;
    let runtime = program.parent().ok_or("Không rõ ứng dụng đang nằm ở đâu.")?;
    let started = Instant::now();
    let next = AtomicU64::new(0);
    let report = |progress: Progress| {
        // Chunks arrive far more often than the screen can show.
        let now = started.elapsed().as_millis() as u64;
        if now >= next.load(Ordering::Relaxed) || progress.done_bytes == progress.total_bytes {
            next.store(now + REPORT_EVERY_MS, Ordering::Relaxed);
            let _ = on_progress.send(progress);
        }
    };
    // With its own: what this one does not know would be deleted.
    let all: [&Tools; 3] = [&TOOLS, &CHINESE_TOOLS, &JAPANESE_TOOLS];
    set.tools().install(&all, root.path(), runtime, installer.cancelled.subscribe(), report).await
}

#[tauri::command]
pub fn cancel_dubbing_tools(installer: State<Installer>) {
    installer.cancelled.send_replace(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_models_are_noticed_for_their_language_only() {
        let root = DataRoot::at(std::path::Path::new("nowhere"));
        assert!(check_models(&root, Language::English, false).is_ok());
        assert!(check_models(&root, Language::Chinese, false).unwrap_err().contains("tiếng Trung"));
        assert!(check_models(&root, Language::Japanese, false).unwrap_err().contains("tiếng Nhật"));
        assert!(check_models(&root, Language::English, true).unwrap_err().contains("phụ đề"));
        assert_eq!(SCREEN_TOOLS.status(root.path()).missing.len(), 2);
    }
}
