//! Commands the UI can call.

use super::{
    readings::{ReadingDetails, ReadingList},
    transcripts::{SavedTranscript, TranscriptList},
    Kind, Store,
};
use crate::commands::blocking;
use tauri::{AppHandle, Manager};

#[tauri::command]
pub async fn list_readings(app: AppHandle, limit: u32) -> Result<ReadingList, String> {
    blocking(move || Ok(app.state::<Store>().readings(limit))).await
}

#[tauri::command]
pub async fn open_reading(app: AppHandle, id: String) -> Result<ReadingDetails, String> {
    blocking(move || app.state::<Store>().reading(&id)).await
}

/// Can be undone with `restore_readings` until `purge_readings` or the next start.
#[tauri::command]
pub async fn delete_readings(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || app.state::<Store>().mark_deleted(Kind::Reading, &ids)).await
}

#[tauri::command]
pub async fn restore_readings(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || app.state::<Store>().restore(Kind::Reading, &ids)).await
}

/// Returns how many could not be deleted yet, because a file is in use.
#[tauri::command]
pub async fn purge_readings(app: AppHandle, ids: Vec<String>) -> Result<usize, String> {
    blocking(move || app.state::<Store>().purge(Kind::Reading, &ids)).await
}

#[tauri::command]
pub async fn list_transcripts(app: AppHandle, limit: u32) -> Result<TranscriptList, String> {
    blocking(move || Ok(app.state::<Store>().transcripts(limit))).await
}

#[tauri::command]
pub async fn open_transcript(app: AppHandle, id: String) -> Result<SavedTranscript, String> {
    blocking(move || app.state::<Store>().transcript(&id)).await
}

/// Can be undone with `restore_transcripts` until `purge_transcripts` or the next start.
#[tauri::command]
pub async fn delete_transcripts(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || app.state::<Store>().mark_deleted(Kind::Transcript, &ids)).await
}

#[tauri::command]
pub async fn restore_transcripts(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || app.state::<Store>().restore(Kind::Transcript, &ids)).await
}

/// Returns how many could not be deleted yet, because a file is in use.
#[tauri::command]
pub async fn purge_transcripts(app: AppHandle, ids: Vec<String>) -> Result<usize, String> {
    blocking(move || app.state::<Store>().purge(Kind::Transcript, &ids)).await
}

#[tauri::command]
pub async fn rename_reading(app: AppHandle, id: String, name: String) -> Result<(), String> {
    blocking(move || app.state::<Store>().rename(Kind::Reading, &id, &name)).await
}

#[tauri::command]
pub async fn rename_transcript(app: AppHandle, id: String, name: String) -> Result<(), String> {
    blocking(move || app.state::<Store>().rename(Kind::Transcript, &id, &name)).await
}

#[tauri::command]
pub async fn change_transcript(app: AppHandle, id: String, index: usize, text: String) -> Result<(), String> {
    blocking(move || app.state::<Store>().change_transcript(&id, index, &text)).await
}
