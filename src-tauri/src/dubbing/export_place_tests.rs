use super::*;
use crate::{
    dubbing::{
        exports::Export,
        project::{Kind, Source, Step},
    },
    ffmpeg::Container,
};
use std::fs;

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("speech-bee-export-place-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(folder.join("dubbing")).unwrap();
        Self(folder)
    }

    fn file(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }

    fn projects(&self) -> PathBuf {
        self.0.join("dubbing")
    }

    fn project_with_export(&self, name: &str, adds: Adds, finished_write: bool) -> (Project, Video, PathBuf, FileMark) {
        let original = self.file("original.mp4", "original video bytes from camera");
        let mut project = Project::new(original.clone(), Kind::Film, "voice".into());
        let orig_meta = fs::metadata(&original).unwrap();
        project.source = Some(Source { seconds: 10.0, bytes: orig_meta.len(), modified: orig_meta.modified().unwrap() });
        project.adds = adds;
        let out = self.file(name, "exported video bytes");
        project.remember_export(Export::of(&out, None).unwrap().with_adds(adds));
        project.output = Some(out.clone());
        for step in Step::ALL {
            if finished_write || step != Step::Write {
                project.finish(step);
            }
        }
        project.save(&self.projects()).unwrap();
        let mark = FileMark::of(&out).unwrap();
        let video = Video { path: original, start: 0.0, seconds: 10.0, speech_track: 0, is_mono: false, sounds: Vec::new(), container: Container::Mp4, is_hdr: false };
        (project, video, out, mark)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        // Clear read-only flags so cleanup always succeeds on Windows.
        fn clear_readonly(dir: &Path) {
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    clear_readonly(&path);
                } else if let Ok(meta) = fs::metadata(&path) {
                    let mut perms = meta.permissions();
                    if perms.readonly() {
                        perms.set_readonly(false);
                        let _ = fs::set_permissions(&path, perms);
                    }
                }
            }
        }
        clear_readonly(&self.0);
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn check_replace_allows_unchanged_modified_project_and_refuses_when_nothing_changed() {
    let temp = Temp::new();
    let (mut project, video, out, mark) = temp.project_with_export("original (tiếng Việt).mp4", Adds::Both, true);
    assert_eq!(check_replace(&temp.projects(), &project, &video, Some((&out, &mark))).unwrap_err().code, RefusalCode::NothingChanged);

    // Changing burn_subtitles counts as a change and allows replacing the same kind.
    project.change_result(Adds::Both, true);
    assert_eq!(check_replace(&temp.projects(), &project, &video, Some((&out, &mark))), Ok(out));
}

#[test]
fn check_replace_refuses_deleted_latest_export_without_falling_back_to_older() {
    let temp = Temp::new();
    let (mut project, video, first, _) = temp.project_with_export("first (tiếng Việt).mp4", Adds::Both, false);
    let second = temp.file("second (tiếng Việt).mp4", "newer export");
    project.remember_export(Export::of(&second, None).unwrap().with_adds(Adds::Both));
    project.save(&temp.projects()).unwrap();

    // Deleting the newest export must lock replace instead of silently targeting `first`.
    fs::remove_file(&second).unwrap();
    assert!(first.is_file());
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::Gone);
}

#[test]
fn check_replace_refuses_modified_file_and_stale_seen_mark() {
    let temp = Temp::new();
    let (project, video, out, mark) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    let stale = FileMark { bytes: mark.bytes + 1, modified: mark.modified };
    assert_eq!(check_replace(&temp.projects(), &project, &video, Some((&out, &stale))).unwrap_err().code, RefusalCode::ChangedOutside);

    fs::write(&out, "modified externally by editor").unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::ChangedOutside);
}

#[test]
fn check_replace_refuses_other_kind_even_for_custom_filename() {
    let temp = Temp::new();
    let (mut project, video, _, _) = temp.project_with_export("của tôi.mp4", Adds::Both, false);
    project.change_result(Adds::Subtitles, false);
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OtherKind);
}

#[test]
fn check_replace_falls_back_to_name_heuristic_for_legacy_exports_without_adds() {
    let temp = Temp::new();
    let (mut project, video, _, _) = temp.project_with_export("phim (tiếng Việt).mp4", Adds::Both, false);
    project.exports[0].adds = None;
    assert!(check_replace(&temp.projects(), &project, &video, None).is_ok());
    project.change_result(Adds::Subtitles, false);
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OtherKind);
}

#[test]
fn check_replace_refuses_untracked_legacy_output_with_not_ours() {
    let temp = Temp::new();
    let (mut project, video, _, _) = temp.project_with_export("phim (tiếng Việt).mp4", Adds::Both, false);
    project.exports.clear();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::NotOurs);
}

#[test]
fn check_replace_refuses_original_video_of_another_project_including_moved_original() {
    let temp = Temp::new();
    let (project, video, out, _) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    // Another project uses `out` directly as its original video.
    let other = Project::new(out.clone(), Kind::Film, "voice".into());
    other.save(&temp.projects()).unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OriginalVideo);

    // Even if `other.video` points to a moved/old path, matching `source` (size + mtime) still detects it.
    let mut moved = Project::open(&temp.projects(), &other.id).unwrap();
    let meta = fs::metadata(&out).unwrap();
    moved.video = temp.0.join("somewhere-else/old-location.mp4");
    moved.source = Some(Source { seconds: 10.0, bytes: meta.len(), modified: meta.modified().unwrap() });
    moved.save(&temp.projects()).unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OriginalVideo);
}

#[test]
fn check_replace_refuses_when_another_project_is_unreadable() {
    let temp = Temp::new();
    let (project, video, _, _) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    let broken_dir = temp.projects().join("brokenproject123");
    fs::create_dir_all(&broken_dir).unwrap();
    fs::write(broken_dir.join("project.json"), "{invalid json").unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::Unsure);
}

#[test]
fn check_replace_refuses_when_container_changed() {
    let temp = Temp::new();
    let (project, mut video, _, _) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    video.container = Container::Mkv;
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OtherContainer);
}

