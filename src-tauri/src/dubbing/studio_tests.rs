use super::*;
use crate::dubbing::{
    fit::{Placed, FASTEST},
    project::{Name, Kind, Line},
};
use std::{cell::{Cell, RefCell}, time::Instant};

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
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(home), projects.clone(), &setup.folder, PathBuf::new());
    let tts = TtsEngine::new(DataRoot::at(home), setup.folder.join("tts.log"));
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
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(home), projects.clone(), &setup.folder, PathBuf::new());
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
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let studio = Studio::new(DataRoot::at(home), setup.folder.clone(), &setup.folder, PathBuf::new());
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
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let library = Library::new(setup.folder.join("projects"));
    let studio = Studio::new(DataRoot::at(home), library.projects.clone(), &setup.folder, PathBuf::new());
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
    work(&mut project, Step::Write).unwrap();
    assert_eq!((project.exports.len(), videos().len()), (1, 2));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn subtitles_only_need_no_voice_until_the_user_wants_one() {
    use crate::ffmpeg::tests::Setup;
    let setup = Setup::new();
    let video = setup.make("a.mp4", "-f lavfi -i testsrc2=size=64x64:duration=2 -f lavfi -i sine=duration=2 -preset ultrafast");
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let projects = setup.folder.join("projects");
    let studio = Studio::new(DataRoot::at(home), projects.clone(), &setup.folder, PathBuf::new());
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

    // Only the voice, over the video from before: its subtitles would be shown with it.
    let sound = setup.make("mix.wav", "-f lavfi -i sine=frequency=500:duration=2 -ar 44100 -ac 2");
    fs::copy(&sound, projects.join(&project.id).join(DUBBED)).unwrap();
    [Step::Read, Step::RemoveVoice, Step::Mix].into_iter().for_each(|step| project.finish(step));
    project.change_result(Adds::Voice, false);
    work(&mut project).unwrap();
    assert!(!out.with_extension("srt").exists() && project.exports.len() == 1 && project.exports[0].subtitles.is_none());
    assert!(!setup.ask("ffprobe", "-show_entries stream=codec_type -of csv=p=0", &out, "").contains("subtitle"));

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
