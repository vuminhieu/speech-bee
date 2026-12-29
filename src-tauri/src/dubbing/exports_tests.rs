use super::*;
use crate::dubbing::{
    library::Library,
    project::{Kind, Line, Source, Step},
    read_lines::{READINGS, VOICE_TRACK},
    studio::{after_step, undo_missing, BACKGROUND, DUBBED, ORIGINAL},
};

struct Temp {
    folder: PathBuf,
    library: Library,
}

impl Temp {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        Self { library: Library::new(folder.join("dubbing")), folder }
    }

    fn file(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.folder.join(name);
        fs::write(&path, contents).unwrap();
        path
    }

    /// A dubbing with all its working files whose video was exported.
    fn finished(&self, video: &Path, exported: &[&Path]) -> Project {
        let mut project = Project::new(video.into(), Kind::Film, "voice".into());
        let file = fs::metadata(video).unwrap();
        project.source = Some(Source { seconds: 1.0, bytes: file.len(), modified: file.modified().unwrap() });
        project.lines = vec![Line { vi: "một".into(), spoken: Some("một".into()), ..Line::new(0.0, 1.0, "One.".into()) }];
        Step::ALL.into_iter().for_each(|step| project.finish(step));
        for path in exported {
            project.remember_export(Export::of(path, None).unwrap());
        }
        project.output = exported.last().map(|path| path.to_path_buf());
        project.save(&self.library.projects).unwrap();
        let folder = self.folder_of(&project);
        fs::create_dir(folder.join(READINGS)).unwrap();
        for (name, bytes) in [(ORIGINAL, 100), (BACKGROUND, 200), (DUBBED, 300), (VOICE_TRACK, 40), ("picture.jpg", 5), ("readings/a.wav", 6)] {
            fs::write(folder.join(name), vec![1; bytes]).unwrap();
        }
        project
    }

    fn folder_of(&self, project: &Project) -> PathBuf {
        self.library.projects.join(&project.id)
    }

    fn open(&self, project: &Project) -> Project {
        Project::open(&self.library.projects, &project.id).unwrap()
    }

    /// Those that may be deleted.
    fn offered(&self, project: &Project) -> Vec<PathBuf> {
        let videos = self.library.videos(&project.id).unwrap().videos;
        videos.into_iter().filter(|video| video.kept_because.is_none()).map(|video| video.path).collect()
    }

    fn delete(&self, project: &Project) -> Deleted {
        self.library.delete_with_videos(&project.id, |path| fs::remove_file(path).map_err(|e| e.to_string())).unwrap()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn only_what_was_really_written_is_offered() {
    let temp = Temp::new();
    let (film, out, mine) = (temp.file("a.mp4", "film"), temp.file("a (tiếng Việt).mp4", "dubbed"), temp.file("mine.mp4", "mine"));
    let mut project = temp.finished(&film, &[&out]);
    // The user chose to write over another file, and it did not get that far.
    project.output = Some(mine.clone());
    project.undo(&[Step::Write]);
    project.save(&temp.library.projects).unwrap();
    assert_eq!(temp.offered(&project), [out.clone()]);
    assert_eq!(temp.library.videos(&project.id).unwrap().unknown, Some(mine.clone()));
    assert!(temp.delete(&project).deleted);
    assert!(mine.is_file() && film.is_file() && !out.exists());
}

#[test]
fn a_video_that_was_replaced_stays() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let project = temp.finished(&film, &[&out]);
    fs::write(&out, "something longer").unwrap();
    let videos = temp.library.videos(&project.id).unwrap().videos;
    assert!(videos[0].kept_because.as_ref().unwrap().contains("thay đổi"));
    assert!(temp.delete(&project).deleted && out.is_file());
}

#[test]
fn a_video_that_another_dubbing_was_made_from_stays() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let first = temp.finished(&film, &[&out]);
    // Written in another way, as the user may have typed it.
    let same = temp.folder.join(".").join("B.MP4");
    let second = temp.finished(if cfg!(windows) { &same } else { &out }, &[]);
    let videos = temp.library.videos(&first.id).unwrap().videos;
    assert!(videos[0].kept_because.as_ref().unwrap().contains("video gốc"));
    assert!(temp.delete(&first).deleted && out.is_file());
    assert!(temp.delete(&second).deleted && out.is_file());
}

