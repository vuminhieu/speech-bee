//! Installs the tools and models for dubbing from inside the app. They are 14 GB, far more than an installer can hold.

use super::computer;
use crate::{
    commands::blocking,
    paths::DataRoot,
    pinned_tools::{Progress, Status, Tools},
};
use serde::Serialize;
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
}

#[tauri::command]
pub async fn dubbing_tools(app: AppHandle) -> Result<DubbingTools, String> {
    blocking(move || {
        let root = app.state::<DataRoot>();
        Ok(DubbingTools { status: TOOLS.status(root.path()), shortcoming: computer::shortcoming() })
    })
    .await
}

/// Returns false when cancelled. What has arrived is kept for the next time.
#[tauri::command]
pub async fn install_dubbing_tools(app: AppHandle, root: State<'_, DataRoot>, installer: State<'_, Installer>, on_progress: Channel<Progress>) -> Result<bool, String> {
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
    TOOLS.install(root.path(), runtime, installer.cancelled.subscribe(), report).await
}

#[tauri::command]
pub fn cancel_dubbing_tools(installer: State<Installer>) {
    installer.cancelled.send_replace(true);
}
