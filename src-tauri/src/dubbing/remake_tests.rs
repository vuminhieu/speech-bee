use super::*;
use crate::{
    dubbing::{
        export_place::{check_free_to_replace_for, check_replace, RefusalCode},
        exports::Export,
        project::Kind,
    },
    ffmpeg::Container,
};
use std::{fs, time::Duration};

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(folder.join("dubbing")).unwrap();
        Self(folder)
    }

    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, name).unwrap();
        path
    }

    fn projects(&self) -> PathBuf {
        self.0.join("dubbing")
    }

    /// A saved dubbing of `film.mp4` that was exported to these places.
    fn exported(&self, places: &[&str]) -> (Project, Video) {
        self.exported_from("film.mp4", places)
    }

    fn exported_from(&self, original: &str, places: &[&str]) -> (Project, Video) {
        let original = self.file(original);
        let mut project = Project::new(original.clone(), Kind::Film, "a".into());
        for place in places {
            let path = self.file(place);
            project.remember_export(Export::of(&path, None).unwrap());
            project.output = Some(path);
        }
        project.save(&self.projects()).unwrap();
        let video = Video { path: original, start: 0.0, seconds: 1.0, speech_track: 0, is_mono: false, sounds: Vec::new(), container: Container::Mp4, is_hdr: false };
        (project, video)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_new_video_goes_beside_the_last_one() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["film (tiếng Việt).mp4", "out/film (tiếng Việt).mp4"]);
    assert_eq!(new_place(&project, &video), temp.0.join("out/film (tiếng Việt 2).mp4"));
    // Counted on, not "2 2".
    let second = temp.file("out/film (tiếng Việt 2).mp4");
    project.remember_export(Export::of(&second, None).unwrap());
    assert_eq!(new_place(&project, &video), temp.0.join("out/film (tiếng Việt 3).mp4"));
    project.adds = Adds::Subtitles;
    assert_eq!(new_place(&project, &video), temp.0.join("out/film (vietsub).mp4"));
}

#[test]
fn a_video_without_a_name_is_called_exactly_like_the_original() {
    let temp = Temp::new();
    let (project, video) = temp.exported_from("Phim  lạ .v2.mp4", &[]);
    assert_eq!(new_place(&project, &video), temp.0.join("Phim  lạ .v2 (tiếng Việt).mp4"));
    // Another place for the original changes nothing about the next name.
    let (mut project, video) = temp.exported(&["film (tiếng Việt).mp4"]);
    project.video = temp.file("moved.mp4");
    assert_eq!(new_place(&project, &video), temp.0.join("film (tiếng Việt 2).mp4"));
}

#[test]
fn a_name_the_user_made_up_gets_a_number() {
    let temp = Temp::new();
    let (project, video) = temp.exported(&["Phần 2.mp4"]);
    assert_eq!(new_place(&project, &video), temp.0.join("Phần 2 2.mp4"));
}

#[test]
fn without_the_last_video_there_is_still_a_place() {
    let temp = Temp::new();
    let (project, video) = temp.exported(&["out/của tôi.mp4"]);
    fs::remove_file(temp.0.join("out/của tôi.mp4")).unwrap();
    assert_eq!(last_video(&project), None);
    assert_eq!(new_place(&project, &video), temp.0.join("out/của tôi.mp4"));
    fs::remove_dir(temp.0.join("out")).unwrap();
    assert_eq!(new_place(&project, &video), temp.0.join("film (tiếng Việt).mp4"));
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::Gone);
}

#[test]
fn a_name_that_was_never_written_is_not_the_last_video() {
    let temp = Temp::new();
    let (mut project, _) = temp.exported(&["film (tiếng Việt).mp4"]);
    project.output = Some(temp.0.join("film (tiếng Việt 2).mp4"));
    assert_eq!(last_video(&project), Some(&*temp.0.join("film (tiếng Việt).mp4")));
}

