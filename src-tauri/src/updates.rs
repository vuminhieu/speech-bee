//! Commands of the update screen: new versions of the app, and the engine and models that go with it.

use crate::{
    app_log,
    activity::Activity,
    ai_components::{self, ComponentStatus, InstallProgress},
    commands::blocking,
    dubbing::library::Library,
    paths::DataRoot,
    stt::SttEngine,
    tts::TtsEngine,
};
use serde::Serialize;
use std::{
    sync::atomic::{AtomicI32, Ordering},
    time::Duration,
};
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};
use tokio::sync::{Mutex, Notify};

#[derive(Default)]
pub struct Updates {
    /// The newest version found, and its installer once downloaded.
    app: Mutex<Option<(Update, Option<Vec<u8>>)>>,
    cancel: Notify,
}

#[derive(Serialize)]
pub struct AppUpdate {
    version: String,
    notes: String,
}

#[tauri::command]
pub async fn ai_component_status(app: AppHandle, activity: State<'_, Activity>) -> Result<Vec<ComponentStatus>, String> {
    let _busy = activity.begin().await;
    blocking(move || Ok(ai_components::status(&app.state::<DataRoot>()))).await
}

/// Downloads and installs the engine and models this version needs. Returns false when cancelled.
#[tauri::command]
pub async fn install_ai_components(
    root: State<'_, DataRoot>,
    activity: State<'_, Activity>,
    tts: State<'_, TtsEngine>,
    stt: State<'_, SttEngine>,
    updates: State<'_, Updates>,
    library: State<'_, Library>,
    on_progress: Channel<InstallProgress>,
) -> Result<bool, String> {
    // It would wait for an hour or more, and everything else in the app behind it.
    let refuse_while_dubbing = || match library.is_running() {
        true => Err("Đang lồng tiếng video. Hãy cài khi việc đó xong hoặc đã dừng.".to_owned()),
        false => Ok(()),
    };
    refuse_while_dubbing()?;
    let last_percent = AtomicI32::new(-1);
    let report = |progress: InstallProgress| {
        if let InstallProgress::Download { share } = progress {
            // Chunks arrive far more often than the screen can show.
            let percent = (share * 100.0) as i32;
            if last_percent.swap(percent, Ordering::Relaxed) == percent {
                return;
            }
        }
        let _ = on_progress.send(progress);
    };
    let prepared = tokio::select! {
        prepared = ai_components::prepare(&root, &report) => prepared?,
        () = updates.cancel.notified() => return Ok(false),
    };
    if let Some(prepared) = prepared {
        refuse_while_dubbing()?;
        report(InstallProgress::Apply);
        // It would keep the engine busy for as long as a translation waits for the user.
        library.stop_ahead();
        let _paused = activity.pause().await;
        prepared.apply(&root, &tts, &stt).await?;
    }
    Ok(true)
}

#[tauri::command]
pub async fn check_app_update(app: AppHandle, updates: State<'_, Updates>) -> Result<Option<AppUpdate>, String> {
    let updater = app.updater_builder().timeout(Duration::from_secs(20)).build().map_err(|e| e.to_string())?;
    let found = updater.check().await.map_err(|e| match e {
        Error::ReleaseNotFound => "Không tìm thấy thông tin phát hành trên GitHub.".to_owned(),
        Error::Reqwest(_) => "Không kết nối được tới GitHub, hãy kiểm tra mạng.".to_owned(),
        other => format!("Không kiểm tra được bản mới: {other}"),
    })?;
    let mut slot = updates.app.lock().await;
    // Keep an installer that is already downloaded.
    let current = slot.take().filter(|(known, _)| found.as_ref().is_some_and(|new| new.version == known.version));
    *slot = current.or(found.map(|update| (update, None)));
    Ok(slot.as_ref().map(|(update, _)| AppUpdate { version: update.version.clone(), notes: update.body.clone().unwrap_or_default() }))
}

/// Downloads the new version and checks its signature. Returns false when cancelled.
#[tauri::command]
pub async fn download_app_update(updates: State<'_, Updates>, on_progress: Channel<f64>) -> Result<bool, String> {
    let mut slot = updates.app.lock().await;
    let (update, installer) = slot.as_mut().ok_or("Hãy kiểm tra bản mới trước.")?;
    if installer.is_none() {
        let mut received = 0;
        let on_chunk = |bytes: usize, total: Option<u64>| {
            received += bytes;
            if let Some(total) = total {
                let _ = on_progress.send(received as f64 / total as f64);
            }
        };
        let bytes = tokio::select! {
            bytes = update.download(on_chunk, || {}) => bytes.map_err(|e| match e {
                Error::Reqwest(_) | Error::Network(_) => "Không tải được bản mới, hãy kiểm tra mạng.".to_owned(),
                other => format!("Bản tải về không hợp lệ nên không được cài: {other}"),
            })?,
            () = updates.cancel.notified() => return Ok(false),
        };
        *installer = Some(bytes);
    }
    Ok(true)
}

/// Starts the installer, which closes the app and opens the new version.
#[tauri::command]
pub async fn install_app_update(activity: State<'_, Activity>, library: State<'_, Library>, tts: State<'_, TtsEngine>, updates: State<'_, Updates>) -> Result<(), String> {
    library.stop_ahead();
    let _paused = activity.try_pause().ok_or("Hãy đợi việc đọc, tạo giọng hoặc chép lời xong rồi cập nhật.")?;
    let slot = updates.app.lock().await;
    let Some((update, Some(installer))) = slot.as_ref() else {
        return Err("Hãy tải bản mới trước.".into());
    };
    // The installer replaces files next to the engine.
    tts.stop().await;
    // The updater ends the app without the usual way out.
    app_log::close();
    update.install(installer).map_err(|e| {
        app_log::note("update", &e.to_string());
        format!("Không mở được bộ cài: {e}")
    })
}

/// Stops a download. What has arrived of the engine and models is kept for the next time.
#[tauri::command]
pub fn cancel_download(updates: State<Updates>) {
    updates.cancel.notify_waiters();
}
