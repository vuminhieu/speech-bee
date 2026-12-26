//! Commands for the queue of videos.

use super::{
    commands::make_project,
    edit::Settings,
    library::Library,
    project::{Adds, Language, Project, Step},
    queue_worker::{entries, tell, view, Queue, QueueView},
    studio::Studio,
    subtitle_file::SubtitleFile,
    tools::check_models,
    write_video::is_same_file,
};
use crate::{commands::blocking, paths::DataRoot, saved::Store};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

/// The queue, with pictures the window may show.
#[tauri::command]
pub async fn dubbing_queue(app: AppHandle) -> Result<QueueView, String> {
    blocking(move || Ok(view(&app))).await
}

/// A name the app gives its own videos, such as `Tập 1 (tiếng Việt 2)`.
fn is_finished_name(video: &Path) -> bool {
    let stem = video.file_stem().unwrap_or_default().to_string_lossy();
    let inside = stem.strip_suffix(')').and_then(|stem| stem.rsplit_once(" (")).map(|(_, inside)| inside.to_owned());
    let labels = [Adds::Both, Adds::Subtitles, Adds::Voice].map(Adds::label);
    let is_number = |rest: &str| rest.is_empty() || rest.trim_start().parse::<u32>().is_ok();
    inside.is_some_and(|inside| labels.iter().any(|label| inside.strip_prefix(label).is_some_and(is_number)))
}

const VIDEOS: [&str; 5] = ["mp4", "m4v", "mov", "mkv", "webm"];
/// Videos too, but the app cannot write them again with the same picture.
const OTHER_VIDEOS: [&str; 14] = ["avi", "wmv", "flv", "ts", "m2ts", "mts", "mpg", "mpeg", "vob", "rm", "rmvb", "3gp", "ogv", "divx"];

fn is_file_of(kinds: &[&str], path: &Path) -> bool {
    path.extension().is_some_and(|kind| kinds.iter().any(|known| kind.eq_ignore_ascii_case(known))) && path.is_file()
}

#[derive(Debug, Default, Serialize)]
pub struct FoundVideos {
    videos: Vec<PathBuf>,
    /// Videos of kinds that cannot be used, and folders in a folder that have videos: an episode may be missing.
    skipped: Vec<PathBuf>,
}

/// The videos among these files and right inside these folders. Finished ones lie beside the originals, and are left out
/// of folders.
#[tauri::command]
pub async fn videos_in(paths: Vec<PathBuf>) -> Result<FoundVideos, String> {
    blocking(move || Ok(find_videos(paths))).await
}

fn find_videos(paths: Vec<PathBuf>) -> FoundVideos {
    let inside = |path: &Path| -> Option<Vec<PathBuf>> { Some(std::fs::read_dir(path).ok()?.flatten().map(|entry| entry.path()).filter(|path| !is_finished_name(path)).collect()) };
    let mut found = FoundVideos::default();
    for path in paths {
        let files = inside(&path);
        let is_folder = files.is_some();
        for file in files.unwrap_or_else(|| vec![path]) {
            let has_videos = |folder: &Path| inside(folder).is_some_and(|files| files.iter().any(|file| is_file_of(&VIDEOS, file) || is_file_of(&OTHER_VIDEOS, file)));
            if is_file_of(&VIDEOS, &file) {
                found.videos.push(file);
            } else if is_file_of(&OTHER_VIDEOS, &file) || (is_folder && has_videos(&file)) {
                found.skipped.push(file);
            }
        }
    }
    found
}

/// Those in the queue that could use the names and notes of this one: in the same language and not approved yet.
fn others(app: &AppHandle, id: &str) -> Result<(Project, Vec<Project>), String> {
    let source = Project::open(&app.state::<Library>().projects, id)?;
    let others = entries(app).into_iter().filter(|entry| entry.id != id).filter_map(|entry| entry.project);
    let fits = |other: &Project| !other.approved && !other.has_video() && other.language == source.language && other.clone().take_names(&source.names, &source.notes);
    let others = others.filter(fits).collect();
    Ok((source, others))
}

/// How many videos in the queue would change if they got the names and notes of this one.
#[tauri::command]
pub async fn count_without_names(app: AppHandle, id: String) -> Result<usize, String> {
    blocking(move || others(&app, &id).map(|(_, others)| others.len())).await
}

/// Gives them these names and notes. What was translated without them is translated again, but not what the user wrote.
#[tauri::command]
pub async fn share_names(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        let (source, others) = others(&app, &id)?;
        let library = app.state::<Library>();
        let share = |project: &mut Project| {
            project.take_names(&source.names, &source.notes);
            Ok(())
        };
        let queue = app.state::<Queue>();
        for other in &others {
            if library.change(&other.id, share).is_err() {
                queue.give_names(&app, &other.id, &source.names, &source.notes, other.next_step() == Some(Step::Translate));
            }
        }
        queue.look();
        tell(&app);
        Ok(())
    })
    .await
}

#[derive(Serialize)]
pub struct Refused {
    video: PathBuf,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    ids: Vec<String>,
    /// Videos that cannot be dubbed. The others were added all the same.
    refused: Vec<Refused>,
    /// Why the whole queue may not get done. It works as far as it can.
    lacks_space: Option<String>,
}