#[test]
fn only_an_unchanged_video_of_the_app_is_replaced() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["film (tiếng Việt).mp4"]);
    let place = |project: &Project| check_replace(&temp.projects(), project, &video, None);
    let last = temp.0.join("film (tiếng Việt).mp4");
    assert_eq!(place(&project), Ok(last.clone()));
    fs::write(&last, "cut by the user").unwrap();
    assert_eq!(place(&project).unwrap_err().code, RefusalCode::ChangedOutside);
    project.exports.clear();
    assert_eq!(place(&project).unwrap_err().code, RefusalCode::NotOurs);
}

#[test]
fn one_kind_of_video_does_not_replace_another() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["film (tiếng Việt 2).mp4"]);
    assert!(check_replace(&temp.projects(), &project, &video, None).is_ok());
    project.adds = Adds::Subtitles;
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OtherKind);
    // Recorded export kind refuses another kind even for a custom filename.
    let (mut project, video) = temp.exported(&["của tôi.mp4"]);
    project.exports[0].adds = Some(Adds::Both);
    project.adds = Adds::Subtitles;
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OtherKind);
}

#[test]
fn a_video_that_another_dubbing_was_made_from_is_not_replaced() {
    let temp = Temp::new();
    let (project, video) = temp.exported(&["film (tiếng Việt).mp4"]);
    Project::new(temp.0.join("film (tiếng Việt).mp4"), Kind::Film, "a".into()).save(&temp.projects()).unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OriginalVideo);
}

#[cfg(windows)]
#[test]
fn a_video_open_in_a_player_is_refused_at_once() {
    use std::os::windows::fs::OpenOptionsExt;
    let temp = Temp::new();
    let (_, _) = temp.exported(&["film (tiếng Việt).mp4"]);
    let path = temp.0.join("film (tiếng Việt).mp4");
    // Lets others read and write, but not replace.
    let open = fs::OpenOptions::new().read(true).share_mode(3).open(&path).unwrap();
    assert_eq!(check_free_to_replace_for(&path, Duration::from_millis(80)).unwrap_err().code, RefusalCode::InUse);
    drop(open);
    assert!(check_free_to_replace_for(&path, Duration::from_millis(80)).is_ok());
}

/// Like the window does it.
fn rename(project: &mut Project, typed: &str) {
    let name = project.name_from(typed).unwrap();
    project.rename(name);
}

/// Writes a video there, as the last step does it.
fn write(temp: &Temp, project: &mut Project, name: &str) {
    let path = temp.file(name);
    project.remember_export(Export::of(&path, None).unwrap());
    project.output = Some(path);
}

#[test]
fn a_video_is_called_like_the_user_named_it() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&[]);
    rename(&mut project, "Hố đen: là gì?");
    assert_eq!(project.title(), "Hố đen: là gì?");
    assert_eq!(new_place(&project, &video), temp.0.join("Hố đen là gì (tiếng Việt).mp4"));
    temp.file("Hố đen là gì (tiếng Việt).mp4");
    assert_eq!(new_place(&project, &video), temp.0.join("Hố đen là gì (tiếng Việt 2).mp4"));
    project.adds = Adds::Voice;
    assert_eq!(new_place(&project, &video), temp.0.join("Hố đen là gì (lồng tiếng).mp4"));
    rename(&mut project, "");
    assert_eq!(new_place(&project, &video), temp.0.join("film (lồng tiếng).mp4"));
}

#[test]
fn a_name_that_no_file_can_have_is_refused() {
    let (project, _) = Temp::new().exported(&[]);
    assert!(project.name_from("???").unwrap_err().contains("tên tệp"));
    assert!(project.name_from(&"dài ".repeat(48)).is_err_and(|e| e.contains("đường dẫn")), "with its folder");
    // The name it has anyway, which must stay what it is.
    assert_eq!(project.name_from("film"), Ok(None));
    let spaced = Project::new("D:/Phim  lạ.mp4".into(), Kind::Film, "a".into());
    assert_eq!(spaced.name_from("Phim  lạ"), Ok(None));
    // Saved by a version that did not look.
    let mut old = project;
    old.name = Some("???".into());
    assert_eq!(old.file_stem(), "film");
}

