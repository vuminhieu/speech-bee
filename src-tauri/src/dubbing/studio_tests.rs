use super::*;
use crate::dubbing::{
    export_place::FileMark,
    fit::{Placed, FASTEST},
    project::{Name, Kind, Line},
    tools::tests::RootWithFfmpeg,
};
use std::{cell::{Cell, RefCell}, time::Instant};

fn test_home() -> PathBuf {
    std::env::var_os("SPEECH_BEE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf())
}

#[test]
fn an_older_ffmpeg_opens_no_video() {
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&folder).unwrap();
    let (video, out) = (folder.join("a.mp4"), folder.join("a.jpg"));
    fs::write(&video, "").unwrap();
    // One that was begun with the app before, and has only its video left to write.
    let mut project = Project::new(video.clone(), Kind::Film, String::new());
    (project.adds, project.burn_subtitles, project.approved) = (Adds::Subtitles, true, true);
    project.lines = vec![Line { vi: "Câu thử.".into(), ..Line::new(0.2, 1.2, "Test.".into()) }];
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    let tts = TtsEngine::new(DataRoot::at(&folder), folder.join("tts.log"));
    let errors = |root: &RootWithFfmpeg| {
        let studio = Studio::new(root.data(), folder.join("projects"), &folder, PathBuf::new());
        let mut project = project.clone();
        [
            studio.probe(&video).map(drop),
            studio.look_at(&video, &out).map(drop),
            studio.draw_sample(&video, &project.look, 0.0, "Câu thử.", &out),
            studio.check_drawing(&project, Step::Write, &Job::default()),
            studio.check_video(&project),
            studio.check_source(&mut project),
            studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}),
        ]
        .map(Result::unwrap_err)
    };
    let refused = "Chưa tải bộ xử lý video bản mới";
    for error in errors(&RootWithFfmpeg::older()) {
        assert!(error.starts_with(refused), "{error}");
    }
    // The pinned one is started. It is not a real program here.
    for error in errors(&RootWithFfmpeg::pinned()) {
        assert!(error.starts_with("Không chạy được ffmpeg"), "{error}");
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn subtitles_of_the_user_are_not_replaced() {
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&folder).unwrap();
    let written = folder.join("written.txt");
    let put = |text: &str, video: &str| put_subtitles_beside(&written, text, &folder.join(video)).unwrap();
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap_or_default();
    for text in ["một", "hai"] {
        put(text, "a.mp4");
        assert_eq!(read("a.srt"), text);
    }
    // Back to the first name after an export to another one: still our own file.
    put("ba", "b.mp4");
    put("bốn", "a.mp4");
    assert_eq!((read("a.srt"), read("b.srt"), read("a.vi.srt")), ("bốn".into(), "ba".into(), String::new()));
    fs::write(folder.join("a.srt"), "written by the user").unwrap();
    put("năm", "a.mp4");
    put("sáu", "a.mp4");
    assert_eq!((read("a.srt"), read("a.vi.srt")), ("written by the user".into(), "sáu".into()));
    // The user corrected that one too.
    fs::write(folder.join("a.vi.srt"), "also by the user").unwrap();
    put("bảy", "a.mp4");
    assert_eq!((read("a.vi.srt"), read("a.vi.2.srt")), ("also by the user".into(), "bảy".into()));
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn old_subtitles_do_not_stay_beside_a_video_without_any() {
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&folder).unwrap();
    let (written, video) = (folder.join("written.txt"), folder.join("a.mp4"));
    put_subtitles_beside(&written, "một", &video).unwrap();
    fs::write(folder.join("a.vi.srt"), "by the user").unwrap();
    fs::write(folder.join("b.srt"), "một").unwrap();
    remove_subtitles_beside(&written, &video);
    assert!(!folder.join("a.srt").exists() && folder.join("a.vi.srt").exists() && folder.join("b.srt").exists());
    // Corrected by the user.
    fs::write(folder.join("a.srt"), "một!").unwrap();
    remove_subtitles_beside(&written, &video);
    assert!(folder.join("a.srt").exists());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn each_kind_of_video_has_its_own_name() {
    let name = |earlier: &str, adds| name_for(Path::new(earlier), adds).to_string_lossy().into_owned();
    assert_eq!(name("a (tiếng Việt).mp4", Adds::Subtitles), "a (vietsub).mp4");
    assert_eq!(name("a (b) (tiếng Việt 12).mkv", Adds::Voice), "a (b) (lồng tiếng).mkv");
    assert_eq!(name("a (vietsub).mp4", Adds::Both), "a (tiếng Việt).mp4");
    for same in ["a (vietsub 2).mp4", "của tôi.mp4", "a (tiếng Việt cũ).mp4", "tiếng Việt).mp4"] {
        assert_eq!(name(same, Adds::Subtitles), same);
    }
}

#[test]
fn a_file_that_is_there_already_is_not_replaced() {
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&folder).unwrap();
    let wanted = folder.join("phim 1.5 (tiếng Việt).mp4");
    for name in ["phim 1.5 (tiếng Việt).mp4", "phim 1.5 (tiếng Việt 2).mp4", "phim 1.5 (tiếng Việt 3).mp4"] {
        assert_eq!(free_name(&wanted), folder.join(name));
        fs::write(folder.join(name), "").unwrap();
    }
    fs::remove_dir_all(folder).unwrap();
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_video_without_a_chosen_place_is_put_next_to_the_original() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let sound = setup.make("dubbed.wav", "-f lavfi -i sine=frequency=500:duration=2 -ar 44100 -ac 2");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&home), setup.folder.join("tts.log"));
    let ready = || {
        let mut project = Project::new(video.clone(), Kind::Film, "voice".into());
        project.lines = vec![Line { vi: "Một.".into(), spoken: Some("Một.".into()), placed: Some(Placed { at: 0.0, until: 1.0, speed: 1.0 }), ..Line::new(0.0, 1.0, "One.".into()) }];
        studio.check_source(&mut project).unwrap();
        Step::ALL.into_iter().filter(|&step| step != Step::Write).for_each(|step| project.finish(step));
        fs::create_dir_all(projects.join(&project.id)).unwrap();
        fs::copy(&sound, projects.join(&project.id).join(DUBBED)).unwrap();
        project
    };
    let work = |project: &mut Project, last| studio.work(project, last, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {});
    let there = setup.folder.join("a (tiếng Việt).mp4");
    fs::write(&there, "of the user").unwrap();

    // Making only the sound writes nothing.
    let mut project = ready();
    work(&mut project, Step::Mix).unwrap();
    assert!(project.output.is_none() && project.next_step() == Some(Step::Write));

    work(&mut project, Step::Write).unwrap();
    let out = setup.folder.join("a (tiếng Việt 2).mp4");
    assert_eq!((project.output.as_ref(), project.next_step()), (Some(&out), None));
    assert!(studio.probe(&out).is_ok() && out.with_extension("srt").is_file());
    assert_eq!(fs::read_to_string(&there).unwrap(), "of the user");

    // One with a name of its own. The original stays what it is.
    let before = (fs::read(&video).unwrap(), fs::metadata(&video).unwrap().modified().unwrap());
    let mut project = ready();
    let name = project.name_from("Hố đen: là gì?").unwrap();
    project.rename(name);
    work(&mut project, Step::Write).unwrap();
    let out = setup.folder.join("Hố đen là gì (tiếng Việt).mp4");
    assert!(project.output.as_ref() == Some(&out) && studio.probe(&out).is_ok() && out.with_extension("srt").is_file());

    // An episode goes into the folder of its film, which is made for it.
    let mut project = ready();
    let folder = setup.folder.join("Đường Về (tiếng Việt)");
    project.film = Some(crate::dubbing::film::InFilm { id: "a".into(), name: "Đường Về".into(), episode: "7".parse().unwrap(), digits: 2, folder: folder.clone() });
    assert!(studio.check_space(&project, Step::Write).is_ok() && !folder.exists());
    work(&mut project, Step::Write).unwrap();
    let out = folder.join("Đường Về - Tập 07 (tiếng Việt).mp4");
    assert!(project.output.as_ref() == Some(&out) && studio.probe(&out).is_ok() && out.with_extension("srt").is_file());
    assert!((fs::read(&video).unwrap(), fs::metadata(&video).unwrap().modified().unwrap()) == before);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_work_waits_for_the_approval() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    // No engine there: reading a line fails.
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, "voice".into());
    project.approved = false;
    project.lines = vec![Line { vi: "Một.".into(), ..Line::new(0.0, 1.0, "One.".into()) }];
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    let seen = RefCell::new(Vec::new());
    let work = |project: &mut Project| studio.work(project, Step::Write, &tts, &Words::default(), &Job::default(), |step, _| seen.borrow_mut().push(step), |_| {});

    work(&mut project).unwrap();
    assert!(project.waits_for_review() && seen.borrow().is_empty() && project.output.is_none());
    assert_eq!(setup.files().into_iter().filter(|name| name.contains("(tiếng Việt")).count(), 0);
    assert_eq!(fs::read_dir(projects.join(&project.id)).unwrap().count(), 1, "only the project itself");

    project.approve().unwrap();
    assert!(work(&mut project).is_err());
    assert_eq!(seen.borrow().first(), Some(&Step::Read));
}

