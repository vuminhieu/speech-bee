//! Maps audio track language tags from ffprobe and reads them for a batch of videos.

use super::{project::Language, tools::check_ffmpeg};
use crate::{
    ffmpeg::{Ffmpeg, PROBE_TIMEOUT},
    paths::DataRoot,
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};
use tokio::sync::Semaphore;

/// Maximum concurrent ffprobe processes across all calls when inspecting batches of videos.
const MAX_PROBES: usize = 4;

fn probe_limit() -> Arc<Semaphore> {
    static LIMIT: OnceLock<Arc<Semaphore>> = OnceLock::new();
    Arc::clone(LIMIT.get_or_init(|| Arc::new(Semaphore::new(MAX_PROBES))))
}

/// Normalises a raw stream `language` tag (trimmed, lowercased, primary subtag before `-` or `_`).
fn primary_tag(tag: &str) -> String {
    tag.trim().split(['-', '_']).next().unwrap_or("").trim().to_lowercase()
}

/// Language category of an audio track as reported by ffprobe stream tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SoundLanguage {
    English,
    Chinese,
    Japanese,
    Other,
    Unmarked,
}

impl SoundLanguage {
    /// Normalises a raw stream `language` tag (trimmed, lowercased, prefix before `-` or `_`).
    pub fn of(tag: &str) -> Self {
        let primary = primary_tag(tag);
        match primary.as_str() {
            "" | "und" | "mul" | "zxx" => Self::Unmarked,
            s if is_local_use_code(s) => Self::Unmarked,
            "en" | "eng" | "english" => Self::English,
            "zh" | "chi" | "zho" | "cmn" | "yue" | "wuu" | "nan" | "hak" | "chinese" | "mandarin" | "cantonese" | "中文" => {
                Self::Chinese
            }
            "ja" | "jpn" | "jp" | "japanese" | "日本語" => Self::Japanese,
            _ => Self::Other,
        }
    }

    /// True when the tag marks Mandarin or generic Chinese (preferred over regional dialects such as `yue` when picking a track).
    pub fn is_mandarin_chinese(tag: &str) -> bool {
        matches!(primary_tag(tag).as_str(), "zh" | "chi" | "zho" | "cmn" | "chinese" | "mandarin" | "中文")
    }

    /// The `SoundLanguage` matching a dubbing `Language`.
    pub fn of_language(language: Language) -> Self {
        match language {
            Language::English => Self::English,
            Language::Chinese => Self::Chinese,
            Language::Japanese => Self::Japanese,
        }
    }
}

/// ISO 639-2 reserved range `qaa`..=`qtz` (local use, treated as unmarked).
fn is_local_use_code(code: &str) -> bool {
    matches!(code.as_bytes(), [b'q', b'a'..=b't', b'a'..=b'z'])
}

/// Runs `probe` for each video concurrently up to `MAX_PROBES` and returns results in the exact order of `videos`.
async fn probe_batch<F>(videos: Vec<PathBuf>, probe: F) -> Result<Vec<Option<Vec<SoundLanguage>>>, String>
where
    F: Fn(&PathBuf) -> Option<Vec<SoundLanguage>> + Send + Sync + 'static,
{
    let limit = probe_limit();
    let probe = Arc::new(probe);
    let mut handles = Vec::with_capacity(videos.len());
    for video in videos {
        let permit = Arc::clone(&limit).acquire_owned().await.map_err(|error| error.to_string())?;
        let probe = Arc::clone(&probe);
        handles.push(spawn_blocking(move || {
            let _permit = permit;
            probe(&video)
        }));
    }
    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.map_err(|error| error.to_string())?);
    }
    Ok(results)
}

/// Language labels of every audio track in each video, in the same order as `videos`.
/// `None` for a video that cannot be read or exceeds the probe timeout.
#[tauri::command]
pub async fn sound_languages(app: AppHandle, videos: Vec<PathBuf>) -> Result<Vec<Option<Vec<SoundLanguage>>>, String> {
    languages_in(&app.state::<DataRoot>(), videos).await
}

