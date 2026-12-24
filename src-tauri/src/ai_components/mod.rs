//! The speech engine and models this version of the app was tested with.
//!
//! `ai-components.json` is compiled into the app. After an app update the list may name other
//! versions than those on disk; the app then downloads the difference from the authors' own pages.

mod download;
mod swap;

use crate::{http, paths::DataRoot, stt::SttEngine, tts::TtsEngine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
    time::{Duration, UNIX_EPOCH},
};
pub use swap::recover;
use swap::Swap;

const ENGINE_ID: &str = "vieneu-engine";

static COMPONENTS: LazyLock<Vec<Component>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../ai-components.json")).expect("ai-components.json is valid"));

#[derive(Deserialize)]
enum Source {
    #[serde(rename = "github-release")]
    GithubRelease,
    #[serde(rename = "huggingface")]
    HuggingFace,
}

#[derive(Deserialize)]
struct Component {
    id: String,
    name: String,
    source: Source,
    repo: String,
    version: String,
    files: Vec<PinnedFile>,
}

#[derive(Deserialize)]
struct PinnedFile {
    /// Where the source keeps it.
    path: String,
    /// Where the app keeps it, below the data root. For the engine: its archive, which only developers keep.
    to: String,
    sha256: String,
    size: u64,
    /// False for files that only the development tools use.
    #[serde(default = "yes")]
    packaged: bool,
}

fn yes() -> bool {
    true
}

impl Component {
    fn is_engine(&self) -> bool {
        self.id == ENGINE_ID
    }

    fn url(&self, file: &PinnedFile) -> String {
        let Self { repo, version, .. } = self;
        match self.source {
            Source::GithubRelease => format!("https://github.com/{repo}/releases/download/{version}/{}", file.path),
            Source::HuggingFace => format!("https://huggingface.co/{repo}/resolve/{version}/{}", file.path),
        }
    }

