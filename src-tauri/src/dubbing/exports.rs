//! Which finished videos may be deleted together with a dubbing.
//!
//! `Project::output` is no proof: it can name a file that the user chose to write over before the work was cancelled.
//! Only what the app wrote, remembered and finds unchanged counts, and never a video that some dubbing was made from.

use super::{compare::Problem, project::{Adds, Project, Source}, remake::last_video, write_video::{is_same_file, long_path}};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Marks of all subtitles that a project ever wrote next to a video.
pub const WRITTEN_SUBTITLES: &str = "written-subtitles.txt";

/// A video this app wrote, and what it looked like right after.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Export {
    pub path: PathBuf,
    pub(super) bytes: u64,
    pub(super) modified: SystemTime,
    #[serde(default)]
    pub adds: Option<Adds>,
    #[serde(default)]
    pub subtitles: Option<PathBuf>,
    /// Where it may be wrong. `None` when nobody looked: it is from an earlier version, or looking failed or was cancelled.
    #[serde(default)]
    pub problems: Option<Vec<Problem>>,
    /// Something is covered all the time although only the subtitles of the original should be: none were found.
    #[serde(default, rename = "alwaysCovered")]
    pub always_covered: bool,
}

impl Export {
    pub fn of(path: &Path, subtitles: Option<PathBuf>) -> io::Result<Self> {
        let file = fs::metadata(long_path(path))?;
        Ok(Self { path: path.to_path_buf(), bytes: file.len(), modified: file.modified()?, adds: None, subtitles, problems: None, always_covered: false })
    }

    pub fn with_adds(mut self, adds: Adds) -> Self {
        self.adds = Some(adds);
        self
    }

    fn is_unchanged(&self) -> bool {
        fs::metadata(long_path(&self.path)).is_ok_and(|file| file.is_file() && file.len() == self.bytes && file.modified().is_ok_and(|time| time == self.modified))
    }
}