#[test]
fn a_full_drive_is_noticed_before_the_work_starts() {
    let here = std::env::temp_dir();
    assert!(check_space(&[(&here, 1_000)]).is_ok());
    let error = check_space(&[(&here, u64::MAX / 2), (&here, 1)]).unwrap_err();
    assert!(error.contains("GB") && error.contains(&here.display().to_string()), "{error}");
    // Two folders of one drive share its space, so both together have to fit.
    let half = fs4::available_space(&here).unwrap() / 5 * 3;
    assert!(check_space(&[(&here, half)]).is_ok() && check_space(&[(&here, half), (&here, half)]).is_err());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_moved_video_is_named_and_can_be_pointed_to_again() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let make = |name: &str, seconds: u32, hz: u32| {
        setup.make(name, &format!("-f lavfi -i testsrc2=size=64x64:duration={seconds} -f lavfi -i sine=frequency={hz}:duration={seconds} -preset ultrafast"))
    };
    let home = test_home();
    let studio = Studio::new(DataRoot::at(&home), setup.folder.clone(), &setup.folder, PathBuf::new());
    let mut project = Project::new(make("a.mp4", 5, 300), Kind::Film, "voice".into());
    project.lines = vec![Line::new(0.0, 1.0, "One.".into())];
    studio.check_source(&mut project).unwrap();
    Step::ALL.into_iter().for_each(|step| project.finish(step));
    project.save(&setup.folder).unwrap();
    let sound = setup.folder.join(&project.id).join(BACKGROUND);
    fs::write(&sound, "").unwrap();

    // Moved without a change: nothing has to be done again.
    let moved = setup.folder.join("b.mp4");
    fs::rename(&project.video, &moved).unwrap();
    assert!(studio.check_source(&mut project).unwrap_err().contains("a.mp4"));
    project.video = moved;
    studio.check_source(&mut project).unwrap();
    assert!(project.next_step().is_none() && sound.exists());
    // Another film, even a longer one.
    let same = std::mem::replace(&mut project.video, make("c.mp4", 9, 300));
    assert!(studio.check_source(&mut project).unwrap_err().contains("không dài bằng"));
    // Another cut under the same name.
    fs::remove_file(&same).unwrap();
    project.video = make("b.mp4", 5, 500);
    studio.check_source(&mut project).unwrap();
    assert!(project.next_step() == Some(Step::RemoveVoice) && !sound.exists());
}