#[test]
fn check_replace_refuses_readonly_file() {
    let temp = Temp::new();
    let (project, video, out, _) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    let mut perms = fs::metadata(&out).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&out, perms).unwrap();
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::ReadOnly);
    assert_eq!(check_free_to_replace_for(&out, Duration::from_millis(50)).unwrap_err().code, RefusalCode::ReadOnly);
}

#[cfg(windows)]
#[test]
fn check_free_to_replace_detects_readers_even_with_delete_sharing_and_retries_brief_locks() {
    use std::os::windows::fs::OpenOptionsExt;
    let temp = Temp::new();
    let (_, _, out, _) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);

    // A player that opens read-only with FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE (7) is still detected.
    let reader = fs::OpenOptions::new().read(true).share_mode(7).open(&out).unwrap();
    assert_eq!(check_free_to_replace_for(&out, Duration::from_millis(120)).unwrap_err().code, RefusalCode::InUse);
    drop(reader);
    assert!(check_free_to_replace_for(&out, Duration::from_millis(120)).is_ok());

    // A brief antivirus-like lock released within the retry window succeeds.
    let brief = fs::OpenOptions::new().read(true).share_mode(7).open(&out).unwrap();
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        drop(brief);
    });
    assert!(check_free_to_replace_for(&out, Duration::from_millis(600)).is_ok());
    handle.join().unwrap();
}

#[test]
fn resolve_new_validates_folder_and_stem_and_avoids_overwriting_existing_files() {
    let temp = Temp::new();
    let (project, video, out, _) = temp.project_with_export("original (tiếng Việt).mp4", Adds::Both, false);

    // Missing or relative folder -> FolderGone.
    let gone = NamedPlace { folder: temp.0.join("no-such-folder"), stem: "ok".into() };
    assert_eq!(resolve_new(&project, &video, Some(&gone)).unwrap_err().code, RefusalCode::FolderGone);
    let relative = NamedPlace { folder: PathBuf::from("relative"), stem: "ok".into() };
    assert_eq!(resolve_new(&project, &video, Some(&relative)).unwrap_err().code, RefusalCode::FolderGone);

    // Invalid names -> BadName.
    for bad in ["", "   ", "a/b", r"a\b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "CON", "nul.test", "COM1", "LPT9", "..", "name."] {
        let named = NamedPlace { folder: temp.0.clone(), stem: bad.into() };
        assert_eq!(resolve_new(&project, &video, Some(&named)).unwrap_err().code, RefusalCode::BadName, "{bad}");
    }

    // Typing the exact existing export name or original video name produces the next numbered name instead of overwriting.
    let same_as_export = NamedPlace { folder: temp.0.clone(), stem: "original (tiếng Việt)".into() };
    let (resolved, taken) = resolve_new(&project, &video, Some(&same_as_export)).unwrap();
    assert!(taken);
    assert_eq!(resolved, temp.0.join("original (tiếng Việt 2).mp4"));
    assert_ne!(resolved, out);

    // Case-insensitive collision on Windows also produces the next numbered name.
    if cfg!(windows) {
        let upper = NamedPlace { folder: temp.0.clone(), stem: "ORIGINAL (TIẾNG VIỆT)".into() };
        let (resolved, taken) = resolve_new(&project, &video, Some(&upper)).unwrap();
        assert!(taken);
        assert_ne!(resolved.to_string_lossy().to_lowercase(), out.to_string_lossy().to_lowercase());
    }

    let same_as_original = NamedPlace { folder: temp.0.clone(), stem: "original".into() };
    let (resolved, taken) = resolve_new(&project, &video, Some(&same_as_original)).unwrap();
    assert!(taken);
    assert_eq!(resolved, temp.0.join("original 2.mp4"));

    // Numbered name does not become "2 2".
    temp.file("original (tiếng Việt 2).mp4", "second");
    let numbered = NamedPlace { folder: temp.0.clone(), stem: "original (tiếng Việt 2)".into() };
    let (resolved, taken) = resolve_new(&project, &video, Some(&numbered)).unwrap();
    assert!(taken);
    assert_eq!(resolved, temp.0.join("original (tiếng Việt 3).mp4"));
}

#[test]
fn put_in_place_for_new_file_never_overwrites_late_appearing_collision() {
    let temp = Temp::new();
    let existing = temp.file("film (tiếng Việt).mp4", "keep me");
    let existing2 = temp.file("film (tiếng Việt 2).mp4", "keep me too");
    let part = temp.file("film (tiếng Việt 2).mp4.part", "brand new video");

    // Even if `out` appeared right before rename, `put_in_place` moves to `3` and leaves both existing files intact.
    let final_path = put_in_place(&part, &existing2, Adds::Both, None, None, || Ok(())).unwrap();
    assert_eq!(final_path, temp.0.join("film (tiếng Việt 3).mp4"));
    assert_eq!(fs::read_to_string(&existing).unwrap(), "keep me");
    assert_eq!(fs::read_to_string(&existing2).unwrap(), "keep me too");
    assert_eq!(fs::read_to_string(&final_path).unwrap(), "brand new video");
    assert!(!part.exists());
}

