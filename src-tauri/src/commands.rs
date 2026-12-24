//! Commands the UI can call.

use crate::{
    activity::Activity,
    audio,
    document::{self, Document},
    paths::{audio_cache, DataRoot},
    speech::{self, SpeechProgress},
    stt::{SttEngine, SttModel, Transcript},
    text_chunks,
    tts::{TtsEngine, Voice, VoiceList},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
use tauri::{async_runtime::spawn_blocking, ipc::Channel, AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// Reference clip length the engine works with, in seconds. The small margin
/// absorbs rounding in the waveform selection.
const CLIP_SECONDS: std::ops::RangeInclusive<f64> = 2.95..=8.05;

/// Longest text read in one go: more than three hours of audio, about 1.1 GB.
/// WAV files cannot grow past 4 GB. Keep in step with `src/lib/speech-estimate.ts`.
const MAX_SPEECH_CHARS: usize = 200_000;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    data_folder: PathBuf,
    tts_installed: bool,
    stt_installed: Vec<SttModel>,
}

/// An audio file inside the cache folder that the UI can play.
#[derive(Serialize)]
pub struct Clip {
    path: PathBuf,
    seconds: f64,
    /// Outline of the audio, so that long clips can be drawn without loading them.
    peaks: Vec<f32>,
}

/// How often speech was cancelled. Each reading compares the count with the one
/// it started with, so a late cancel cannot stop a reading started after it.
#[derive(Default)]
pub struct SpeechCancels(AtomicU64);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Speech {
    clip: Clip,
    elapsed_seconds: f64,
}

#[tauri::command]
pub fn app_status(root: State<DataRoot>) -> AppStatus {
    AppStatus {
        data_folder: root.path().to_path_buf(),
        tts_installed: root.engine().is_file(),
        stt_installed: SttModel::ALL.into_iter().filter(|m| m.is_installed(&root)).collect(),
    }
}

#[tauri::command]
pub async fn list_voices(activity: State<'_, Activity>, tts: State<'_, TtsEngine>) -> Result<VoiceList, String> {
    let _busy = activity.begin().await;
    tts.voices().await
}

/// Reads the text part by part. Returns `None` when `cancel_speech` was called meanwhile.
#[tauri::command]
pub async fn synthesize(
    app: AppHandle,
    activity: State<'_, Activity>,
    tts: State<'_, TtsEngine>,
    cancels: State<'_, SpeechCancels>,
    text: String,
    voice: String,
    speed: f32,
    on_progress: Channel<SpeechProgress>,
) -> Result<Option<Speech>, String> {
    let _busy = activity.begin().await;
    let started = Instant::now();
    let cancels_before = cancels.0.load(Ordering::Relaxed);
    if text.trim().chars().count() > MAX_SPEECH_CHARS {
        return Err("Văn bản quá dài để đọc một lần. Hãy chọn một phần rồi đọc.".into());
    }
    let chunks = text_chunks::split(&text);
    if chunks.is_empty() {
        return Err("Văn bản không có chữ nào để đọc.".into());
    }
    let path = new_cache_file(&app)?;
    let (tts, voice) = (&*tts, &voice);
    let summary = speech::read_aloud(
        &chunks,
        &path,
        |part| async move { tts.speak(&part, voice, speed).await },
        || cancels.0.load(Ordering::Relaxed) != cancels_before,
        |progress| {
            let _ = on_progress.send(progress);
        },
    )
    .await?;
    Ok(summary.map(|s| Speech {
        clip: Clip { path, seconds: s.seconds, peaks: s.peaks },
        elapsed_seconds: started.elapsed().as_secs_f64(),
    }))
}

/// Takes effect when the part being read is finished, within a few seconds.
#[tauri::command]
pub fn cancel_speech(cancels: State<SpeechCancels>) {
    cancels.0.fetch_add(1, Ordering::Relaxed);
}

/// Converts any supported file to a WAV the UI can show and the engine can read.
#[tauri::command]
pub async fn prepare_reference(app: AppHandle, path: PathBuf) -> Result<Clip, String> {
    let output = new_cache_file(&app)?;
    blocking(move || {
        let audio = audio::decode(&path)?;
        if audio.seconds() < 3.0 {
            return Err("Tệp mẫu quá ngắn, cần ít nhất 3 giây giọng nói.".into());
        }
        audio::write_wav(&output, &audio.samples, audio.sample_rate)?;
        Ok(Clip { path: output, seconds: audio.seconds(), peaks: speech::shrink(&audio.samples) })
    })
    .await
}

#[tauri::command]
pub async fn clone_voice(
    app: AppHandle,
    activity: State<'_, Activity>,
    tts: State<'_, TtsEngine>,
    name: String,
    clip: PathBuf,
    start: f64,
    end: f64,
) -> Result<Voice, String> {
    let _busy = activity.begin().await;
    let name = name.trim();
    if name.is_empty() {
        return Err("Hãy đặt tên cho giọng.".into());
    }
    if !CLIP_SECONDS.contains(&(end - start)) {
        return Err("Đoạn mẫu cần dài từ 3 đến 8 giây.".into());
    }
    let source = cached(&app, &clip)?;
    let cropped = new_cache_file(&app)?;
    let wav = blocking(move || {
        let audio = audio::decode(&source)?;
        audio::write_wav(&cropped, audio.slice(start, end), audio.sample_rate)?;
        let wav = fs::read(&cropped).map_err(|e| format!("Không đọc được đoạn mẫu: {e}"));
        let _ = fs::remove_file(&cropped);
        wav
    })
    .await?;
    let id = format!("giong_{}", &uuid::Uuid::new_v4().simple().to_string()[..10]);
    tts.clone_voice(&id, name, wav).await
}

#[tauri::command]
pub async fn delete_voice(activity: State<'_, Activity>, tts: State<'_, TtsEngine>, id: String) -> Result<(), String> {
    let _busy = activity.begin().await;
    // The id becomes part of a URL; cloned ids only use these characters.
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err("Mã giọng không hợp lệ.".into());
    }
    tts.delete_voice(&id).await
}