/// Dubs a real video into `outputs/dubbing/<name>/` and shows what came out. Runs again only what is not finished there:
/// `SPEECH_BEE_VIDEO=<file> cargo test --lib -- --ignored --nocapture real_video`
///
/// `SPEECH_BEE_KIND=talk` for a presentation, `SPEECH_BEE_NOTES` for the translator, `SPEECH_BEE_LAST=translate` to stop early.
/// `SPEECH_BEE_LANGUAGE=chinese` for a Chinese one, and then `SPEECH_BEE_NAMES="林晓雨=Lâm Hiểu Vũ;..."`.
#[test]
#[ignore = "needs a video and the downloaded dubbing tools"]
fn real_video() {
    let variable = |name: &str| std::env::var(name).ok();
    let video = PathBuf::from(variable("SPEECH_BEE_VIDEO").expect("SPEECH_BEE_VIDEO is not set"));
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = home.join("outputs/dubbing");
    fs::create_dir_all(&projects).unwrap();
    // One project for each video, found again by its name.
    let id: String = video.file_stem().unwrap().to_string_lossy().chars().filter(char::is_ascii_alphanumeric).collect();
    let mut project = if projects.join(&id).join("project.json").is_file() {
        Project::open(&projects, &id).unwrap()
    } else {
        let kind = if variable("SPEECH_BEE_KIND").as_deref() == Some("talk") { Kind::Talk } else { Kind::Film };
        let mut project = Project::new(video, kind, "giong_kenh_cu".into());
        project.output = Some(projects.join(format!("{id}.mp4")));
        project.id = id;
        project.notes = variable("SPEECH_BEE_NOTES").unwrap_or_default();
        project.language = variable("SPEECH_BEE_LANGUAGE").map_or(Language::English, |name| serde_json::from_value(name.into()).unwrap());
        let names = variable("SPEECH_BEE_NAMES").unwrap_or_default();
        project.names = names.split(';').filter_map(|name| name.split_once('=')).map(|(heard, name)| Name { name: name.into(), heard: heard.into() }).collect();
        project
    };
    let last = variable("SPEECH_BEE_LAST").map_or(Step::Write, |name| serde_json::from_value(name.into()).unwrap());

    // The app gets its folder in the same long form, `\\?\D:\...`, which not every program can read.
    let root = DataRoot::at(&home.canonicalize().unwrap());
    let tts = TtsEngine::new(root.clone(), projects.join("tts-engine.log"));
    // `cargo build` puts the app's program into a folder above this test program.
    let program = std::env::current_exe().unwrap().ancestors().map(|dir| dir.join("speech-bee.exe")).find(|exe| exe.is_file()).expect("run `cargo build` first");
    let studio = Studio::new(root, projects.clone(), &projects, program);
    let (step, started) = (Cell::new(None), Cell::new(Instant::now()));
    let least_memory = Cell::new(f64::MAX);
    let worked = studio.work(&mut project, last, &tts, &Words::default(), &Job::default(), |now, share| {
        if step.get() != Some(now) {
            step.set(Some(now));
            started.set(Instant::now());
        }
        if share > 0.5 && least_memory.get() == f64::MAX {
            least_memory.set(free_memory());
        }
        println!("{now:?} {:.0}% after {:.0?}", share * 100.0, started.get().elapsed());
    }, |_| {});
    println!("last step took {:.0?}, free memory halfway {:.1} GB", started.get().elapsed(), least_memory.get());
    for line in &project.lines {
        println!("{:8.2} {:8.2} {}\n{:18}{}", line.start, line.end, line.en, "", line.spoken.as_ref().unwrap_or(&line.vi));
    }
    println!("{} lines, {} skipped", project.lines.len(), project.lines.iter().filter(|l| l.skip).count());
    let read: Vec<_> = project.lines.iter().filter_map(|l| Some((l, l.placed?))).collect();
    if !read.is_empty() {
        let count = |wanted: &dyn Fn(&Line, Placed) -> bool| read.iter().filter(|(l, p)| wanted(l, *p)).count();
        let (fastest, reworded) = (count(&|_, p| p.speed >= FASTEST), count(&|l, _| l.spoken.as_ref() != Some(&l.vi)));
        let late = read.iter().map(|(l, p)| p.at - l.start).fold(0.0, f64::max);
        let mut speeds: Vec<_> = read.iter().map(|(_, p)| p.speed).collect();
        speeds.sort_by(f64::total_cmp);
        println!("{} read, {fastest} at full speed, {reworded} reworded, latest {late:.2} s, middle speed {:.2}", read.len(), speeds[speeds.len() / 2]);
        assert!(read.windows(2).all(|pair| pair[0].1.until <= pair[1].1.at), "readings overlap");
    }
    worked.unwrap();
    if project.next_step().is_none() {
        let hash = |file: &Path| {
            let run = |program: &str, before: &str, after: &str| {
                let mut command = std::process::Command::new(studio.ffmpeg.program(program));
                command.args(before.split_whitespace()).arg(file).args(after.split_whitespace());
                String::from_utf8(command.output().unwrap().stdout).unwrap()
            };
            // What the frames contain, and when they are shown.
            let times = run("ffprobe", "-v error -select_streams V:0 -show_entries packet=pts_time -of csv=p=0", "");
            (run("ffmpeg", "-v error -i", "-map 0:V -c copy -f streamhash -hash md5 -"), times.lines().count(), times)
        };
        let out = project.output.clone().unwrap();
        let (got, want) = (hash(&out), hash(&project.video));
        assert!(got == want, "the picture changed");
        println!("same picture, {} frames at the same times: {}", got.1, out.display());
    }
}

/// Cancels the work once in each step, and goes on from there:
/// `SPEECH_BEE_VIDEO=<Chinese video> cargo test --lib -- --ignored --nocapture every_step`
#[test]
#[ignore = "needs a video and the downloaded dubbing tools"]
fn every_step_can_be_cancelled_and_goes_on() {
    let video = PathBuf::from(std::env::var("SPEECH_BEE_VIDEO").expect("SPEECH_BEE_VIDEO is not set"));
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&projects).unwrap();
    let root = DataRoot::at(&home.canonicalize().unwrap());
    let tts = TtsEngine::new(root.clone(), projects.join("tts-engine.log"));
    let program = std::env::current_exe().unwrap().ancestors().map(|dir| dir.join("speech-bee.exe")).find(|exe| exe.is_file()).expect("run `cargo build` first");
    let studio = Studio::new(root, projects.clone(), &projects, program);
    let mut project = Project::new(video, Kind::Film, "mai_anh".into());
    project.language = Language::Chinese;
    project.output = Some(projects.join("out.mp4"));
    project.save(&projects).unwrap();
    for target in Step::ALL {
        let (job, cancelled) = (Job::default(), Cell::new(None));
        let first = Cell::new(None);
        let worked = studio.work(&mut project, Step::Write, &tts, &Words::default(), &job, |step, share| {
            first.set(first.get().or(Some(step)));
            if step == target && share > 0.0 && cancelled.get().is_none() {
                cancelled.set(Some(Instant::now()));
                job.cancel();
            }
        }, |_| {});
        let took = cancelled.get().expect("the step was reached").elapsed();
        println!("{target:?}: went on with {:?}, stopped {took:.1?} after cancelling, {worked:?}", first.get());
        assert!(took.as_secs_f64() < 5.0, "{target:?} took {took:.1?} to stop");
        // The app reads the project again after that, so only what was saved counts.
        project = Project::open(&projects, &project.id).unwrap();
        assert!(project.next_step().is_none_or(|next| next >= target), "{target:?}: earlier steps were lost");
    }
    let translated: Vec<_> = project.lines.iter().map(|line| line.vi.clone()).collect();
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    assert!(project.next_step().is_none() && project.lines.iter().map(|line| &line.vi).eq(&translated));
    assert!((studio.probe(&projects.join("out.mp4")).unwrap().seconds - project.source.unwrap().seconds).abs() < 0.5);
    tts.shutdown();
    let _ = fs::remove_dir_all(&projects);
}