#[test]
fn put_in_place_for_replace_checks_seen_mark_and_callback_immediately_before_rename() {
    let temp = Temp::new();
    let (project, video, out, mark) = temp.project_with_export("film (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("film (tiếng Việt).mp4.part", "new video contents");

    // Stale mark refuses and keeps the old file intact.
    let stale = FileMark { bytes: mark.bytes + 99, modified: mark.modified };
    assert!(put_in_place(&part, &out, Adds::Both, Some(&stale), None, || Ok(())).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // Failing check callback refuses and keeps the old file intact.
    assert!(put_in_place(&part, &out, Adds::Both, Some(&mark), None, || Err(refuse(RefusalCode::OriginalVideo))).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // Valid mark and passing check atomically replaces the old file without leaving extra files.
    let final_path = put_in_place(&part, &out, Adds::Both, Some(&mark), None, || {
        check_replace(&temp.projects(), &project, &video, Some((&out, &mark))).map(|_| ())
    })
    .unwrap();
    assert_eq!(final_path, out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "new video contents");
    assert!(!part.exists());
}

#[cfg(windows)]
#[test]
fn file_mark_from_windows_handle_matches_metadata_mark() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION};

    let temp = Temp::new();
    let path = temp.file("sample.mp4", "exact bytes");
    let expected = FileMark::of(&path).unwrap();
    let file = fs::File::open(&path).unwrap();
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.unwrap();
    assert_eq!(file_mark_from_info(&info), Some(expected));
}

#[test]
fn is_same_file_matches_hard_links() {
    let temp = Temp::new();
    let a = temp.file("orig.mp4", "video data");
    let b = temp.0.join("hardlink.mp4");
    fs::hard_link(&a, &b).unwrap();
    assert!(is_same_file(&a, &b));
}

#[test]
fn recover_pending_exports_cleans_only_recorded_app_part_and_restores_previous_state() {
    use crate::dubbing::{library::Library, project::PendingExport};

    let temp = Temp::new();
    let (mut project, _, old_out, _) = temp.project_with_export("film (tiếng Việt).mp4", Adds::Both, true);
    let before = project.snapshot_before_export();
    let recorded_part = temp.file("speech-bee-a1b2c3d4.part", "half-written video");
    let unrelated_part = temp.file("some-other-download.mp4.part", "do not delete me");

    // Simulate an app exit mid-export after changing to Vietsub.
    project.change_result(Adds::Subtitles, true);
    project.output = Some(temp.0.join("film (vietsub).mp4"));
    project.stale_parts.push(recorded_part.clone());
    project.pending_export = Some(PendingExport {
        target: Some(temp.0.join("film (vietsub).mp4")),
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: true,
        before: before.clone(),
        recovered: false,
    });
    project.save(&temp.projects()).unwrap();

    let library = Library::new(temp.projects());
    recover_pending_exports_sync(&library);

    // Only the recorded `speech-bee-<8hex>.part` file was removed; old video and unrelated `.part` stay intact.
    assert!(!recorded_part.exists());
    assert!(unrelated_part.is_file());
    assert!(old_out.is_file());

    let recovered = Project::open(&temp.projects(), &project.id).unwrap();
    assert_eq!(recovered.adds, Adds::Both);
    assert!(!recovered.burn_subtitles);
    assert_eq!(recovered.output, Some(old_out));
    assert!(recovered.is_finished(Step::Write));
    assert_eq!(recovered.replaces, None);
    assert!(recovered.stale_parts.is_empty(), "cleaned part must be removed from stale_parts");
    let pending = recovered.pending_export.as_ref().expect("notice kept for resume");
    assert!(pending.recovered);
    assert_eq!(pending.adds, Adds::Subtitles);
    assert!(pending.burn_subtitles);

    // Running recovery again does nothing once already recovered.
    recover_pending_exports_sync(&library);
    assert!(unrelated_part.is_file());
}

#[test]
fn recover_pending_exports_never_deletes_non_app_part_files_and_drops_invalid_entries() {
    use crate::dubbing::library::Library;

    let temp = Temp::new();
    let (mut project, _, old_out, _) = temp.project_with_export("film (tiếng Việt).mp4", Adds::Both, true);
    let user_part = temp.file("download.mp4.part", "user part");
    let legacy_part = temp.file("film (vietsub).mp4.a1b2c3d4.part", "legacy naming");
    // Inject non-matching entries into `stale_parts`; startup must drop them without deleting any of those files.
    project.stale_parts = vec![old_out.clone(), user_part.clone(), legacy_part.clone()];
    project.save(&temp.projects()).unwrap();

    recover_pending_exports_sync(&Library::new(temp.projects()));
    assert!(old_out.is_file(), "must never delete a video file");
    assert!(user_part.is_file(), "must never delete a user .part file");
    assert!(legacy_part.is_file(), "must only delete exact speech-bee-<8hex>.part files");
    let reloaded = Project::open(&temp.projects(), &project.id).unwrap();
    assert!(reloaded.stale_parts.is_empty(), "non-matching entries must be pruned from stale_parts");
}

#[test]
fn recover_pending_exports_recognizes_video_placed_right_before_crash() {
    use crate::dubbing::{library::Library, project::PendingExport};

    let temp = Temp::new();
    let (mut project, _, old_out, _) = temp.project_with_export("film (tiếng Việt).mp4", Adds::Both, true);
    let before = project.snapshot_before_export();
    // Simulate a crash between rename and immediate save: the new file is already at `target` with `part_mark`.
    let placed = temp.file("film (vietsub).mp4", "completed vietsub export");
    let mark = FileMark::of(&placed).unwrap();
    project.pending_export = Some(PendingExport {
        target: Some(placed.clone()),
        part_mark: Some(mark),
        adds: Adds::Subtitles,
        burn_subtitles: true,
        before,
        recovered: false,
    });
    project.save(&temp.projects()).unwrap();

    recover_pending_exports_sync(&Library::new(temp.projects()));
    let finished = Project::open(&temp.projects(), &project.id).unwrap();
    assert_eq!(finished.pending_export, None);
    assert!(finished.is_finished(Step::Write));
    assert_eq!(finished.output, Some(placed.clone()));
    assert_eq!(finished.adds, Adds::Subtitles);
    assert!(finished.burn_subtitles);
    assert_eq!(finished.exports.last().unwrap().path, placed);
    assert!(old_out.is_file());
}

#[cfg(windows)]
#[test]
fn recover_pending_exports_retains_locked_or_disconnected_stale_parts_and_cleans_on_next_start() {
    use crate::dubbing::{library::Library, project::PendingExport};
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let (mut project, _, _, _) = temp.project_with_export("film (tiếng Việt).mp4", Adds::Both, true);
    let before = project.snapshot_before_export();
    let locked_part = temp.file("speech-bee-deadbeef.part", "locked temp");
    let unlocked_part = temp.file("speech-bee-12345678.part", "stale first run");
    let offline_drive_part = temp.0.join("missing-usb-dir").join("speech-bee-cafebabe.part");
    project.pending_export = Some(PendingExport {
        target: None,
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: false,
        before,
        recovered: false,
    });
    project.stale_parts = vec![locked_part.clone(), unlocked_part.clone(), offline_drive_part.clone()];
    project.save(&temp.projects()).unwrap();

    // Hold `locked_part` open with share_mode(0) so deletion fails on the first startup.
    let lock = fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&locked_part).unwrap();
    let library = Library::new(temp.projects());
    recover_pending_exports_sync(&library);
    assert!(locked_part.is_file());
    assert!(!unlocked_part.exists(), "unlocked stale part was cleaned");
    let mid = Project::open(&temp.projects(), &project.id).unwrap();
    assert!(mid.stale_parts.contains(&locked_part), "failed deletion must not be forgotten");
    assert!(mid.stale_parts.contains(&offline_drive_part), "part in missing folder (unplugged drive) must not be forgotten");
    assert!(!mid.stale_parts.contains(&unlocked_part), "cleaned part must be removed from stale_parts");

    // Dismissing `pending_export` must NOT erase `stale_parts`.
    library
        .change(&project.id, |p| {
            p.pending_export = None;
            Ok(())
        })
        .unwrap();

    // Once unlocked, the next startup still removes `locked_part` and cleans up its entry.
    drop(lock);
    recover_pending_exports_sync(&library);
    assert!(!locked_part.exists());
    let done = Project::open(&temp.projects(), &project.id).unwrap();
    assert!(!done.stale_parts.contains(&locked_part));
    assert!(done.stale_parts.contains(&offline_drive_part));
}

