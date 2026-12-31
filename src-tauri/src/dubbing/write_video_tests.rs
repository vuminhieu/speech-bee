//! The promise of the whole feature: the picture stays the original one, bit for bit.

use super::*;
use crate::ffmpeg::tests::{Setup, ENCODE, PICTURE};
use std::path::PathBuf;

const SOUND: &str = "-f lavfi -i sine=duration=3";
/// Frames that are stored in another order than they are shown, as in most films.
const REORDERED: &str = "-c:v libx264 -preset medium -bf 3 -c:a aac";

impl Setup {
    /// Dubs a video with a tone of the given length.
    fn dub(&self, film: &Path, sound_seconds: f64) -> PathBuf {
        let sound = self.make("mix.wav", &format!("-y -f lavfi -i sine=frequency=880:duration={sound_seconds} -ac 2 -ar 44100"));
        let subtitles = self.folder.join("phụ đề.srt");
        std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào các bạn\n\n").unwrap();
        let video = self.tools.probe(film).unwrap();
        let out = self.folder.join("bản lồng tiếng").with_extension(video.container.extension());
        write_video(&self.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &self.folder }, &out, &Job::default(), |_| {}).unwrap();
        out
    }

    fn picture(&self, file: &Path) -> String {
        self.ask("ffmpeg", "-i", file, "-map 0:V -c copy -f streamhash -hash md5 -")
    }

    /// Time and length of every frame.
    fn frames(&self, file: &Path) -> Vec<String> {
        let times = self.ask("ffprobe", "-select_streams v:0 -show_entries packet=pts_time,duration_time -of csv=p=0", file, "");
        times.lines().map(str::to_owned).collect()
    }

    fn tracks(&self, file: &Path) -> String {
        self.ask("ffprobe", "-show_entries stream=codec_type,codec_name:stream_disposition=default:stream_tags=language -of csv=p=0", file, "")
    }

    /// Red, green and blue of a small area of a frame near the end.
    fn colour(&self, file: &Path, area: &str) -> Vec<u8> {
        let filter = format!("crop={area},scale=1:1:in_color_matrix=bt709:out_range=pc,format=rgb24");
        let output = std::process::Command::new(self.tools.program("ffmpeg"))
            .args(["-v", "error", "-ss", "2.5", "-i"]).arg(file).args(["-frames:v", "1", "-vf", &filter, "-f", "rawvideo", "-"]).output().unwrap();
        assert_eq!(output.stdout.len(), 3, "{}", String::from_utf8_lossy(&output.stderr));
        output.stdout
    }

    fn assert_same_picture(&self, film: &Path, out: &Path) {
        assert_eq!(self.picture(out), self.picture(film), "{}", film.display());
        let (got, want) = (self.frames(out), self.frames(film));
        assert_eq!(got.len(), want.len(), "{}", film.display());
        let moved = got.iter().zip(&want).find(|(got, want)| got != want);
        assert!(moved.is_none(), "{}: time of a frame and what it should be: {moved:?}", film.display());
    }
}

/// Encoders to verify when burning subtitles: always `X264` explicitly, plus automatic selection
/// (which picks `Nvenc` when available and tests fallback to `X264` otherwise).
fn burn_choices(setup: &Setup, video: &Video) -> Vec<Option<Encoder>> {
    match check_drawing(&setup.tools, video, &setup.folder, &Job::default()) {
        Ok(Encoder::Nvenc) => vec![Some(Encoder::X264), None],
        _ => vec![None],
    }
}