/// A finished video that is still there.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishedVideo {
    pub path: PathBuf,
    bytes: u64,
    /// Goes together with the video.
    subtitles: Option<PathBuf>,
    /// Why it cannot be deleted from here.
    pub kept_because: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FinishedVideos {
    pub videos: Vec<FinishedVideo>,
    /// Probably written by the app, but by a version that did not remember it.
    pub unknown: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct Kept {
    pub path: PathBuf,
    pub reason: String,
}

/// What became of a dubbing that was to be deleted with its videos.
#[derive(Debug, Serialize)]
pub struct Deleted {
    /// False when a video was refused. The dubbing then stays, so that it can be tried again.
    pub deleted: bool,
    pub trashed: Vec<PathBuf>,
    pub kept: Vec<Kept>,
}

/// How many places of the newest finished video the user should look at.
pub fn places_to_watch(project: &Project) -> usize {
    let last = last_video(project);
    let export = project.exports.iter().rev().find(|export| Some(&*export.path) == last);
    export.and_then(|export| export.problems.as_ref()).map_or(0, Vec::len)
}

/// The user looked at them and finds the video right.
pub fn accept_video(project: &mut Project) {
    let last = last_video(project).map(PathBuf::from);
    for export in project.exports.iter_mut().filter(|export| Some(&export.path) == last.as_ref()) {
        export.problems = Some(Vec::new());
    }
}

pub fn mark(contents: &[u8]) -> String {
    Sha256::digest(contents).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn finished_videos(projects: &Path, project: &Project) -> FinishedVideos {
    let originals = Originals::find(projects);
    let written = fs::read_to_string(projects.join(&project.id).join(WRITTEN_SUBTITLES)).unwrap_or_default();
    let videos = project.exports.iter().filter(|export| export.path.is_file()).map(|export| {
        let subtitles = export.subtitles.clone().filter(|path| fs::read(path).is_ok_and(|text| written.contains(&mark(&text))));
        FinishedVideo::look(export, subtitles, &originals)
    });
    let is_known = |path: &PathBuf| project.exports.iter().any(|export| is_same_file(&export.path, path));
    FinishedVideos { videos: videos.collect(), unknown: project.output.clone().filter(|path| path.is_file() && !is_known(path)) }
}

impl FinishedVideo {
    /// Looks whether the app may delete a video it wrote.
    fn look(export: &Export, subtitles: Option<PathBuf>, originals: &Originals) -> Self {
        let kept_because = if export.is_unchanged() { originals.reason_to_keep(&export.path) } else { Some("đã bị thay đổi sau khi ứng dụng ghi ra".into()) };
        Self { path: export.path.clone(), bytes: fs::metadata(&export.path).map_or(0, |file| file.len()), subtitles, kept_because }
    }
}

/// The videos all dubbings on this computer were made from.
pub(super) struct Originals {
    /// With the saved source mark and what the app calls the dubbing.
    videos: Vec<(PathBuf, Option<Source>, String)>,
    /// One of the dubbings cannot be read, so its video is not known.
    pub(super) incomplete: bool,
}

impl Originals {
    pub(super) fn find(projects: &Path) -> Self {
        let mut found = Self { videos: Vec::new(), incomplete: false };
        let Ok(entries) = fs::read_dir(projects) else { return Self { incomplete: true, ..found } };
        for entry in entries.flatten().filter(|entry| Project::exists_in(&entry.path())) {
            match entry.file_name().into_string().map_err(|_| String::new()).and_then(|id| Project::open(projects, &id)) {
                Ok(project) => found.videos.push((project.video.clone(), project.source.clone(), project.title())),
                Err(_) => found.incomplete = true,
            }
        }
        found
    }

    /// Returns the title of the dubbing whose original video matches `video`, by path/file ID or (when the original moved) saved size + modified time.
    pub(super) fn match_original(&self, video: &Path, mark: Option<(u64, SystemTime)>) -> Option<&str> {
        self.videos.iter().find_map(|(original, source, name)| {
            let same_path = is_same_file(original, video);
            let moved_same = !original.is_file()
                && source.as_ref().zip(mark).is_some_and(|(s, (bytes, modified))| s.bytes == bytes && s.modified == modified);
            (same_path || moved_same).then_some(name.as_str())
        })
    }

    fn reason_to_keep(&self, video: &Path) -> Option<String> {
        let mark = fs::metadata(video).ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
        if let Some(name) = self.match_original(video, mark) {
            return Some(format!("đang là video gốc của bản lồng tiếng “{name}”"));
        }
        self.incomplete.then(|| "có bản lồng tiếng không đọc được, nên không chắc video này có đang được dùng không".into())
    }
}

/// Moves the videos away one by one with `trash`. The project keeps those that were refused.
pub fn trash_videos(projects: &Path, project: &mut Project, trash: impl Fn(&Path) -> Result<(), String>) -> Deleted {
    let result = move_away(finished_videos(projects, project).videos, trash);
    project.exports.retain(|export| !result.trashed.contains(&export.path));
    result
}

/// Passes over the videos that have a reason to be kept.
fn move_away(videos: Vec<FinishedVideo>, trash: impl Fn(&Path) -> Result<(), String>) -> Deleted {
    // Checked again after it: some drives have no recycle bin.
    let away = |path: &Path| trash(path).and_then(|()| if path.exists() { Err("Windows không chuyển được tệp này vào Thùng rác".to_owned()) } else { Ok(()) });
    let mut result = Deleted { deleted: false, trashed: Vec::new(), kept: Vec::new() };
    for video in videos.into_iter().filter(|video| video.kept_because.is_none()) {
        let mut refused = false;
        for path in [Some(video.path.clone()), video.subtitles].into_iter().flatten() {
            if refused {
                break;
            }
            match away(&path) {
                Ok(()) => result.trashed.push(path),
                Err(reason) => {
                    refused = true;
                    result.kept.push(Kept { path, reason });
                }
            }
        }
    }
    result
}

/// Never deletes for good: where there is no recycle bin the file stays.
pub fn to_recycle_bin(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| format!("không chuyển được vào Thùng rác: {e}"))
}

#[cfg(test)]
#[path = "exports_tests.rs"]
mod tests;