#[test]
fn resolve_new_accepts_uncreated_film_folder_and_enforces_path_length_limit() {
    use crate::dubbing::film::InFilm;

    let temp = Temp::new();
    let (mut project, video, _, _) = temp.project_with_export("original (tiếng Việt).mp4", Adds::Both, false);
    let film_dir = temp.0.join("Phim Mới (tiếng Việt)");
    assert!(!film_dir.exists());
    project.film = Some(InFilm {
        id: "f1".into(),
        name: "Phim Mới".into(),
        episode: "1".parse().unwrap(),
        digits: 2,
        folder: film_dir.clone(),
    });

    // Uncreated film folder is accepted for custom naming of the first episode.
    let named = NamedPlace { folder: film_dir.clone(), stem: "Tập 1 đặc biệt".into() };
    let (resolved, taken) = resolve_new(&project, &video, Some(&named)).unwrap();
    assert!(!taken && resolved == film_dir.join("Tập 1 đặc biệt.mp4"));

    // An unrelated missing folder is still rejected with FolderGone.
    let other_missing = NamedPlace { folder: temp.0.join("not-the-film-folder"), stem: "ok".into() };
    assert_eq!(resolve_new(&project, &video, Some(&other_missing)).unwrap_err().code, RefusalCode::FolderGone);

    // Custom names producing a path over 240 UTF-16 code units are refused with BadName.
    let long_stem = NamedPlace { folder: temp.0.clone(), stem: "a".repeat(235) };
    assert_eq!(resolve_new(&project, &video, Some(&long_stem)).unwrap_err().code, RefusalCode::BadName);
}

#[test]
fn check_replace_refuses_mismatched_seen_path_and_own_original_video() {
    let temp = Temp::new();
    let (mut project, video, out, mark) = temp.project_with_export("out (tiếng Việt).mp4", Adds::Both, false);
    let other_path = temp.file("other (tiếng Việt).mp4", "other file");
    assert_eq!(check_replace(&temp.projects(), &project, &video, Some((&other_path, &mark))).unwrap_err().code, RefusalCode::ChangedOutside);

    // Even if `exports.last()` somehow pointed to the project's own original video, it is refused as OriginalVideo.
    let orig_meta = fs::metadata(&project.video).unwrap();
    project.exports.clear();
    project.remember_export(Export::of(&project.video, None).unwrap().with_adds(Adds::Both));
    let _ = orig_meta;
    assert_eq!(check_replace(&temp.projects(), &project, &video, None).unwrap_err().code, RefusalCode::OriginalVideo);
    assert!(out.is_file());
}

#[cfg(windows)]
#[test]
fn long_paths_above_256_and_300_chars_work_for_both_new_and_replace() {
    let temp = Temp::new();
    // Build nested directories reaching ~256 and ~305 total characters.
    let mut deep_256 = temp.0.clone();
    while deep_256.to_string_lossy().len() < 220 {
        deep_256 = deep_256.join("thu_muc_dai_kiem_thu");
    }
    let mut deep_300 = deep_256.clone();
    while deep_300.to_string_lossy().len() < 270 {
        deep_300 = deep_300.join("them_tang_thu_muc");
    }
    for dir in [&deep_256, &deep_300] {
        fs::create_dir_all(crate::dubbing::write_video::long_path(dir)).unwrap();
        let orig = dir.join("goc_video.mp4");
        fs::write(crate::dubbing::write_video::long_path(&orig), "original long video bytes").unwrap();

        let target = dir.join("tap_01_da_xuat (tiếng Việt).mp4");
        assert!(target.to_string_lossy().len() >= 250, "path len={}", target.to_string_lossy().len());
        let part_new = dir.join("speech-bee-abcd1234.part");
        fs::write(crate::dubbing::write_video::long_path(&part_new), "first export bytes").unwrap();

        // New file placement succeeds past MAX_PATH.
        let placed = put_in_place(&part_new, &target, Adds::Both, None, None, || Ok(())).unwrap();
        assert_eq!(placed, target);
        assert_eq!(fs::read_to_string(crate::dubbing::write_video::long_path(&target)).unwrap(), "first export bytes");

        // Replace check + placement succeeds past MAX_PATH.
        let mut project = Project::new(orig.clone(), Kind::Film, "voice".into());
        project.adds = Adds::Both;
        project.remember_export(Export::of(&target, None).unwrap().with_adds(Adds::Both));
        project.output = Some(target.clone());
        project.save(&temp.projects()).unwrap();
        let video = Video { path: orig.clone(), start: 0.0, seconds: 2.0, speech_track: 0, is_mono: false, sounds: Vec::new(), container: Container::Mp4, is_hdr: false };
        let mark = FileMark::of(&target).unwrap();
        assert_eq!(check_replace(&temp.projects(), &project, &video, Some((&target, &mark))), Ok(target.clone()));

        let part_rep = dir.join("speech-bee-ef567890.part");
        fs::write(crate::dubbing::write_video::long_path(&part_rep), "replaced long video").unwrap();
        let replaced = put_in_place(&part_rep, &target, Adds::Both, Some(&mark), None, || {
            check_replace(&temp.projects(), &project, &video, Some((&target, &mark))).map(|_| ())
        })
        .unwrap();
        assert_eq!(replaced, target);
        assert_eq!(fs::read_to_string(crate::dubbing::write_video::long_path(&target)).unwrap(), "replaced long video");
        assert!(is_same_file(&target, &target));
    }
}

