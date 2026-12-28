//! Commands for the queue of videos.

use super::{
    commands::{make_project, Called},
    edit::Settings,
    film::{check_episode, episodes, film_name, folder_for},
    library::Library,
    project::{with_names, Adds, Language, Name, Project, Step},
    queue_worker::{entries, tell, view, Queue, QueueView},
    studio::Studio,
    subtitle_file::SubtitleFile,
    tools::check_models,
    video_names::{digits_for, Episode},
    write_video::is_same_file,
};
use crate::{commands::blocking, paths::DataRoot, saved::{films::Film, Store}};
use serde::{Deserialize, Serialize};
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

/// Which dubbings are meant to be called by the same names.
#[derive(Clone, Copy)]
pub struct Sharing<'a> {
    pub film: Option<&'a str>,
    pub language: Language,
    pub names: &'a [Name],
    pub notes: &'a str,
}

impl<'a> Sharing<'a> {
    fn of(source: &'a Project) -> Self {
        Self { film: source.film.as_ref().map(|film| &*film.id), language: source.language, names: &source.names, notes: &source.notes }
    }

    /// Those that would change: not approved yet, and episodes of the same film. Without a film: others in the queue
    /// without one.
    fn others(&self, app: &AppHandle) -> Vec<Project> {
        let all = match self.film {
            Some(film) => episodes(&app.state::<Library>(), film),
            None => entries(app).into_iter().filter_map(|entry| entry.project).filter(|project| project.film.is_none()).collect(),
        };
        all.into_iter().filter(|project| self.fits(project)).collect()
    }

    fn fits(&self, other: &Project) -> bool {
        !other.approved && !other.has_video() && other.language == self.language && other.clone().take_names(self.names, self.notes)
    }

    /// What was translated without them is translated again, but not what the user wrote.
    pub fn give(&self, app: &AppHandle) {
        let (library, queue) = (app.state::<Library>(), app.state::<Queue>());
        for other in self.others(app) {
            let take = |project: &mut Project| {
                project.take_names(self.names, self.notes);
                Ok(())
            };
            if library.change(&other.id, take).is_err() {
                queue.give_names(app, &other.id, self.names, self.notes, other.next_step() == Some(Step::Translate));
            }
        }
        queue.look();
        tell(app);
    }

    pub fn count(&self, app: &AppHandle) -> usize {
        self.others(app).len()
    }

    /// The film with these names for its later episodes. `None` when it has them all, or there is none.
    fn film_with(&self, store: &Store) -> Option<Film> {
        let mut film = store.film(self.film?).ok()?;
        let settings = film.settings.as_mut()?;
        let (names, notes) = with_names((&settings.names, &settings.notes), (self.names, self.notes));
        let changes = names != settings.names || notes != settings.notes;
        (settings.names, settings.notes) = (names, notes);
        changes.then_some(film)
    }
}

/// Who could use the names and notes of a dubbing.
#[derive(Serialize)]
pub struct WithoutNames {
    /// How many that are not approved yet.
    videos: usize,
    /// Also episodes the film gets later.
    later: bool,
}

#[tauri::command]
pub async fn count_without_names(app: AppHandle, id: String) -> Result<WithoutNames, String> {
    blocking(move || {
        let source = Project::open(&app.state::<Library>().projects, &id)?;
        let sharing = Sharing::of(&source);
        Ok(WithoutNames { videos: sharing.count(&app), later: sharing.film_with(&app.state::<Store>()).is_some() })
    })
    .await
}

/// Gives them these names and notes.
#[tauri::command]
pub async fn share_names(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        let source = Project::open(&app.state::<Library>().projects, &id)?;
        let (sharing, store) = (Sharing::of(&source), app.state::<Store>());
        if let Some(Film { id, settings: Some(settings), .. }) = sharing.film_with(&store) {
            store.set_film_settings(&id, &settings)?;
        }
        sharing.give(&app);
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

#[derive(Deserialize)]
pub struct NewVideo {
    path: PathBuf,
    /// Without one it is called like the video. Not for an episode.
    name: Option<String>,
    /// Needed in a film.
    episode: Option<String>,
}

/// The film that new videos are episodes of.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ForFilm {
    /// Has this name.
    New(String),
    /// Has this id.
    Known(String),
}

/// The film, and whether it is new. A new one starts with these settings, and goes beside its episodes.
fn film_for(store: &Store, wanted: ForFilm, videos: &[NewVideo], language: Language, settings: &Settings) -> Result<(Film, bool), String> {
    let name = match wanted {
        ForFilm::Known(id) => return store.film(&id).map(|film| (film, false)),
        ForFilm::New(typed) => film_name(&typed)?,
    };
    let beside = videos.first().and_then(|video| video.path.parent()).ok_or("Chưa chọn video nào.")?;
    let numbers: Vec<Episode> = videos.iter().filter_map(|video| video.episode.as_deref()?.parse().ok()).collect();
    let folder = folder_for(beside, &name);
    let film = Film { id: uuid::Uuid::new_v4().simple().to_string(), name, language, settings: Some(settings.clone()), digits: digits_for(&numbers), folder };
    store.add_film(&film)?;
    Ok((film, true))
}

