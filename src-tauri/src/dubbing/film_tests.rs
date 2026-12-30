use super::*;
use crate::{
    dubbing::{
        export_place::check_replace,
        exports::Export,
        project::{Kind, Language},
        remake::{last_video, new_place},
    },
    ffmpeg::{Container, Video},
};
use std::fs;
use tauri::async_runtime::block_on;

struct Temp {
    folder: PathBuf,
    store: Store,
    library: Library,
}

impl Temp {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(folder.join("dubbing")).unwrap();
        Self { store: Store::open(&folder), library: Library::new(folder.join("dubbing")), folder }
    }

    fn file(&self, name: &str) -> PathBuf {
        let path = self.folder.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, name).unwrap();
        path
    }

    /// `Đường Về` with these episodes, whose videos are called `gốc 7.mp4`.
    fn film(&self, id: &str, numbers: &[&str]) -> Film {
        let settings = Project::new(PathBuf::new(), Kind::Film, "giọng".into()).settings();
        let film = Film { id: id.into(), name: "Đường Về".into(), language: Language::Chinese, settings: Some(settings), digits: 2, folder: folder_for(&self.folder, "Đường Về") };
        self.store.add_film(&film).unwrap();
        for number in numbers {
            let mut project = Project::new(self.file(&format!("{id} gốc {number}.mp4")), Kind::Film, "giọng".into());
            project.film = Some(film.with(number.parse().unwrap()));
            project.save(&self.library.projects).unwrap();
        }
        film
    }

    fn episode(&self, film: &str, number: &str) -> Project {
        let is_it = |project: &Project| project.film.as_ref().is_some_and(|film| film.episode.to_string() == number);
        episodes(&self.library, film).into_iter().find(is_it).unwrap()
    }

    fn write(&self, project: &mut Project, path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "video").unwrap();
        project.remember_export(Export::of(path, None).unwrap());
        project.output = Some(path.into());
        project.save(&self.library.projects).unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        self.store.close();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn video(project: &Project) -> Video {
    Video { path: project.video.clone(), start: 0.0, seconds: 1.0, speech_track: 0, is_mono: false, sounds: Vec::new(), container: Container::Mp4, is_hdr: false }
}

#[test]
fn an_episode_is_called_by_its_film_and_goes_into_its_folder() {
    let temp = Temp::new();
    let film = temp.film("a", &["7"]);
    let project = temp.episode("a", "7");
    assert_eq!(project.title(), "Đường Về - Tập 07");
    assert_eq!(new_place(&project, &video(&project)), temp.folder.join("Đường Về (tiếng Việt)/Đường Về - Tập 07 (tiếng Việt).mp4"));
    assert!(!film.folder.exists(), "only made when something is written");
    let summary = temp.library.list().pop().unwrap();
    assert!(summary.title == "Đường Về - Tập 07" && summary.film == project.film);
}

#[test]
fn a_film_takes_each_episode_and_each_video_once() {
    let temp = Temp::new();
    let film = temp.film("a", &["6", "7-8"]);
    let there = episodes(&temp.library, "a");
    let check = |number: &str, name: &str| check_episode(&there, &film.with(number.parse().unwrap()), &temp.folder.join(name));
    temp.file("mới.mp4");
    assert_eq!(check("9", "mới.mp4"), Ok(()));
    assert!(check("8", "mới.mp4").unwrap_err().contains("tập 7-8"));
    assert!(check("9", "A GỐC 6.mp4").is_err_and(|e| e.contains("tập 6")) || !cfg!(windows));
    let long = Film { folder: temp.folder.join("d".repeat(200)), ..film.clone() };
    assert!(check_episode(&there, &long.with("9".parse().unwrap()), &temp.folder.join("mới.mp4")).unwrap_err().contains("quá dài"));

    let id = temp.episode("a", "6").id;
    assert!(set_episode(&temp.library, &id, "7".parse().unwrap()).is_err());
    assert_eq!(set_episode(&temp.library, &id, "5".parse().unwrap()).unwrap().title(), "Đường Về - Tập 05");
}

