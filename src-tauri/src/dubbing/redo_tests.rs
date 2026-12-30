use super::*;
use crate::dubbing::project::{Kind, Name};
use std::{fs, path::PathBuf};

fn finished() -> Project {
    let mut project = Project::new("film.mp4".into(), Kind::Film, "a".into());
    let line = |en: &str, vi: &str| Line { vi: vi.into(), spoken: Some(vi.into()), ..Line::new(0.0, 1.0, en.into()) };
    project.lines = vec![line("One.", "một"), Line { edited: true, ..line("Two.", "của tôi") }];
    Step::ALL.into_iter().for_each(|step| project.finish(step));
    project
}

fn settings(project: &Project) -> Settings {
    Settings {
        kind: project.kind,
        notes: project.notes.clone(),
        names: project.names.clone(),
        voice: project.voice.clone(),
        original_voice: project.original_voice,
        adds: project.adds,
        burn_subtitles: project.burn_subtitles,
        look: project.look,
    }
}

#[test]
fn the_video_is_written_again_from_what_is_there() {
    let mut project = finished();
    let wanted = settings(&project);
    Redo::Video.apply(&mut project, wanted, true, None).unwrap();
    assert_eq!(project.steps_until(Step::Write), [Step::Write]);
    assert!(project.approved, "nothing new has to be approved");
    // Another voice reads all lines.
    let wanted = Settings { voice: "b".into(), ..settings(&project) };
    Redo::Video.apply(&mut project, wanted, false, None).unwrap();
    assert_eq!((project.next_step(), project.lines[0].vi.as_str()), (Some(Step::Read), "một"));
}

#[test]
fn a_translation_nobody_approved_does_not_get_into_a_video() {
    let mut project = finished();
    project.approved = false;
    let before = project.clone();
    let wanted = Settings { voice: "b".into(), ..settings(&project) };
    assert!(Redo::Video.apply(&mut project, wanted, false, None).is_err());
    assert_eq!(project, before);
}

#[test]
fn a_new_translation_stops_only_when_that_is_wanted() {
    for stop in [true, false] {
        let mut project = finished();
        let names = vec![Name { name: "Anna".into(), heard: "Ana".into() }];
        let wanted = Settings { names: names.clone(), ..settings(&project) };
        Redo::Translation.apply(&mut project, wanted, stop, None).unwrap();
        assert_eq!((project.next_step(), project.approved, project.names.clone()), (Some(Step::Translate), !stop, names));
        assert_eq!(project.lines.iter().map(|line| line.vi.as_str()).collect::<Vec<_>>(), ["", "của tôi"]);
        assert_eq!(project.last_allowed(Step::Write), if stop { Step::Translate } else { Step::Write });
    }
}

#[test]
fn words_come_from_a_file_or_are_listened_for() {
    let folder = std::env::temp_dir().join(format!("speech-bee-redo-{}", uuid::Uuid::new_v4().simple()));
    fs::create_dir_all(&folder).unwrap();
    let path: PathBuf = folder.join("film.srt");
    fs::write(&path, "1\n00:00:01,000 --> 00:00:02,000\nXin chào.\n").unwrap();
    let file = |vietnamese| SubtitleFile { path: Some(path.clone()), vietnamese, in_video: false };

    let start = |subtitles: Option<SubtitleFile>, language| {
        let mut project = finished();
        let given = Given::find(subtitles.as_ref(), &project, language)?;
        let wanted = settings(&project);
        Redo::Words { language, subtitles }.apply(&mut project, wanted, false, given)?;
        Ok::<_, String>(project)
    };
    let listened = start(None, Language::Chinese).unwrap();
    assert_eq!((listened.next_step(), listened.lines.len(), listened.language, listened.asked_words), (Some(Step::Listen), 0, Language::Chinese, Some(AskedWords::Listen)));
    let in_video = start(Some(SubtitleFile { path: None, vietnamese: false, in_video: true }), Language::Japanese).unwrap();
    assert_eq!((in_video.words_from, in_video.asked_words), (WordsFrom::Video, Some(AskedWords::Video)));
    let original = start(Some(file(false)), Language::English).unwrap();
    assert_eq!((original.next_step(), original.lines[0].en.as_str(), original.asked_words), (Some(Step::Translate), "Xin chào.", Some(AskedWords::SourceFile)));
    let vietnamese = start(Some(file(true)), Language::English).unwrap();
    assert_eq!((vietnamese.next_step(), vietnamese.lines[0].vi.as_str(), vietnamese.approved, vietnamese.asked_words), (Some(Step::Read), "Xin chào.", true, Some(AskedWords::VietnameseFile)));

    // Found out before anything is forgotten.
    fs::write(&path, "nothing").unwrap();
    assert!(start(Some(file(true)), Language::English).is_err());
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn the_window_names_what_is_made_again() {
    let read = |json: &str| serde_json::from_str::<Redo>(json).unwrap();
    assert!(matches!(read(r#"{"from":"video"}"#), Redo::Video));
    assert!(matches!(read(r#"{"from":"translation"}"#), Redo::Translation));
    let words = read(r#"{"from":"words","language":"chinese","subtitles":{"path":null,"vietnamese":true}}"#);
    assert!(matches!(words, Redo::Words { language: Language::Chinese, subtitles: Some(SubtitleFile { path: None, vietnamese: true, in_video: false }) }));
}

#[test]
fn names_the_translator_never_got_are_remembered() {
    let named = |project: &Project, name: &str| Settings { names: vec![Name { name: name.into(), heard: String::new() }], ..settings(project) };
    let mut project = finished();
    let wanted = named(&project, "  ");
    project.change_settings(wanted, false);
    assert!(!project.translation_is_old, "an empty row says nothing");
    let wanted = named(&project, "Anna");
    project.change_settings(wanted, false);
    assert!(project.translation_is_old);
    // Kept on purpose, or made anew.
    let mut kept = project.clone();
    let same = settings(&kept);
    Redo::Video.apply(&mut kept, same.clone(), false, None).unwrap();
    assert!(!kept.translation_is_old);
    Redo::Translation.apply(&mut project, same, false, None).unwrap();
    assert!(!project.translation_is_old);
}

#[test]
fn a_video_that_is_gone_is_noticed_before_anything_is_lost() {
    let root = crate::paths::DataRoot::at(&std::env::temp_dir());
    let studio = Studio::new(root, std::env::temp_dir(), &std::env::temp_dir(), "speech-bee".into());
    let mut project = finished();
    project.video = "no such film.mp4".into();
    assert!(check(&studio, &project, &crate::dubbing::job::Job::default()).unwrap_err().contains("Không tìm thấy video"));
}

#[test]
fn redoing_clears_a_stale_pending_export_record_while_keeping_stale_parts() {
    let mut project = finished();
    let stale = PathBuf::from("speech-bee-a1b2c3d4.part");
    project.stale_parts.push(stale.clone());
    project.pending_export = Some(crate::dubbing::project::PendingExport {
        target: Some(PathBuf::from("out.mp4")),
        part_mark: None,
        adds: project.adds,
        burn_subtitles: project.burn_subtitles,
        before: crate::dubbing::project::BeforeExport {
            adds: project.adds,
            burn_subtitles: project.burn_subtitles,
            output: project.output.clone(),
            exported: true,
        },
        recovered: true,
    });
    let wanted = settings(&project);
    Redo::Translation.apply(&mut project, wanted, true, None).unwrap();
    assert!(project.pending_export.is_none());
    assert_eq!(project.stale_parts, vec![stale], "uncleaned temp parts must stay tracked across redo");
}
