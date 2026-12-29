//! These run the real ffmpeg on small videos that ffmpeg makes itself.

use super::*;

pub struct Setup {
    pub tools: Ffmpeg,
    pub folder: PathBuf,
}

impl Setup {
    pub fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let folder = std::env::temp_dir().join(format!("speech-bee thử tiếng Việt {}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&folder).unwrap();
        Self { tools: Ffmpeg::in_root(&crate::paths::DataRoot::at(root)), folder }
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
    // A cover picture does not make a song a video.
    let song = setup.make("bài hát.mp3", "-f lavfi -i sine=duration=1 -f lavfi -i testsrc2=duration=0.04 -map 0 -map 1 -c:v png -disposition:v attached_pic");
    assert_eq!(setup.tools.probe(&song).unwrap_err(), "Tệp này không có hình.");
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
    // Files often do not say it.
    assert_eq!((track(&["eng", "und"], true), track(&["", ""], true), track(&["eng"], true), track(&["fra", "und"], false)), ((1, false), (0, false), (0, false), (0, false)));
}