#[test]
fn nothing_is_offered_while_a_dubbing_cannot_be_read() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let (project, broken) = (temp.finished(&film, &[&out]), temp.finished(&film, &[]));
    fs::write(temp.folder_of(&broken).join("project.json"), "{").unwrap();
    assert!(temp.offered(&project).is_empty());
    // Leftovers of a deleted one say nothing about videos.
    fs::remove_file(temp.folder_of(&broken).join("project.json")).unwrap();
    assert_eq!(temp.offered(&project), [out]);
}

#[test]
fn older_dubbings_do_not_know_what_they_wrote() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let mut project = temp.finished(&film, &[]);
    project.output = Some(out.clone());
    project.save(&temp.library.projects).unwrap();
    let path = temp.folder_of(&project).join("project.json");
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for new in ["exports", "trimmed"] {
        assert!(json.as_object_mut().unwrap().remove(new).is_some());
    }
    fs::write(&path, json.to_string()).unwrap();
    let videos = temp.library.videos(&project.id).unwrap();
    assert!(videos.videos.is_empty() && videos.unknown.as_ref() == Some(&out));
    assert!(temp.delete(&project).deleted && out.is_file());
}

#[test]
fn subtitles_go_with_the_video_unless_they_were_corrected() {
    let temp = Temp::new();
    let (film, out, other) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"), temp.file("c.mp4", "dubbed 2"));
    let (ours, corrected) = (temp.file("b.srt", "một"), temp.file("c.srt", "hai, đã sửa"));
    let mut project = temp.finished(&film, &[]);
    project.remember_export(Export::of(&out, Some(ours.clone())).unwrap());
    project.remember_export(Export::of(&other, Some(corrected.clone())).unwrap());
    project.save(&temp.library.projects).unwrap();
    fs::write(temp.folder_of(&project).join(WRITTEN_SUBTITLES), format!("{}\n{}\n", mark(b"m\xe1\xbb\x99t"), mark(b"hai"))).unwrap();
    assert!(temp.delete(&project).deleted);
    assert!(!out.exists() && !other.exists() && !ours.exists() && corrected.is_file());
}

#[test]
fn the_original_is_never_deleted() {
    let temp = Temp::new();
    let film = temp.file("a.mp4", "film");
    let project = temp.finished(&film, &[&temp.folder.join(".").join(if cfg!(windows) { "A.mp4" } else { "a.mp4" })]);
    assert!(temp.offered(&project).is_empty());
    assert!(temp.delete(&project).deleted && film.is_file());
}

#[test]
fn a_refused_video_keeps_the_dubbing() {
    let temp = Temp::new();
    let (film, one, two) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "one"), temp.file("c.mp4", "two"));
    let project = temp.finished(&film, &[&one, &two]);
    let refuse_two = |path: &Path| if path == two { Err("ổ này không có Thùng rác".to_owned()) } else { fs::remove_file(path).map_err(|e| e.to_string()) };
    let result = temp.library.delete_with_videos(&project.id, refuse_two).unwrap();
    assert!(!result.deleted && result.trashed == [one] && two.is_file());
    assert!(result.kept[0].path == two && result.kept[0].reason.contains("Thùng rác"));
    assert_eq!(temp.offered(&project), [two.clone()]);
    // Saying yes without doing it is a refusal too.
    let result = temp.library.delete_with_videos(&project.id, |_| Ok(())).unwrap();
    assert!(!result.deleted && result.kept.len() == 1);
    assert!(temp.delete(&project).deleted && !two.exists());
}

#[cfg(windows)]
#[test]
fn a_dubbing_in_use_is_still_there_and_what_was_trashed_is_told() {
    use std::os::windows::fs::OpenOptionsExt;
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let project = temp.finished(&film, &[&out]);
    let in_use = fs::OpenOptions::new().read(true).share_mode(0).open(temp.folder_of(&project).join(VOICE_TRACK)).unwrap();
    let result = temp.delete(&project);
    assert!(!result.deleted && result.trashed == [out] && result.kept[0].path == temp.folder_of(&project));
    assert!(temp.library.list()[0].problem.is_none() && temp.library.delete(&project.id).is_err());
    assert!(temp.open(&project).exports.is_empty());
    drop(in_use);
    assert!(temp.delete(&project).deleted && !temp.folder_of(&project).exists());
}