#[cfg(windows)]
#[test]
fn put_in_place_retries_transient_sharing_violations_and_blocks_concurrent_writes() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    // 1. Brief antivirus-like lock on `.part` during new-file move succeeds after retry.
    let target_new = temp.0.join("fresh (tiếng Việt).mp4");
    let part_new = temp.file("fresh (tiếng Việt).mp4.1111aaaa.part", "fresh bytes");
    let lock = fs::OpenOptions::new().read(true).share_mode(1).open(&part_new).unwrap();
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        drop(lock);
    });
    let placed = put_in_place_for(&part_new, &target_new, Adds::Both, None, Duration::from_secs(2), None, || Ok(())).unwrap();
    releaser.join().unwrap();
    assert_eq!(placed, target_new);

    // 2. Brief lock on `out` during replace retries with full check and succeeds once released.
    let (project, video, out, mark) = temp.project_with_export("replace (tiếng Việt).mp4", Adds::Both, false);
    let part_rep = temp.file("speech-bee-2222bbbb.part", "updated bytes");
    let lock = fs::OpenOptions::new().read(true).share_mode(1).open(&out).unwrap();
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        drop(lock);
    });
    let replaced = put_in_place_for(&part_rep, &out, Adds::Both, Some(&mark), Duration::from_secs(2), None, || {
        // While handle is held by `put_replace`, concurrent write open must fail with sharing violation (32).
        let write_attempt = fs::OpenOptions::new().write(true).open(&out);
        assert!(write_attempt.is_err(), "target must not allow concurrent writers while held");
        check_replace(&temp.projects(), &project, &video, Some((&out, &mark))).map(|_| ())
    })
    .unwrap();
    releaser.join().unwrap();
    assert_eq!(replaced, out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "updated bytes");
}

#[cfg(windows)]
#[test]
fn put_replace_refuses_readonly_file_directly_and_zero_file_index_is_unknown() {
    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("ro (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("speech-bee-3333cccc.part", "new bytes");
    let mut perms = fs::metadata(&out).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&out, perms).unwrap();
    assert!(put_in_place_for(&part, &out, Adds::Both, Some(&mark), Duration::from_millis(100), None, || Ok(())).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    assert_eq!(crate::dubbing::write_video::file_id_from_parts(42, 0, 0), None);
    assert_eq!(crate::dubbing::write_video::file_id_from_parts(42, 0, 1), Some((42, 0, 1)));
}

#[cfg(windows)]
#[test]
fn put_replace_unc_fallback_verifies_and_replaces_when_admin_share_is_accessible() {
    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("unc_test (tiếng Việt).mp4", Adds::Both, false);
    let raw = out.to_string_lossy();
    let Some((drive, rest)) = raw.split_once(":\\") else { return };
    let unc_out = PathBuf::from(format!(r"\\localhost\{drive}$\{rest}"));
    // Skip silently on machines where the localhost administrative share is disabled.
    if fs::metadata(&unc_out).is_err() {
        return;
    }
    let part_raw = temp.file("speech-bee-4444dddd.part", "unc replaced bytes");
    let part_str = part_raw.to_string_lossy();
    let Some((pdrive, prest)) = part_str.split_once(":\\") else { return };
    let unc_part = PathBuf::from(format!(r"\\localhost\{pdrive}$\{prest}"));

    // Refused on the second check during UNC fallback leaves the target untouched.
    assert!(put_in_place_for(&unc_part, &unc_out, Adds::Both, Some(&mark), Duration::from_millis(200), None, || Err(refuse(RefusalCode::OriginalVideo))).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // Passing check succeeds through the UNC fallback path.
    let res = put_in_place_for(&unc_part, &unc_out, Adds::Both, Some(&mark), Duration::from_millis(200), None, || Ok(())).unwrap();
    assert_eq!(res, unc_out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "unc replaced bytes");
}

#[cfg(windows)]
#[test]
fn cancelling_during_final_replace_retry_keeps_old_file_intact() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let (project, video, out, mark) = temp.project_with_export("retry_cancel (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("speech-bee-5555eeee.part", "must not overwrite after cancel");
    // Hold `out` without delete sharing so `put_replace` enters the retry loop, then release AFTER cancelling.
    let lock = fs::OpenOptions::new().read(true).share_mode(1).open(&out).unwrap();
    let job = std::sync::Arc::new(Job::default());
    let job_canceller = std::sync::Arc::clone(&job);
    let driver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(80));
        job_canceller.cancel();
        std::thread::sleep(Duration::from_millis(120));
        drop(lock);
    });

    let result = put_in_place_for(&part, &out, Adds::Both, Some(&mark), Duration::from_secs(3), Some(&job), || {
        check_replace(&temp.projects(), &project, &video, Some((&out, &mark))).map(|_| ())
    });
    driver.join().unwrap();
    assert!(result.is_err(), "cancelled replace retry must abort instead of overwriting");
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes", "old file must stay intact after cancel");
}

#[test]
fn latest_export_intact_checks_live_file_mark_for_intact_deleted_and_modified() {
    let temp = Temp::new();
    let (project, _, out, _) = temp.project_with_export("intact_check (tiếng Việt).mp4", Adds::Both, true);
    assert!(latest_export_intact(&temp.projects(), &project.id), "unchanged latest export is intact");

    // Modified externally -> not intact.
    fs::write(&out, "modified externally by user").unwrap();
    assert!(!latest_export_intact(&temp.projects(), &project.id), "externally modified export must not be reported intact");

    // Deleted -> not intact.
    fs::remove_file(&out).unwrap();
    assert!(!latest_export_intact(&temp.projects(), &project.id), "deleted export must not be reported intact");
}