/// Reads a real video while it waits for the approval, and shows what is left to do afterwards:
/// `SPEECH_BEE_VIDEO=<Chinese video> cargo test --lib -- --ignored --nocapture real_reading_ahead`
#[test]
#[ignore = "needs a video and the downloaded dubbing tools"]
fn real_reading_ahead() {
    let video = PathBuf::from(std::env::var("SPEECH_BEE_VIDEO").expect("SPEECH_BEE_VIDEO is not set"));
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&projects).unwrap();
    let root = DataRoot::at(&home.canonicalize().unwrap());
    let tts = TtsEngine::new(root.clone(), projects.join("tts-engine.log"));
    let program = std::env::current_exe().unwrap().ancestors().map(|dir| dir.join("speech-bee.exe")).find(|exe| exe.is_file()).expect("run `cargo build` first");
    let studio = Studio::new(root, projects.clone(), &projects, program);
    let mut project = Project::new(video, Kind::Film, "mai_anh".into());
    project.language = Language::Chinese;
    project.approved = false;
    project.output = Some(projects.join("out.mp4"));
    let work = |project: &mut Project| {
        let (step, started) = (Cell::new(Step::Listen), Cell::new(Instant::now()));
        studio.work(project, Step::Write, &tts, &Words::default(), &Job::default(), |now, share| {
            if step.replace(now) != now {
                started.set(Instant::now());
            }
            if share >= 1.0 {
                println!("  {now:?} took {:.1?}", started.get().elapsed());
            }
        }, |_| {}).unwrap();
    };
    work(&mut project);
    assert!(project.waits_for_review());
    project.save(&projects).unwrap();
    let saved = || fs::read(projects.join(&project.id).join("project.json")).unwrap();
    let before = saved();

    let started = Instant::now();
    let read = Cell::new(0);
    studio.read_ahead(project.clone(), &tts, &Words::default(), &Job::default(), |done| read.set(done)).unwrap();
    println!("{} lines read ahead in {:.1?}", read.get(), started.elapsed());
    assert!(read.get() == project.lines.len() && saved() == before);
    let again = Instant::now();
    studio.read_ahead(project.clone(), &tts, &Words::default(), &Job::default(), |_| {}).unwrap();
    println!("once more in {:.1?}", again.elapsed());

    // As someone reads a translation: one line in ten gets other words.
    for line in project.lines.iter_mut().step_by(10) {
        line.vi = format!("{} nhé", line.vi.trim_end_matches(['.', '!', '?']));
        line.edited = true;
    }
    project.approve().unwrap();
    let started = Instant::now();
    work(&mut project);
    println!("everything after the approval took {:.1?}", started.elapsed());
    assert!(project.next_step().is_none());
    tts.shutdown();
    let _ = fs::remove_dir_all(&projects);
}