#[test]
fn without_the_choice_no_video_is_touched() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let project = temp.finished(&film, &[&out]);
    temp.library.delete(&project.id).unwrap();
    assert!(film.is_file() && out.is_file() && !temp.folder_of(&project).exists());
}

#[test]
fn writing_again_replaces_what_was_known() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let mut project = temp.finished(&film, &[&out]);
    fs::write(&out, "dubbed again").unwrap();
    project.remember_export(Export::of(&out, None).unwrap());
    assert_eq!(project.exports.len(), 1);
    project.save(&temp.library.projects).unwrap();
    assert_eq!(temp.offered(&project), [out]);
}

#[test]
fn trimming_removes_three_files_and_nothing_else() {
    let temp = Temp::new();
    let (film, out) = (temp.file("a.mp4", "film"), temp.file("b.mp4", "dubbed"));
    let project = temp.finished(&film, &[&out]);
    let summary = |library: &Library| library.list().into_iter().find(|s| s.id == project.id).unwrap();
    let before = summary(&temp.library);
    assert!(before.freeable == 600 && before.bytes > 651);
    assert_eq!(temp.library.trim(&project.id).unwrap(), 600);
    let folder = temp.folder_of(&project);
    let mut left: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["picture.jpg", "project.json", "readings", "voice.wav"]);
    assert!(film.is_file() && out.is_file() && folder.join("readings/a.wav").is_file());
    let after = summary(&temp.library);
    assert!(after.trimmed && after.exported && after.freeable == 0);
    assert!(temp.library.trim(&project.id).is_err());
}

#[test]
fn trimming_is_refused_when_it_could_not_be_undone() {
    let temp = Temp::new();
    let refused = |project: &Project| {
        let listed = temp.library.list().into_iter().find(|s| s.id == project.id).unwrap().freeable;
        assert!(temp.library.trim(&project.id).is_err() && listed == 0 && temp.folder_of(project).join(DUBBED).is_file());
    };
    let film = temp.file("a.mp4", "film");
    let mut unfinished = temp.finished(&film, &[]);
    unfinished.undo(&[Step::Write]);
    unfinished.save(&temp.library.projects).unwrap();
    refused(&unfinished);
    let voiceless = temp.finished(&film, &[]);
    fs::remove_file(temp.folder_of(&voiceless).join(VOICE_TRACK)).unwrap();
    refused(&voiceless);
    let good = temp.finished(&film, &[]);
    let running = temp.library.begin_for_queue(&good.id).unwrap();
    assert!(temp.library.trim(&good.id).is_err());
    drop(running);
    fs::write(&film, "another film").unwrap();
    refused(&good);
    fs::remove_file(&film).unwrap();
    refused(&good);
}

/// What is left to do, one after the other, as if every step made its file.
fn steps_left(temp: &Temp, project: &mut Project, stop_after: usize) -> Vec<Step> {
    let folder = temp.folder_of(project);
    undo_missing(&folder, project);
    let mut done = Vec::new();
    while let Some(step) = project.next_step().filter(|&step| step <= Step::Mix && done.len() < stop_after) {
        match step {
            Step::RemoveVoice => [ORIGINAL, BACKGROUND].map(|name| fs::write(folder.join(name), "new").unwrap()).len(),
            Step::Mix => fs::write(folder.join(DUBBED), "new").map(|()| 1).unwrap(),
            _ => 0,
        };
        after_step(project, step);
        project.save(&temp.library.projects).unwrap();
        done.push(step);
    }
    done
}

#[test]
fn a_trimmed_dubbing_is_made_again_without_reading() {
    let temp = Temp::new();
    let film = temp.file("a.mp4", "film");
    let id = temp.finished(&film, &[]);
    temp.library.trim(&id.id).unwrap();
    let mut project = temp.open(&id);
    assert_eq!(steps_left(&temp, &mut project, 9), [Step::RemoveVoice, Step::Mix]);
    assert!(!project.trimmed && project.next_step().is_none());
}