/// Makes a project for each video, all with the same settings, puts them at the end of the queue and lets it go on.
/// `subtitles` are looked for beside each video.
/// With `after_first` the others are only translated when the user approved the first one.
#[tauri::command]
pub async fn add_to_dubbing_queue(app: AppHandle, videos: Vec<PathBuf>, language: Language, settings: Settings, stop_for_review: bool, after_first: bool, subtitles: Option<SubtitleFile>) -> Result<Added, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language)?;
        let (store, library, queue) = (app.state::<Store>(), app.state::<Library>(), app.state::<Queue>());
        let projects = &library.projects;
        let known = store.dubbing_queue()?;
        let mut known: Vec<PathBuf> = known.iter().filter_map(|place| Project::open(projects, &place.id).ok()).map(|project| project.video).collect();
        let mut added = Added { ids: Vec::new(), refused: Vec::new(), lacks_space: None };
        for video in videos {
            let is_known = known.iter().any(|other| is_same_file(other, &video));
            let made = if is_known {
                Err("Video này đã có trong hàng đợi.".to_owned())
            } else {
                make_project(&app, video.clone(), None, language, settings.clone(), stop_for_review, subtitles.clone())
            };
            match made.and_then(|project| store.add_to_queue(&project.id, added.ids.first().filter(|_| after_first && stop_for_review).map(String::as_str)).map(|()| project.id)) {
                Ok(id) => {
                    added.ids.push(id);
                    known.push(video);
                    // Work can begin while the others are still looked at. The user may stop it meanwhile.
                    if added.ids.len() == 1 {
                        queue.go();
                    } else {
                        queue.look();
                    }
                    tell(&app);
                }
                Err(reason) => added.refused.push(Refused { video, reason }),
            }
        }
        added.lacks_space = lacks_space(&app, projects)?;
        Ok(added)
    })
    .await
}

/// Each video alone may still fit where all of them do not.
fn lacks_space(app: &AppHandle, projects: &Path) -> Result<Option<String>, String> {
    let queue = app.state::<Store>().dubbing_queue()?;
    let left: Vec<_> = queue.iter().filter(|place| place.problem.is_none()).filter_map(|place| Project::open(projects, &place.id).ok()).collect();
    Ok(app.state::<Studio>().check_space_for_all(&left).err())
}

#[tauri::command]
pub fn start_dubbing_queue(app: AppHandle, queue: State<Queue>) {
    queue.go();
    tell(&app);
}

/// Stops within a few seconds. What the step it is at has not saved is done again later.
#[tauri::command]
pub fn pause_dubbing_queue(app: AppHandle, queue: State<Queue>) {
    queue.pause();
    tell(&app);
}

/// These come first, in this order.
#[tauri::command]
pub async fn order_dubbing_queue(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || {
        app.state::<Store>().order_queue(&ids)?;
        tell(&app);
        Ok(())
    })
    .await
}

/// The dubbing itself stays, with all that was done.
#[tauri::command]
pub async fn remove_from_dubbing_queue(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || leave_queue(&app, &id)).await
}

/// Before a dubbing is deleted too: its place would lead nowhere.
pub fn leave_queue(app: &AppHandle, id: &str) -> Result<(), String> {
    app.state::<Store>().remove_from_queue(id)?;
    let queue = app.state::<Queue>();
    queue.leave(id);
    // Others may have waited for its approval.
    queue.look();
    tell(app);
    Ok(())
}

/// Takes one that failed in again.
#[tauri::command]
pub async fn retry_in_dubbing_queue(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        app.state::<Store>().set_queue_problem(&id, None)?;
        app.state::<Queue>().go();
        tell(&app);
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_folder_has_besides_usable_videos_is_told() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        for inside in ["Phần 2", "Ảnh"] {
            std::fs::create_dir_all(folder.join(inside)).unwrap();
        }
        for file in ["Tập 1.mp4", "Tập 1 (tiếng Việt).mp4", "Tập 2.MKV", "Tập 3.avi", "Tập 1.srt", "Phần 2/Tập 4.mp4", "Ảnh/bìa.jpg"] {
            std::fs::write(folder.join(file), "x").unwrap();
        }
        let names = |paths: Vec<PathBuf>| {
            let mut names: Vec<_> = paths.iter().map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect();
            names.sort();
            names
        };
        let found = find_videos(vec![folder.clone(), folder.join("Tập 3.avi"), folder.join("Tập 1.srt")]);
        assert_eq!(names(found.videos), ["Tập 1.mp4", "Tập 2.MKV"]);
        assert_eq!(names(found.skipped), ["Phần 2", "Tập 3.avi", "Tập 3.avi"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn finished_videos_are_known_by_their_names() {
        for name in ["Tập 1 (tiếng Việt).mp4", "Tập 1 (vietsub 2).mkv", "a (b) (lồng tiếng).mp4"] {
            assert!(is_finished_name(Path::new(name)), "{name}");
        }
        for name in ["Tập 1.mp4", "Tập 1 (2026).mp4", "Phim (tiếng Việt hay).mp4", "(tiếng Việt).mp4"] {
            assert!(!is_finished_name(Path::new(name)), "{name}");
        }
    }
}
