//! Where the video goes when it is made again after the user changed something.

use super::{
    exports::finished_videos,
    project::{Adds, Project},
    studio::{finished_name, free_name, name_for},
};
use crate::ffmpeg::Video;
use std::path::{Path, PathBuf};

/// The newest finished video that is still there.
pub fn last_video(project: &Project) -> Option<&Path> {
    // The app did not always remember its exports.
    let newest_first = project.exports.iter().rev().map(|export| &export.path).chain(&project.output);
    newest_first.map(PathBuf::as_path).find(|path| path.is_file())
}

/// A free name in the folder of the last video, or next to the original when that folder is gone.
pub fn new_place(project: &Project, video: &Video) -> PathBuf {
    let is_reachable = |path: &&Path| path.parent().is_some_and(Path::is_dir);
    let earlier = last_video(project).or_else(|| project.exports.last().map(|export| export.path.as_path()).filter(is_reachable));
    let wanted = earlier.map_or_else(|| finished_name(video, project.adds), |earlier| name_for(&without_number(earlier, project.adds), project.adds));
    free_name(&wanted.with_extension(video.container.extension()))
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
