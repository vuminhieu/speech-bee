//! Locates the TTS engine and the STT models on disk.

use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[cfg(windows)]
const ENGINE_FILE: &str = "vieneu.exe";
#[cfg(not(windows))]
const ENGINE_FILE: &str = "vieneu";

#[cfg(windows)]
const ONNX_RUNTIME_FILE: &str = "onnxruntime.dll";
#[cfg(target_os = "macos")]
const ONNX_RUNTIME_FILE: &str = "libonnxruntime.dylib";
#[cfg(not(any(windows, target_os = "macos")))]
const ONNX_RUNTIME_FILE: &str = "libonnxruntime.so";

/// Folder that holds `engines/` and `models/`.
#[derive(Clone)]
pub struct DataRoot(PathBuf);

impl DataRoot {
    /// Looks, in order, at `SPEECH_BEE_HOME`, at every folder above the
    /// executable (covers the installed app and running from the source tree),
    /// then falls back to the per-user data folder. The engine folder counts even
    /// without the engine in it: that is an installation waiting for its downloads.
    pub fn locate(app: &AppHandle) -> tauri::Result<Self> {
        if let Some(home) = std::env::var_os("SPEECH_BEE_HOME") {
            return Ok(Self(home.into()));
        }
        let exe = tauri::process::current_binary(&app.env())?;
        if let Some(found) = exe.ancestors().skip(1).find(|dir| engine_folder_in(dir).is_dir()) {
            return Ok(Self(found.to_path_buf()));
        }
        Ok(Self(app.path().app_local_data_dir()?))
    }

    #[cfg(test)]
    pub fn at(root: &Path) -> Self {
        Self(root.to_path_buf())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn engine(&self) -> PathBuf {
        engine_in(&self.0)
    }

    /// ONNX Runtime library that ships with the TTS engine.
    pub fn onnx_runtime(&self) -> PathBuf {
        onnx_runtime_in(&self.0)
    }

    pub fn stt_model(&self, relative: &str) -> PathBuf {
        self.0.join("models").join("stt").join(relative)
    }
}

fn engine_folder_in(root: &Path) -> PathBuf {
    root.join("engines").join("vieneu")
}

fn engine_in(root: &Path) -> PathBuf {
    engine_folder_in(root).join(ENGINE_FILE)
}

pub fn onnx_runtime_in(root: &Path) -> PathBuf {
    root.join("engines").join("vieneu").join("runtime").join(ONNX_RUNTIME_FILE)
}

/// One folder for each video being dubbed. Not in the cache, because the work on them goes on after a restart.
pub fn dubbing_projects(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_local_data_dir()?.join("dubbing"))
}

/// Generated and prepared audio, the only folder the UI may read from, apart from videos the user picks.
pub fn audio_cache(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_cache_dir()?.join("audio"))
}

/// Where downloaded videos go until the user chooses another folder.
pub fn downloaded_videos(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().video_dir().or_else(|_| app.path().download_dir())?.join("Speech Bee"))
}
