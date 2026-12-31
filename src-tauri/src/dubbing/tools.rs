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

static FFMPEG: LazyLock<Tools> = LazyLock::new(|| TOOLS.only("ffmpeg"));

/// Fails unless the pinned ffmpeg is there: an older one stays on the computer until the new one is installed, and must not open videos.
pub fn check_ffmpeg(root: &DataRoot) -> Result<(), String> {
    if FFMPEG.status(root.path()).missing.is_empty() {
        return Ok(());
    }
    Err("Chưa tải bộ xử lý video bản mới. Hãy tải trong màn VietSub và Thuyết Minh rồi thử lại.".into())
}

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
pub mod tests {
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

    /// A folder for tools with programs in the place of ffmpeg that do not run. Removed when dropped.
    pub struct RootWithFfmpeg(std::path::PathBuf);

    impl RootWithFfmpeg {
        /// `from` is the checksum of the archive it was unpacked from.
        fn new(from: Option<&str>) -> Self {
            let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
            let place = folder.join("engines/ffmpeg");
            std::fs::create_dir_all(&place).unwrap();
            for name in ["ffmpeg.exe", "ffprobe.exe"] {
                std::fs::write(place.join(name), "").unwrap();
            }
            if let Some(from) = from {
                std::fs::write(place.join(".unpacked-from"), from).unwrap();
            }
            Self(folder)
        }

        /// As version 0.17.0 of the app left it: ffmpeg 8.0.1.
        pub fn older() -> Self {
            Self::new(Some("467cde100a47ed4b03a897988aeb4a296890c1e2b2d2864204657d002bc5fb90"))
        }

        pub fn pinned() -> Self {
            let list: serde_json::Value = serde_json::from_str(include_str!("../../../dubbing-components.json")).unwrap();
            let ffmpeg = list.as_array().unwrap().iter().find(|component| component["id"] == "ffmpeg").unwrap();
            Self::new(ffmpeg["files"][0]["sha256"].as_str())
        }

        pub fn data(&self) -> DataRoot {
            DataRoot::at(&self.0)
        }
    }

    impl Drop for RootWithFfmpeg {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn only_the_pinned_ffmpeg_is_accepted() {
        assert_eq!(check_ffmpeg(&RootWithFfmpeg::pinned().data()), Ok(()));
        assert!(check_ffmpeg(&RootWithFfmpeg::older().data()).is_err());
        assert!(check_ffmpeg(&RootWithFfmpeg::new(None).data()).is_err());
        assert!(check_ffmpeg(&DataRoot::at(std::path::Path::new("nowhere"))).is_err());
        let half = RootWithFfmpeg::pinned();
        std::fs::remove_file(half.0.join("engines/ffmpeg/ffprobe.exe")).unwrap();
        assert!(check_ffmpeg(&half.data()).is_err());
    }
}
