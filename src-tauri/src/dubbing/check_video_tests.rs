//! Good videos of every kind, and videos that were broken on purpose.

use super::*;
use crate::{
    dubbing::{
        fit::Placed,
        look::Look,
        subtitles,
        video_encoder::Encoder,
        write_video::{check_drawing, write_video_with, Parts},
    },
    ffmpeg::tests::Setup,
};

/// Another picture every second, for twenty seconds.
const SCENES: &str = "-f lavfi -i nullsrc=size=32x18:rate=1:duration=20,geq=lum='random(1)*255':cb=128:cr=128,scale=320:180:flags=neighbor,fps=25";
const ORIGINAL_SOUND: &str = "-f lavfi -i anoisesrc=color=pink:seed=7:amplitude=0.3:duration=20:sample_rate=44100";
/// `FILM` stands for the two above.
const ENCODE: &str = "FILM -c:v libx264 -preset ultrafast -g 50 -c:a aac";
const READ: [(f64, f64); 4] = [(1.0, 3.0), (5.0, 7.0), (10.0, 12.0), (15.0, 18.0)];

struct Film {
    setup: Setup,
    original: Video,
    voice: PathBuf,
    sound: PathBuf,
    lines: Vec<Line>,
}

impl Film {
    fn new(name: &str, encode: &str) -> Self {
        let setup = Setup::new();
        let film = setup.make(name, &encode.replace("FILM", &format!("{SCENES} {ORIGINAL_SOUND}")));
        let speaks = READ.map(|(at, until)| format!("between(t,{at},{until})")).join("+");
        let voice = setup.make("voice.wav", &format!("-f lavfi -i anoisesrc=seed=1:amplitude=0.3:duration=18:sample_rate=48000 -af volume=0:enable='not({speaks})'"));
        let sound = setup.folder.join("dubbed.wav");
        let mixed = Command::new(setup.tools.program("ffmpeg"))
            .args("-v error -f lavfi -i anoisesrc=color=pink:seed=2:amplitude=0.1:duration=20:sample_rate=44100 -i".split(' ')).arg(&voice)
            .args("-filter_complex amix=inputs=2:normalize=0 -ac 2 -ar 44100".split(' ')).arg(&sound).output().unwrap();
        assert!(mixed.status.success(), "{}", String::from_utf8_lossy(&mixed.stderr));
        let lines = READ.map(|(at, until)| Line { vi: "một hai ba".into(), spoken: Some("một hai ba".into()), placed: Some(Placed { at, until, speed: 1.0 }), ..Line::new(at, until, "x".into()) }).to_vec();
        let original = setup.tools.probe(&film).unwrap();
        Self { setup, original, voice, sound, lines }
    }

    /// As the app writes it.
    fn write(&self, with_sound: bool, burn: bool, look: Look) -> PathBuf {
        self.write_with(with_sound, burn, look, None)
    }

    fn write_with(&self, with_sound: bool, burn: bool, look: Look, encoder: Option<Encoder>) -> PathBuf {
        let cues = subtitles::cues(&self.lines);
        let srt = self.setup.folder.join("s.srt");
        fs::write(&srt, subtitles::to_srt(&cues)).unwrap();
        let out = self.setup.folder.join("xong").with_extension(self.original.container.extension());
        let parts = Parts { video: &self.original, sound: with_sound.then_some(&*self.sound), subtitles: Some(&srt), burn, look, covered: None, folder: &self.setup.folder };
        write_video_with(&self.setup.tools, &parts, encoder, &out, &Job::default(), |_| {}).unwrap();
        out
    }