#[cfg(windows)]
#[test]
fn long_filename_250_chars_uses_short_part_and_places_successfully() {
    let temp = Temp::new();
    let target_name = format!("{} (vietsub).mp4", "v".repeat(236));
    assert_eq!(target_name.len(), 250);
    let target = temp.0.join(&target_name);
    let part = crate::ffmpeg::unique_part_path(&target);
    assert!(crate::ffmpeg::is_app_temp_part(&part));
    assert!(part.file_name().unwrap().len() < 30);
    fs::write(long_path(&part), "250-char output video bytes").unwrap();

    let placed = put_in_place(&part, &target, Adds::Subtitles, None, None, || Ok(())).unwrap();
    assert_eq!(placed, target);
    assert_eq!(fs::read_to_string(long_path(&target)).unwrap(), "250-char output video bytes");
}

#[cfg(windows)]
#[test]
fn put_replace_unc_fallback_verifies_mark_callback_and_cancellation_directly() {
    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("fallback (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("speech-bee-6666ffff.part", "fallback new bytes");
    let part_long = long_path(&part);
    let out_long = long_path(&out);

    // 1. Stale FileMark is refused.
    let stale = FileMark { bytes: mark.bytes + 1, modified: mark.modified };
    assert!(put_replace_unc_fallback(&part_long, &out_long, &out, &stale, None, &|| Ok(())).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // 2. Callback refusal stops rename.
    assert!(put_replace_unc_fallback(&part_long, &out_long, &out, &mark, None, &|| Err(refuse(RefusalCode::OriginalVideo))).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // 3. Cancelled job stops rename right before fs::rename.
    let cancelled = Job::default();
    cancelled.cancel();
    assert!(put_replace_unc_fallback(&part_long, &out_long, &out, &mark, Some(&cancelled), &|| Ok(())).is_err());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");

    // 4. Valid check and uncancelled job replaces target.
    let placed = put_replace_unc_fallback(&part_long, &out_long, &out, &mark, None, &|| Ok(())).unwrap();
    assert_eq!(placed, out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "fallback new bytes");
}

#[cfg(windows)]
#[test]
fn check_free_to_replace_with_cancel_stops_immediately_when_cancelled() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let out = temp.file("locked_precheck.mp4", "bytes");
    let _lock = fs::OpenOptions::new().read(true).share_mode(1).open(&out).unwrap();
    let job = std::sync::Arc::new(Job::default());
    let canceller = std::sync::Arc::clone(&job);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        canceller.cancel();
    });
    let started = Instant::now();
    assert!(check_free_to_replace_with_cancel(&out, Duration::from_secs(2), Some(&job)).is_ok());
    assert!(job.is_cancelled());
    assert!(started.elapsed() < Duration::from_millis(600), "cancel must abort retry promptly, took {:?}", started.elapsed());
}

#[test]
fn legacy_and_previous_round_project_json_deserialize_cleanly() {
    let temp = Temp::new();
    let (project, _, _, _) = temp.project_with_export("compat (tiếng Việt).mp4", Adds::Both, true);
    let mut value: serde_json::Value = serde_json::to_value(&project).unwrap();

    // 1. Baseline (124d5f7) project JSON has no `pendingExport`, no `staleParts`, and no `exports[].adds`.
    let obj = value.as_object_mut().unwrap();
    obj.remove("pendingExport");
    obj.remove("staleParts");
    if let Some(arr) = obj.get_mut("exports").and_then(|v| v.as_array_mut()) {
        for item in arr {
            if let Some(map) = item.as_object_mut() {
                map.remove("adds");
            }
        }
    }
    let baseline: Project = serde_json::from_value(value.clone()).unwrap();
    assert!(baseline.pending_export.is_none());
    assert!(baseline.stale_parts.is_empty());

    // 2. Round-1 project JSON with removed fields (`pendingExport.part` and `pendingExport.oldIntact`) opens cleanly.
    value["pendingExport"] = serde_json::json!({
        "part": "D:\\Videos\\old.mp4.a1b2c3d4.part",
        "target": "D:\\Videos\\old.mp4",
        "partMark": null,
        "adds": "subtitles",
        "burnSubtitles": false,
        "before": { "adds": "both", "burnSubtitles": false, "output": null, "exported": false },
        "recovered": true,
        "oldIntact": true
    });
    let from_round_1: Project = serde_json::from_value(value).unwrap();
    assert!(from_round_1.pending_export.as_ref().is_some_and(|p| p.recovered));
}

