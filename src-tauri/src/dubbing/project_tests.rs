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
