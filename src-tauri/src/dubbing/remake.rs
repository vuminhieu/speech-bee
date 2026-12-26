//! Where the video goes and what it is called: the first one, and those that are made after the user changed something.

use super::{
    exports::finished_videos,
    film::InFilm,
    project::{Adds, Project},
    studio::{free_name, name_for},
    video_names::safe_file_name,
};
use crate::{ffmpeg::Video, saved::checked_name};
use std::path::{Path, PathBuf};

/// The newest finished video that is still there.
pub fn last_video(project: &Project) -> Option<&Path> {
    // The app did not always remember its exports.
    let newest_first = project.exports.iter().rev().map(|export| &export.path).chain(&project.output);
    newest_first.map(PathBuf::as_path).find(|path| path.is_file())
}

/// The last video, or where it was when only the file is gone.
fn last_place(project: &Project) -> Option<&Path> {
    let is_reachable = |path: &&Path| path.parent().is_some_and(Path::is_dir);
    last_video(project).or_else(|| project.exports.last().map(|export| export.path.as_path()).filter(is_reachable))
}

/// A free name in the folder of the last video, or next to the original when that folder is gone.
pub fn new_place(project: &Project, video: &Video) -> PathBuf {
    let extension = video.container.extension();
    let wanted = match last_place(project) {
        None => project.first_place(project.adds, extension),
        Some(last) => project.newly_named(last, project.adds, extension).unwrap_or_else(|| name_for(&without_number(last, project.adds), project.adds)),
    };
    free_name(&wanted.with_extension(extension))
}

/// What the window for saving starts with.
pub fn suggested_place(project: &Project, video: &Video, adds: Adds) -> PathBuf {
    let extension = video.container.extension();
    match project.output.as_deref() {
        None => project.first_place(adds, extension),
        Some(earlier) => project.newly_named(earlier, adds, extension).unwrap_or_else(|| name_for(earlier, adds)),
    }
}

/// The name of a video of any kind, with or without a number, that the app makes from `stem`.
fn is_made_from(path: &Path, stem: &str) -> bool {
    let plain = without_number(&name_for(path, Adds::Both), Adds::Both);
    plain.file_stem().is_some_and(|name| name.to_string_lossy() == finished_stem(stem, Adds::Both))
}

/// Fails when Windows would not take the path of a video that is called so in this folder.
pub fn check_length(folder: &Path, stem: &str) -> Result<(), String> {
    /// Windows allows 259. The rest is for a number, and for the subtitles beside it.
    const LONGEST: usize = 240;
    if folder.join(finished_stem(stem, Adds::Both)).to_string_lossy().encode_utf16().count() > LONGEST {
        return Err("Tên này cộng với đường dẫn thư mục thì quá dài. Hãy đặt tên ngắn hơn.".into());
    }
    Ok(())
}

pub fn finished_stem(stem: &str, adds: Adds) -> String {
    format!("{stem} ({})", adds.label())
}

impl Project {
    fn original_stem(&self) -> String {
        self.video.file_stem().unwrap_or_default().to_string_lossy().into_owned()
    }

    /// What its files are called, before ` (tiếng Việt)`. Without a name it is exactly the one of the original.
    pub fn file_stem(&self) -> String {
        let title = self.film.as_ref().map(InFilm::title);
        // Earlier versions also took names that no file can have.
        title.as_deref().or(self.name.as_deref()).and_then(safe_file_name).unwrap_or_else(|| self.original_stem())
    }

    /// The folder for the first video: that of the film, or of the original.
    pub fn first_folder(&self) -> &Path {
        self.film.as_ref().map(|film| &*film.folder).or(self.video.parent()).unwrap_or(Path::new(""))
    }

    pub fn first_place(&self, adds: Adds, extension: &str) -> PathBuf {
        self.first_folder().join(format!("{}.{extension}", finished_stem(&self.file_stem(), adds)))
    }

    /// Beside `last`, when that still has the name from before. `None` when it has the present one, or one the user chose
    /// for this file alone.
    fn newly_named(&self, last: &Path, adds: Adds, extension: &str) -> Option<PathBuf> {
        // In earlier versions files did not follow the name.
        let is_older = || self.name.is_some() && self.file_stem() != self.original_stem() && is_made_from(last, &self.original_stem());
        let name = self.first_place(adds, extension).file_name()?.to_owned();
        (self.renamed || is_older()).then(|| last.with_file_name(name))
    }

