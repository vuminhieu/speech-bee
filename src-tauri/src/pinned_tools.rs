//! Tools and models that are not part of the installer: which ones, where they come from and where they go.
//!
//! The app installs them itself. For the source tree `scripts/fetch-pinned-files.mjs` does the same with
//! the same list and leaves the same marks, so keep the two in step.

use crate::{
    ai_components::{fetch, rename, Content},
    commands::blocking,
    http,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tokio::sync::watch;

/// Downloads and half unpacked archives, below the root.
const WORK: &str = ".dubbing-tools";
/// Inside every unpacked folder: the checksum of the archive it came from.
const NOTE: &str = ".unpacked-from";
/// Room for what archives unpack to, and for the computer to go on working.
const SPARE: u64 = 5 << 30;
/// Libraries of Visual C++, which a fresh Windows lacks. They come with the app, next to its program.
const RUNTIME: [&str; 4] = ["msvcp140.dll", "msvcp140_1.dll", "vcruntime140.dll", "vcruntime140_1.dll"];

#[derive(Deserialize, Clone)]
enum Source {
    #[serde(rename = "github-release")]
    GithubRelease,
    #[serde(rename = "huggingface")]
    HuggingFace,
    #[serde(rename = "pypi")]
    PyPi,
}

#[derive(Clone, Deserialize)]
struct Component {
    #[serde(default)]
    id: String,
    name: String,
    source: Source,
    repo: String,
    version: String,
    files: Vec<PinnedFile>,
}

#[derive(Clone, Deserialize)]
struct PinnedFile {
    path: String,
    to: String,
    sha256: String,
    size: u64,
    unpack: Option<Unpack>,
}

#[derive(Clone, Deserialize)]
struct Unpack {
    to: String,
    /// How many folders at the start of each path are left out.
    strip: u32,
    #[serde(default)]
    only: Vec<String>,
    needs: Vec<String>,
}

impl Component {
    fn url(&self, file: &PinnedFile) -> String {
        let Self { repo, version, .. } = self;
        match self.source {
            Source::GithubRelease => format!("https://github.com/{repo}/releases/download/{version}/{}", file.path),
            Source::HuggingFace => format!("https://huggingface.co/{repo}/resolve/{version}/{}", file.path),
            Source::PyPi => format!("https://files.pythonhosted.org/packages/{}", file.path),
        }
    }
}

impl PinnedFile {
    /// What was checked when it was downloaded is not read again.
    fn is_installed(&self, root: &Path) -> bool {
        match &self.unpack {
            Some(unpack) => {
                let folder = root.join(&unpack.to);
                fs::read_to_string(folder.join(NOTE)).is_ok_and(|from| from == self.sha256) && unpack.is_complete(&folder)
            }
            None => fs::metadata(root.join(&self.to)).is_ok_and(|file| file.len() == self.size),
        }
    }

    /// How much of it was downloaded before.
    fn downloaded(&self, root: &Path) -> u64 {
        let length = |name: &str| fs::metadata(root.join(WORK).join(name)).map_or(0, |file| file.len());
        length(&self.sha256).max(length(&format!("{}.part", self.sha256))).min(self.size)
    }

    /// The file or folder it ends up as.
    fn place(&self, root: &Path) -> PathBuf {
        root.join(self.unpack.as_ref().map_or(&self.to, |unpack| &unpack.to))
    }
}

impl Unpack {
    fn is_complete(&self, folder: &Path) -> bool {
        self.needs.iter().all(|name| folder.join(name).exists())
    }
}

/// A list such as `dubbing-components.json`.
pub struct Tools(Vec<Component>);

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Names of what is not installed, or in another version than the pinned one.
    pub missing: Vec<String>,
    /// Size of what is missing, and how much of that is here already.
    pub total_bytes: u64,
    pub done_bytes: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub total_bytes: u64,
    pub done_bytes: u64,
}

impl Tools {
    pub fn new(list: &str) -> Self {
        Self(serde_json::from_str(list).expect("the list of components is valid"))
    }

    /// The components whose id starts like this, as a list of their own.
    pub fn only(&self, start: &str) -> Self {
        Self(self.0.iter().filter(|component| component.id.starts_with(start)).cloned().collect())
    }

    /// The smallest first, so that trouble shows early.
    fn wrong_files(&self, root: &Path) -> Vec<(&Component, &PinnedFile)> {
        let all = self.0.iter().flat_map(|component| component.files.iter().map(move |file| (component, file)));
        let mut wrong: Vec<_> = all.filter(|(_, file)| !file.is_installed(root)).collect();
        wrong.sort_by_key(|(_, file)| file.size);
        wrong
    }

    pub fn status(&self, root: &Path) -> Status {
        let wrong = self.wrong_files(root);
        let is_wrong = |component: &&Component| component.files.iter().any(|file| !file.is_installed(root));
        Status {
            missing: self.0.iter().filter(is_wrong).map(|component| component.name.clone()).collect(),
            total_bytes: wrong.iter().map(|(_, file)| file.size).sum(),
            done_bytes: wrong.iter().map(|(_, file)| file.downloaded(root)).sum(),
        }
    }