#[test]
fn after_a_new_name_the_next_video_has_it() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["out/film (tiếng Việt 2).mp4"]);
    rename(&mut project, "Hố đen");
    assert_eq!(new_place(&project, &video), temp.0.join("out/Hố đen (tiếng Việt).mp4"), "in the folder of the last one");
    project.save(&temp.projects()).unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None), Ok(temp.0.join("out/film (tiếng Việt 2).mp4")), "to be replaced it keeps its name");
    // Written over under the old name: a new file still gets the new one.
    write(&temp, &mut project, "out/film (tiếng Việt 2).mp4");
    assert_eq!(new_place(&project, &video), temp.0.join("out/Hố đen (tiếng Việt).mp4"));
    write(&temp, &mut project, "out/Hố đen (tiếng Việt).mp4");
    assert_eq!(new_place(&project, &video), temp.0.join("out/Hố đen (tiếng Việt 2).mp4"));
    // And once more, also back to the first.
    rename(&mut project, "Lỗ đen");
    rename(&mut project, "Lỗ đen sâu");
    assert_eq!(new_place(&project, &video), temp.0.join("out/Lỗ đen sâu (tiếng Việt).mp4"));
    rename(&mut project, "");
    assert_eq!(new_place(&project, &video), temp.0.join("out/film (tiếng Việt).mp4"));
}

#[test]
fn a_name_from_the_save_window_stays() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["của tôi.mp4"]);
    rename(&mut project, "Hố đen");
    assert_eq!(new_place(&project, &video), temp.0.join("của tôi 2.mp4"));
    // Chosen after the new name.
    let (mut project, video) = temp.exported(&["film (tiếng Việt).mp4"]);
    rename(&mut project, "Hố đen");
    write(&temp, &mut project, "bản cuối.mp4");
    assert_eq!(new_place(&project, &video), temp.0.join("bản cuối 2.mp4"));
}

#[test]
fn a_name_from_before_files_followed_it_is_used_from_now_on() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&["film (tiếng Việt).mp4"]);
    project.name = Some("Hố đen".into());
    let mut saved = serde_json::to_value(&project).unwrap();
    saved.as_object_mut().unwrap().remove("renamed").unwrap();
    let project: Project = serde_json::from_value(saved).unwrap();
    assert_eq!(new_place(&project, &video), temp.0.join("Hố đen (tiếng Việt).mp4"));
}

#[test]
fn a_place_nothing_was_written_to_is_left_with_the_old_name() {
    let temp = Temp::new();
    let (mut project, _) = temp.exported(&[]);
    // Cancelled while it was written.
    project.output = Some(temp.0.join("film (tiếng Việt 2).mp4"));
    rename(&mut project, "Hố đen");
    assert_eq!(project.output, None);
    // The user chose these.
    for chosen in ["bản cuối.mp4", "out/film (tiếng Việt).mp4"] {
        project.output = Some(temp.0.join(chosen));
        rename(&mut project, "");
        rename(&mut project, "Hố đen");
        assert_eq!(project.output, Some(temp.0.join(chosen)));
    }
    // An earlier video is still the one to show.
    let (mut project, _) = temp.exported(&["film (tiếng Việt).mp4"]);
    let last = project.output.clone();
    project.output = Some(temp.0.join("film (tiếng Việt 2).mp4"));
    rename(&mut project, "Hố đen");
    assert_eq!(project.output, last);
    rename(&mut project, "Lỗ đen");
    assert_eq!(project.output, last, "it is there");
}

#[test]
fn default_new_place_follows_renamed_project_and_video_kind() {
    let temp = Temp::new();
    let (mut project, video) = temp.exported(&[]);
    rename(&mut project, "Hố đen");
    project.adds = Adds::Subtitles;
    assert_eq!(new_place(&project, &video), temp.0.join("Hố đen (vietsub).mp4"));
    let (mut project, video) = temp.exported(&["out/film (tiếng Việt).mp4"]);
    project.adds = Adds::Voice;
    assert_eq!(new_place(&project, &video), temp.0.join("out/film (lồng tiếng).mp4"));
    rename(&mut project, "Hố đen");
    assert_eq!(new_place(&project, &video), temp.0.join("out/Hố đen (lồng tiếng).mp4"));
}
