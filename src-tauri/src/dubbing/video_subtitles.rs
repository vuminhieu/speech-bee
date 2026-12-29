//! The words of a video from the subtitles it has, instead of listening: from a track of its own, else from the picture.

use super::{
    job::Job,
    project::{Language, Line},
    screen_rows::heal,
    screen_text::ScreenReader,
    subtitle_file::{from_screen, is_in, marks, read_srt},
};
use crate::{app_log, ffmpeg::Ffmpeg, sidecar::AppChild};
use serde::Deserialize;
use std::{
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// A track with fewer lines only translates signs and songs.
const FEWEST: usize = 5;
/// Kinds of tracks that are text. The others are pictures.
const TEXTS: [&str; 5] = ["subrip", "ass", "ssa", "mov_text", "webvtt"];

#[derive(Debug, Deserialize)]
struct Probed {
    #[serde(default)]
    streams: Vec<Track>,
}

#[derive(Debug, Deserialize)]
struct Track {
    index: usize,
    #[serde(default)]
    codec_name: String,
    #[serde(default)]
    tags: Tags,
}

#[derive(Debug, Default, Deserialize)]
struct Tags {
    #[serde(default)]
    language: String,
}

/// `None` when the video has none in this language. Fails only when the job is cancelled: whatever else goes wrong is
/// noted, and the words can still be listened for.
pub fn words_in_video(reader: &ScreenReader, video: &Path, seconds: f64, language: Language, folder: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Option<Vec<Line>>, String> {
    let found = in_tracks(reader.ffmpeg, video, language, folder, job);
    job.check()?;
    match found {
        Ok(Some(lines)) => return Ok(Some(lines)),
        Ok(None) => {}
        Err(e) => app_log::note("subtitle track", &e),
    }
    let shown = reader.read(video, seconds, language, job, on_share);
    job.check()?;
    let lines = shown.map(|found| from_screen(heal(found.shown), language)).unwrap_or_else(|e| {
        app_log::note("screen", &e);
        Vec::new()
    });
    Ok(Some(lines).filter(|lines| !lines.is_empty()))
}

/// The track with the most lines of those in this language.
fn in_tracks(ffmpeg: &Ffmpeg, video: &Path, language: Language, folder: &Path, job: &Job) -> Result<Option<Vec<Line>>, String> {
    let mut best: Option<Vec<Line>> = None;
    for track in tracks(ffmpeg, video)? {
        let marked = track.tags.language.to_lowercase();
        let says_nothing = marked.is_empty() || marked == "und";
        if !TEXTS.contains(&track.codec_name.as_str()) || !(says_nothing || marks(language).iter().any(|mark| mark.eq_ignore_ascii_case(&marked))) {
            continue;
        }
        let out = folder.join("track.srt");
        let mut command = Command::new(ffmpeg.program("ffmpeg"));
        command.args(["-nostdin", "-v", "error", "-y", "-i"]).arg(video).args(["-map", &format!("0:{}", track.index), "-f", "srt"]).arg(&out);
        let text = job.run(&mut command, |_| None, |_| {}).and_then(|()| fs::read_to_string(&out).map_err(|e| e.to_string()));
        let _ = fs::remove_file(&out);
        job.check()?;
        // Marks are sometimes wrong too.
        let Some(text) = text.ok().filter(|text| is_in(text, language)) else { continue };
        let lines = read_srt(&text, language);
        if lines.len() >= FEWEST && best.as_ref().is_none_or(|best| lines.len() > best.len()) {
            best = Some(lines);
        }
    }
    Ok(best)
}

fn tracks(ffmpeg: &Ffmpeg, video: &Path) -> Result<Vec<Track>, String> {
    let mut command = Command::new(ffmpeg.program("ffprobe"));
    command.args(["-v", "error", "-select_streams", "s", "-show_entries", "stream=index,codec_name:stream_tags=language", "-of", "json"]).arg(video);
    let mut child = AppChild::spawn(command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()))?;
    let mut found = Vec::new();
    child.stdout.take().expect("stdout is piped").read_to_end(&mut found).map_err(|e| e.to_string())?;
    serde_json::from_slice::<Probed>(&found).map(|probed| probed.streams).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffmpeg::tests::Setup;

    fn srt(lines: &[&str]) -> String {
        lines.iter().enumerate().map(|(i, line)| format!("{}\n00:00:{:02},000 --> 00:00:{:02},500\n{line}\n\n", i + 1, i + 1, i + 1)).collect()
    }

    #[test]
    #[ignore = "needs ffmpeg"]
    fn the_track_in_the_right_language_is_taken() {
        let setup = Setup::new();
        let english = ["Who are you?", "Nobody.", "Go home.", "I live here.", "Do you?", "Yes."];
        let texts = [
            ("vi", srt(&["Ông là ai?", "Không ai cả.", "Về nhà đi.", "Tôi sống ở đây.", "Thật ư?", "Đúng vậy."])),
            ("signs", srt(&["Station", "Hotel"])),
            ("en", srt(&english)),
            ("ja", srt(&["誰だ?", "誰もいない", "帰れ", "ここに住んでる", "本当?", "はい"])),
            ("zh", srt(&["你是谁", "没有人", "回家吧", "我住在这儿", "真的吗", "是的"])),
        ];
        for (name, text) in &texts {
            fs::write(setup.folder.join(name), text).unwrap();
        }
        let film = setup.folder.join("film.mkv");
        let mut command = Command::new(setup.tools.program("ffmpeg"));
        command.args(["-v", "error", "-f", "lavfi", "-i", "color=size=32x32:duration=8"]);
        for (name, _) in &texts {
            command.args(["-f", "srt", "-i"]).arg(setup.folder.join(name));
        }
        command.args(["-map", "0", "-map", "1", "-map", "2", "-map", "3", "-map", "4", "-map", "5"]);
        // The Japanese and the Chinese one do not say what they are.
        command.args(["-metadata:s:s:0", "language=vie", "-metadata:s:s:1", "language=eng", "-metadata:s:s:2", "language=eng"]).arg(&film);
        assert!(command.status().unwrap().success());
        let found = |language| in_tracks(&setup.tools, &film, language, &setup.folder, &Job::default()).unwrap().unwrap();
        assert_eq!(found(Language::English).iter().map(|line| line.en.as_str()).collect::<Vec<_>>().join(" "), english.join(" "));
        assert_eq!((&*found(Language::Chinese)[0].en, &*found(Language::Japanese)[0].en), ("你是谁", "誰だ?"));
        let none = setup.make("none.mkv", "-f lavfi -i color=size=32x32:duration=1");
        assert!(in_tracks(&setup.tools, &none, Language::English, &setup.folder, &Job::default()).unwrap().is_none());
    }
}