#[test]
fn a_new_name_reaches_all_episodes_but_no_file_that_is_there() {
    let temp = Temp::new();
    let film = temp.film("a", &["1", "2"]);
    temp.film("b", &["1"]);
    // Nothing is written yet, so the folder can have the name too.
    let renamed = rename_film(&temp.store, &temp.library, "a", " Đường  Về: Nhà ").unwrap();
    assert!(renamed.name == "Đường Về: Nhà" && renamed.folder == temp.folder.join("Đường Về Nhà (tiếng Việt)"));
    let mut first = temp.episode("a", "1");
    let out = new_place(&first, &video(&first));
    assert_eq!(out, renamed.folder.join("Đường Về Nhà - Tập 01 (tiếng Việt).mp4"));
    assert_eq!(temp.episode("b", "1").title(), "Đường Về - Tập 01");

    temp.write(&mut first, &out);
    let again = rename_film(&temp.store, &temp.library, "a", "Về Nhà").unwrap();
    assert!(again.folder == renamed.folder && out.is_file());
    let first = temp.episode("a", "1");
    assert_eq!(new_place(&first, &video(&first)), renamed.folder.join("Về Nhà - Tập 01 (tiếng Việt).mp4"));
    assert_eq!(check_replace(&temp.library.projects, &first, &video(&first), None), Ok(out));
    assert_eq!(temp.episode("a", "2").title(), "Về Nhà - Tập 02");

    // What cannot be is refused before anything changes.
    for typed in ["", "???", &"dài ".repeat(48)] {
        assert!(rename_film(&temp.store, &temp.library, "a", typed).is_err());
    }
    assert!(temp.store.film("a").unwrap().name == "Về Nhà" && temp.store.film("b").unwrap().name == film.name);
}

#[test]
fn videos_can_go_into_another_folder() {
    let temp = Temp::new();
    temp.film("a", &["1"]);
    let folder = temp.folder.join("Đã dịch");
    assert!(move_film(&temp.store, &temp.library, "a", folder.clone()).is_err(), "not there");
    fs::create_dir(&folder).unwrap();
    move_film(&temp.store, &temp.library, "a", folder.clone()).unwrap();
    let project = temp.episode("a", "1");
    assert_eq!(new_place(&project, &video(&project)), folder.join("Đường Về - Tập 01 (tiếng Việt).mp4"));
    // Chosen by the user, so another name of the film does not change it.
    assert_eq!(rename_film(&temp.store, &temp.library, "a", "Về Nhà").unwrap().folder, folder);
}

#[test]
fn an_episode_that_is_worked_on_gets_the_name_before_it_is_written() {
    let temp = Temp::new();
    temp.film("a", &["1", "2"]);
    let mut working = temp.episode("a", "1");
    let running = block_on(temp.library.begin(&working.id)).unwrap().unwrap();
    // Chosen by the old name, like when a video is made again. Nothing is there yet.
    working.output = Some(new_place(&working, &video(&working)));
    rename_film(&temp.store, &temp.library, "a", "Về Nhà").unwrap();
    assert_eq!((temp.episode("a", "1").title(), temp.episode("a", "2").title()), ("Đường Về - Tập 01".into(), "Về Nhà - Tập 02".into()));
    assert!(ungroup(&temp.store, &temp.library, "a").unwrap_err().contains("Tập 01"));
    assert!(delete_film(&temp.store, &temp.library, "a", |_| panic!("nothing is deleted")).is_err());

    assert!(renew(&temp.store, &mut working) && !renew(&temp.store, &mut working));
    assert_eq!((working.title(), working.output.clone()), ("Về Nhà - Tập 01".into(), None));
    drop(running);
}