/// Makes a project for each video, all with the same settings, puts them at the end of the queue and lets it go on.
/// `subtitles` are looked for beside each video.
/// With a `film` they are its episodes. One that the film has already is refused.
/// With `after_first` the others are only translated when the user approved the first one.
#[tauri::command]
pub async fn add_to_dubbing_queue(app: AppHandle, videos: Vec<NewVideo>, film: Option<ForFilm>, language: Language, settings: Settings, stop_for_review: bool, after_first: bool, subtitles: Option<SubtitleFile>) -> Result<Added, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language, subtitles.as_ref().is_some_and(|file| file.in_video))?;
        let (store, library, queue) = (app.state::<Store>(), app.state::<Library>(), app.state::<Queue>());
        let projects = &library.projects;
        let known = store.dubbing_queue()?;
        let mut known: Vec<PathBuf> = known.iter().filter_map(|place| Project::open(projects, &place.id).ok()).map(|project| project.video).collect();
        let mut added = Added { ids: Vec::new(), refused: Vec::new(), lacks_space: None };
        let (film, is_new) = film.map(|film| film_for(&store, film, &videos, language, &settings)).transpose()?.unzip();
        let mut there = film.as_ref().map(|film| episodes(&library, &film.id)).unwrap_or_default();
        for NewVideo { path: video, name, episode } in videos {
            let called = match &film {
                // In a film it is known also when it left the queue, and as which episode.
                Some(film) => episode.unwrap_or_default().parse().and_then(|episode| {
                    let film = film.with(episode);
                    check_episode(&there, &film, &video).map(|()| Called::Episode(film))
                }),
                None => Ok(Called::Name(name.as_deref())),
            };
            let made = called.and_then(|called| {
                if known.iter().any(|other| is_same_file(other, &video)) {
                    return Err("Video này đã có trong hàng đợi.".to_owned());
                }
                let project = make_project(&app, video.clone(), called, language, settings.clone(), stop_for_review, subtitles.clone())?;
                there.push(project.clone());
                Ok(project)
            });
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
        if let (Some(film), Some(true), true) = (film, is_new, added.ids.is_empty()) {
            store.remove_film(&film.id)?;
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
    use crate::dubbing::project::Kind;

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
    fn a_folder_with_finished_episodes_only_has_its_originals() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        // What is after a dot looks like the ending of a file.
        for film in ["Đường Về", "Mr. Robot"] {
            let own = folder.join(film);
            let done = folder_for(&own, film);
            std::fs::create_dir_all(&done).unwrap();
            std::fs::write(own.join("gốc 1.mp4"), "x").unwrap();
            std::fs::write(done.join(format!("{film} - Tập 01 (tiếng Việt).mp4")), "x").unwrap();
            std::fs::write(done.join(format!("{film} - Tập 01 (tiếng Việt).srt")), "x").unwrap();
            let found = find_videos(vec![own.clone()]);
            assert!(found.videos == [own.join("gốc 1.mp4")] && found.skipped.is_empty(), "{film}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_new_film_goes_beside_its_episodes() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        let store = Store::open(&folder);
        let settings = Project::new(PathBuf::new(), Kind::Film, "a".into()).settings();
        let videos: Vec<NewVideo> = serde_json::from_str(r#"[{"path":"D:/Phim/1.mp4","name":null,"episode":"1"},{"path":"D:/Phim/2.mp4","name":null,"episode":"120"}]"#).unwrap();
        let wanted = |json: &str| serde_json::from_str::<ForFilm>(json).unwrap();
        let (film, is_new) = film_for(&store, wanted(r#"{"new":" Đường Về? "}"#), &videos, Language::Chinese, &settings).unwrap();
        assert!(is_new && film.name == "Đường Về?" && film.digits == 3 && film.folder == Path::new("D:/Phim/Đường Về (tiếng Việt)"));
        let (again, is_new) = film_for(&store, wanted(&format!(r#"{{"known":"{}"}}"#, film.id)), &videos, Language::Chinese, &settings).unwrap();
        assert!(!is_new && again.id == film.id && again.language == Language::Chinese);
        assert!(film_for(&store, wanted(r#"{"new":" "}"#), &videos, Language::Chinese, &settings).is_err() && store.films().unwrap().len() == 1);
        store.close();
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn names_are_shared_within_a_film() {
        let names = [Name { name: "Lan".into(), heard: "兰".into() }];
        let project = |film: Option<&str>| {
            let mut project = Project::new("a.mp4".into(), Kind::Film, "a".into());
            project.approved = false;
            project.film = film.map(|id| crate::dubbing::film::InFilm { id: id.into(), name: "Phim".into(), episode: Episode::One(1), digits: 2, folder: PathBuf::new() });
            project
        };
        let mut source = project(Some("a"));
        source.names = names.to_vec();
        let sharing = Sharing::of(&source);
        assert!(sharing.film == Some("a") && sharing.fits(&project(Some("a"))) && !sharing.fits(&source));
        let mut approved = project(Some("a"));
        approved.approved = true;
        assert!(!sharing.fits(&approved));

        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&folder).unwrap();
        let store = Store::open(&folder);
        for id in ["a", "b"] {
            store.add_film(&Film { id: id.into(), name: "Phim".into(), language: Language::English, settings: Some(project(None).settings()), digits: 2, folder: PathBuf::new() }).unwrap();
        }
        let film = sharing.film_with(&store).unwrap();
        assert!(film.id == "a" && film.settings.as_ref().unwrap().names == names);
        store.set_film_settings("a", film.settings.as_ref().unwrap()).unwrap();
        assert!(sharing.film_with(&store).is_none(), "it has them now");
        assert!(store.film("b").unwrap().settings.unwrap().names.is_empty() && Sharing::of(&project(None)).film_with(&store).is_none());
        store.close();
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