async fn languages_in(root: &DataRoot, videos: Vec<PathBuf>) -> Result<Vec<Option<Vec<SoundLanguage>>>, String> {
    check_ffmpeg(root)?;
    let ffmpeg = Arc::new(Ffmpeg::in_root(root));
    probe_batch(videos, move |video| {
        let probed = ffmpeg.probe_with_timeout(video, PROBE_TIMEOUT)?;
        Some(probed.sounds.iter().map(|sound| SoundLanguage::of(&sound.language)).collect())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::tools::tests::RootWithFfmpeg;
    use std::time::Duration;

    #[test]
    fn an_older_ffmpeg_opens_no_video() {
        let ask = |root: RootWithFfmpeg| tauri::async_runtime::block_on(languages_in(&root.data(), vec!["nowhere.mp4".into()]));
        assert!(ask(RootWithFfmpeg::older()).unwrap_err().contains("bộ xử lý video bản mới"));
        assert_eq!(ask(RootWithFfmpeg::pinned()), Ok(vec![None]));
    }

    #[test]
    fn maps_english_tags() {
        for tag in ["en", "eng", "english", "ENG", "English", "en-US", "en_GB", "  en-AU  ", "en - US"] {
            assert_eq!(SoundLanguage::of(tag), SoundLanguage::English, "tag: {tag}");
        }
    }

    #[test]
    fn maps_chinese_tags() {
        for tag in [
            "zh",
            "chi",
            "zho",
            "cmn",
            "yue",
            "wuu",
            "nan",
            "hak",
            "chinese",
            "mandarin",
            "cantonese",
            "中文",
            "zh-Hans",
            "zh_TW",
            "CMN-Hans",
        ] {
            assert_eq!(SoundLanguage::of(tag), SoundLanguage::Chinese, "tag: {tag}");
        }
    }

    #[test]
    fn identifies_mandarin_chinese_tags_separately_from_dialects() {
        for tag in ["zh", "chi", "zho", "cmn", "zh-Hans", "CMN-Hans", "chinese", "mandarin", "中文"] {
            assert!(SoundLanguage::is_mandarin_chinese(tag), "expected Mandarin: {tag}");
        }
        for tag in ["yue", "wuu", "nan", "hak", "cantonese", "yue-HK", "en", "jpn", ""] {
            assert!(!SoundLanguage::is_mandarin_chinese(tag), "expected non-Mandarin: {tag}");
        }
    }

    #[test]
    fn maps_japanese_tags() {
        for tag in ["ja", "jpn", "jp", "japanese", "日本語", "ja-JP", "JPN", "  ja_JP "] {
            assert_eq!(SoundLanguage::of(tag), SoundLanguage::Japanese, "tag: {tag}");
        }
    }

    #[test]
    fn maps_unmarked_tags_and_local_use_range() {
        for tag in ["", "   ", "und", "UND", "mul", "zxx", "qaa", "qaz", "qba", "qta", "qtz", "QAA-x-custom"] {
            assert_eq!(SoundLanguage::of(tag), SoundLanguage::Unmarked, "tag: {tag}");
        }
    }

    #[test]
    fn maps_other_tags() {
        for tag in ["mis", "fr", "fre", "vi", "vie", "ko", "kor", "qua", "qzz", "qa", "qaaa", "unknown"] {
            assert_eq!(SoundLanguage::of(tag), SoundLanguage::Other, "tag: {tag}");
        }
    }

    #[test]
    fn maps_project_language_and_serializes_camel_case() {
        assert_eq!(SoundLanguage::of_language(Language::English), SoundLanguage::English);
        assert_eq!(SoundLanguage::of_language(Language::Chinese), SoundLanguage::Chinese);
        assert_eq!(SoundLanguage::of_language(Language::Japanese), SoundLanguage::Japanese);
        assert_eq!(serde_json::to_string(&SoundLanguage::English).unwrap(), "\"english\"");
        assert_eq!(serde_json::to_string(&SoundLanguage::Chinese).unwrap(), "\"chinese\"");
        assert_eq!(serde_json::to_string(&SoundLanguage::Japanese).unwrap(), "\"japanese\"");
        assert_eq!(serde_json::to_string(&SoundLanguage::Other).unwrap(), "\"other\"");
        assert_eq!(serde_json::to_string(&SoundLanguage::Unmarked).unwrap(), "\"unmarked\"");
    }

    #[test]
    fn probe_batch_preserves_input_order_when_earlier_videos_finish_slower() {
        let videos = vec![PathBuf::from("slow.mkv"), PathBuf::from("fast.mkv"), PathBuf::from("broken.mkv")];
        let result = tauri::async_runtime::block_on(probe_batch(videos, |video| {
            match video.file_name().and_then(|n| n.to_str()) {
                Some("slow.mkv") => {
                    std::thread::sleep(Duration::from_millis(60));
                    Some(vec![SoundLanguage::Japanese])
                }
                Some("fast.mkv") => Some(vec![SoundLanguage::English]),
                _ => None,
            }
        }))
        .unwrap();
        assert_eq!(result, vec![Some(vec![SoundLanguage::Japanese]), Some(vec![SoundLanguage::English]), None]);
    }
}
