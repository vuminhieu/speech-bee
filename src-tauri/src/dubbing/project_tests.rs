use super::*;

fn temp_folder() -> PathBuf {
    std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()))
}

fn example() -> Project {
    let mut project = Project::new(PathBuf::from(r"D:\Phim hay\Tập 1 – mở đầu.mkv"), Kind::Film, "giong_kenh_cu".into());
    project.notes = "Anna là chị của Tom".into();
    project.lines = vec![
        Line { vi: "Chào anh.".into(), ..Line::new(1.25, 2.5, "Hello there.".into()) },
        Line { vi: "Ổn mà.".into(), spoken: Some("Ổn.".into()), skip: true, ..Line::new(3.0, 9.75, "It's \"fine\"".into()) },
    ];
    project
}

#[test]
fn project_round_trip() {
    let folder = temp_folder();
    let mut project = example();
    project.finish(Step::Listen);
    project.save(&folder).unwrap();
    let opened = Project::open(&folder, &project.id).unwrap();
    assert_eq!(opened, project);
    // Saving again replaces the file and leaves nothing else behind.
    project.lines[0].vi = "Xin chào.".into();
    project.save(&folder).unwrap();
    assert_eq!(Project::open(&folder, &project.id).unwrap().lines[0].vi, "Xin chào.");
    assert_eq!(fs::read_dir(folder.join(&project.id)).unwrap().count(), 1);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_unreadable_project_is_reported_not_deleted() {
    let folder = temp_folder();
    let project = example();
    project.save(&folder).unwrap();
    let file = folder.join(&project.id).join(PROJECT_FILE);
    let saved = fs::read_to_string(&file).unwrap();
    // A newer app may also have renamed fields, which must not hide the reason.
    let newer = saved.replacen("\"version\": 1", "\"version\": 99", 1).replacen("originalVoice", "renamed", 1);
    for (broken, reason) in [(saved[..saved.len() / 2].to_owned(), "EOF"), (newer, "phiên bản Speech Bee khác")] {
        fs::write(&file, &broken).unwrap();
        let error = Project::open(&folder, &project.id).unwrap_err();
        assert!(error.contains(&file.display().to_string()) && error.contains(reason), "{error}");
        assert_eq!(fs::read_to_string(&file).unwrap(), broken);
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn saving_is_all_or_nothing() {
    let folder = temp_folder();
    let mut project = example();
    project.save(&folder).unwrap();
    // The new version cannot be written: something is in the way of the temporary file.
    fs::create_dir(folder.join(&project.id).join(format!("{PROJECT_FILE}.new"))).unwrap();
    project.lines.clear();
    assert!(project.save(&folder).is_err());
    assert_eq!(Project::open(&folder, &project.id).unwrap().lines.len(), 2);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_unfinished_step_is_done_again() {
    let mut project = example();
    assert_eq!(project.next_step(), Some(Step::Listen));
    project.finish(Step::Listen);
    project.finish(Step::Listen);
    // Some lines are translated already, but the step was cut off.
    assert_eq!(project.next_step(), Some(Step::Translate));
    for step in Step::ALL {
        project.finish(step);
    }
    assert_eq!(project.next_step(), None);
}

#[test]
fn a_copied_project_does_not_overwrite_the_one_it_came_from() {
    let folder = temp_folder();
    let project = example();
    project.save(&folder).unwrap();
    fs::create_dir(folder.join("copy")).unwrap();
    fs::copy(folder.join(&project.id).join(PROJECT_FILE), folder.join("copy").join(PROJECT_FILE)).unwrap();
    let mut copy = Project::open(&folder, "copy").unwrap();
    copy.lines.clear();
    copy.save(&folder).unwrap();
    assert_eq!(Project::open(&folder, &project.id).unwrap(), project);
    assert!(Project::open(&folder, "copy").unwrap().lines.is_empty());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_id_from_outside_cannot_leave_the_folder() {
    let folder = temp_folder();
    for id in ["", "..", r"..\other", "a/b", "C:"] {
        assert!(Project::open(&folder, id).unwrap_err().contains("không hợp lệ"), "{id}");
    }
}

#[test]
fn an_older_project_counts_as_approved() {
    let folder = temp_folder();
    let mut project = example();
    project.save(&folder).unwrap();
    let file = folder.join(&project.id).join(PROJECT_FILE);
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert!(saved.as_object_mut().unwrap().remove("approved").is_some());
    fs::write(&file, saved.to_string()).unwrap();
    assert!(Project::open(&folder, &project.id).unwrap().approved);
    project.approved = false;
    project.save(&folder).unwrap();
    assert!(!Project::open(&folder, &project.id).unwrap().approved);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn nothing_is_read_before_the_translation_is_approved() {
    let mut project = example();
    assert_eq!(Step::ALL.map(|step| project.last_allowed(step)), Step::ALL);
    assert!(project.check_approved().is_ok());
    project.approved = false;
    assert_eq!([Step::Listen, Step::Translate, Step::Mix, Step::Write].map(|step| project.last_allowed(step)), [Step::Listen, Step::Translate, Step::Translate, Step::Translate]);
    assert!(project.check_approved().is_err());
}

#[test]
fn only_a_complete_translation_can_be_approved() {
    let mut project = example();
    project.approved = false;
    project.finish(Step::Listen);
    assert!(!project.waits_for_review() && project.approve().is_err());
    project.finish(Step::Translate);
    assert!(project.waits_for_review());
    // Its English was corrected, so the old translation is gone.
    project.lines[0].vi.clear();
    let error = project.approve().unwrap_err();
    assert!(error.contains("1 câu") && !project.approved, "{error}");
    // Nothing is missing where the user emptied a line, or it could not be translated.
    project.lines[0].edited = true;
    project.lines.push(Line { skip: true, ..Line::new(10.0, 11.0, "???".into()) });
    project.approve().unwrap();
    assert!(project.approved && !project.waits_for_review() && project.next_step() == Some(Step::Read));
    assert!(project.approve().is_err());
}

#[test]
fn missing_translations_are_made_when_the_work_goes_on() {
    let mut project = example();
    project.approved = false;
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.translate_missing();
    assert_eq!(project.next_step(), Some(Step::Read));
    project.lines[0].vi.clear();
    project.translate_missing();
    assert_eq!(project.next_step(), Some(Step::Translate));
    // An approved one goes on with what it has.
    project.finish(Step::Translate);
    project.approved = true;
    project.translate_missing();
    assert_eq!(project.next_step(), Some(Step::Read));
}

#[test]
fn a_project_from_before_the_choice_gets_voice_and_subtitles() {
    let folder = temp_folder();
    let mut project = example();
    project.adds = Adds::Subtitles;
    project.save(&folder).unwrap();
    assert_eq!(Project::open(&folder, &project.id).unwrap().adds, Adds::Subtitles);
    let file = folder.join(&project.id).join(PROJECT_FILE);
    let old = fs::read_to_string(&file).unwrap().replacen("\"adds\": \"subtitles\",", "", 1);
    assert!(!old.contains("adds"));
    fs::write(&file, old).unwrap();
    assert_eq!(Project::open(&folder, &project.id).unwrap().adds, Adds::Both);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_chosen_place_is_kept_until_something_was_written_there() {
    let folder = temp_folder();
    fs::create_dir(&folder).unwrap();
    let out = folder.join("film.mp4");
    let mut project = example();
    let left = |project: &mut Project| { project.output = Some(out.clone()); project.leave_written_output(); project.output.is_some() };
    assert!(left(&mut project), "the export was stopped before");
    // Never over a file, whoever made it.
    fs::write(&out, "").unwrap();
    assert!(!left(&mut project));
    project.remember_export(Export::of(&out, None).unwrap());
    fs::remove_file(&out).unwrap();
    assert!(!left(&mut project), "written once, and deleted by the user");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_project_from_before_there_was_a_choice_is_english() {
    let project = Project::new("film.mp4".into(), Kind::Film, "a".into());
    let mut saved = serde_json::to_value(&project).unwrap();
    assert_eq!(saved["language"], "english");
    saved.as_object_mut().unwrap().remove("language");
    assert_eq!(serde_json::from_value::<Project>(saved.clone()).unwrap().language, Language::English);
    for language in Language::ALL {
        saved["language"] = language.id().into();
        assert_eq!(serde_json::from_value::<Project>(saved.clone()).unwrap().language, language);
    }
}

#[test]
fn names_of_another_episode_lead_to_a_new_translation_but_keep_what_the_user_wrote() {
    let name = |name: &str, heard: &str| Name { name: name.into(), heard: heard.into() };
    let mut project = example();
    project.lines = vec![Line { vi: "máy dịch".into(), ..Line::new(0.0, 1.0, "One.".into()) }, Line { vi: "tôi viết".into(), edited: true, ..Line::new(1.0, 2.0, "Two.".into()) }];
    (project.names, project.notes, project.approved) = (vec![name("Peter", "Pitter")], "Của tập này.".into(), false);
    project.finished = vec![Step::Listen, Step::Translate];
    let shared = [name("Reggie", "Reggy")];
    assert!(project.take_names(&shared, " "));
    assert_eq!((project.names.len(), project.names[0].name.as_str(), project.notes.as_str()), (2, "Reggie", "Của tập này."));
    assert_eq!((project.lines[0].vi.as_str(), project.lines[1].vi.as_str(), project.next_step()), ("", "tôi viết", Some(Step::Translate)));
    // The same once more changes nothing.
    project.finish(Step::Translate);
    assert!(!project.take_names(&shared, "") && project.next_step() != Some(Step::Translate));
    // Notes of both are kept, and only once.
    assert!(project.take_names(&shared, "Của cả bộ.") && project.notes == "Của cả bộ.\nCủa tập này.");
    assert!(!project.take_names(&shared, "Của cả bộ."));
}

#[test]
fn names_it_has_already_change_nothing() {
    let name = |name: &str, heard: &str| Name { name: name.into(), heard: heard.into() };
    let mut project = example();
    project.names = vec![name("Lan", "兰"), name("Minh", "明")];
    project.finish(Step::Translate);
    assert!(!project.take_names(&[name("Minh", "明")], "") && project.is_finished(Step::Translate), "the order alone means nothing");
    assert!(project.take_names(&[name("Hoa", "花"), name("Minh", "敏")], ""));
    assert_eq!(project.names, [name("Hoa", "花"), name("Minh", "敏"), name("Lan", "兰")]);
}

/// Lines are told apart by their times, also after they were saved.
#[test]
fn times_are_the_same_after_saving() {
    let folder = temp_folder();
    let mut project = example();
    project.lines = (0..2000).map(|i| f64::from(i) * 1.7 + 1.0 / 3.0).chain([1959.2259999999999]).map(|start| Line::new(start, start + 0.1, "a".into())).collect();
    project.save(&folder).unwrap();
    assert!(Project::open(&folder, &project.id).unwrap().lines == project.lines);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn deleted_lines_are_saved_and_older_projects_have_none() {
    let folder = temp_folder();
    let mut project = example();
    project.removed = vec![Removed { line: project.lines.remove(0), before: 1 }];
    project.save(&folder).unwrap();
    assert_eq!(Project::open(&folder, &project.id).unwrap(), project);
    let file = folder.join(&project.id).join(PROJECT_FILE);
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert!(saved.as_object_mut().unwrap().remove("removed").is_some());
    fs::write(&file, saved.to_string()).unwrap();
    project.removed.clear();
    assert_eq!(Project::open(&folder, &project.id).unwrap(), project);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn replace_permission_is_never_persisted_and_older_exports_open_cleanly() {
    let folder = temp_folder();
    let mut project = example();
    let video_file = folder.join("out.mp4");
    fs::create_dir_all(&folder).unwrap();
    fs::write(&video_file, "exported").unwrap();
    let mark = crate::dubbing::export_place::FileMark::of(&video_file).unwrap();
    project.replaces = Some(mark);
    project.remember_export(Export::of(&video_file, None).unwrap().with_adds(Adds::Subtitles));
    project.save(&folder).unwrap();

    let raw = fs::read_to_string(folder.join(&project.id).join(PROJECT_FILE)).unwrap();
    assert!(!raw.contains("replaces"), "replace permission must never be written to disk");
    let opened = Project::open(&folder, &project.id).unwrap();
    assert_eq!(opened.replaces, None);
    assert_eq!(opened.exports[0].adds, Some(Adds::Subtitles));

    // Older project.json without `Export.adds` opens cleanly with `adds: None`.
    let mut saved: serde_json::Value = serde_json::from_str(&raw).unwrap();
    saved["exports"][0].as_object_mut().unwrap().remove("adds");
    fs::write(folder.join(&project.id).join(PROJECT_FILE), saved.to_string()).unwrap();
    let older = Project::open(&folder, &project.id).unwrap();
    assert_eq!(older.exports[0].adds, None);
    assert_eq!(older.pending_export, None);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn restoring_before_export_reverts_export_settings_while_keeping_read_lines() {
    let mut project = example();
    project.adds = Adds::Both;
    project.burn_subtitles = false;
    project.output = Some(PathBuf::from("old.mp4"));
    Step::ALL.into_iter().for_each(|step| project.finish(step));

    let before = project.snapshot_before_export();
    // Simulate changing export options and reading an edited line before cancelling.
    project.change_result(Adds::Subtitles, true);
    project.output = Some(PathBuf::from("new.mp4"));
    project.lines[0].vi = "Đã sửa.".into();
    project.lines[0].spoken = Some("Đã sửa.".into());
    project.finish(Step::Read);

    project.restore_before_export(&before);
    assert_eq!(project.adds, Adds::Both);
    assert!(!project.burn_subtitles);
    assert_eq!(project.output, Some(PathBuf::from("old.mp4")));
    assert!(project.is_finished(Step::Write));
    assert_eq!(project.lines[0].vi, "Đã sửa.");
    assert_eq!(project.lines[0].spoken.as_deref(), Some("Đã sửa."));
    assert!(project.is_finished(Step::Read));
}

#[test]
fn asked_words_round_trips_and_infers_older_projects() {
    let folder = temp_folder();
    let mut project = example();
    project.asked_words = Some(AskedWords::SourceFile);
    project.save(&folder).unwrap();
    let opened = Project::open(&folder, &project.id).unwrap();
    assert_eq!(opened.asked_words, Some(AskedWords::SourceFile));
    assert_eq!(opened.effective_asked_words(), Some(AskedWords::SourceFile));

    // Older project.json without `askedWords` opens cleanly with `None`.
    let file = folder.join(&project.id).join(PROJECT_FILE);
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert!(saved.as_object_mut().unwrap().remove("askedWords").is_some());
    fs::write(&file, saved.to_string()).unwrap();
    let mut older = Project::open(&folder, &project.id).unwrap();
    assert_eq!(older.asked_words, None);
    // Listening with non-empty `en` cannot tell listening apart from sourceFile -> None.
    assert_eq!(older.effective_asked_words(), None);

    // Video / NotInVideo infer Video.
    older.words_from = WordsFrom::Video;
    assert_eq!(older.effective_asked_words(), Some(AskedWords::Video));
    older.words_from = WordsFrom::NotInVideo;
    assert_eq!(older.effective_asked_words(), Some(AskedWords::Video));

    // Listening with lines that all have empty `en` infers VietnameseFile.
    older.words_from = WordsFrom::Listening;
    older.lines = vec![Line { vi: "Xin chào.".into(), ..Line::new(0.0, 1.0, String::new()) }];
    assert_eq!(older.effective_asked_words(), Some(AskedWords::VietnameseFile));

    // Empty lines list cannot be inferred.
    older.lines.clear();
    assert_eq!(older.effective_asked_words(), None);

    fs::remove_dir_all(folder).unwrap();
}