#[test]
fn a_new_name_during_the_work_never_leads_over_the_last_video() {
    let temp = Temp::new();
    temp.film("a", &["1"]);
    let mut working = temp.episode("a", "1");
    let last = new_place(&working, &video(&working));
    temp.write(&mut working, &last);
    // It is made again beside the last one.
    working.output = Some(new_place(&working, &video(&working)));
    let running = block_on(temp.library.begin(&working.id)).unwrap().unwrap();
    rename_film(&temp.store, &temp.library, "a", "Về Nhà").unwrap();
    renew(&temp.store, &mut working);
    assert!(working.output.is_none() && last_video(&working) == Some(&*last));
    assert_eq!(new_place(&working, &video(&working)), last.with_file_name("Về Nhà - Tập 01 (tiếng Việt).mp4"));
    // To be replaced, it stays the place.
    working.output = Some(last.clone());
    rename_film(&temp.store, &temp.library, "a", "Nhà").unwrap();
    renew(&temp.store, &mut working);
    assert_eq!(working.output, Some(last));
    drop(running);
}

#[test]
fn names_that_did_not_reach_all_are_told_at_the_next_start() {
    let temp = Temp::new();
    let film = temp.film("a", &["1", "2"]);
    // Cut off right after the database.
    temp.store.rename_film("a", "Về Nhà", &film.folder).unwrap();
    match_films(&temp.store, &temp.library).unwrap();
    assert_eq!((temp.episode("a", "1").title(), temp.episode("a", "2").title()), ("Về Nhà - Tập 01".into(), "Về Nhà - Tập 02".into()));
}

#[test]
fn a_lost_film_is_put_together_again() {
    let mut temp = Temp::new();
    let film = temp.film("a", &["1", "7-8"]);
    temp.film("b", &["3"]);
    let id = temp.episode("a", "1").id;
    temp.library.change(&id, |project| { project.notes = "Lan là chị".into(); Ok(()) }).unwrap();
    // The folder counts as used last when something in it changes.
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(temp.library.projects.join(&id).join("x"), "").unwrap();
    temp.store.close();
    fs::remove_file(temp.folder.join("speech-bee.db")).unwrap();
    temp.store = Store::open(&temp.folder);
    assert!(temp.store.films().unwrap().is_empty());
    match_films(&temp.store, &temp.library).unwrap();
    let found = temp.store.film("a").unwrap();
    assert!(temp.store.films().unwrap().len() == 2 && found.name == film.name && found.folder == film.folder && found.digits == 2);
    assert_eq!(found.settings.unwrap().notes, "Lan là chị");
    assert_eq!(episodes(&temp.library, "a").len(), 2);
}

#[test]
fn episodes_can_be_on_their_own_again() {
    let temp = Temp::new();
    temp.film("a", &["1"]);
    let id = temp.episode("a", "1").id;
    ungroup(&temp.store, &temp.library, "a").unwrap();
    let project = Project::open(&temp.library.projects, &id).unwrap();
    assert!(project.film.is_none() && project.title() == "Đường Về - Tập 01" && temp.store.film("a").is_err());
    assert_eq!(new_place(&project, &video(&project)), temp.folder.join("Đường Về - Tập 01 (tiếng Việt).mp4"));
}

#[test]
fn a_film_goes_with_its_last_episode_and_no_original() {
    let temp = Temp::new();
    temp.film("a", &["1", "2"]);
    let stays = temp.episode("a", "2").id;
    let delete = |id: &str| if id == stays { Ok(false) } else { temp.library.delete(id).map(|()| true) };
    assert_eq!(delete_film(&temp.store, &temp.library, "a", delete), Ok(false));
    assert!(temp.store.film("a").is_ok() && episodes(&temp.library, "a").len() == 1);
    assert_eq!(delete_film(&temp.store, &temp.library, "a", |id| temp.library.delete(id).map(|()| true)), Ok(true));
    assert!(temp.store.film("a").is_err() && temp.folder.join("a gốc 1.mp4").is_file() && temp.folder.join("a gốc 2.mp4").is_file());
}

#[test]
fn a_project_from_before_there_were_films_has_none() {
    let mut saved = serde_json::to_value(Project::new("film.mp4".into(), Kind::Film, "a".into())).unwrap();
    saved.as_object_mut().unwrap().remove("film").unwrap();
    assert!(serde_json::from_value::<Project>(saved).unwrap().film.is_none());
}