/// Gigabytes.
fn free_memory() -> f64 {
    let ask = "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB";
    let output = std::process::Command::new("powershell").args(["-NoProfile", "-Command", ask]).output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim().replace(',', ".").parse().unwrap()
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_trimmed_dubbing_is_exported_again_without_the_engine() {
    use crate::{dubbing::library::Library, ffmpeg::tests::Setup};
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let voice = setup.make("voice.wav", "-f lavfi -i sine=frequency=500:duration=2 -ar 48000 -ac 1");
    let background = setup.make("background.wav", "-f lavfi -i sine=frequency=100:duration=2 -ar 44100 -ac 2");
    let home = test_home();
    let library = Library::new(setup.folder.join("projects"));
    let studio = Studio::new(DataRoot::at(&home), library.projects.clone(), &setup.folder, PathBuf::new());
    // No engine there: reading a line would fail.
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let work = |project: &mut Project, last| {
        undo_missing(&library.projects.join(&project.id), project);
        studio.work(project, last, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {})
    };

    let mut project = Project::new(video, Kind::Film, "voice".into());
    project.lines = vec![Line { vi: "Một.".into(), spoken: Some("Một.".into()), placed: Some(Placed { at: 0.0, until: 1.0, speed: 1.0 }), ..Line::new(0.0, 1.0, "One.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate, Step::Read, Step::RemoveVoice].into_iter().for_each(|step| project.finish(step));
    project.save(&library.projects).unwrap();
    let folder = library.projects.join(&project.id);
    fs::copy(&voice, folder.join(VOICE_TRACK)).unwrap();
    fs::copy(&background, folder.join(BACKGROUND)).unwrap();
    work(&mut project, Step::Write).unwrap();
    let first = project.output.clone().unwrap();
    assert!(project.exports.len() == 1 && project.exports[0].path == first && project.exports[0].subtitles == Some(first.with_extension("srt")));
    let sound = fs::read(folder.join(DUBBED)).unwrap();

    library.trim(&project.id).unwrap();
    assert!(!folder.join(DUBBED).exists());
    // Stands in for removing the voice, which needs a graphics card.
    fs::copy(&background, folder.join(BACKGROUND)).unwrap();
    let mut project = Project::open(&library.projects, &project.id).unwrap();
    work(&mut project, Step::Mix).unwrap();
    assert!(project.next_step().is_none() && project.output.as_ref() == Some(&first) && !project.trimmed);
    assert!(fs::read(folder.join(DUBBED)).unwrap() == sound, "another sound than before");
    let videos = || setup.files().into_iter().filter(|name| name.contains("(tiếng Việt")).collect::<Vec<_>>();
    assert_eq!(videos(), ["a (tiếng Việt).mp4", "a (tiếng Việt).srt"]);

    project.undo(&[Step::Write]);
    project.replaces = Some(FileMark::of(&first).unwrap());
    work(&mut project, Step::Write).unwrap();
    assert_eq!((project.exports.len(), videos().len()), (1, 2));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn subtitles_only_need_no_voice_until_the_user_wants_one() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    // No engine there: reading a line fails.
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video.clone(), Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Một câu.".into(), ..Line::new(0.5, 1.5, "One.".into()) }];
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    let seen = RefCell::new(Vec::new());
    let work = |project: &mut Project| studio.work(project, Step::Write, &tts, &Words::default(), &Job::default(), |step, _| seen.borrow_mut().push(step), |_| {});

    work(&mut project).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");
    assert_eq!((project.output.as_ref(), project.next_step()), (Some(&out), None));
    assert!(seen.borrow().iter().all(|&step| step == Step::Write));
    assert!(fs::read_to_string(out.with_extension("srt")).unwrap().contains("00:00:00,500 --> 00:00:01,500\nMột câu."));
    let hash = |file: &Path| setup.ask("ffmpeg", "-i", file, "-map 0:V -map 0:a -c copy -f streamhash -hash md5 -");
    assert_eq!(hash(&out), hash(&video));
    assert_eq!(project.exports[0].subtitles, Some(out.with_extension("srt")));

    // Now with the voice: it goes on with reading.
    seen.borrow_mut().clear();
    project.change_result(Adds::Both, false);
    assert!(work(&mut project).is_err() && seen.borrow().first() == Some(&Step::Read));

    // Only the voice, as a new file of its own kind: has no subtitle track and no sidecar .srt.
    let sound = setup.make("mix.wav", "-f lavfi -i sine=frequency=500:duration=2 -ar 44100 -ac 2");
    fs::copy(&sound, projects.join(&project.id).join(DUBBED)).unwrap();
    [Step::Read, Step::RemoveVoice, Step::Mix].into_iter().for_each(|step| project.finish(step));
    project.change_result(Adds::Voice, false);
    project.output = None;
    work(&mut project).unwrap();
    let voice_out = setup.folder.join("a (lồng tiếng).mp4");
    assert_eq!(project.output.as_ref(), Some(&voice_out));
    assert!(!voice_out.with_extension("srt").exists() && project.exports.last().unwrap().subtitles.is_none());
    assert!(!setup.ask("ffprobe", "-show_entries stream=codec_type -of csv=p=0", &voice_out, "").contains("subtitle"));
    // Previous Vietsub file and its subtitles stayed untouched.
    assert!(out.is_file() && out.with_extension("srt").is_file());

    // Every line left out.
    project.lines[0].skip = true;
    project.lines[0].placed = None;
    project.change_result(Adds::Subtitles, false);
    project.output = None;
    let error = work(&mut project).unwrap_err();
    assert!(error.starts_with("Không có câu nào có phụ đề"), "another place would not help: {error}");
    project.change_result(Adds::Both, false);
    work(&mut project).unwrap();
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn stopping_after_file_placement_still_records_the_export() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Một câu.".into(), ..Line::new(0.5, 1.5, "One.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    // Cancel once progress crosses the writing milestone into post-write checking.
    let job = Job::default();
    studio
        .work(&mut project, Step::Write, &tts, &Words::default(), &job, |step, share| {
            if step == Step::Write && share > 0.3 {
                job.cancel();
            }
        }, |_| {})
        .unwrap();
    assert!(job.is_cancelled());
    assert!(job.placed().is_some());
    assert!(project.is_finished(Step::Write));
    assert_eq!(project.exports.len(), 1);
    assert!(project.exports[0].path.is_file());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn unwritable_sidecar_subtitles_do_not_fail_an_already_written_video() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Một câu.".into(), ..Line::new(0.5, 1.5, "One.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    // Block every sidecar subtitle slot with directories so `put_subtitles_beside` fails after the video is placed.
    let out = setup.folder.join("a (vietsub).mp4");
    fs::create_dir(out.with_extension("srt")).unwrap();
    fs::create_dir(out.with_extension("vi.srt")).unwrap();
    for i in 2..100 {
        fs::create_dir(out.with_extension(format!("vi.{i}.srt"))).unwrap();
    }

    let job = Job::default();
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &job, |_, _| {}, |_| {}).unwrap();
    assert!(project.is_finished(Step::Write));
    assert_eq!(project.exports.len(), 1);
    assert_eq!(project.exports[0].path, out);
    assert!(out.is_file());
    assert_eq!(project.exports[0].subtitles, None);
    let warning = job.warning().expect("sidecar subtitle failure must record a user-visible warning");
    assert!(warning.contains(".srt"), "{warning}");
    // Verify the exact same real `Studio::write` warning surfaces in both first-run screen flow and queue flow.
    assert_eq!(
        crate::dubbing::commands::finish_work_and_show(Ok(Some(project.clone())), &job).unwrap_err(),
        warning
    );
    assert_eq!(
        crate::dubbing::queue_worker::finish_queue_step(Ok(Some(project)), Step::Write, &job).unwrap_err(),
        crate::dubbing::queue_worker::Trouble::Video(warning)
    );
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn new_file_never_overwrites_and_replace_updates_in_place_without_extra_files() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Câu đầu.".into(), ..Line::new(0.2, 1.2, "First.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    // First export creates `a (vietsub).mp4`.
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let first = setup.folder.join("a (vietsub).mp4");
    assert_eq!(project.output.as_ref(), Some(&first));
    assert_eq!(project.exports[0].adds, Some(Adds::Subtitles));

    // Exporting again WITHOUT `replaces` never overwrites `first`, even if `output` points to it.
    project.lines[0].vi = "Câu hai.".into();
    project.undo(&[Step::Write]);
    project.output = Some(first.clone());
    project.replaces = None;
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let second = setup.folder.join("a (vietsub 2).mp4");
    assert_eq!(project.output.as_ref(), Some(&second));
    assert!(first.is_file() && second.is_file());

    // Exporting WITH valid `replaces` overwrites the newest export (`second`) in place without creating extra files.
    let before_count = setup.files().len();
    let mark = FileMark::of(&second).unwrap();
    project.lines[0].vi = "Câu ba.".into();
    project.undo(&[Step::Write]);
    project.output = Some(second.clone());
    project.replaces = Some(mark);
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    assert_eq!(project.output.as_ref(), Some(&second));
    assert_eq!(setup.files().len(), before_count);
    assert!(fs::read_to_string(second.with_extension("srt")).unwrap().contains("Câu ba."));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn export_refuses_when_target_is_modified_or_deleted_mid_write_and_restores_settings() {
    use crate::dubbing::{
        commands::finalize_export_result,
        project::PendingExport,
    };
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.burn_subtitles = false;
    project.lines = vec![Line { vi: "Câu đầu.".into(), ..Line::new(0.2, 1.2, "First.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");

    // Case 1: target file is externally modified mid-write while replacing with burn_subtitles = true.
    let before = project.snapshot_before_export();
    let mark = FileMark::of(&out).unwrap();
    project.change_result(Adds::Subtitles, true);
    project.output = Some(out.clone());
    project.replaces = Some(mark.clone());
    project.pending_export = Some(PendingExport {
        target: Some(out.clone()),
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: true,
        before: before.clone(),
        recovered: false,
    });
    project.save(&projects).unwrap();
    let job = Job::default();
    let tampered = Cell::new(false);
    let worked = studio
        .work(&mut project, Step::Write, &tts, &Words::default(), &job, |step, share| {
            if step == Step::Write && share > 0.0 && !tampered.replace(true) {
                fs::write(&out, "edited by user externally").unwrap();
            }
        }, |_| {})
        .map(|()| Some(project.clone()));
    assert!(tampered.get());
    assert_eq!(job.placed(), None, "rename milestone must not be marked when put_in_place refused");
    let err = finalize_export_result(&projects, &project.id, &before, true, &job, worked).unwrap_err();
    assert!(err.contains("đã thay đổi bởi chương trình khác"), "must report real reason, got: {err}");
    assert!(!err.contains("đã thay bản cũ"), "must NOT falsely claim old file was replaced: {err}");
    assert_eq!(fs::read_to_string(&out).unwrap(), "edited by user externally");
    let restored = Project::open(&projects, &project.id).unwrap();
    assert!(!restored.burn_subtitles, "burn_subtitles must be restored to before");
    assert!(restored.is_finished(Step::Write));
    assert_eq!(restored.pending_export, None);

    // Case 2: target file is deleted mid-write -> reports Gone and restores settings.
    let mut p2 = Project::new(setup.folder.join("a.mp4"), Kind::Film, String::new());
    p2.adds = Adds::Subtitles;
    p2.lines = vec![Line { vi: "Câu hai.".into(), ..Line::new(0.2, 1.2, "Two.".into()) }];
    studio.check_source(&mut p2).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| p2.finish(step));
    p2.save(&projects).unwrap();
    studio.work(&mut p2, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out2 = p2.output.clone().unwrap();
    let before2 = p2.snapshot_before_export();
    let mark2 = FileMark::of(&out2).unwrap();
    p2.change_result(Adds::Subtitles, true);
    p2.output = Some(out2.clone());
    p2.replaces = Some(mark2);
    p2.save(&projects).unwrap();
    let job2 = Job::default();
    let removed = Cell::new(false);
    let worked2 = studio
        .work(&mut p2, Step::Write, &tts, &Words::default(), &job2, |step, share| {
            if step == Step::Write && share > 0.0 && !removed.replace(true) {
                fs::remove_file(&out2).unwrap();
            }
        }, |_| {})
        .map(|()| Some(p2.clone()));
    let err2 = finalize_export_result(&projects, &p2.id, &before2, true, &job2, worked2).unwrap_err();
    assert!(err2.contains("không còn ở thư mục đã lưu"), "got: {err2}");
    assert!(!err2.contains("đã thay bản cũ"), "got: {err2}");
    assert!(!Project::open(&projects, &p2.id).unwrap().burn_subtitles);

    // Case 3: post-milestone failure (even if cancelled) uses job.placed() to report the saved video accurately.
    let job3 = Job::default();
    job3.mark_placed(out.clone());
    job3.cancel();
    let post_cancel = finalize_export_result(&projects, &project.id, &before, true, &job3, Ok(None)).unwrap_err();
    assert!(post_cancel.contains("đã thay bản cũ") && post_cancel.contains(&out.display().to_string()), "{post_cancel}");
    let post_new_err = finalize_export_result(&projects, &project.id, &before, false, &job3, Err("ổ đầy".into())).unwrap_err();
    assert!(post_new_err.contains("đã được lưu tại") && post_new_err.contains("ổ đầy"), "{post_new_err}");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_persists_export_before_post_write_check_and_records_part_before_ffmpeg() {
    use crate::dubbing::project::PendingExport;
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Câu thử.".into(), ..Line::new(0.2, 1.2, "Test.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    let before = project.snapshot_before_export();
    let user_part = setup.folder.join("a (vietsub).mp4.part");
    fs::write(&user_part, "user file must stay").unwrap();
    project.pending_export = Some(PendingExport {
        target: None,
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: false,
        before,
        recovered: true, // Must be reset to false when writing starts.
    });
    project.save(&projects).unwrap();

    let saw_part_on_disk = Cell::new(false);
    let saw_export_during_check = Cell::new(false);
    let projects_ref = &projects;
    let id = project.id.clone();
    studio
        .work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |step, share| {
            if step == Step::Write && share > 0.0 && share <= 0.3 && !saw_part_on_disk.get() {
                let on_disk = Project::open(projects_ref, &id).unwrap();
                let has_short_part = on_disk.stale_parts.iter().any(|p| crate::ffmpeg::is_app_temp_part(p));
                if has_short_part && on_disk.pending_export.as_ref().is_some_and(|p| !p.recovered) {
                    saw_part_on_disk.set(true);
                }
            }
            if step == Step::Write && share > 0.3 && !saw_export_during_check.get() {
                // Immediately after rename and `.srt` placement (during post-write check), project.json must ALREADY
                // record the export, its sidecar `.srt`, finished Step::Write, and cleared pending_export/stale_parts.
                let on_disk = Project::open(projects_ref, &id).unwrap();
                assert!(on_disk.is_finished(Step::Write), "Step::Write must be persisted before post-write check");
                assert_eq!(on_disk.exports.len(), 1, "Export must be persisted before post-write check");
                assert!(on_disk.exports[0].subtitles.is_some(), "sidecar .srt path must be persisted before post-write check");
                assert_eq!(on_disk.pending_export, None, "pending_export must be cleared before post-write check");
                assert!(on_disk.stale_parts.is_empty(), "stale_parts must be cleared once placed");
                saw_export_during_check.set(true);
            }
        }, |_| {})
        .unwrap();

    assert!(saw_part_on_disk.get(), "stale_parts must record speech-bee-<8hex>.part before ffmpeg finishes");
    assert!(saw_export_during_check.get(), "Export must be saved on disk before check_video runs");
    assert_eq!(fs::read_to_string(&user_part).unwrap(), "user file must stay", "unrelated user .part file must never be overwritten");
    let final_disk = Project::open(&projects, &id).unwrap();
    assert_eq!(final_disk.pending_export, None);
    assert!(final_disk.stale_parts.is_empty());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_final_check_blocks_replace_when_target_becomes_another_projects_original() {
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Câu gốc.".into(), ..Line::new(0.2, 1.2, "Orig.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");
    let before_bytes = fs::read(&out).unwrap();
    let mark = FileMark::of(&out).unwrap();

    // Start replacing `out`. While encoding, another project claims `out` as its original video WITHOUT changing `out`'s FileMark!
    // Only `check_replace` inside `Studio::write`'s final placement callback can catch this.
    project.lines[0].vi = "Câu mới.".into();
    project.undo(&[Step::Write]);
    project.output = Some(out.clone());
    project.replaces = Some(mark);
    project.save(&projects).unwrap();
    let injected = Cell::new(false);
    let err = studio
        .work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |step, share| {
            if step == Step::Write && share > 0.0 && !injected.replace(true) {
                let other = Project::new(out.clone(), Kind::Film, String::new());
                other.save(&projects).unwrap();
            }
        }, |_| {})
        .unwrap_err();
    assert!(injected.get());
    assert!(err.contains("video gốc"), "final check_replace in Studio::write must reject OriginalVideo, got: {err}");
    assert_eq!(fs::read(&out).unwrap(), before_bytes, "old file must stay untouched");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn replacing_layer_subtitles_with_burned_subtitles_removes_old_app_srt() {
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.burn_subtitles = false;
    project.lines = vec![Line { vi: "Câu một.".into(), ..Line::new(0.2, 1.2, "One.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");
    assert!(out.with_extension("srt").is_file());

    // Replace the same kind with burned subtitles: the old app-generated `.srt` must be removed.
    let mark = FileMark::of(&out).unwrap();
    project.change_result(Adds::Subtitles, true);
    project.output = Some(out.clone());
    project.replaces = Some(mark);
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    assert!(!out.with_extension("srt").exists(), "old app sidecar .srt must be removed when burning subtitles");
    assert_eq!(project.exports.last().unwrap().subtitles, None);
}

#[cfg(windows)]
#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_succeeds_for_long_video_paths_above_256_chars() {
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let mut deep = setup.folder.clone();
    while deep.to_string_lossy().len() < 235 {
        deep = deep.join("thu_muc_rat_dai_test");
    }
    fs::create_dir_all(long_path(&deep)).unwrap();
    let source_short = setup.make("src.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let long_video = deep.join("video_goc_ten_dai.mp4");
    assert!(long_video.to_string_lossy().len() >= 250, "len={}", long_video.to_string_lossy().len());
    fs::copy(&source_short, long_path(&long_video)).unwrap();

    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(long_video.clone(), Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Xin chào.".into(), ..Line::new(0.2, 1.2, "Hello.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    // New file export with >260 char output path succeeds.
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = project.output.clone().unwrap();
    assert!(out.to_string_lossy().len() >= 260, "out len={}", out.to_string_lossy().len());
    assert!(long_path(&out).is_file());

    // Replacing that >260 char output also succeeds.
    let mark = FileMark::of(&out).unwrap();
    project.lines[0].vi = "Chào bạn.".into();
    project.undo(&[Step::Write]);
    project.output = Some(out.clone());
    project.replaces = Some(mark);
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    assert!(fs::read_to_string(long_path(&out.with_extension("srt"))).unwrap().contains("Chào bạn."));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn stopping_first_write_keeps_output_unset_on_disk_and_records_stale_part() {
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=4 -f lavfi -i sine=duration=4 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    // Burn subtitles so ffmpeg encodes long enough to cancel mid-write reliably.
    project.burn_subtitles = true;
    project.lines = vec![Line { vi: "Câu đầu tiên.".into(), ..Line::new(0.2, 3.5, "First line.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    assert_eq!(project.output, None);

    let job = Job::default();
    let saw_part_without_output = Cell::new(false);
    let projects_ref = &projects;
    let id = project.id.clone();
    let cancelled = studio.work(&mut project, Step::Write, &tts, &Words::default(), &job, |step, share| {
        if step == Step::Write && share > 0.0 && !saw_part_without_output.get() {
            let on_disk = Project::open(projects_ref, &id).unwrap();
            assert_eq!(on_disk.output, None, "first-run write must NOT persist unwritten output before completion");
            assert_eq!(on_disk.stale_parts.len(), 1, "first-run write must record its temp part in stale_parts");
            assert!(crate::ffmpeg::is_app_temp_part(&on_disk.stale_parts[0]));
            saw_part_without_output.set(true);
            job.cancel();
        }
    }, |_| {});
    assert!(cancelled.is_err() && job.is_cancelled());
    assert!(saw_part_without_output.get());
    assert_eq!(project.output, None);

    let after_stop = Project::open(&projects, &id).unwrap();
    assert_eq!(after_stop.output, None, "stopped first write must leave output as None on disk");
    assert!(after_stop.stale_parts.is_empty(), "removed temp part must be cleared from stale_parts");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_exports_250_char_filename_with_short_temp_part() {
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let stem = "n".repeat(236);
    let source_name = format!("{stem}.mp4");
    let expected_out_name = format!("{stem} (vietsub).mp4");
    assert_eq!(expected_out_name.len(), 250);
    let short_src = setup.make("src.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let long_name_video = setup.folder.join(&source_name);
    fs::copy(&short_src, long_path(&long_name_video)).unwrap();

    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(long_name_video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Xin chào.".into(), ..Line::new(0.2, 1.2, "Hello.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = project.output.clone().unwrap();
    assert_eq!(out.file_name().unwrap().to_str().unwrap(), expected_out_name);
    assert!(long_path(&out).is_file());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_persists_part_mark_before_rename_and_look_again_blocks_changed_target() {
    use crate::dubbing::{
        commands::look_again_export,
        export_place::{ExportChoice, Place},
        project::PendingExport,
    };
    use crate::ffmpeg::tests::Setup;

    let setup = Setup::new();
    let video_path = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video_path.clone(), Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Câu gốc.".into(), ..Line::new(0.2, 1.2, "Orig.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");
    let mark = FileMark::of(&out).unwrap();
    let before = project.snapshot_before_export();

    // 1. Trigger a mid-write change so `put_in_place` refuses AFTER `part_mark` was saved to disk.
    project.undo(&[Step::Write]);
    project.output = Some(out.clone());
    project.replaces = Some(mark.clone());
    project.pending_export = Some(PendingExport {
        target: Some(out.clone()),
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: false,
        before,
        recovered: false,
    });
    project.save(&projects).unwrap();
    let tampered = Cell::new(false);
    let _ = studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |step, share| {
        if step == Step::Write && share > 0.0 && !tampered.replace(true) {
            fs::write(&out, "changed before rename").unwrap();
        }
    }, |_| {});
    let on_disk = Project::open(&projects, &project.id).unwrap();
    assert!(
        on_disk.pending_export.as_ref().and_then(|p| p.part_mark.as_ref()).is_some(),
        "Studio::write must persist part_mark before calling put_in_place"
    );

    // 2. `look_again_export` refuses a stale replace target right before Step::Write.
    let video = studio.probe(&video_path).unwrap();
    let choice = ExportChoice {
        adds: Adds::Subtitles,
        burn_subtitles: false,
        place: Place::Replace { path: out.clone(), seen: mark },
    };
    assert!(look_again_export(&projects, &video, &choice, &mut project).is_err());
}

#[test]
fn forget_removed_part_keeps_entry_when_parent_folder_is_missing() {
    let dir = std::env::temp_dir().join(format!("speech-bee-stale-part-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();

    let missing_drive_part = dir.join("unplugged-usb").join("speech-bee-a1b2c3d4.part");
    let still_there_part = dir.join("speech-bee-11223344.part");
    let removed_part = dir.join("speech-bee-55667788.part");
    fs::write(&still_there_part, "still on disk").unwrap();

    let mut stale = vec![missing_drive_part.clone(), still_there_part.clone(), removed_part.clone()];

    // 1. Missing parent folder (unplugged USB / offline network drive) -> must keep entry for retry on next start.
    forget_removed_part(&mut stale, &missing_drive_part);
    assert!(stale.contains(&missing_drive_part), "part in missing parent folder must not be forgotten");

    // 2. Existing parent folder, file still on disk -> must keep entry.
    forget_removed_part(&mut stale, &still_there_part);
    assert!(stale.contains(&still_there_part), "existing part file must not be forgotten");

    // 3. Existing parent folder, file already removed -> forget entry while preserving others.
    forget_removed_part(&mut stale, &removed_part);
    assert!(!stale.contains(&removed_part), "removed part inside existing folder must be forgotten");
    assert_eq!(stale, vec![missing_drive_part, still_there_part]);

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn studio_write_passes_job_to_put_in_place_so_cancel_aborts_replace_retry() {
    use crate::dubbing::project::PendingExport;
    use crate::ffmpeg::tests::Setup;
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::Arc;
    use std::time::Duration;

    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = test_home();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(&home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(&setup.folder), setup.folder.join("tts.log"));
    let mut project = Project::new(video, Kind::Film, String::new());
    project.adds = Adds::Subtitles;
    project.lines = vec![Line { vi: "Câu cũ.".into(), ..Line::new(0.2, 1.2, "Old.".into()) }];
    studio.check_source(&mut project).unwrap();
    [Step::Listen, Step::Translate].into_iter().for_each(|step| project.finish(step));
    project.save(&projects).unwrap();

    // First export creates `a (vietsub).mp4`.
    studio.work(&mut project, Step::Write, &tts, &Words::default(), &Job::default(), |_, _| {}, |_| {}).unwrap();
    let out = setup.folder.join("a (vietsub).mp4");
    let before_bytes = fs::read(&out).unwrap();
    let mark = FileMark::of(&out).unwrap();
    let before = project.snapshot_before_export();

    // Prepare an in-place replace export with `pending_export` so `Studio::write` writes `part_mark` right before `put_in_place`.
    project.lines[0].vi = "Câu mới.".into();
    project.undo(&[Step::Write]);
    project.output = Some(out.clone());
    project.replaces = Some(mark);
    project.pending_export = Some(PendingExport {
        target: Some(out.clone()),
        part_mark: None,
        adds: Adds::Subtitles,
        burn_subtitles: false,
        before,
        recovered: false,
    });
    project.save(&projects).unwrap();

    // Lock `out` without FILE_SHARE_DELETE so `put_in_place` enters its 3-second sharing-violation retry loop.
    let lock = fs::OpenOptions::new().read(true).share_mode(1).open(&out).unwrap();
    let job = Arc::new(Job::default());
    let driver_job = Arc::clone(&job);
    let driver_projects = projects.clone();
    let driver_id = project.id.clone();
    let driver = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut saw_part_mark = false;
        while Instant::now() < deadline {
            if let Ok(saved) = Project::open(&driver_projects, &driver_id) {
                if saved.pending_export.as_ref().and_then(|p| p.part_mark.as_ref()).is_some() {
                    saw_part_mark = true;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        // Let `put_in_place` enter its retry loop, cancel `job`, then release `lock` well within PLACE_RETRY_LIMIT (3s).
        std::thread::sleep(Duration::from_millis(60));
        driver_job.cancel();
        std::thread::sleep(Duration::from_millis(250));
        drop(lock);
        saw_part_mark
    });

    let result = studio.work(&mut project, Step::Write, &tts, &Words::default(), &job, |_, _| {}, |_| {});
    let saw_part_mark = driver.join().unwrap();

    assert!(saw_part_mark, "Studio::write must reach final placement before cancel");
    assert!(result.is_err(), "cancelling during final replace retry in Studio::write must abort");
    assert!(job.is_cancelled());
    assert_eq!(job.placed(), None, "cancelled replace must not report file placed");
    assert_eq!(fs::read(&out).unwrap(), before_bytes, "old exported video must stay intact");
}