#[test]
fn encode_keeps_exact_nvenc_arguments_and_supports_x264() {
    let sdr = Video {
        path: PathBuf::from("a.mp4"),
        start: 0.0,
        seconds: 3.0,
        speech_track: 0,
        is_mono: false,
        sounds: Vec::new(),
        container: Container::Mp4,
        is_hdr: false,
    };
    let as_text = |args: Vec<OsString>| args.into_iter().map(|arg| arg.into_string().unwrap()).collect::<Vec<_>>().join(" ");
    assert_eq!(
        as_text(encode(&sdr, Encoder::Nvenc, Vec::new())),
        "-pix_fmt yuv420p -c:v h264_nvenc -preset p7 -cq 18 -b:v 0 -fps_mode passthrough -enc_time_base:v demux"
    );
    assert_eq!(
        as_text(encode(&sdr, Encoder::X264, Vec::new())),
        "-pix_fmt yuv420p -c:v libx264 -preset medium -crf 18 -fps_mode passthrough -enc_time_base:v demux"
    );
    let hdr = Video { is_hdr: true, ..sdr };
    let hdr_args = as_text(encode(&hdr, Encoder::X264, vec!["subtitles=s.srt".into()]));
    assert!(hdr_args.contains(&format!("-filter:v:0 {TO_USUAL_COLOURS},subtitles=s.srt")), "{hdr_args}");
    assert!(hdr_args.contains("-c:v libx264 -preset medium -crf 18"), "{hdr_args}");
    assert!(hdr_args.ends_with("-colorspace bt709 -color_primaries bt709 -color_trc bt709"), "{hdr_args}");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_picture_is_the_original_bit_for_bit() {
    let setup = Setup::new();
    for (name, encode) in [("a.mp4", ENCODE), ("a.mov", ENCODE), ("a.mkv", ENCODE), ("b.mp4", REORDERED), ("b.mkv", REORDERED), ("a.mkv", "-y -c:v libx265 -preset ultrafast -c:a ac3"), ("b.mov", "-c:v prores -c:a pcm_s16le")] {
        let film = setup.make(name, &format!("{PICTURE} {SOUND} {encode}"));
        assert_eq!(setup.frames(&film).len(), 75);
        let out = setup.dub(&film, 3.0);
        setup.assert_same_picture(&film, &out);
        assert_eq!(out.extension(), film.extension());
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn webm_becomes_mkv_without_encoding_again() {
    let setup = Setup::new();
    let film = setup.make("a.webm", &format!("{PICTURE} {SOUND} -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -c:a libopus"));
    let out = setup.dub(&film, 3.0);
    setup.assert_same_picture(&film, &out);
    assert_eq!(out.extension().unwrap(), "mkv");
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn sound_shorter_or_longer_than_the_picture_changes_nothing() {
    let setup = Setup::new();
    let film = setup.make("a.mp4", &format!("{PICTURE} {SOUND} {ENCODE}"));
    for seconds in [1.0, 5.0] {
        setup.assert_same_picture(&film, &setup.dub(&film, seconds));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_sound_is_where_it_was_mixed() {
    let setup = Setup::new();
    for name in ["a.mp4", "a.mkv"] {
        // The original has a tone from 1.25 s on. It goes through the same steps as in the app.
        let film = setup.make(name, &format!("{PICTURE} {SOUND} -af adelay=1250:all=1 {ENCODE}"));
        let video = setup.tools.probe(&film).unwrap();
        let sound = setup.folder.join("sound.wav");
        setup.tools.extract_audio(&video, 44_100, 2, &sound, &Job::default(), |_| {}).unwrap();
        let subtitles = setup.folder.join("s.srt");
        std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào\n\n").unwrap();
        let out = setup.folder.join(format!("out-{name}"));
        write_video(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &setup.folder }, &out, &Job::default(), |_| {}).unwrap();
        let start_of = |file: &Path| {
            let text = setup.ask("ffmpeg", "-i", file, "-map 0:a:0 -af silencedetect=noise=-30dB:d=0.5,ametadata=print:key=lavfi.silence_end:file=- -f null -");
            let end = text.lines().find_map(|line| line.strip_prefix("lavfi.silence_end=")).unwrap_or_else(|| panic!("{name}: {text}"));
            end.parse::<f64>().unwrap()
        };
        assert!((start_of(&out) - start_of(&film)).abs() < 0.003, "{name}: {} and {}", start_of(&out), start_of(&film));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn changing_frame_rates_are_kept() {
    let setup = Setup::new();
    for name in ["a.mp4", "a.mkv"] {
        // Every fourth frame is missing, so the time between frames changes all the time.
        let film = setup.make(name, &format!("{PICTURE} {SOUND} -vf select=mod(n\\,4) -fps_mode vfr {ENCODE}"));
        assert_eq!(setup.frames(&film).len(), 56);
        setup.assert_same_picture(&film, &setup.dub(&film, 3.0));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_picture_that_starts_late_stays_late() {
    let setup = Setup::new();
    for name in ["a.mp4", "a.mkv"] {
        let film = setup.make(name, &format!("-itsoffset 0.5 {PICTURE} {SOUND} {ENCODE}"));
        let first: f64 = setup.frames(&film)[0].split(',').next().unwrap().parse().unwrap();
        assert!((first - 0.5).abs() < 0.03, "{first}");
        setup.assert_same_picture(&film, &setup.dub(&film, 3.5));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_film_that_starts_late_as_a_whole_keeps_its_times() {
    let setup = Setup::new();
    for name in ["a.mp4", "a.mkv"] {
        let film = setup.make(name, &format!("-itsoffset 2 {PICTURE} -itsoffset 2 {SOUND} {ENCODE}"));
        let first: f64 = setup.frames(&film)[0].split(',').next().unwrap().parse().unwrap();
        assert!((first - 2.0).abs() < 0.03, "{first}");
        let out = setup.dub(&film, 3.0);
        setup.assert_same_picture(&film, &out);
        // The new sound starts when the old one did.
        let start = |file: &Path| -> f64 {
            let times = setup.ask("ffprobe", "-select_streams a:0 -show_entries packet=pts_time -of csv=p=0", file, "");
            times.lines().next().unwrap().trim_end_matches(',').parse().unwrap()
        };
        assert!((start(&out) - start(&film)).abs() < 0.05, "{name}: {} and {}", start(&out), start(&film));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_cover_image_does_not_become_a_second_film() {
    let setup = Setup::new();
    let plain = setup.make("plain.mkv", &format!("{PICTURE} {SOUND} {ENCODE}"));
    let cover = setup.make("cover.jpg", "-f lavfi -i testsrc2=size=64x64 -frames:v 1");
    let film = setup.folder.join("film.mkv");
    let made = std::process::Command::new(setup.tools.program("ffmpeg"))
        .args(["-v", "error", "-i"]).arg(&plain).args(["-c", "copy", "-attach"]).arg(&cover).args(["-metadata:s:t", "mimetype=image/jpeg"]).arg(&film).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    assert_eq!(setup.tracks(&film).matches("video").count(), 2);
    let out = setup.dub(&film, 3.0);
    setup.assert_same_picture(&film, &out);
    assert_eq!(setup.tracks(&out).matches("video").count(), 1);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_only_sound_is_the_vietnamese_one_and_the_rest_is_still_there() {
    let setup = Setup::new();
    let write = |name: &str, text: &str| { let path = setup.folder.join(name); std::fs::write(&path, text).unwrap(); path };
    write("en.srt", "1\n00:00:00,100 --> 00:00:02,000\nOriginal subtitle\n\n");
    write("chapters.txt", ";FFMETADATA1\n[CHAPTER]\nTIMEBASE=1/1\nSTART=0\nEND=1\ntitle=One\n[CHAPTER]\nTIMEBASE=1/1\nSTART=1\nEND=3\ntitle=Two\n");
    for (name, subtitles) in [("a.mp4", "mov_text"), ("a.mkv", "srt")] {
        let first = setup.make(&format!("plain-{name}"), &format!("{PICTURE} {SOUND} {SOUND} -map 0 -map 1 -map 2 -metadata:s:a:0 language=eng -metadata:s:a:1 language=fra {ENCODE}"));
        // The folder has spaces in its name, so files inside it are given one by one.
        let film = setup.folder.join(name);
        let made = std::process::Command::new(setup.tools.program("ffmpeg"))
            .args(["-v", "error", "-i"]).arg(&first).arg("-i").arg(setup.folder.join("en.srt")).arg("-i").arg(setup.folder.join("chapters.txt"))
            .args(["-map", "0", "-map", "1", "-map_chapters", "2", "-c", "copy", "-c:s", subtitles, "-metadata:s:s:0", "language=eng", "-disposition:s:0", "default"]).arg(&film)
            .output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let out = setup.dub(&film, 3.0);
        let got = setup.tracks(&out);
        let picture = setup.tracks(&film).lines().next().unwrap().to_owned();
        let want = format!("{picture}\naac,audio,1,vie\n{codec},subtitle,1,vie\n{codec},subtitle,0,eng\n", codec = if subtitles == "srt" { "subrip" } else { subtitles });
        let tidy = |text: &str| text.lines().map(|l| l.trim_end_matches(',').replace(",und", "")).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
        // Files with chapters carry an extra data track for them.
        let got: Vec<_> = tidy(&got).lines().filter(|l| !l.contains("data")).map(str::to_owned).collect();
        assert_eq!(got.join("\n"), tidy(&want), "{name}");
        let chapters = setup.ask("ffprobe", "-show_chapters -of csv=p=0", &out, "");
        assert!(chapters.contains("One") && chapters.contains("Two"), "{name}: {chapters}");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn subtitles_can_be_drawn_into_the_picture() {
    let setup = Setup::new();
    let film = setup.make("a.mp4", &format!("-f lavfi -i color=black:size=640x360:rate=25:duration=3 {SOUND} {ENCODE}"));
    setup.dub(&film, 3.0);
    let video = setup.tools.probe(&film).unwrap();
    let (sound, subtitles) = (setup.folder.join("mix.wav"), setup.folder.join("s.srt"));
    std::fs::copy(setup.folder.join("phụ đề.srt"), &subtitles).unwrap();
    let out = setup.folder.join("burned.mp4");
    for encoder in burn_choices(&setup, &video) {
        write_video_with(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: true, look: Look::default(), covered: None, folder: &setup.folder }, encoder, &out, &Job::default(), |_| {}).unwrap();
        // The same frames at the same times, but with letters while the subtitle is shown.
        let times = |file: &Path| {
            let mut times: Vec<_> = setup.frames(file).iter().map(|f| f.split(',').next().unwrap().to_owned()).collect();
            // Stored in another order than shown.
            times.sort();
            times
        };
        assert_eq!(times(&out), times(&film), "{encoder:?}");
        let brightest = |at: &str| {
            let text = setup.ask("ffmpeg", &format!("-ss {at} -i"), &out, "-frames:v 1 -vf signalstats,metadata=print:key=lavfi.signalstats.YMAX:file=- -f null -");
            text.lines().find_map(|l| l.strip_prefix("lavfi.signalstats.YMAX=")).unwrap().parse::<f64>().unwrap()
        };
        assert!(brightest("1.0") > 150.0 && brightest("2.5") < 40.0, "{encoder:?}: {} and {}", brightest("1.0"), brightest("2.5"));
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn drawing_subtitles_keeps_times_finer_than_the_frame_rate() {
    let setup = Setup::new();
    // Some frames follow each other faster than the frame rate says, as in videos from X.
    let film = setup.make("a.mp4", &format!("{PICTURE} {SOUND} -vf settb=1/90000,setpts=N*3600-mod(N\\,10)*7 -fps_mode passthrough -enc_time_base 1/90000 -video_track_timescale 90000 {ENCODE}"));
    let (sound, subtitles) = (setup.make("mix.wav", "-y -f lavfi -i sine=duration=3 -ac 2 -ar 44100"), setup.folder.join("s.srt"));
    std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào\n\n").unwrap();
    let out = setup.folder.join("burned.mp4");
    let video = setup.tools.probe(&film).unwrap();
    for encoder in burn_choices(&setup, &video) {
        write_video_with(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: true, look: Look::default(), covered: None, folder: &setup.folder }, encoder, &out, &Job::default(), |_| {}).unwrap();
        let times = |file: &Path| {
            let mut times: Vec<f64> = setup.frames(file).iter().map(|f| f.split(',').next().unwrap().parse().unwrap()).collect();
            times.sort_by(f64::total_cmp);
            times
        };
        let (got, want) = (times(&out), times(&film));
        assert_eq!(got.len(), want.len(), "{encoder:?}");
        let moved = got.iter().zip(&want).find(|(got, want)| (*got - *want).abs() > 0.000_02);
        assert!(moved.is_none(), "{encoder:?}: time of a frame and what it should be: {moved:?}");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_original_file_is_never_touched() {
    let setup = Setup::new();
    let film = setup.make("a.mp4", &format!("{PICTURE} {SOUND} {ENCODE}"));
    let before = std::fs::read(&film).unwrap();
    setup.dub(&film, 3.0);
    let video = setup.tools.probe(&film).unwrap();
    let (sound, subtitles) = (setup.folder.join("mix.wav"), setup.folder.join("phụ đề.srt"));
    let parts = Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &setup.folder };
    // The same file, written in another way.
    let same = setup.folder.join(".").join("A.MP4");
    let refused = write_video(&setup.tools, &parts, &same, &Job::default(), |_| {});
    assert_eq!(refused.unwrap_err(), "Không ghi đè lên video gốc. Hãy chọn tên khác.");
    assert!(std::fs::read(&film).unwrap() == before);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn cancelling_leaves_no_output() {
    let setup = Setup::new();
    let film = setup.make("a.mp4", &format!("{PICTURE} {SOUND} {ENCODE}"));
    let done = setup.dub(&film, 3.0);
    std::fs::remove_file(&done).unwrap();
    let before = setup.files();
    let video = setup.tools.probe(&film).unwrap();
    let (sound, subtitles) = (setup.folder.join("mix.wav"), setup.folder.join("phụ đề.srt"));
    let job = Job::default();
    // Reported once more after the last frame, so a quick machine may be finished by then.
    let result = write_video(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &setup.folder }, &done, &job, |_| job.cancel());
    if result.is_ok() {
        std::fs::remove_file(&done).unwrap();
    }
    assert_eq!(setup.files(), before);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_film_that_cannot_be_written_again_is_noticed_early() {
    let setup = Setup::new();
    // MP4 cannot hold this picture, though ffmpeg can read such a file.
    let film = setup.folder.join("điện thoại.mp4");
    let made = setup.make("a.3gp", &format!("{PICTURE} {SOUND} -c:v h263 -s 352x288 -c:a aac"));
    std::fs::rename(made, &film).unwrap();
    let before = setup.files();
    let error = check_copy(&setup.tools, &setup.tools.probe(&film).unwrap(), &setup.folder).unwrap_err();
    assert!(error.contains("h263"), "{error}");
    // Sound that MP4 cannot hold does not matter: it is not copied.
    let good = setup.folder.join("b.mp4");
    let made = setup.make("b.3gp", &format!("{PICTURE} {SOUND} -c:v libx264 -preset ultrafast -c:a libopencore_amrnb -ar 8000 -ac 1 -b:a 12.2k"));
    std::fs::rename(made, &good).unwrap();
    check_copy(&setup.tools, &setup.tools.probe(&good).unwrap(), &setup.folder).unwrap();
    assert_eq!(setup.files().len(), before.len() + 1);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn captions_that_mp4_cannot_hold_are_left_out() {
    let setup = Setup::new();
    std::fs::write(setup.folder.join("cc.scc"), "Scenarist_SCC V1.0\n\n00:00:00:10\t9420 9420 94ae 94ae 9470 9470 c8e5 ecec ef80 942f 942f\n\n").unwrap();
    let plain = setup.make("plain.mp4", &format!("{PICTURE} {SOUND} {ENCODE}"));
    let (mov, film) = (setup.folder.join("cc.mov"), setup.folder.join("cc.m4v"));
    let made = std::process::Command::new(setup.tools.program("ffmpeg"))
        .args(["-v", "error", "-i"]).arg(&plain).arg("-i").arg(setup.folder.join("cc.scc")).args(["-map", "0", "-map", "1", "-c", "copy"]).arg(&mov).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    // Such files come from shops, not from ffmpeg: only the name of the format differs.
    let mut bytes = std::fs::read(&mov).unwrap();
    bytes[8..12].copy_from_slice(b"M4V ");
    std::fs::write(&film, bytes).unwrap();
    let video = setup.tools.probe(&film).unwrap();
    assert_eq!(video.container, Container::Mp4);
    assert!(setup.tracks(&film).contains("eia_608"));
    check_copy(&setup.tools, &video, &setup.folder).unwrap();
    let out = setup.dub(&film, 3.0);
    setup.assert_same_picture(&film, &out);
    assert!(!setup.tracks(&out).contains("eia_608"));
}

/// The packets of each sound track, without their times.
fn sounds(setup: &Setup, file: &Path) -> String {
    setup.ask("ffmpeg", "-i", file, "-map 0:a -c copy -f streamhash -hash md5 -")
}

/// Track and time of every packet of sound.
fn sound_times(setup: &Setup, file: &Path) -> Vec<(String, f64)> {
    let times = setup.ask("ffprobe", "-select_streams a -show_entries packet=stream_index,pts_time -of csv=p=0", file, "");
    let packet = |line: &str| {
        let (track, time) = line.split_once(',').unwrap();
        (track.to_owned(), time.trim_end_matches(',').parse().unwrap())
    };
    times.lines().map(str::trim).filter(|line| !line.is_empty()).map(packet).collect()
}

/// MP4 stores where a track starts in units of its own, so everything may move by less than a thousandth of a second.
fn assert_same_sounds(setup: &Setup, film: &Path, out: &Path) {
    assert_eq!(sounds(setup, out), sounds(setup, film), "{}", film.display());
    let (got, want) = (sound_times(setup, out), sound_times(setup, film));
    assert_eq!(got.len(), want.len(), "{}", film.display());
    let moved = got.iter().zip(&want).find(|(got, want)| got.0 != want.0 || (got.1 - want.1).abs() > 0.001);
    assert!(moved.is_none(), "{}: {moved:?}", film.display());
}

fn hello(setup: &Setup) -> PathBuf {
    let subtitles = setup.folder.join("s.srt");
    std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào\n\n").unwrap();
    subtitles
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn with_subtitles_only_picture_and_sound_are_the_original_ones() {
    let setup = Setup::new();
    let subtitles = hello(&setup);
    for (name, before, encode) in [
        ("a.mp4", "-itsoffset 0", ENCODE),
        ("b.mkv", "-itsoffset 0", "-y -c:v libx264 -preset ultrafast -c:a ac3"),
        ("c.mov", "-itsoffset 0", "-c:v prores -c:a pcm_s16le"),
        ("d.webm", "-itsoffset 0", "-c:v libvpx-vp9 -deadline realtime -cpu-used 8 -c:a libopus"),
        // Everything starts late.
        ("e.mp4", "-itsoffset 2", ENCODE),
        ("e.mkv", "-itsoffset 2", ENCODE),
    ] {
        // Two languages: neither is lost, nor put in front of the other.
        let film = setup.make(name, &format!("{before} {PICTURE} {before} {SOUND} {before} -f lavfi -i sine=frequency=500:duration=3 -map 0 -map 1 -map 2 -metadata:s:a:0 language=eng -metadata:s:a:1 language=fra {encode}"));
        let video = setup.tools.probe(&film).unwrap();
        let out = setup.folder.join(format!("out-{name}")).with_extension(video.container.extension());
        write_video(&setup.tools, &Parts { video: &video, sound: None, subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &setup.folder }, &out, &Job::default(), |_| {}).unwrap();
        setup.assert_same_picture(&film, &out);
        assert_same_sounds(&setup, &film, &out);
        let tracks = setup.tracks(&out);
        let of = |kind: &str| tracks.lines().filter(|line| line.contains(kind)).map(str::to_owned).collect::<Vec<_>>();
        assert!(of("audio")[0].ends_with("1,eng") && of("audio")[1].ends_with("0,fra"), "{name}: {tracks}");
        assert!(of("subtitle").len() == 1 && of("subtitle")[0].ends_with("1,vie"), "{name}: {tracks}");
        let at = setup.ask("ffprobe", "-select_streams s:0 -show_entries packet=pts_time,size -of csv=p=0", &out, "");
        let start = video.start.max(0.0) + 0.5;
        assert!(at.lines().any(|line| line.split(',').next().unwrap().parse::<f64>().is_ok_and(|time| (time - start).abs() < 0.03)), "{name}: {at}");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn with_the_voice_only_there_are_no_vietnamese_subtitles() {
    let setup = Setup::new();
    let sound = setup.make("mix.wav", "-f lavfi -i sine=frequency=880:duration=3 -ac 2 -ar 44100");
    let subtitles = hello(&setup);
    for (name, codec) in [("a.mp4", "mov_text"), ("a.mkv", "srt")] {
        let plain = setup.make(&format!("plain-{name}"), &format!("{PICTURE} {SOUND} {ENCODE}"));
        let film = setup.folder.join(name);
        let made = std::process::Command::new(setup.tools.program("ffmpeg"))
            .args(["-v", "error", "-i"]).arg(&plain).arg("-i").arg(&subtitles)
            .args(["-map", "0", "-map", "1", "-c", "copy", "-c:s", codec, "-metadata:s:s:0", "language=eng", "-disposition:s:0", "default"]).arg(&film).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        // MP4 would show the English ones on its own.
        let kept = usize::from(name == "a.mkv");
        for (film, kept) in [(&film, kept), (&plain, 0)] {
            let video = setup.tools.probe(film).unwrap();
            let out = setup.folder.join(format!("out-{name}"));
            // Nothing to draw: the picture stays the original one.
            write_video(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: None, burn: true, look: Look::default(), covered: None, folder: &setup.folder }, &out, &Job::default(), |_| {}).unwrap();
            setup.assert_same_picture(film, &out);
            let tracks = setup.tracks(&out);
            assert!(tracks.matches("audio").count() == 1 && tracks.contains("audio,1,vie"), "{tracks}");
            let subtitles: Vec<_> = tracks.lines().filter(|line| line.contains("subtitle")).collect();
            assert!(subtitles.len() == kept && subtitles.iter().all(|line| line.ends_with("0,eng")), "{tracks}");
            std::fs::remove_file(&out).unwrap();
        }
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn sound_that_cannot_be_copied_is_encoded_again() {
    let setup = Setup::new();
    let subtitles = hello(&setup);
    let film = setup.folder.join("b.mp4");
    let made = setup.make("b.3gp", &format!("{PICTURE} {SOUND} -c:v libx264 -preset ultrafast -c:a libopencore_amrnb -ar 8000 -ac 1 -b:a 12.2k"));
    std::fs::rename(made, &film).unwrap();
    let out = setup.folder.join("out.mp4");
    let video = setup.tools.probe(&film).unwrap();
    write_video(&setup.tools, &Parts { video: &video, sound: None, subtitles: Some(&subtitles), burn: false, look: Look::default(), covered: None, folder: &setup.folder }, &out, &Job::default(), |_| {}).unwrap();
    setup.assert_same_picture(&film, &out);
    assert!(setup.tracks(&out).contains("aac,audio"), "{}", setup.tracks(&out));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn drawing_subtitles_keeps_the_original_sound_in_time() {
    let setup = Setup::new();
    let subtitles = hello(&setup);
    for before in ["-itsoffset 0", "-itsoffset 2"] {
        let film = setup.make("a.mp4", &format!("-y {before} -f lavfi -i color=black:size=640x360:rate=25:duration=3 {before} {SOUND} {ENCODE}"));
        let video = setup.tools.probe(&film).unwrap();
        let out = setup.folder.join("burned.mp4");
        for encoder in burn_choices(&setup, &video) {
            write_video_with(&setup.tools, &Parts { video: &video, sound: None, subtitles: Some(&subtitles), burn: true, look: Look::default(), covered: None, folder: &setup.folder }, encoder, &out, &Job::default(), |_| {}).unwrap();
            let hash = |file: &Path| setup.ask("ffmpeg", "-i", file, "-map 0:a -c copy -f streamhash -hash md5 -");
            assert_eq!(hash(&out), hash(&film), "{encoder:?}");
            assert!(!setup.tracks(&out).contains("subtitle"), "{encoder:?}: would be shown on top of the drawn ones");
            // How far the sound is from the picture.
            let first = |file: &Path, track: &str| -> f64 {
                let times = setup.ask("ffprobe", &format!("-select_streams {track} -show_entries packet=pts_time -of csv=p=0"), file, "");
                times.lines().filter_map(|time| time.trim_end_matches(',').parse::<f64>().ok()).fold(f64::MAX, f64::min)
            };
            let apart = |file: &Path| first(file, "a:0") - first(file, "v:0");
            // Less than a frame: in a film that starts late the run-up of the sound is counted too.
            assert!((apart(&out) - apart(&film)).abs() < 0.03, "{encoder:?}: {} and {}", apart(&out), apart(&film));
            std::fs::remove_file(&out).unwrap();
        }
    }
}

/// A light grey picture with a red field, as an HDR video would hold it.
fn hdr(setup: &Setup, name: &str, transfer: &str) -> PathBuf {
    let to_hdr = "zscale=tin=bt709:min=bt709:pin=bt709:rin=tv:t=linear:npl=203,format=gbrpf32le,zscale=t=TRANSFER:m=bt2020nc:p=bt2020:r=tv:npl=203,format=yuv420p10le";
    let filter = format!("drawbox=x=0:y=0:w=320:h=180:color=0xC02020:t=fill,format=yuv420p,setparams=colorspace=bt709:color_primaries=bt709:color_trc=bt709:range=tv,{}", to_hdr.replace("TRANSFER", transfer));
    let encode = format!("-c:v libx265 -preset ultrafast -x265-params log-level=error -color_primaries bt2020 -color_trc {transfer} -colorspace bt2020nc -c:a aac");
    setup.make(name, &format!("-f lavfi -i color=0xC0C0C0:size=640x360:rate=25:duration=3 {SOUND} -vf {filter} {encode}"))
}

#[test]
#[ignore = "needs the downloaded ffmpeg and Vulkan"]
fn drawing_into_an_hdr_picture_gives_the_usual_colours() {
    let setup = Setup::new();
    let sound = setup.make("mix.wav", "-y -f lavfi -i sine=duration=3 -ac 2 -ar 44100");
    let subtitles = setup.folder.join("s.srt");
    std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào\n\n").unwrap();
    // HLG looks a little different on every screen, so there is no exact colour to expect.
    for (name, transfer, near) in [("pq.mp4", "smpte2084", 24), ("hlg.mkv", "arib-std-b67", 40)] {
        let film = hdr(&setup, name, transfer);
        let video = setup.tools.probe(&film).unwrap();
        assert!(video.is_hdr, "{name}");
        check_drawing(&setup.tools, &video, &setup.folder, &Job::default()).unwrap();
        let write = |burn: bool, encoder: Option<Encoder>| {
            let out = setup.folder.join(format!("out-{burn}-{name}"));
            write_video_with(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn, look: Look::default(), covered: None, folder: &setup.folder }, encoder, &out, &Job::default(), |_| {}).unwrap();
            out
        };
        // On a layer of their own they leave the HDR picture alone.
        setup.assert_same_picture(&film, &write(false, None));
        for encoder in burn_choices(&setup, &video) {
            let out = write(true, encoder);
            let kind = setup.ask("ffprobe", "-select_streams v:0 -show_entries stream=pix_fmt,color_space,color_transfer,color_primaries -of default=nw=1:nk=1", &out, "");
            assert_eq!(kind.split_whitespace().collect::<Vec<_>>(), ["yuv420p", "bt709", "bt709", "bt709"], "{name} {encoder:?}");
            assert_eq!(setup.frames(&out).len(), 75, "{name} {encoder:?}");
            // Red and grey as they were before they became HDR.
            for (area, want) in [("8:8:100:60", [0xC0, 0x20, 0x20]), ("8:8:500:60", [0xC0, 0xC0, 0xC0])] {
                let colour = setup.colour(&out, area);
                assert!(colour.iter().zip(want).all(|(&got, want)| (i32::from(got) - want).abs() <= near), "{name} {encoder:?}: {colour:?} instead of {want:?}");
            }
        }
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn drawing_falls_back_to_x264_when_nvenc_cannot_encode_the_picture() {
    let setup = Setup::new();
    let look = |name: &str, size: &str| {
        let film = setup.make(name, &format!("-f lavfi -i testsrc2=size={size}:rate=25:duration=1 {SOUND} {ENCODE}"));
        let video = setup.tools.probe(&film).unwrap();
        check_drawing(&setup.tools, &video, &setup.folder, &Job::default())
    };
    look("a.mp4", "640x360").unwrap();
    // Smaller than what hardware NVENC takes, so even on an NVIDIA card this falls back to libx264.
    assert_eq!(look("b.mp4", "64x64").unwrap(), Encoder::X264);
    assert_eq!(setup.files(), ["a.mp4", "b.mp4"]);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn something_is_covered_only_at_its_times() {
    use crate::dubbing::look::Cover;
    let setup = Setup::new();
    let picture = "-f lavfi -i color=0x2040A0:size=640x360:rate=25:duration=4";
    let bar = "-vf drawbox=x=100:y=300:w=440:h=30:color=white:t=fill";
    let film = setup.make("a.mp4", &format!("{picture} {SOUND} {bar} {ENCODE}"));
    // The sound starts first, and the picture a second later. It is kept that way.
    let late = setup.make("late.mkv", &format!("-itsoffset 1 {picture} {SOUND} {bar} {ENCODE}"));
    let sound = setup.make("mix.wav", "-y -f lavfi -i sine=duration=3 -ac 2 -ar 44100");
    let subtitles = setup.folder.join("s.srt");
    std::fs::write(&subtitles, "1\n00:00:00,000 --> 00:00:00,100\nA\n\n").unwrap();
    let is_white = |path: &Path, at: f64| {
        let args = ["-v", "error", "-ss", &at.to_string(), "-i", path.to_str().unwrap(), "-frames:v", "1", "-vf", "crop=20:8:300:310,scale=1:1,format=gray", "-f", "rawvideo", "-"].map(str::to_owned);
        std::process::Command::new(setup.tools.program("ffmpeg")).args(args).output().unwrap().stdout[0] > 235
    };
    for (film, first) in [(&film, 0.2), (&late, 1.2)] {
        let video = setup.tools.probe(film).unwrap();
        for encoder in burn_choices(&setup, &video) {
            for solid in [true, false] {
                let look = Look { cover: Some(Cover { x: 0.1, y: 0.7, width: 0.8, height: 0.28, solid, timed: true }), ..Look::default() };
                let out = setup.folder.join("out").with_extension(film.extension().unwrap());
                let parts = Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: true, look, covered: Some(&[(1.5, 2.0), (2.5, 2.8)]), folder: &setup.folder };
                write_video_with(&setup.tools, &parts, encoder, &out, &Job::default(), |_| {}).unwrap();
                let seen = [first, 1.4, 1.6, 1.9, 2.1, 2.4, 2.6, 2.7, 2.9].map(|at| is_white(&out, at));
                assert_eq!(seen, [true, true, false, false, true, true, false, false, true], "{film:?} {encoder:?} {solid}");
            }
        }
    }
    assert!(!setup.files().iter().any(|name| name.ends_with(".txt")));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn subtitles_look_as_chosen_and_hide_what_is_below() {
    use crate::dubbing::look::{Behind, Colour, Cover};
    let setup = Setup::new();
    // Blue, with a white bar where subtitles would be.
    let film = setup.make("a.mp4", &format!("-f lavfi -i color=0x2040A0:size=640x360:rate=25:duration=3 {SOUND} -vf drawbox=x=100:y=300:w=440:h=30:color=white:t=fill {ENCODE}"));
    let sound = setup.make("mix.wav", "-y -f lavfi -i sine=duration=3 -ac 2 -ar 44100");
    let subtitles = setup.folder.join("s.srt");
    std::fs::write(&subtitles, "1\n00:00:00,500 --> 00:00:01,500\nXin chào\n\n").unwrap();
    let video = setup.tools.probe(&film).unwrap();
    let near = |got: &[u8], want: [i32; 3]| got.iter().zip(want).all(|(&got, want)| (i32::from(got) - want).abs() < 30);
    let cover = |solid| Some(Cover { x: 0.1, y: 0.78, width: 0.8, height: 0.18, solid, timed: false });
    // At 2.5 s no subtitle is shown, so only the cover is seen.
    let bar = "20:8:300:310";
    for encoder in burn_choices(&setup, &video) {
        let write = |name: &str, look: Look| {
            let out = setup.folder.join(name);
            write_video_with(&setup.tools, &Parts { video: &video, sound: Some(&sound), subtitles: Some(&subtitles), burn: true, look, covered: None, folder: &setup.folder }, encoder, &out, &Job::default(), |_| {}).unwrap();
            assert_eq!(setup.frames(&out).len(), 75, "{name} {encoder:?}");
            out
        };
        assert!(near(&setup.colour(&write("plain.mp4", Look::default()), bar), [255, 255, 255]), "{encoder:?}");
        let black = write("black.mp4", Look { cover: cover(true), ..Look::default() });
        assert!(near(&setup.colour(&black, bar), [0, 0, 0]) && near(&setup.colour(&black, "20:20:300:100"), [0x20, 0x40, 0xA0]), "{encoder:?}");
        let blurred = setup.colour(&write("blurred.mp4", Look { cover: cover(false), ..Look::default() }), bar);
        assert!(blurred[0] > 0x40 && blurred[0] < 235, "{encoder:?}: {blurred:?}");
    }

    let look = Look { size: 40, bottom: 60, colour: Colour::Yellow, behind: Behind::Box, cover: None };
    let sample = setup.folder.join("sample.jpg");
    draw_sample(&setup.tools, &video, &look, 99.0, "Xin chào, dấu tiếng Việt", &sample).unwrap();
    let highest = |area: &str, value: &str| {
        let text = setup.ask("ffmpeg", "-i", &sample, &format!("-vf crop={area},signalstats,metadata=print:key=lavfi.signalstats.{value}:file=- -f null -"));
        text.lines().find_map(|line| line.strip_prefix(&format!("lavfi.signalstats.{value}="))).unwrap().parse::<f64>().unwrap()
    };
    // Bright letters in a dark box, above where they usually are.
    let area = "iw/3:ih/8:iw/3:ih*0.66";
    assert!(highest(area, "YMAX") > 180.0 && highest(area, "YMIN") < 45.0, "{} {}", highest(area, "YMAX"), highest(area, "YMIN"));
    assert_eq!(setup.files().iter().filter(|name| name.ends_with(".srt")).count(), 1);
}