    fn check(&self, path: &Path, with_sound: bool, burn: bool, look: Look) -> Vec<Problem> {
        let cues = if burn { subtitles::cues(&self.lines) } else { Vec::new() };
        let sound = with_sound.then(|| Sound { whole: &self.sound, voice: &self.voice, lines: &self.lines });
        let finished = Finished { original: &self.original, path, sound, drawn: &cues, cover: look.cover.filter(|_| burn), folder: &self.setup.folder };
        let found = check(&self.setup.tools, &finished, &Job::default(), |_| {}).unwrap();
        assert!(!self.setup.folder.join("check").exists());
        found
    }

    /// Changes a good video, and tells what is found in it then.
    fn broken(&self, good: &Path, args: &str) -> Vec<Problem> {
        let name = "hỏng.mp4";
        let _ = fs::remove_file(self.setup.folder.join(name));
        let bad = self.setup.folder.join(name);
        let made = Command::new(self.setup.tools.program("ffmpeg")).args(["-v", "error", "-i"]).arg(good).args(args.split(' ')).arg(&bad).current_dir(&self.setup.folder).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        self.check(&bad, true, false, Look::default())
    }
}

fn covered() -> Look {
    Look { size: 60, cover: Some(Cover { x: 0.0, y: 0.6, width: 1.0, height: 0.4, solid: false, timed: false }), ..Look::default() }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn good_videos_are_left_alone() {
    // The picture of the last one starts late.
    for (name, encode) in [("a.mp4", ENCODE), ("a.mkv", ENCODE), ("b.mov", "FILM -c:v libx264 -bf 3 -c:a aac"), ("c.mkv", "-itsoffset 0.5 FILM -c:v libx264 -preset ultrafast -c:a ac3")] {
        let film = Film::new(name, encode);
        for with_sound in [true, false] {
            let out = film.write(with_sound, false, Look::default());
            assert_eq!(film.check(&out, with_sound, false, Look::default()), [], "{name}, own sound: {with_sound}");
        }
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn good_videos_with_subtitles_in_the_picture_are_left_alone() {
    let film = Film::new("a.mp4", ENCODE);
    let encoders = match check_drawing(&film.setup.tools, &film.original, &film.setup.folder, &Job::default()) {
        Ok(Encoder::Nvenc) => vec![Some(Encoder::X264), None],
        _ => vec![None],
    };
    for encoder in encoders {
        for look in [Look::default(), covered()] {
            let out = film.write_with(true, true, look, encoder);
            assert_eq!(film.check(&out, true, true, look), [], "{encoder:?}");
        }
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_video_cut_from_a_longer_one_is_left_alone() {
    let mut film = Film::new("a.mp4", ENCODE);
    // Copied from the middle, it keeps the frames since the last whole picture, which are not shown.
    let cut = film.setup.folder.join("cắt.mp4");
    let args = ["-v", "error", "-ss", "3.3", "-i"];
    assert!(Command::new(film.setup.tools.program("ffmpeg")).args(args).arg(&film.original.path).args(["-c", "copy"]).arg(&cut).status().unwrap().success());
    film.original = film.setup.tools.probe(&cut).unwrap();
    let out = film.write(true, false, Look::default());
    assert_eq!(film.check(&out, true, false, Look::default()), []);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn broken_videos_are_found() {
    use Fault::{LineMissing, OtherPicture, OtherSound, Shorter};
    let film = Film::new("a.mp4", ENCODE);
    let good = film.write(true, false, Look::default());
    let picture = "-c:a copy -c:v libx264 -preset ultrafast";
    let sound = "-c:v copy -c:a aac";
    for (what, args, fault, around) in [
        ("cut short", "-t 13 -c copy".to_owned(), Shorter, 13.0),
        ("silent for four seconds", format!("-af volume=0:enable='between(t,4,8)' {sound}"), OtherSound, 4.0),
        ("a second late", format!("-af adelay=1000:all=1 {sound}"), LineMissing, 1.0),
        ("0.3 seconds late", format!("-af adelay=300:all=1 {sound}"), LineMissing, 1.0),
        ("much too loud", format!("-af volume=20dB {sound}"), OtherSound, 0.0),
        ("much too soft", format!("-af volume=-20dB {sound}"), OtherSound, 0.0),
        ("black for three seconds", format!("-vf drawbox=t=fill:color=black:enable='between(t,8,11)' {picture}"), OtherPicture, 9.0),
        ("standing still", format!("-vf loop=loop=200:size=1:start=200 -t 20 {picture}"), OtherPicture, 9.5),
        ("the original sound", format!("-i {} -map 0:v -map 1:a -c copy", film.original.path.file_name().unwrap().to_string_lossy()), LineMissing, 1.0),
    ] {
        let found = film.broken(&good, &args);
        let first = found.iter().find(|problem| problem.fault == fault);
        assert!(first.is_some_and(|problem| (problem.from - around).abs() < 2.0), "{what}: {found:?}");
    }
    // Too short to be noticed. When that changes, the guide for users has to change too.
    assert_eq!(film.broken(&good, &format!("-af volume=0:enable='between(t,3.2,4)' {sound}")), []);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_line_that_was_not_mixed_is_found() {
    let film = Film::new("a.mp4", ENCODE);
    let good = film.write(true, false, Look::default());
    // The sound that was made lacks the line too, so only the reading tells.
    let without = "volume=0:enable='between(t,10,12)'";
    let quiet = film.setup.folder.join("thiếu.wav");
    assert!(Command::new(film.setup.tools.program("ffmpeg")).args(["-v", "error", "-i"]).arg(&film.sound).args(["-af", without]).arg(&quiet).status().unwrap().success());
    let film = Film { sound: quiet, ..film };
    let out = film.write(true, false, Look::default());
    assert_eq!(good, out);
    assert_eq!(film.check(&out, true, false, Look::default()), [Problem { fault: Fault::LineMissing, from: 10.0, until: 12.0 }]);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn damaged_files_are_found_and_a_cancelled_check_leaves_nothing() {
    let film = Film::new("a.mp4", ENCODE);
    let good = film.write(true, false, Look::default());
    let mut bytes = fs::read(&good).unwrap();
    let middle = bytes.len() / 2;
    let length = bytes.len() / 5;
    bytes[middle..middle + length].fill(0x55);
    let bad = film.setup.folder.join("hư.mp4");
    fs::write(&bad, bytes).unwrap();
    assert!(!film.check(&bad, true, false, Look::default()).is_empty());

    // The list of what is in an MP4 file is at its end, so nothing can open half of one.
    let half = film.setup.folder.join("nửa.mp4");
    fs::write(&half, &fs::read(&good).unwrap()[..middle]).unwrap();
    assert_eq!(film.check(&half, true, false, Look::default()).iter().map(|problem| problem.fault).collect::<Vec<_>>(), [Fault::Unreadable]);

    let job = Job::default();
    job.cancel();
    let finished = Finished { original: &film.original, path: &good, sound: None, drawn: &[], cover: None, folder: &film.setup.folder };
    assert!(check(&film.setup.tools, &finished, &job, |_| {}).is_err() && !film.setup.folder.join("check").exists());
}

/// Prints how long it takes for a video of `SPEECH_BEE_VIDEO` that is compared with itself.
#[test]
#[ignore = "needs a real video"]
fn real_video_check() {
    let path = PathBuf::from(std::env::var_os("SPEECH_BEE_VIDEO").expect("SPEECH_BEE_VIDEO names a video"));
    let setup = Setup::new();
    let original = setup.tools.probe(&path).unwrap();
    let started = std::time::Instant::now();
    let finished = Finished { original: &original, path: &path, sound: None, drawn: &[], cover: None, folder: &setup.folder };
    let found = check(&setup.tools, &finished, &Job::default(), |_| {}).unwrap();
    println!("{:.0} minutes of video took {:.1} s: {found:?}", original.seconds / 60.0, started.elapsed().as_secs_f64());
    assert_eq!(found, []);
}
