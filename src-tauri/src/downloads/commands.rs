//! Commands of the download screen.

use super::{
    link::{links_in, Link},
    list::{Download, Downloads, AT_ONCE},
    progress::Progress,
    yt_dlp::YtDlp,
};
use crate::{
    commands::{blocking, explore},
    dubbing::{
        exports::{to_recycle_bin, Deleted, FinishedVideo},
        library::Library,
    },
    paths::DataRoot,
};
use serde::Serialize;
use std::{cell::Cell, fs, path::PathBuf, sync::Arc};
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// A download as the screen shows it.
#[derive(Serialize)]
pub struct Shown {
    #[serde(flatten)]
    download: Download,
    /// Size of its files. `None` before the end and when they are gone.
    bytes: Option<u64>,
}

impl From<Download> for Shown {
    fn from(download: Download) -> Self {
        let size = |file: &PathBuf| fs::metadata(file).map_or(0, |file| file.len());
        let bytes = download.file().is_some().then(|| download.files.iter().map(size).sum());
        Self { download, bytes }
    }
}

#[derive(Serialize)]
pub struct Overview {
    /// Where new videos go.
    folder: PathBuf,
    downloads: Vec<Shown>,
}

#[derive(Serialize)]
pub struct Tools {
    missing: Vec<String>,
    /// Of yt-dlp.
    version: Option<String>,
}

#[derive(Serialize)]
pub struct AddedLinks {
    downloads: Vec<Shown>,
    /// IDs that have to be started.
    start: Vec<String>,
    known: usize,
    /// The links that cannot be downloaded, and why.
    refused: Vec<Refused>,
}

#[derive(Serialize)]
struct Refused {
    link: String,
    reason: String,
}

fn shown(downloads: &Downloads) -> Vec<Shown> {
    downloads.all().into_iter().map(Shown::from).collect()
}

#[tauri::command]
pub async fn download_tools(app: AppHandle) -> Result<Tools, String> {
    blocking(move || {
        let tools = YtDlp::in_root(&app.state::<DataRoot>());
        let missing = tools.missing();
        let version = if missing.is_empty() { Some(tools.version()?) } else { None };
        Ok(Tools { missing, version })
    })
    .await
}

/// Installs the newest yt-dlp and returns its version. The sites change often, and an old one stops working then.
#[tauri::command]
pub async fn update_download_tools(app: AppHandle, downloads: State<'_, Downloads>) -> Result<String, String> {
    // Downloads that are started meanwhile wait for these places.
    let _all = downloads.places.try_acquire_many(AT_ONCE).map_err(|_| "Đang tải video. Hãy đợi xong rồi cập nhật.")?;
    blocking(move || {
        let tools = YtDlp::in_root(&app.state::<DataRoot>());
        tools.update()?;
        tools.version()
    })
    .await
}

#[tauri::command]
pub async fn list_downloads(app: AppHandle) -> Result<Overview, String> {
    blocking(move || {
        let downloads = app.state::<Downloads>();
        Ok(Overview { folder: downloads.folder(), downloads: shown(&downloads) })
    })
    .await
}

/// Returns `None` when the user closes the dialog.
#[tauri::command]
pub async fn choose_download_folder(app: AppHandle) -> Result<Option<PathBuf>, String> {
    blocking(move || {
        let downloads = app.state::<Downloads>();
        let mut dialog = app.dialog().file().set_title("Chọn nơi lưu video").set_directory(downloads.folder());
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        let Some(chosen) = dialog.blocking_pick_folder() else { return Ok(None) };
        let folder = chosen.into_path().map_err(|e| format!("Đường dẫn không hợp lệ: {e}"))?;
        downloads.change_folder(folder.clone())?;
        Ok(Some(folder))
    })
    .await
}

