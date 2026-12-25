//! Commands the UI can call.

use super::{
    name_sets::{NameSet, NameSetInput},
    readings::{ReadingDetails, ReadingList},
    settings::Settings,
    transcripts::{SavedTranscript, TranscriptList},
    words::WordList,
    Kind, Store,
};
use crate::{commands::blocking, pronunciation::WordInput};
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

#[tauri::command]
pub async fn list_words(app: AppHandle) -> Result<WordList, String> {
    blocking(move || Ok(app.state::<Store>().word_list())).await
}

/// Returns the new list.
#[tauri::command]
pub async fn save_word(app: AppHandle, word: WordInput) -> Result<WordList, String> {
    blocking(move || {
        let store = app.state::<Store>();
        store.save_word(word)?;
        Ok(store.word_list())
    })
    .await
}

/// Returns the new list. Words of the app stay in it, as they came with it.
#[tauri::command]
pub async fn delete_word(app: AppHandle, id: String) -> Result<WordList, String> {
    blocking(move || {
        let store = app.state::<Store>();
        store.delete_word(&id)?;
        Ok(store.word_list())
    })
    .await
}

#[tauri::command]
pub async fn list_name_sets(app: AppHandle) -> Result<Vec<NameSet>, String> {
    blocking(move || app.state::<Store>().name_sets()).await
}

/// Takes the place of the one with the same name and language. Returns the new list.
#[tauri::command]
pub async fn save_name_set(app: AppHandle, set: NameSetInput) -> Result<Vec<NameSet>, String> {
    blocking(move || {
        let store = app.state::<Store>();
        store.save_name_set(set)?;
        store.name_sets()
    })
    .await
}

/// Returns the new list.
#[tauri::command]
pub async fn delete_name_set(app: AppHandle, id: String) -> Result<Vec<NameSet>, String> {
    blocking(move || {
        let store = app.state::<Store>();
        store.delete_name_set(&id)?;
        store.name_sets()
    })
    .await
}

/// Leaves alone what is `None`.
#[tauri::command]
pub async fn mark_voice(app: AppHandle, id: String, favorite: Option<bool>, hidden: Option<bool>) -> Result<(), String> {
    blocking(move || app.state::<Store>().mark_voice(&id, favorite, hidden)).await
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    blocking(move || app.state::<Store>().save_settings(settings)).await
}