    /// Installs what is missing. Goes on where an earlier call stopped. Returns false when `cancelled` became true.
    /// `runtime` is the folder with the libraries of Visual C++. Downloads of `all` lists, which may be half done, stay.
    pub async fn install(&self, all: &[&Tools], root: &Path, runtime: &Path, mut cancelled: watch::Receiver<bool>, on_progress: impl Fn(Progress)) -> Result<bool, String> {
        let wrong = self.wrong_files(root);
        let work = root.join(WORK);
        fs::create_dir_all(&work).map_err(|e| format!("Không ghi được vào {}: {e}", root.display()))?;
        let Status { total_bytes, done_bytes, .. } = self.status(root);
        if let Ok(free) = fs4::available_space(&work) {
            check_room(total_bytes - done_bytes + SPARE, free, root)?;
        }
        let client = http::for_downloads()?;
        // All other files: finished ones, and what is already here of later ones.
        let mut others = done_bytes;
        for (component, file) in wrong {
            others -= file.downloaded(root);
            let report = |bytes: u64| on_progress(Progress { total_bytes, done_bytes: others + bytes });
            let content = Content { sha256: file.sha256.clone(), size: file.size };
            let url = component.url(file);
            let downloaded = tokio::select! {
                downloaded = fetch(&client, &url, &content, &work, report) => downloaded.map_err(|e| format!("Không tải được {}: {e}", component.name))?,
                // Not while unpacking, which would go on alone and get in the way of the next try.
                _ = cancelled.wait_for(|cancelled| *cancelled) => return Ok(false),
            };
            let (file, root, runtime) = (file.clone(), root.to_path_buf(), runtime.to_path_buf());
            blocking(move || put_in_place(&file, &downloaded, &root, &runtime)).await.map_err(|e| format!("Không cài được {}: {e}", component.name))?;
            others += content.size;
        }
        keep_only(all, &work);
        Ok(true)
    }

}

/// Downloads that belong to none of the lists are leftovers of an older version.
fn keep_only(lists: &[&Tools], work: &Path) {
    let is_known = |name: &str| lists.iter().flat_map(|list| &list.0).flat_map(|component| &component.files).any(|file| name.starts_with(&file.sha256));
    for entry in fs::read_dir(work).into_iter().flatten().flatten().filter(|entry| !is_known(&entry.file_name().to_string_lossy())) {
        let _ = if entry.path().is_dir() { fs::remove_dir_all(entry.path()) } else { fs::remove_file(entry.path()) };
    }
    // Only works when nothing is left.
    let _ = fs::remove_dir(work);
}

fn check_room(needed: u64, free: u64, root: &Path) -> Result<(), String> {
    let shown = |bytes: u64| format!("{:.1} GB", bytes as f64 / f64::from(1 << 30)).replace('.', ",");
    match free < needed {
        true => Err(format!("Ổ chứa {} còn trống {}, cần {}. Hãy dọn bớt rồi cài lại.", root.display(), shown(free), shown(needed))),
        false => Ok(()),
    }
}

fn put_in_place(file: &PinnedFile, downloaded: &Path, root: &Path, runtime: &Path) -> Result<(), String> {
    let place = file.place(root);
    fs::create_dir_all(place.parent().expect("is below the root")).map_err(|e| e.to_string())?;
    let Some(unpack) = &file.unpack else {
        return rename(downloaded, &place).map_err(|e| e.to_string());
    };
    let work = root.join(WORK);
    let (new, old) = (work.join("unpacking"), work.join("old"));
    for leftover in [&new, &old] {
        let _ = fs::remove_dir_all(leftover);
    }
    fs::create_dir_all(&new).map_err(|e| e.to_string())?;
    extract(&downloaded.file_name().expect("is a file").to_string_lossy(), unpack, &new)?;
    if !unpack.is_complete(&new) {
        return Err("tệp nén thiếu thành phần".into());
    }
    if unpack.needs.iter().any(|name| name.ends_with(".exe")) {
        // Windows looks for them next to each program. They are missing in the source tree, on computers that have them anyway.
        for name in RUNTIME.iter().filter(|name| runtime.join(name).is_file()) {
            fs::copy(runtime.join(name), new.join(name)).map_err(|e| e.to_string())?;
        }
    }
    fs::write(new.join(NOTE), &file.sha256).map_err(|e| e.to_string())?;
    if place.exists() {
        // Moved aside, not deleted: Windows would delete only part of a folder with a running program in it.
        rename(&place, &old).map_err(|e| e.to_string())?;
    }
    if let Err(e) = rename(&new, &place) {
        let _ = rename(&old, &place);
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(&old);
    let _ = fs::remove_file(downloaded);
    Ok(())
}

/// `archive` lies next to the folder `into`. Uses the tar that ships with Windows, which reads all the kinds in the lists.
/// It cannot open paths with some Vietnamese letters, as in user names, so it only gets to see relative ones.
fn extract(archive: &str, unpack: &Unpack, into: &Path) -> Result<(), String> {
    let mut command = Command::new(tar());
    command.current_dir(into).arg("-xf").arg(format!("../{archive}")).args(["--strip-components", &unpack.strip.to_string()]).args(&unpack.only);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|e| format!("không chạy được bộ giải nén của Windows ({e})"))?;
    match output.status.success() {
        true => Ok(()),
        false => Err(format!("không giải nén được: {}", String::from_utf8_lossy(&output.stderr).trim())),
    }
}

/// Not the one of another program that comes first in `PATH`.
fn tar() -> PathBuf {
    match std::env::var_os("SystemRoot") {
        Some(windows) => Path::new(&windows).join("System32").join("tar.exe"),
        None => "tar".into(),
    }
}

#[cfg(test)]
#[path = "pinned_tools_tests.rs"]
mod tests;