#[test]
fn stopping_halfway_does_not_forget_the_export() {
    let temp = Temp::new();
    let film = temp.file("a.mp4", "film");
    let id = temp.finished(&film, &[]);
    temp.library.trim(&id.id).unwrap();
    assert_eq!(steps_left(&temp, &mut temp.open(&id), 1), [Step::RemoveVoice]);
    let mut again = temp.open(&id);
    assert!(again.trimmed && again.is_finished(Step::Write));
    assert_eq!(steps_left(&temp, &mut again, 9), [Step::Mix]);
    assert!(again.next_step().is_none());
}

#[test]
fn changes_after_trimming_need_another_export() {
    let temp = Temp::new();
    let film = temp.file("a.mp4", "film");
    let id = temp.finished(&film, &[]);
    temp.library.trim(&id.id).unwrap();
    let change = crate::dubbing::edit::LineChange { index: 0, vi: Some("khác".into()), skip: None, en: None, voice: None, emotion: None };
    let mut project = temp.library.change(&id.id, |p| p.change_lines(vec![change])).unwrap();
    assert_eq!(steps_left(&temp, &mut project, 9), [Step::Read, Step::RemoveVoice, Step::Mix]);
    assert!(!project.trimmed && project.next_step() == Some(Step::Write));
}

#[test]
fn trimming_that_was_cut_off_is_understood() {
    let temp = Temp::new();
    let film = temp.file("a.mp4", "film");
    let make = |gone: &[&str]| {
        let mut project = temp.finished(&film, &[]);
        project.trimmed = true;
        gone.iter().for_each(|name| fs::remove_file(temp.folder_of(&project).join(name)).unwrap());
        steps_left(&temp, &mut project, 9)
    };
    assert_eq!(make(&[ORIGINAL]), []);
    assert_eq!(make(&[ORIGINAL, BACKGROUND]), [Step::RemoveVoice, Step::Mix]);
    assert_eq!(make(&[DUBBED]), [Step::Mix]);
    assert_eq!(make(&[VOICE_TRACK]), [Step::Read, Step::Mix]);
    // Nothing was removed yet: nothing to do, and nothing to offer either.
    let mut project = temp.finished(&film, &[]);
    project.trimmed = true;
    assert!(undo_missing(&temp.folder_of(&project), &mut project) && !project.trimmed);
}

#[test]
#[ignore = "puts a tiny file into the real recycle bin"]
fn the_recycle_bin_takes_a_file() {
    let temp = Temp::new();
    let file = temp.file("Speech Bee thử Thùng rác.txt", "có thể xóa");
    to_recycle_bin(&file).unwrap();
    assert!(!file.exists());
}

#[test]
fn problems_belong_to_the_newest_video_that_is_there() {
    let folder = std::env::temp_dir().join(format!("speech-bee-problems-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&folder).unwrap();
    let mut project = Project::new("film.mp4".into(), Kind::Film, "a".into());
    assert_eq!(places_to_watch(&project), 0);
    let problem = Problem { fault: crate::dubbing::compare::Fault::OtherSound, from: 1.0, until: 2.0 };
    for (name, problems) in [("a.mp4", Some(vec![problem; 2])), ("b.mp4", Some(vec![problem])), ("c.mp4", None)] {
        fs::write(folder.join(name), "x").unwrap();
        project.remember_export(Export { problems, ..Export::of(&folder.join(name), None).unwrap() });
    }
    // Nobody looked into the newest one.
    assert_eq!(places_to_watch(&project), 0);
    fs::remove_file(folder.join("c.mp4")).unwrap();
    assert_eq!(places_to_watch(&project), 1);
    fs::remove_file(folder.join("b.mp4")).unwrap();
    assert_eq!(places_to_watch(&project), 2);
    accept_video(&mut project);
    assert_eq!(places_to_watch(&project), 0);
    assert_eq!(project.exports[1].problems.as_ref().map(Vec::len), Some(1), "others keep theirs");
    fs::remove_dir_all(&folder).unwrap();

    // Version 0.9.1 did not look into videos.
    let mut saved = serde_json::to_value(&project.exports[1]).unwrap();
    assert_eq!(saved["problems"][0]["fault"], "otherSound");
    saved.as_object_mut().unwrap().remove("problems");
    assert_eq!(serde_json::from_value::<Export>(saved).unwrap().problems, None);
}
