//! These run the real ffmpeg on small videos that ffmpeg makes itself.

use super::*;

pub struct Setup {
    pub tools: Ffmpeg,
    pub folder: PathBuf,
}

impl Setup {
    pub fn new() -> Self {
        let root = std::env::var_os("SPEECH_BEE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf());
        let folder = std::env::temp_dir().join(format!("speech-bee thử tiếng Việt {}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&folder).unwrap();
        Self { tools: Ffmpeg::in_root(&crate::paths::DataRoot::at(&root)), folder }
    }

    /// Runs ffmpeg with arguments separated by spaces and returns the path of the file it made.
    pub fn make(&self, name: &str, args: &str) -> PathBuf {
        let path = self.folder.join(name);
        let made = Command::new(self.tools.program("ffmpeg")).args(["-v", "error"]).args(args.split(' ')).arg(&path).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        path
    }

    /// What ffmpeg or ffprobe prints about a file.
    pub fn ask(&self, program: &str, before: &str, file: &Path, after: &str) -> String {
        let split = |args: &str| args.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let output = Command::new(self.tools.program(program)).args(["-v", "error"]).args(split(before)).arg(file).args(split(after)).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    }

    pub fn files(&self) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(&self.folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

pub const PICTURE: &str = "-f lavfi -i testsrc2=size=320x180:rate=25:duration=3";
pub const ENCODE: &str = "-c:v libx264 -preset ultrafast -c:a aac";

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn probe_reads_length_and_streams() {
    let setup = Setup::new();
    let sound = "-f lavfi -i sine=duration=3";
    let film = setup.make("Phim có dấu.mp4", &format!("{PICTURE} {sound} {sound} -map 0 -map 1 -map 2 {ENCODE}"));
    let info = setup.tools.probe(&film).unwrap();
    assert!((info.seconds - 3.0).abs() < 0.1, "{}", info.seconds);
    assert_eq!((info.speech_track, info.container), (0, Container::Mp4));
    let film = setup.make("nhiều tiếng.mkv", &format!("{PICTURE} {sound} {sound} -map 0 -map 1 -map 2 -metadata:s:a:0 language=fra -metadata:s:a:1 language=eng {ENCODE}"));
    assert_eq!(setup.tools.probe(&film).unwrap().speech_track, 1);
    for (name, container) in [("phim.mkv", Container::Mkv), ("phim.mov", Container::Mov), ("phim.m4v", Container::Mp4)] {
        let film = setup.make(name, &format!("{PICTURE} {sound} {ENCODE}"));
        assert_eq!(setup.tools.probe(&film).unwrap().container, container);
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_file_without_sound_is_refused() {
    let setup = Setup::new();
    let silent = setup.make("im lặng.mp4", &format!("{PICTURE} {ENCODE}"));
    assert_eq!(setup.tools.probe(&silent).unwrap_err(), "Video này không có tiếng.");
    // A cover picture does not make an audio file a video; non-whitelisted audio formats are refused as unsupported.
    let m4a = setup.make("bài hát.m4a", "-f lavfi -i sine=duration=1 -f lavfi -i testsrc2=duration=0.04 -map 0 -map 1 -c:a aac -c:v png -disposition:v attached_pic");
    assert_eq!(setup.tools.probe(&m4a).unwrap_err(), "Tệp này không có hình.");
    let mp3 = setup.make("bài hát.mp3", "-f lavfi -i sine=duration=1 -f lavfi -i testsrc2=duration=0.04 -map 0 -map 1 -c:v png -disposition:v attached_pic");
    assert_eq!(setup.tools.probe(&mp3).unwrap_err(), "Chỉ nhận video MP4, MOV, MKV hoặc WebM.");
    let text = setup.folder.join("chữ.mp4");
    std::fs::write(&text, "not a video").unwrap();
    assert_eq!(setup.tools.probe(&text).unwrap_err(), "Không đọc được video này. Tệp có thể bị hỏng.");
}

/// ffmpeg moves late sound to the start of these, so every line would be read too early.
#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn formats_that_lose_the_position_of_sound_are_refused() {
    let setup = Setup::new();
    for name in ["phim.ts", "phim.mpg"] {
        let film = setup.make(name, &format!("{PICTURE} -itsoffset 1.5 -f lavfi -i sine=duration=1.5 -c:v mpeg2video -c:a mp2"));
        assert_eq!(setup.tools.probe(&film).unwrap_err(), "Chỉ nhận video MP4, MOV, MKV hoặc WebM.", "{name}");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn sound_that_starts_late_keeps_its_place() {
    let setup = Setup::new();
    for (name, encode) in [("trễ.mp4", ENCODE), ("trễ.mov", ENCODE), ("trễ.mkv", ENCODE), ("trễ.webm", "-c:v libvpx -c:a libopus")] {
        let film = setup.make(name, &format!("{PICTURE} -itsoffset 1.5 -f lavfi -i sine=duration=1.5 {encode}"));
        let out = setup.folder.join("tiếng.wav");
        let film = setup.tools.probe(&film).unwrap();
        setup.tools.extract_audio(&film, 16_000, 1, &out, &Job::default(), |_| {}).unwrap();
        let mut wav = hound::WavReader::open(&out).unwrap();
        assert_eq!((wav.spec().sample_rate, wav.spec().channels, wav.spec().bits_per_sample), (16_000, 1, 16));
        let first = wav.samples::<i16>().position(|s| s.unwrap().abs() > 500).unwrap();
        assert!((first as f64 / 16_000.0 - 1.5).abs() < 0.05, "{name} starts at {}", first as f64 / 16_000.0);
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn progress_reaches_the_end() {
    let setup = Setup::new();
    let film = setup.make("phim.mp4", &format!("{PICTURE} -f lavfi -i sine=duration=3 {ENCODE}"));
    let seen = std::cell::RefCell::new(Vec::new());
    let out = setup.folder.join("a.wav");
    let film = setup.tools.probe(&film).unwrap();
    setup.tools.extract_audio(&film, 44_100, 2, &out, &Job::default(), |share| seen.borrow_mut().push(share)).unwrap();
    let seen = seen.borrow();
    assert_eq!(seen.last(), Some(&1.0));
    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]) && seen.iter().all(|s| (0.0..=1.0).contains(s)), "{seen:?}");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn cancelling_ffmpeg_leaves_no_file_and_no_process() {
    let setup = Setup::new();
    // At reading speed `-re` this would take a minute.
    let out = setup.folder.join("dài.wav");
    let job = Job::default();
    let started = std::time::Instant::now();
    let args = ["-re", "-f", "lavfi", "-i", "sine=duration=60", "-f", "wav"].map(OsString::from);
    let result = setup.tools.run(&args, 60.0, &out, &job, |share| {
        assert!(share < 0.1, "{share} of a minute after {:?}", started.elapsed());
        // Reported while it runs, so the file is there and the process is alive.
        if !setup.files().is_empty() {
            job.cancel();
        }
    });
    assert!(result.is_err() && job.is_cancelled());
    assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    // Windows would refuse to remove a file that a process still writes to.
    assert!(setup.files().is_empty(), "{:?}", setup.files());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_failure_says_why_and_leaves_no_file() {
    let setup = Setup::new();
    let out = setup.folder.join("a.wav");
    let missing = Video { path: "không có.mp4".into(), start: 0.0, seconds: 1.0, speech_track: 0, is_mono: false, sounds: Vec::new(), container: Container::Mp4, is_hdr: false };
    let error = setup.tools.extract_audio(&missing, 16_000, 1, &out, &Job::default(), |_| {}).unwrap_err();
    assert!(error.contains("No such file"), "{error}");
    assert!(setup.files().is_empty());
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn sound_with_one_channel_stays_as_loud() {
    let setup = Setup::new();
    let film = setup.make("một kênh.mkv", &format!("{PICTURE} -f lavfi -i sine=duration=3 -ac 1 -c:v libx264 -preset ultrafast -c:a pcm_s16le"));
    let out = setup.folder.join("tiếng.wav");
    setup.tools.extract_audio(&setup.tools.probe(&film).unwrap(), 44_100, 2, &out, &Job::default(), |_| {}).unwrap();
    let loudest = hound::WavReader::open(&out).unwrap().into_samples::<i16>().map(|s| s.unwrap().abs()).max().unwrap();
    // ffmpeg makes this tone with an eighth of the full range.
    assert!((4_000..4_200).contains(&loudest), "{loudest}");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_picture_of_a_video_is_a_small_jpeg() {
    let setup = Setup::new();
    let film = setup.make("phim.mp4", &format!("{PICTURE} -f lavfi -i sine=duration=3 {ENCODE}"));
    let out = setup.folder.join("ảnh.jpg");
    setup.tools.picture(&setup.tools.probe(&film).unwrap(), &out).unwrap();
    assert!(std::fs::read(&out).unwrap().starts_with(&[0xFF, 0xD8, 0xFF]));
}

#[test]
fn the_sound_track_follows_the_language() {
    let track = |languages: &[&str], chinese: bool| {
        let sounds = languages.iter().map(|language| Sound { language: (*language).into(), is_mono: *language == "chi" }).collect();
        let video = Video { path: "film.mkv".into(), start: 0.0, seconds: 1.0, speech_track: 0, is_mono: false, sounds, container: Container::Mkv, is_hdr: false };
        let language = if chinese { crate::dubbing::project::Language::Chinese } else { Default::default() };
        let video = language.choose_track(video);
        (video.speech_track, video.is_mono)
    };
    assert_eq!((track(&["eng", "chi"], true), track(&["eng", "chi"], false)), ((1, true), (0, false)));
    assert_eq!((track(&["chi", "eng"], true), track(&["chi", "eng"], false)), ((0, true), (1, false)));
    let japanese = |languages: &[&str]| {
        let sounds = languages.iter().map(|language| Sound { language: (*language).into(), is_mono: false }).collect();
        let video = Video { path: "film.mkv".into(), start: 0.0, seconds: 1.0, speech_track: 0, is_mono: false, sounds, container: Container::Mkv, is_hdr: false };
        crate::dubbing::project::Language::Japanese.choose_track(video).speech_track
    };
    assert_eq!((japanese(&["eng", "jpn"]), japanese(&["vie", "ja"]), japanese(&["eng", "und"]), japanese(&["eng"])), (1, 1, 1, 0));
    // Regional subtags and alternate ISO/full names share the same language mapping as prefill.
    assert_eq!(track(&["jpn", "en-US"], false), (1, false));
    assert_eq!(track(&["eng", "zh-Hans"], true), (1, false));
    assert_eq!(japanese(&["eng", "ja-JP"]), 1);
    // Mandarin tracks win over Chinese dialects when both exist; dialect is still used if no Mandarin track exists.
    assert_eq!(track(&["yue", "chi"], true), (1, true));
    assert_eq!(track(&["yue", "cmn"], true), (1, false));
    assert_eq!(track(&["eng", "yue", "chi"], true), (2, true));
    assert_eq!(track(&["nan", "chi"], true), (1, true));
    assert_eq!(track(&["eng", "yue"], true), (1, false));
    // Files often do not say it.
    assert_eq!((track(&["eng", "und"], true), track(&["", ""], true), track(&["eng"], true), track(&["fra", "und"], false)), ((1, false), (0, false), (0, false), (0, false)));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn failing_finish_removes_part_file_and_keeps_existing_output() {
    let setup = Setup::new();
    let out = setup.folder.join("existing.wav");
    let user_part = setup.folder.join("existing.wav.part");
    fs::write(&out, "original bytes").unwrap();
    fs::write(&user_part, "user download in progress").unwrap();
    let args = ["-f", "lavfi", "-i", "sine=duration=1", "-f", "wav"].map(OsString::from);
    let err = setup
        .tools
        .run_to(None, &args, 1.0, &out, &Job::default(), |_| {}, |part| {
            assert!(part.is_file(), "ffmpeg wrote its unique temporary .part file");
            assert_ne!(part, user_part, "must not overwrite an existing user .part file");
            Err("refused at final check".into())
        })
        .unwrap_err();
    assert_eq!(err, "refused at final check");
    assert_eq!(fs::read_to_string(&out).unwrap(), "original bytes");
    assert_eq!(fs::read_to_string(&user_part).unwrap(), "user download in progress");
    assert_eq!(setup.files(), ["existing.wav", "existing.wav.part"]);
}

#[test]
fn unique_part_path_uses_short_app_pattern_and_matcher_rejects_other_names() {
    let dir = std::env::temp_dir().join(format!("speech-bee-part-name-{}", uuid::Uuid::new_v4().simple()));
    fs::create_dir_all(&dir).unwrap();
    // Even for a 250-char output filename, the temporary part name stays short (`speech-bee-<8hex>.part`).
    let long_out = dir.join(format!("{}.mp4", "a".repeat(246)));
    let part = unique_part_path(&long_out);
    let name = part.file_name().unwrap().to_str().unwrap();
    assert_eq!(part.parent(), Some(dir.as_path()));
    assert_eq!(name.len(), "speech-bee-01234567.part".len());
    assert!(is_app_temp_part(&part));

    // Only exact `speech-bee-<8 lowercase hex>.part` names match.
    assert!(!is_app_temp_part(&dir.join("movie.mp4.part")));
    assert!(!is_app_temp_part(&dir.join("movie.mp4.a1b2c3d4.part")));
    assert!(!is_app_temp_part(&dir.join("speech-bee-1234567.part")));
    assert!(!is_app_temp_part(&dir.join("speech-bee-123456789.part")));
    assert!(!is_app_temp_part(&dir.join("speech-bee-ABCDEF12.part")));
    assert!(!is_app_temp_part(&dir.join("speech-bee-1234567g.part")));
    assert!(!is_app_temp_part(&dir.join("speech-bee-12345678.mp4")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_output_with_timeout_kills_slow_process_and_reads_fast_output() {
    let mut fast = Command::new(std::env::current_exe().unwrap());
    fast.arg("--list");
    let out = run_output_with_timeout(&mut fast, Duration::from_secs(5));
    assert!(out.is_some_and(|bytes| !bytes.is_empty()));

    #[cfg(windows)]
    {
        let started = std::time::Instant::now();
        let mut slow = Command::new(r"C:\Windows\System32\PING.EXE");
        slow.args(["-n", "10", "127.0.0.1"]);
        let timed_out = run_output_with_timeout(&mut slow, Duration::from_millis(200));
        assert!(timed_out.is_none());
        assert!(started.elapsed() < Duration::from_secs(2), "timeout took {:?}", started.elapsed());
    }
}

#[test]
fn probe_timeout_and_format_whitelist_are_configured() {
    assert_eq!(PROBE_TIMEOUT, Duration::from_secs(15));
    let ffmpeg = Ffmpeg::in_root(&crate::paths::DataRoot::at(Path::new(".")));
    let cmd = ffmpeg.probe_command(Path::new("movie.mp4"));
    let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    let wl = args.iter().position(|a| a == "-format_whitelist").expect("missing -format_whitelist");
    assert_eq!(args.get(wl + 1).map(String::as_str), Some("mov,matroska"));
    assert!(wl + 1 < args.len() - 1, "-format_whitelist must precede input path");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn probe_reads_every_supported_container_and_refuses_dash_playlists() {
    let setup = Setup::new();
    let sound = "-f lavfi -i sine=duration=2";
    for (name, args, expected) in [
        ("sample.mp4", format!("{PICTURE} {sound} {ENCODE}"), Container::Mp4),
        ("sample.m4v", format!("{PICTURE} {sound} {ENCODE}"), Container::Mp4),
        ("sample.mov", format!("{PICTURE} {sound} {ENCODE}"), Container::Mov),
        ("sample.mkv", format!("{PICTURE} {sound} {ENCODE}"), Container::Mkv),
        ("sample.webm", format!("{PICTURE} {sound} -c:v libvpx -c:a libopus"), Container::Mkv),
    ] {
        let film = setup.make(name, &args);
        let probed = setup.tools.probe(&film).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(probed.container, expected, "{name}");
        let fast = setup.tools.probe_with_timeout(&film, PROBE_TIMEOUT).unwrap_or_else(|| panic!("timeout probe failed for {name}"));
        assert_eq!(fast.container, expected, "{name}");
    }

    // A DASH playlist disguised as .mp4 or .mkv must be refused without touching external/UNC paths inside it.
    let missing_target = setup.folder.join("must_never_be_opened.mp4");
    let dash = format!(
        r#"<?xml version="1.0"?><MPD xmlns="urn:mpeg:dash:schema:mpd:2011"><Period><AdaptationSet><Representation id="1" mimeType="video/mp4"><BaseURL>{}</BaseURL></Representation></AdaptationSet></Period></MPD>"#,
        missing_target.display()
    );
    for fake in ["fake_dash.mp4", "fake_dash.mkv"] {
        let path = setup.folder.join(fake);
        fs::write(&path, &dash).unwrap();
        assert!(setup.tools.probe(&path).is_err(), "{fake} must be refused by probe");
        assert!(setup.tools.probe_with_timeout(&path, PROBE_TIMEOUT).is_none(), "{fake} must be refused by probe_with_timeout");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn internal_ffmpeg_run_uses_fixed_part_filename() {
    let setup = Setup::new();

    // 1. A leftover `<out>.part` from an abrupt exit is reused and renamed into `out`, never left behind beside a random name.
    let out = setup.folder.join("original.wav");
    let fixed_part = setup.folder.join("original.wav.part");
    fs::write(&fixed_part, "leftover from previous crash").unwrap();
    let args = ["-f", "lavfi", "-i", "sine=duration=1", "-f", "wav"].map(OsString::from);
    setup.tools.run(&args, 1.0, &out, &Job::default(), |_| {}).unwrap();
    assert_eq!(setup.files(), ["original.wav"]);
    assert!(!fixed_part.exists());

    // 2. While `run` is actively writing, the only temporary file in the folder has the exact fixed `<out>.part` name.
    let live_out = setup.folder.join("dubbed.wav");
    let job = Job::default();
    let observed = std::cell::RefCell::new(Vec::<String>::new());
    let live_args = ["-re", "-f", "lavfi", "-i", "sine=duration=30", "-f", "wav"].map(OsString::from);
    let _ = setup.tools.run(&live_args, 30.0, &live_out, &job, |_| {
        let current: Vec<String> = setup.files().into_iter().filter(|name| name != "original.wav").collect();
        if !current.is_empty() && observed.borrow().is_empty() {
            *observed.borrow_mut() = current;
            job.cancel();
        }
    });
    assert_eq!(*observed.borrow(), vec!["dubbed.wav.part".to_owned()]);
}