/// Puts every link in `text` on the list. Nothing is downloaded yet.
#[tauri::command]
pub async fn add_downloads(app: AppHandle, text: String) -> Result<AddedLinks, String> {
    blocking(move || {
        let (mut links, mut refused) = (Vec::new(), Vec::new());
        for link in links_in(&text) {
            match Link::parse(link) {
                Ok(link) => links.push(link),
                Err(reason) => refused.push(Refused { link: link.to_owned(), reason }),
            }
        }
        if links.is_empty() && refused.is_empty() {
            return Err("Không thấy link nào. Hãy dán link video YouTube hoặc bài viết X.".into());
        }
        let downloads = app.state::<Downloads>();
        let added = downloads.add(links)?;
        Ok(AddedLinks { downloads: shown(&downloads), start: added.start, known: added.known, refused })
    })
    .await
}

/// Downloads a video of the list, as soon as there is a place for it, and returns what became of it:
/// it has files, an error, or neither when it was stopped.
#[tauri::command]
pub async fn run_download(app: AppHandle, downloads: State<'_, Downloads>, id: String, on_progress: Channel<Progress>) -> Result<Shown, String> {
    // Before any waiting, so that it can be stopped from the start.
    let running = downloads.begin(&id)?;
    let job = Arc::clone(&running.job);
    let place = job.unless_cancelled(async { downloads.places.acquire().await.map_err(|e| e.to_string()) }).await;
    if place.is_err() {
        return downloads.get(&id).map(Shown::from);
    }
    blocking(move || {
        let downloads = app.state::<Downloads>();
        let download = downloads.get(&id)?;
        downloads.update(&id, |download| (download.error, download.error_detail, download.files) = (None, None, Vec::new()))?;
        let _ = on_progress.send(Progress::reading());
        let is_named = Cell::new(false);
        let result = YtDlp::in_root(&app.state::<DataRoot>()).download(&download.url, &download.folder, &download.parts(), &job, |progress| {
            if !is_named.replace(true) {
                // A post with several videos goes by the name of the first one.
                let _ = downloads.update(&id, |download| download.info.clone_from(&progress.info));
            }
            let _ = on_progress.send(progress);
        });
        downloads.update(&id, |download| match result {
            Ok(files) => download.finish(files),
            Err(_) if job.is_cancelled() => {}
            Err(e) => (download.error, download.error_detail) = (Some(e.message), e.detail),
        })?;
        downloads.get(&id).map(Shown::from)
    })
    .await
}

/// Takes effect within a second.
#[tauri::command]
pub fn stop_download(downloads: State<Downloads>, id: String) {
    downloads.stop(&id);
}

/// Finished videos stay on the disk.
#[tauri::command]
pub async fn remove_download(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || app.state::<Downloads>().remove(&id)).await
}

/// The files of a finished download, and which of them can be deleted.
#[tauri::command]
pub async fn downloaded_videos(app: AppHandle, id: String) -> Result<Vec<FinishedVideo>, String> {
    blocking(move || Ok(app.state::<Downloads>().get(&id)?.videos(&app.state::<Library>().projects))).await
}

/// Moves the videos to the recycle bin and takes them off the list.
#[tauri::command]
pub async fn delete_download(app: AppHandle, id: String) -> Result<Deleted, String> {
    blocking(move || app.state::<Downloads>().delete_videos(&id, &app.state::<Library>().projects, to_recycle_bin)).await
}

/// Opens the folder of a finished video with the file selected.
#[tauri::command]
pub async fn show_download(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || explore(&finished(&app, &id)?, "/select,")).await
}

/// Opens a finished video in the player of this computer.
#[tauri::command]
pub async fn play_download(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || explore(&finished(&app, &id)?, "")).await
}

/// The window names videos by their ID only, so it cannot open just any file.
fn finished(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    let download = app.state::<Downloads>().get(id)?;
    download.file().map(Into::into).ok_or_else(|| "Không còn tệp video này nữa. Có thể tệp đã bị xóa hoặc chuyển đi.".into())
}