    /// Files that are missing or differ from the pinned ones.
    fn wrong_files(&self, root: &DataRoot, verified: &mut Verified) -> Vec<&PinnedFile> {
        let engine_is_right = self.is_engine() && engine_version(root).as_deref() == Some(self.version.as_str());
        let is_right = |file: &PinnedFile, verified: &mut Verified| if self.is_engine() { engine_is_right } else { verified.matches(root, file) };
        self.files.iter().filter(|file| file.packaged).filter(|file| !is_right(file, verified)).collect()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentStatus {
    id: &'static str,
    name: &'static str,
    version: &'static str,
    state: State,
    download_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum State {
    Ready,
    Outdated,
    Missing,
}

/// Blocking. The first call reads every model file; later ones only look at sizes and dates.
pub fn status(root: &DataRoot) -> Vec<ComponentStatus> {
    let mut verified = Verified::load(root);
    let all = COMPONENTS.iter().map(|component| {
        let wrong = component.wrong_files(root, &mut verified);
        let present = |file: &&PinnedFile| if component.is_engine() { root.engine().is_file() } else { root.path().join(&file.to).is_file() };
        let state = match () {
            _ if wrong.is_empty() => State::Ready,
            _ if wrong.iter().all(present) => State::Outdated,
            _ => State::Missing,
        };
        // A commit is only recognisable by its beginning.
        let version = match component.source {
            Source::GithubRelease => &component.version,
            Source::HuggingFace => &component.version[..8],
        };
        ComponentStatus { id: &component.id, name: &component.name, version, state, download_bytes: wrong.iter().map(|f| f.size).sum() }
    });
    let all = all.collect();
    verified.save();
    all
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "stage")]
pub enum InstallProgress {
    Download { share: f64 },
    /// Everything is downloaded; the files are being replaced and tried.
    Apply,
}

/// Files that are downloaded and checked, ready to replace the current ones.
pub struct Prepared {
    swap: Swap,
    /// Downloaded or unpacked file, and its place below the data root.
    files: Vec<(PathBuf, PathBuf)>,
}

/// Downloads what is missing or different. Can be dropped at any time; the next call goes on from there.
pub async fn prepare(root: &DataRoot, on_progress: impl Fn(InstallProgress)) -> Result<Option<Prepared>, String> {
    let swap = Swap::begin(root.path())?;
    let mut verified = Verified::load(root);
    let wrong: Vec<_> = COMPONENTS.iter().flat_map(|c| c.wrong_files(root, &mut verified).into_iter().map(move |file| (c, file))).collect();
    if wrong.is_empty() {
        return Ok(None);
    }
    let client = http::client()
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .user_agent("speech-bee")
        .build()
        .map_err(|e| e.to_string())?;
    let total: u64 = wrong.iter().map(|(_, file)| file.size).sum();
    let mut before = 0;
    let mut files = Vec::new();
    for (component, file) in wrong {
        let report = |bytes: u64| on_progress(InstallProgress::Download { share: (before + bytes) as f64 / total as f64 });
        let downloaded = download::fetch(&client, &component.url(file), file, &swap.downloads(), report)
            .await
            .map_err(|e| format!("Không tải được {}: {e}", component.name))?;
        if component.is_engine() {
            files.extend(unpack(&downloaded, &swap.unpacked()).map_err(|e| format!("Không giải nén được bộ đọc: {e}"))?);
        } else {
            files.push((downloaded, PathBuf::from(&file.to)));
        }
        before += file.size;
    }
    Ok(Some(Prepared { swap, files }))
}

impl Prepared {
    /// Replaces the files and reads a sentence with the result. Puts the old files back if that fails.
    /// Nothing else may use the engine or models meanwhile.
    pub async fn apply(self, root: &DataRoot, tts: &TtsEngine, stt: &SttEngine) -> Result<(), String> {
        tts.stop().await;
        stt.unload();
        let engine_changes = self.files.iter().any(|(_, to)| to.starts_with("engines"));
        let mut result = self.swap.replace(&self.files).map_err(|e| format!("Không thay được tệp: {e}"));
        if result.is_ok() && engine_changes {
            result = tts.try_out().await;
        }
        if let Err(error) = result {
            tts.stop().await;
            return Err(match self.swap.undo() {
                Ok(()) => format!("Chưa cập nhật được nên bản cũ đã được giữ lại. {error}"),
                Err(undo) => format!("{error} Chưa trả lại được bản cũ ({undo}). Hãy mở lại Speech Bee."),
            });
        }
        self.swap.finish();
        // The files just checked need not be read again at the next start.
        let mut verified = Verified::load(root);
        for file in COMPONENTS.iter().filter(|c| !c.is_engine()).flat_map(|c| &c.files) {
            if self.files.iter().any(|(_, to)| *to == Path::new(&file.to)) {
                verified.remember(root, file);
            }
        }
        verified.save();
        Ok(())
    }
}

/// Unpacks the engine. The program comes last in the result: its version then vouches for the files before it.
fn unpack(archive: &Path, folder: &Path) -> io::Result<Vec<(PathBuf, PathBuf)>> {
    let _ = fs::remove_dir_all(folder);
    let mut archive = zip::ZipArchive::new(File::open(archive)?)?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.enclosed_name().ok_or_else(|| io::Error::other("đường dẫn không hợp lệ"))?;
        let path = folder.join(&name);
        fs::create_dir_all(path.parent().expect("is below the folder"))?;
        io::copy(&mut entry, &mut File::create(&path)?)?;
        files.push((path, Path::new("engines").join("vieneu").join(name)));
    }
    files.sort_by_key(|(path, _)| path.extension().is_some_and(|e| e == "exe"));
    Ok(files)
}

/// Such as "v0.2.7"; `None` when the engine is missing or does not run.
fn engine_version(root: &DataRoot) -> Option<String> {
    let mut command = Command::new(root.engine());
    command.arg("--version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok()?;
    String::from_utf8_lossy(&output.stdout).split_whitespace().last().map(str::to_owned)
}

/// Remembers which files were read and found right, by size and date, because reading them all takes a while.
struct Verified {
    path: PathBuf,
    files: HashMap<String, Seen>,
}

#[derive(Serialize, Deserialize, PartialEq)]
struct Seen {
    sha256: String,
    size: u64,
    modified_ms: u128,
}

impl Verified {
    fn load(root: &DataRoot) -> Self {
        let path = swap::folder(root.path()).join("verified.json");
        let files = fs::read(&path).ok().and_then(|json| serde_json::from_slice(&json).ok()).unwrap_or_default();
        Self { path, files }
    }

    fn save(&self) {
        // Without it the files are only read again next time.
        let _ = fs::create_dir_all(self.path.parent().expect("is in a folder"));
        let _ = fs::write(&self.path, serde_json::to_vec(&self.files).expect("plain data"));
    }

    fn matches(&mut self, root: &DataRoot, file: &PinnedFile) -> bool {
        let Some(seen) = Self::look(root, file) else { return false };
        if seen.size != file.size {
            return false;
        }
        if self.files.get(&file.to) == Some(&seen) {
            return true;
        }
        let right = sha256(&root.path().join(&file.to)).is_ok_and(|sum| sum == file.sha256);
        if right {
            self.files.insert(file.to.clone(), seen);
        }
        right
    }

    fn remember(&mut self, root: &DataRoot, file: &PinnedFile) {
        if let Some(seen) = Self::look(root, file) {
            self.files.insert(file.to.clone(), seen);
        }
    }

    fn look(root: &DataRoot, file: &PinnedFile) -> Option<Seen> {
        let metadata = fs::metadata(root.path().join(&file.to)).ok()?;
        let modified_ms = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis();
        Some(Seen { sha256: file.sha256.clone(), size: metadata.len(), modified_ms })
    }
}

fn sha256(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(hex(hash)),
            read => hash.update(&buffer[..read]),
        }
    }
}

fn hex(hash: Sha256) -> String {
    hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests;