    /// The name for what the user typed, `None` for the one of the original. Fails when no file can have it.
    pub fn name_from(&self, typed: &str) -> Result<Option<String>, String> {
        let Some(name) = checked_name(typed)?.filter(|name| *name != self.original_stem().split_whitespace().collect::<Vec<_>>().join(" ")) else { return Ok(None) };
        let stem = safe_file_name(&name).ok_or("Tên này không dùng làm tên tệp được. Hãy đặt tên có chữ hoặc số.")?;
        check_length(self.video.parent().unwrap_or(Path::new("")), &stem)?;
        Ok(Some(name))
    }

    /// Files that are there keep their names.
    pub fn rename(&mut self, name: Option<String>) {
        if self.call_anew(|project| project.name = name) {
            self.output = last_video(self).map(PathBuf::from);
        }
    }

    /// For any change of what it is called. Returns whether it forgot where the next video was to go: that was chosen by
    /// the old name. Nothing takes its place, because work that is running would write over it.
    pub fn call_anew(&mut self, change: impl FnOnce(&mut Self)) -> bool {
        let before = self.file_stem();
        self.renamed |= last_place(self).is_some_and(|last| is_made_from(last, &before));
        // A place the app chose by the old name, where nothing was written: the work was cancelled.
        let folders = [Some(self.first_folder()), last_place(self).and_then(Path::parent)];
        let is_unused = |path: &PathBuf| !path.exists() && self.exports.iter().all(|export| export.path != *path);
        let is_old = self.output.as_ref().is_some_and(|path| is_unused(path) && folders.contains(&path.parent()) && is_made_from(path, &before));
        if is_old {
            self.output = None;
        }
        change(self);
        is_old
    }
}

/// Whether the last video is of the kind that would be made now. One kind must not replace another.
pub fn is_same_kind(project: &Project) -> bool {
    last_video(project).is_some_and(|last| name_for(last, project.adds) == last)
}

/// The last video itself. Refused unless the app wrote it, nobody changed it since, and no dubbing was made from it.
pub fn same_place(projects: &Path, project: &Project, video: &Video) -> Result<PathBuf, String> {
    let refused = |reason: &str| format!("Không ghi đè được bản cũ: {reason}. Hãy chọn “Lưu thành tệp mới”.");
    let last = last_video(project).ok_or_else(|| refused("tệp không còn ở chỗ cũ"))?;
    let known = finished_videos(projects, project).videos.into_iter().find(|known| known.path == last);
    if let Some(reason) = known.ok_or_else(|| refused("không chắc tệp này do ứng dụng ghi ra"))?.kept_because {
        return Err(refused(&reason));
    }
    if last.with_extension(video.container.extension()) != last {
        return Err(refused("video gốc bây giờ là loại tệp khác"));
    }
    if !is_same_kind(project) {
        return Err(refused("đó là loại video khác"));
    }
    // Found out now, not after the lines were read.
    if !can_be_replaced(last) {
        return Err(refused("tệp đang mở ở chương trình khác"));
    }
    Ok(last.to_owned())
}

/// `film (tiếng Việt 2).mp4` is counted on from `film (tiếng Việt).mp4`. Numbers in other names mean something else.
fn without_number(path: &Path, adds: Adds) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let label = adds.label();
    let base = stem.strip_suffix(')').and_then(|stem| stem.rsplit_once(&format!(" ({label} "))).filter(|(_, number)| number.parse::<u32>().is_ok());
    match base {
        Some((base, _)) => path.with_file_name(format!("{base} ({label}).{}", path.extension().unwrap_or_default().to_string_lossy())),
        None => path.to_owned(),
    }
}

/// Windows does not replace a file that a player holds open.
#[cfg(windows)]
fn can_be_replaced(path: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    const DELETE: u32 = 0x0001_0000;
    std::fs::OpenOptions::new().access_mode(DELETE).open(path).is_ok()
}

#[cfg(not(windows))]
fn can_be_replaced(_: &Path) -> bool {
    true
}

#[cfg(test)]
#[path = "remake_tests.rs"]
mod tests;
