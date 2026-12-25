//! Commands the UI can call.

use crate::{
    activity::Activity,
    audio,
    document::{self, Document},
    paths::{audio_cache, DataRoot},
    pronunciation::{checked_spoken, marked, Words},
    saved::{
        checked_name,
        readings::{NewReading, Reading},
        transcripts::SavedTranscript,
        Store,
    },
    speech::{self, SpeechProgress},
    stt::{SttEngine, SttModel},
    text_chunks::{self, Chunk},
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
    pub path: PathBuf,
    pub seconds: f64,
    /// Outline of the audio, so that long clips can be drawn without loading them.
    pub peaks: Vec<f32>,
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
    /// Only for readings that were to be saved.
    reading: Option<Reading>,
    /// Why it will be gone when the app closes.
    not_saved: Option<String>,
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
pub async fn list_voices(app: AppHandle, activity: State<'_, Activity>, tts: State<'_, TtsEngine>) -> Result<VoiceList, String> {
    let _busy = activity.begin().await;
    let list = tts.voices().await?;
    blocking(move || Ok(app.state::<Store>().with_voice_choices(list))).await
}

/// Reads the text part by part, and saves the result when `save_as` has the name of the voice. Returns `None` when `cancel_speech` was called meanwhile.
#[tauri::command]
pub async fn synthesize(
    app: AppHandle,
    activity: State<'_, Activity>,
    tts: State<'_, TtsEngine>,
    cancels: State<'_, SpeechCancels>,
    text: String,
    voice: String,
    speed: f64,
    save_as: Option<String>,
    on_progress: Channel<SpeechProgress>,
) -> Result<Option<Speech>, String> {
    let _busy = activity.begin().await;
    let started = Instant::now();
    let cancels_before = cancels.0.load(Ordering::Relaxed);
    if text.trim().chars().count() > MAX_SPEECH_CHARS {
        return Err("Văn bản quá dài để đọc một lần. Hãy chọn một phần rồi đọc.".into());
    }
    let chunks = parts_to_read(&text, &words_now(&app).await?);
    if chunks.is_empty() {
        return Err("Văn bản không có chữ nào để đọc.".into());
    }
    let path = new_cache_file(&app)?;
    let (tts, voice_id) = (&*tts, &voice);
    let summary = speech::read_aloud(
        &chunks,
        &path,
        |part| async move { tts.speak(&part, voice_id, speed as f32).await },
        || cancels.0.load(Ordering::Relaxed) != cancels_before,
        |progress| {
            let _ = on_progress.send(progress);
        },
    )
    .await?;
    let Some(summary) = summary else {
        return Ok(None);
    };
    let clip = Clip { path, seconds: summary.seconds, peaks: summary.peaks };
    let elapsed_seconds = started.elapsed().as_secs_f64();
    let new = save_as.map(|voice_name| NewReading {
        text,
        voice_id: voice,
        voice_name,
        speed,
        seconds: clip.seconds,
        elapsed_seconds,
        peaks: clip.peaks.clone(),
    });
    blocking(move || Ok(Some(finish_speech(&app.state::<Store>(), clip, elapsed_seconds, new)))).await
}

/// Words are replaced after the text was cut: a cut goes through spaces, also those between the marks of English words.
fn parts_to_read(text: &str, words: &Words) -> Vec<Chunk> {
    let spoken = |chunk: Chunk| Chunk { text: words.spoken_form(&chunk.text), ..chunk };
    text_chunks::split(text).into_iter().map(spoken).collect()
}

/// How words are to be read, as the user has it at this moment.
pub async fn words_now(app: &AppHandle) -> Result<Words, String> {
    let app = app.clone();
    blocking(move || Ok(app.state::<Store>().words())).await
}

/// Reads one word in a sentence, because some are read differently alone. The table is left out: this is for comparing
/// a new way to read a word with the word as it is.
#[tauri::command]
pub async fn preview_word(app: AppHandle, activity: State<'_, Activity>, tts: State<'_, TtsEngine>, voice: String, text: String, english: bool) -> Result<Clip, String> {
    let _busy = activity.begin().await;
    let sentence = format!("Tôi đang nói về {} với bạn.", marked(&checked_spoken(&text)?, english));
    let wav = tts.speak(&sentence, &voice, 1.0).await?;
    let path = new_cache_file(&app)?;
    blocking(move || keep_clip(path, &wav)).await
}

pub fn keep_clip(path: PathBuf, wav: &[u8]) -> Result<Clip, String> {
    fs::write(&path, wav).map_err(|e| format!("Không lưu được âm thanh: {e}"))?;
    let audio = audio::decode(&path)?;
    Ok(Clip { seconds: audio.seconds(), peaks: speech::shrink(&audio.samples), path })
}

fn finish_speech(store: &Store, mut clip: Clip, elapsed_seconds: f64, save: Option<NewReading>) -> Speech {
    let Some(new) = save else {
        return Speech { clip, elapsed_seconds, reading: None, not_saved: None };
    };
    let (reading, not_saved) = store.keep_reading(&new, &clip.path);
    clip.path = reading.path.clone();
    Speech { clip, elapsed_seconds, reading: Some(reading), not_saved }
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
    let voice = tts.clone_voice(&id, name, wav).await?;
    keep_own_voice(&app, tts.own_voices(), id).await;
    Ok(voice)
}

/// The voice itself is fine when this fails, and the next start tries again.
async fn keep_own_voice(app: &AppHandle, folder: PathBuf, id: String) {
    let app = app.clone();
    let _ = blocking(move || app.state::<Store>().keep_own_voice(&folder, &id)).await;
}

/// Without a name, a voice of the engine gets its own one back.
#[tauri::command]
pub async fn rename_voice(app: AppHandle, activity: State<'_, Activity>, tts: State<'_, TtsEngine>, id: String, name: String) -> Result<(), String> {
    let _busy = activity.begin().await;
    let name = checked_name(&name)?;
    if tts.is_own(&id)? {
        tts.rename_voice(&id, &name.ok_or("Hãy đặt tên cho giọng.")?)?;
        keep_own_voice(&app, tts.own_voices(), id).await;
        return Ok(());
    }
    blocking(move || app.state::<Store>().name_voice(&id, name.as_deref())).await
}

#[tauri::command]
pub async fn delete_voice(app: AppHandle, activity: State<'_, Activity>, tts: State<'_, TtsEngine>, id: String) -> Result<(), String> {
    let _busy = activity.begin().await;
    tts.delete_voice(&id).await?;
    // The voice is gone either way. A row left behind belongs to nothing.
    let _ = blocking(move || app.state::<Store>().forget_voice(&id)).await;
    Ok(())
}

/// A new transcript.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcribed {
    #[serde(flatten)]
    saved: SavedTranscript,
    /// Why it will be gone when the app closes.
    not_saved: Option<String>,
}