#[cfg(windows)]
#[test]
fn put_replace_refuses_when_target_is_swapped_during_check() {
    let temp = Temp::new();

    // 1. Different-content swap during `check()` must be refused and keep the swapped file intact.
    let (_, _, out, mark) = temp.project_with_export("swap_diff (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("speech-bee-7777aaaa.part", "new export bytes");
    let replacement = temp.file("incoming_diff.tmp", "saved by another program");
    let err = put_in_place_for(&part, &out, Adds::Both, Some(&mark), Duration::from_millis(200), None, || {
        fs::rename(&replacement, &out).unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "got: {err}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "saved by another program");

    // 2. Same-size, same-mtime swap during `check()` must still be caught via file ID re-check.
    let (_, _, out_same, mark_same) = temp.project_with_export("swap_same_mark (tiếng Việt).mp4", Adds::Both, false);
    let part_same = temp.file("speech-bee-7777bbbb.part", "new export bytes");
    let swapped_text = "other-program-bytes!"; // 20 bytes, same length as "exported video bytes"
    assert_eq!(swapped_text.len() as u64, mark_same.bytes);
    let replacement_same = temp.file("incoming_same.tmp", swapped_text);
    fs::OpenOptions::new().write(true).open(&replacement_same).unwrap().set_modified(mark_same.modified).unwrap();
    assert_eq!(FileMark::of(&replacement_same).unwrap(), mark_same);
    let err = put_in_place_for(&part_same, &out_same, Adds::Both, Some(&mark_same), Duration::from_millis(200), None, || {
        fs::rename(&replacement_same, &out_same).unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "got: {err}");
    assert_eq!(fs::read_to_string(&out_same).unwrap(), swapped_text);
}

#[cfg(windows)]
#[test]
fn put_replace_unc_fallback_refuses_when_target_is_swapped_during_check() {
    let temp = Temp::new();

    // 1. Different-content swap during `check()` in UNC fallback must be refused and keep the swapped file intact.
    let (_, _, out, mark) = temp.project_with_export("unc_swap_diff (tiếng Việt).mp4", Adds::Both, false);
    let part = temp.file("speech-bee-8888aaaa.part", "new export bytes");
    let replacement = temp.file("unc_incoming_diff.tmp", "saved by another program on share");
    let (part_long, out_long) = (long_path(&part), long_path(&out));
    let (_, err) = put_replace_unc_fallback(&part_long, &out_long, &out, &mark, None, &|| {
        fs::rename(&replacement, &out).unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "got: {err}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "saved by another program on share");

    // 2. Same-size, same-mtime swap during `check()` in UNC fallback must still be caught via file ID re-check.
    let (_, _, out_same, mark_same) = temp.project_with_export("unc_swap_same (tiếng Việt).mp4", Adds::Both, false);
    let part_same = temp.file("speech-bee-8888bbbb.part", "new export bytes");
    let swapped_text = "other-program-bytes!";
    assert_eq!(swapped_text.len() as u64, mark_same.bytes);
    let replacement_same = temp.file("unc_incoming_same.tmp", swapped_text);
    fs::OpenOptions::new().write(true).open(&replacement_same).unwrap().set_modified(mark_same.modified).unwrap();
    assert_eq!(FileMark::of(&replacement_same).unwrap(), mark_same);
    let (part_same_long, out_same_long) = (long_path(&part_same), long_path(&out_same));
    let (_, err) = put_replace_unc_fallback(&part_same_long, &out_same_long, &out_same, &mark_same, None, &|| {
        fs::rename(&replacement_same, &out_same).unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "got: {err}");
    assert_eq!(fs::read_to_string(&out_same).unwrap(), swapped_text);

    // 3. In-place modification during `check()` in UNC fallback must be refused and keep the modified file intact.
    let (_, _, out_mod, mark_mod) = temp.project_with_export("unc_mod (tiếng Việt).mp4", Adds::Both, false);
    let part_mod = temp.file("speech-bee-8888cccc.part", "new export bytes");
    let (part_mod_long, out_mod_long) = (long_path(&part_mod), long_path(&out_mod));
    let (_, err) = put_replace_unc_fallback(&part_mod_long, &out_mod_long, &out_mod, &mark_mod, None, &|| {
        fs::write(&out_mod, "edited in place during check").unwrap();
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "got: {err}");
    assert_eq!(fs::read_to_string(&out_mod).unwrap(), "edited in place during check");
}

#[cfg(windows)]
#[test]
fn put_replace_unc_retries_when_target_is_read_and_reports_in_use_not_readonly() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("unc_reader (tiếng Việt).mp4", Adds::Both, false);
    let raw = out.to_string_lossy();
    let Some((drive, rest)) = raw.split_once(":\\") else { return };
    let unc_out = PathBuf::from(format!(r"\\localhost\{drive}$\{rest}"));
    if fs::metadata(&unc_out).is_err() {
        return;
    }

    // 1. Reader opens target during `check()` (holding it for 150ms) -> UNC fallback hits ERROR_ACCESS_DENIED on SMB,
    //    must classify it as retryable InUse (not ReadOnly) and succeed once the reader closes.
    let part1 = temp.file("speech-bee-9999aaaa.part", "replaced after brief reader");
    let part1_str = part1.to_string_lossy();
    let Some((pdrive, prest)) = part1_str.split_once(":\\") else { return };
    let unc_part1 = PathBuf::from(format!(r"\\localhost\{pdrive}$\{prest}"));
    let spawned = std::sync::atomic::AtomicBool::new(false);
    let out_for_reader = out.clone();
    let replaced = put_in_place_for(&unc_part1, &unc_out, Adds::Both, Some(&mark), Duration::from_secs(2), None, || {
        if !spawned.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let reader = fs::OpenOptions::new().read(true).share_mode(5).open(&out_for_reader).unwrap();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(150));
                drop(reader);
            });
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(replaced, unc_out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "replaced after brief reader");

    // 2. Reader holds target with FILE_SHARE_READ | FILE_SHARE_DELETE longer than retry limit -> reports InUse, never ReadOnly.
    let mark2 = FileMark::of(&out).unwrap();
    let part2 = temp.file("speech-bee-9999bbbb.part", "should not replace");
    let part2_str = part2.to_string_lossy();
    let Some((pdrive2, prest2)) = part2_str.split_once(":\\") else { return };
    let unc_part2 = PathBuf::from(format!(r"\\localhost\{pdrive2}$\{prest2}"));
    let _held = fs::OpenOptions::new().read(true).share_mode(5).open(&out).unwrap();
    let err = put_in_place_for(&unc_part2, &unc_out, Adds::Both, Some(&mark2), Duration::from_millis(200), None, || Ok(())).unwrap_err();
    assert!(err.contains("đang mở ở chương trình khác"), "expected InUse, got: {err}");
    assert!(!err.contains("chỉ đọc"), "must not misreport as read-only: {err}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "replaced after brief reader");
}

#[cfg(windows)]
#[test]
fn put_replace_unc_retries_when_reader_closes_between_rename_and_probe() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("unc_gap (tiếng Việt).mp4", Adds::Both, false);
    let raw = out.to_string_lossy();
    let Some((drive, rest)) = raw.split_once(":\\") else { return };
    let unc_out = PathBuf::from(format!(r"\\localhost\{drive}$\{rest}"));
    if fs::metadata(&unc_out).is_err() {
        return;
    }
    let part = temp.file("speech-bee-9999cccc.part", "replaced after gap");
    let part_str = part.to_string_lossy();
    let Some((pdrive, prest)) = part_str.split_once(":\\") else { return };
    let unc_part = PathBuf::from(format!(r"\\localhost\{pdrive}$\{prest}"));
    let unc_out_long = long_path(&unc_out);

    // 1. Reader is open during fs::rename -> SMB returns ERROR_ACCESS_DENIED (5).
    //    While reader stays open, classifier marks retryable InUse.
    let reader = fs::OpenOptions::new().read(true).share_mode(5).open(&out).unwrap();
    let rename_err = fs::rename(&unc_part, &unc_out).unwrap_err();
    assert_eq!(rename_err.raw_os_error(), Some(5));
    let (retry_in_use, msg_in_use) = classify_unc_rename_access_denied(&unc_out_long, &unc_out, &rename_err);
    assert!(retry_in_use, "active reader must be retryable");
    assert!(msg_in_use.contains("đang mở ở chương trình khác"), "got: {msg_in_use}");

    // 2. Reader closes RIGHT BEFORE the exclusive-open probe executes -> probe returns Ok(File),
    //    so classifier must still mark retryable (never abort with a fatal error when the file just became free).
    drop(reader);
    let (retry_after_close, msg_after_close) = classify_unc_rename_access_denied(&unc_out_long, &unc_out, &rename_err);
    assert!(retry_after_close, "closing reader between rename and probe must stay retryable, got: {msg_after_close}");
    assert!(msg_after_close.contains("Không ghi được"), "fallback message if retries expire should be the real write error, got: {msg_after_close}");
    assert!(!msg_after_close.contains("đang mở") && !msg_after_close.contains("chỉ đọc"), "must not misreport reason: {msg_after_close}");

    // 3. The subsequent retry succeeds and replaces the target cleanly.
    let placed = put_in_place_for(&unc_part, &unc_out, Adds::Both, Some(&mark), Duration::from_secs(2), None, || Ok(())).unwrap();
    assert_eq!(placed, unc_out);
    assert_eq!(fs::read_to_string(&out).unwrap(), "replaced after gap");
}

#[cfg(windows)]
#[test]
fn put_replace_unc_unwritable_folder_reports_write_error_not_in_use_or_readonly() {
    let temp = Temp::new();
    let locked_dir = temp.0.join("locked_folder");
    fs::create_dir_all(&locked_dir).unwrap();
    let out = locked_dir.join("target (tiếng Việt).mp4");
    fs::write(&out, "exported video bytes").unwrap();
    let mark = FileMark::of(&out).unwrap();
    let part = locked_dir.join("speech-bee-9999dddd.part");
    fs::write(&part, "should not replace").unwrap();

    let raw = out.to_string_lossy();
    let Some((drive, rest)) = raw.split_once(":\\") else { return };
    let unc_out = PathBuf::from(format!(r"\\localhost\{drive}$\{rest}"));
    if fs::metadata(&unc_out).is_err() {
        return;
    }
    let part_str = part.to_string_lossy();
    let Some((pdrive, prest)) = part_str.split_once(":\\") else { return };
    let unc_part = PathBuf::from(format!(r"\\localhost\{pdrive}$\{prest}"));

    let Ok(user) = std::env::var("USERNAME") else { return };
    let deny_arg = format!("{user}:(WD,AD,DC)");
    let applied = std::process::Command::new("icacls")
        .arg(&locked_dir)
        .args(["/deny", &deny_arg])
        .output()
        .is_ok_and(|o| o.status.success());
    if !applied {
        return;
    }
    struct AclGuard {
        dir: PathBuf,
        user: String,
    }
    impl Drop for AclGuard {
        fn drop(&mut self) {
            let _ = std::process::Command::new("icacls").arg(&self.dir).args(["/remove:d", &self.user]).output();
        }
    }
    let _acl_guard = AclGuard { dir: locked_dir.clone(), user };

    let err = put_in_place_for(&unc_part, &unc_out, Adds::Both, Some(&mark), Duration::from_millis(200), None, || Ok(())).unwrap_err();
    assert!(err.contains("Không ghi được"), "expected real write error, got: {err}");
    assert!(!err.contains("đang mở"), "unwritable folder must not be reported as in-use: {err}");
    assert!(!err.contains("chỉ đọc"), "unwritable folder must not be reported as read-only: {err}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");
}

#[cfg(windows)]
#[test]
fn put_replace_unc_cancelling_during_reader_retry_stops_promptly_and_keeps_old_file() {
    use std::os::windows::fs::OpenOptionsExt;

    let temp = Temp::new();
    let (_, _, out, mark) = temp.project_with_export("unc_cancel (tiếng Việt).mp4", Adds::Both, false);
    let raw = out.to_string_lossy();
    let Some((drive, rest)) = raw.split_once(":\\") else { return };
    let unc_out = PathBuf::from(format!(r"\\localhost\{drive}$\{rest}"));
    if fs::metadata(&unc_out).is_err() {
        return;
    }
    let part = temp.file("speech-bee-9999eeee.part", "must not overwrite after unc cancel");
    let part_str = part.to_string_lossy();
    let Some((pdrive, prest)) = part_str.split_once(":\\") else { return };
    let unc_part = PathBuf::from(format!(r"\\localhost\{pdrive}$\{prest}"));

    let reader = fs::OpenOptions::new().read(true).share_mode(5).open(&out).unwrap();
    let job = std::sync::Arc::new(Job::default());
    let canceller = std::sync::Arc::clone(&job);
    let driver = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(80));
        canceller.cancel();
        std::thread::sleep(Duration::from_millis(120));
        drop(reader);
    });

    let started = Instant::now();
    let err = put_in_place_for(&unc_part, &unc_out, Adds::Both, Some(&mark), Duration::from_secs(3), Some(&job), || Ok(())).unwrap_err();
    driver.join().unwrap();
    assert_eq!(err, "Đã dừng.");
    assert!(started.elapsed() < Duration::from_secs(1), "cancel on UNC retry took {:?}", started.elapsed());
    assert_eq!(fs::read_to_string(&out).unwrap(), "exported video bytes");
}