#[tauri::command]
pub async fn transcribe(
    app: AppHandle,
    activity: State<'_, Activity>,
    path: PathBuf,
    model: SttModel,
    on_progress: Channel<f64>,
) -> Result<Transcript, String> {
    let _busy = activity.begin().await;
    blocking(move || {
        app.state::<SttEngine>().transcribe(&app.state::<DataRoot>(), model, &path, |done| {
            let _ = on_progress.send(done);
        })
    })
    .await
}

/// Gets the text out of a Word or plain text file the user opened or dropped.
#[tauri::command]
pub async fn read_document(path: PathBuf) -> Result<Document, String> {
    blocking(move || document::read(&path)).await
}

/// Asks where to save a generated clip. Returns false when cancelled.
#[tauri::command]
pub async fn export_audio(app: AppHandle, clip: PathBuf, file_name: String) -> Result<bool, String> {
    let source = cached(&app, &clip)?;
    blocking(move || save_with_dialog(&app, &file_name, "WAV", "wav", |to| fs::copy(&source, to).map(drop))).await
}

#[tauri::command]
pub async fn export_text(app: AppHandle, text: String, file_name: String) -> Result<bool, String> {
    blocking(move || save_with_dialog(&app, &file_name, "Văn bản", "txt", |to| fs::write(to, &text))).await
}

fn save_with_dialog(app: &AppHandle, file_name: &str, label: &str, extension: &str, write: impl Fn(&Path) -> std::io::Result<()>) -> Result<bool, String> {
    let Some(chosen) = app.dialog().file().set_file_name(file_name).add_filter(label, &[extension]).blocking_save_file() else {
        return Ok(false);
    };
    let chosen = chosen.into_path().map_err(|e| format!("Đường dẫn không hợp lệ: {e}"))?;
    write(&chosen).map_err(|e| format!("Không lưu được tệp: {e}"))?;
    Ok(true)
}

fn new_cache_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = audio_cache(app).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{}.wav", uuid::Uuid::new_v4())))
}

/// Resolves a path from the UI to a file in the cache, ignoring any folder part.
fn cached(app: &AppHandle, clip: &Path) -> Result<PathBuf, String> {
    let name = clip.file_name().ok_or("Tệp âm thanh không hợp lệ.")?;
    let path = audio_cache(app).map_err(|e| e.to_string())?.join(name);
    path.is_file().then_some(path).ok_or_else(|| "Âm thanh này không còn nữa, hãy tạo lại.".into())
}

pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    spawn_blocking(work).await.map_err(|e| format!("Tác vụ dừng đột ngột: {e}"))?
}