#[tauri::command]
pub async fn transcribe(
    app: AppHandle,
    activity: State<'_, Activity>,
    path: PathBuf,
    model: SttModel,
    on_progress: Channel<f64>,
) -> Result<Transcribed, String> {
    let _busy = activity.begin().await;
    blocking(move || {
        let transcript = app.state::<SttEngine>().transcribe(&app.state::<DataRoot>(), model, &path, |done| {
            let _ = on_progress.send(done);
        })?;
        let kept = app.state::<Store>().keep_transcript(&path, model, &transcript);
        let not_saved = kept.as_ref().err().cloned();
        let (id, created_at) = kept.unwrap_or_default();
        Ok(Transcribed { saved: SavedTranscript { id, created_at, name: None, path, model, source_exists: true, transcript }, not_saved })
    })
    .await
}

/// Gets the text out of a Word or plain text file the user opened or dropped.
#[tauri::command]
pub async fn read_document(path: PathBuf) -> Result<Document, String> {
    blocking(move || document::read(&path)).await
}

/// Asks where to save a generated clip, saved in the app or not. Returns false when cancelled.
#[tauri::command]
pub async fn export_audio(app: AppHandle, clip: PathBuf, file_name: String) -> Result<bool, String> {
    let source = clip_in(&[app.state::<Store>().sounds(), audio_cache(&app).map_err(|e| e.to_string())?], &clip)?;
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

pub fn new_cache_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = audio_cache(app).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{}.wav", uuid::Uuid::new_v4())))
}

fn cached(app: &AppHandle, clip: &Path) -> Result<PathBuf, String> {
    clip_in(&[audio_cache(app).map_err(|e| e.to_string())?], clip)
}

/// Resolves a path from the UI to a file in one of the folders, ignoring any folder part.
pub fn clip_in(folders: &[PathBuf], clip: &Path) -> Result<PathBuf, String> {
    let name = clip.file_name().ok_or("Tệp âm thanh không hợp lệ.")?;
    let found = folders.iter().map(|folder| folder.join(name)).find(|path| path.is_file());
    found.ok_or_else(|| "Âm thanh này không còn nữa, hãy tạo lại.".into())
}

pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    spawn_blocking(work).await.map_err(|e| format!("Tác vụ dừng đột ngột: {e}"))?
}

/// Shows a file in Explorer: selected in its folder with the option `/select,`, or opened in its own program without one.
pub fn explore(file: &Path, option: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer reads its arguments in its own way; file names cannot contain quotes.
        let shown = std::process::Command::new("explorer").raw_arg(format!("{option}\"{}\"", file.display())).spawn();
        shown.map_err(|e| format!("Không mở được {}: {e}", file.display()))?;
    }
    #[cfg(not(windows))]
    let _ = (file, option);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_texts_are_cut_before_words_are_replaced() {
        let words = Words::default();
        // Every place a cut could fall on has one of the words with spaces in its reading.
        let text = "GPT-4o ".repeat(400);
        let parts = parts_to_read(&text, &words);
        assert!(parts.len() > 1);
        for part in &parts {
            assert_eq!(part.text.matches("<en>").count(), part.text.matches("</en>").count());
            assert!(part.text.starts_with("<en>GPT four O</en>") && part.text.ends_with("</en>"), "{}", part.text);
        }
        assert_eq!(parts.iter().map(|part| part.text.matches("four").count()).sum::<usize>(), 400);
        assert_eq!(parts_to_read("Tôi dùng USD.", &words)[0].text, "Tôi dùng đô la Mỹ.");
    }

    #[test]
    fn voice_samples_are_not_saved() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&folder);
        let path = folder.join("sample.wav");
        fs::write(&path, "RIFF").unwrap();
        let clip = || Clip { path: path.clone(), seconds: 1.0, peaks: vec![0.5] };
        let sample = finish_speech(&store, clip(), 0.5, None);
        assert!(sample.reading.is_none() && sample.clip.path == path && path.is_file());
        assert_eq!(store.readings(200).total, 0);

        let new = NewReading { text: "một".into(), voice_id: "a".into(), voice_name: "A".into(), speed: 1.0, seconds: 1.0, elapsed_seconds: 0.5, peaks: vec![0.5] };
        let speech = finish_speech(&store, clip(), 0.5, Some(new));
        assert!(!path.exists() && speech.clip.path.is_file() && speech.not_saved.is_none());
        assert_eq!(store.readings(200).readings[0].path, speech.clip.path);
        drop(store);
        fs::remove_dir_all(folder).unwrap();
    }
}
