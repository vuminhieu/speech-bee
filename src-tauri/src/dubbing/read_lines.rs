//! Reads the translated lines aloud and puts them on one track that is as long as the video.

use super::{
    fit::{words_that_fit, Slot, COMFORTABLE},
    job::Job,
    project::{Emotion, Line, Project, Step},
    same_meaning::keeps_meaning,
    translate::Translator,
    translate_prompt as prompt,
};
use crate::pronunciation::Words;
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    collections::HashSet,
    fs::{self, File},
    future::Future,
    io::{BufWriter, Cursor},
    path::{Path, PathBuf},
};

/// The voice of all lines, inside the project's folder.
pub const VOICE_TRACK: &str = "voice.wav";
/// Every reading is kept here under a name made from its text, so that only changed lines are read again.
pub const READINGS: &str = "readings";
/// What the engine returns, and the format of the track.
const RATE: u32 = 48_000;
const SPEC: hound::WavSpec = hound::WavSpec { channels: 1, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
/// Which readings are in the voice, one name on each line.
const VOICE_READINGS: &str = "voice-readings.txt";
/// Goes into the names of readings. Raise it when the same text would sound different.
const READING_VERSION: &str = "1";
const REWRITES: usize = 2;
/// The share of the words that fit to ask for after an answer that was still too long.
const TIGHTER: f64 = 0.85;
/// Lines of up to this many words lose their meaning when they get shorter. They are read faster instead.
const TOO_SHORT_TO_REWORD: usize = 5;
const REWRITE_TOKENS: u32 = 160;

pub trait Reader {
    /// Returns a WAV file.
    async fn read(&self, text: &str, voice: &str, emotion: Emotion) -> Result<Vec<u8>, String>;
    /// Writes a faster copy of a WAV file with the same pitch.
    fn speed_up(&self, from: &Path, to: &Path, speed: f64) -> Result<(), String>;
}

pub struct ReadLines<'a, R, T> {
    pub reader: &'a R,
    /// Asked for a shorter wording when a line does not fit.
    pub translator: &'a T,
    /// How words are written for the voice.
    pub words: &'a Words,
    /// The project's folder.
    pub folder: &'a Path,
    pub job: &'a Job,
}

struct Reading {
    path: PathBuf,
    samples: u32,
}

impl Reading {
    fn open(path: PathBuf) -> Option<Self> {
        let samples = hound::WavReader::open(&path).ok()?.duration();
        Some(Self { path, samples })
    }

    fn seconds(&self) -> f64 {
        f64::from(self.samples) / f64::from(RATE)
    }
}

impl<R: Reader, T: Translator> ReadLines<'_, R, T> {
    pub async fn run(
        &self,
        project: &mut Project,
        video_seconds: f64,
        mut save: impl FnMut(&Project) -> Result<(), String>,
        on_share: impl Fn(f64),
    ) -> Result<(), String> {
        fs::create_dir_all(self.folder).map_err(unwritable)?;
        let mut track = Track::new(&self.folder.join(VOICE_TRACK), video_seconds)?;
        let used = self.read_all(project, video_seconds, Some(&mut track), &mut save, on_share).await?;
        track.finish()?;
        fs::write(self.folder.join(VOICE_READINGS), used).map_err(unwritable)
    }

    /// Reads everything the way `run` will, but only leaves the readings. A voice track that is not the one of the
    /// project would be taken for it. `project` is a copy: its changes are of no use to anyone.
    pub async fn run_ahead(&self, project: &mut Project, video_seconds: f64, on_share: impl Fn(f64)) -> Result<(), String> {
        self.read_all(project, video_seconds, None, &mut |_| Ok(()), on_share).await.map(drop)
    }

    /// Returns the names of the readings, one on each line.
    async fn read_all(
        &self,
        project: &mut Project,
        video_seconds: f64,
        mut track: Option<&mut Track>,
        save: &mut impl FnMut(&Project) -> Result<(), String>,
        on_share: impl Fn(f64),
    ) -> Result<String, String> {
        fs::create_dir_all(self.folder.join(READINGS)).map_err(unwritable)?;
        let background = prompt::background(project);
        let mut free_from = 0.0;
        let mut used = String::new();
        for i in 0..project.lines.len() {
            self.job.check()?;
            on_share(i as f64 / project.lines.len() as f64);
            let line = &project.lines[i];
            if line.skip || !line.vi.contains(char::is_alphanumeric) {
                // The original voice stays here, so nothing may be read over it.
                free_from = line.end.max(free_from);
                project.lines[i].placed = None;
                continue;
            }
            let next_start = project.lines.get(i + 1).map_or(video_seconds, |next| next.start);
            let slot = Slot::new(line.start, next_start, free_from);
            let named = |e: String| if self.job.is_cancelled() { e } else { format!("Không đọc được câu {} (\"{}\"): {e}", i + 1, line.vi) };
            let (text, mut reading) = self.wording(project, i, &slot, &background).await.map_err(named)?;
            used += &format!("{}\n", reading_name(&reading.path));
            let mut placed = slot.place(reading.seconds(), video_seconds);
            if placed.speed > 1.0 {
                reading = self.faster(&reading, placed.speed).map_err(named)?;
                placed.until = (placed.at + reading.seconds()).min(video_seconds);
            }
            if let Some(track) = &mut track {
                track.add(placed.at, &reading)?;
            }
            free_from = placed.free_after();
            let line = &mut project.lines[i];
            line.placed = Some(placed);
            if line.spoken.as_ref() != Some(&text) {
                line.spoken = Some(text);
                save(project)?;
            }
        }
        Ok(used)
    }

    /// Finds the words to read. The real length of the reading decides: "42.000" is one word, but takes long to say.
    async fn wording(&self, project: &Project, i: usize, slot: &Slot, background: &str) -> Result<(String, Reading), String> {
        let line = &project.lines[i];
        let mut text = line.spoken.as_ref().unwrap_or(&line.vi).clone();
        let voice = project.voice_of(line);
        let mut reading = self.reading(voice, line.emotion, &text).await?;
        // Settled in an earlier run, or worded by the user, maybe in a file of subtitles: then there is no original.
        if line.spoken.is_some() || line.edited || line.en.is_empty() {
            return Ok((text, reading));
        }
        let mut margin = 1.0;
        for _ in 0..REWRITES {
            let (need, words) = (slot.need(reading.seconds()), text.split_whitespace().count());
            if need <= COMFORTABLE || words <= TOO_SHORT_TO_REWORD {
                break;
            }
            let question = prompt::shorter(background, line, &text, words_that_fit(words, need, margin));
            margin = TIGHTER;
            let answer = self.twice(|| self.translator.ask(&question, REWRITE_TOKENS)).await?;
            let Some(shorter) = prompt::read_shorter(&answer, line, &text) else { continue };
            if !keeps_meaning(&text, &shorter) {
                // Room for the words that were missing: as many as can still be read at a natural speed.
                margin = COMFORTABLE;
                continue;
            }
            // The longer reading is still there when this one fails.
            let Ok(other) = self.reading(voice, line.emotion, &shorter).await else {
                self.job.check()?;
                continue;
            };
            if other.samples < reading.samples {
                (text, reading) = (shorter, other);
            }
        }
        Ok((text, reading))
    }

    async fn reading(&self, voice: &str, emotion: Emotion, text: &str) -> Result<Reading, String> {
        let text = self.words.spoken_form(text);
        let path = reading_file(self.folder, voice, emotion, &text);
        if let Some(reading) = Reading::open(path.clone()) {
            return Ok(reading);
        }
        let wav = self.twice(|| self.reader.read(&text, voice, emotion)).await?;
        let samples = without_silence(&decode(&wav)?).ok_or("bộ đọc trả về âm thanh trống.")?;
        // Written under another name first: a file that was cut off must not be taken for a reading.
        let part = path.with_extension("part");
        let write = || -> Result<(), hound::Error> {
            let mut writer = hound::WavWriter::create(&part, SPEC)?;
            samples.iter().try_for_each(|&sample| writer.write_sample(sample))?;
            writer.finalize()
        };
        write().map_err(unwritable)?;
        fs::rename(&part, &path).map_err(unwritable)?;
        Ok(Reading { path, samples: samples.len() as u32 })
    }

    /// One failure should not end a job of an hour.
    async fn twice<A, F: Future<Output = Result<A, String>>>(&self, ask: impl Fn() -> F) -> Result<A, String> {
        match self.job.unless_cancelled(ask()).await {
            Err(_) if !self.job.is_cancelled() => self.job.unless_cancelled(ask()).await,
            result => result,
        }
    }

    fn faster(&self, reading: &Reading, speed: f64) -> Result<Reading, String> {
        let name = reading_name(&reading.path);
        let path = reading.path.with_file_name(format!("{name}-{:.0}.wav", speed * 100.0));
        if let Some(faster) = Reading::open(path.clone()) {
            return Ok(faster);
        }
        self.reader.speed_up(&reading.path, &path, speed)?;
        Reading::open(path).ok_or_else(|| "không tăng tốc được giọng đọc.".into())
    }
}

/// `text` is what the engine is given.
fn reading_file(folder: &Path, voice: &str, emotion: Emotion, text: &str) -> PathBuf {
    // Without an emotion it has the name it always had, so nothing is read again. No voice has a "+" in its id.
    let voice = emotion.for_engine().map_or(Cow::Borrowed(voice), |emotion| format!("{voice}+{emotion}").into());
    let name: String = Sha256::digest([READING_VERSION, &*voice, text].join("|")).iter().take(16).map(|b| format!("{b:02x}")).collect();
    folder.join(READINGS).join(name + ".wav")
}

fn reading_name(file: &Path) -> Cow<'_, str> {
    file.file_stem().expect("readings have names").to_string_lossy()
}

/// Counts `(lines_to_read, lines_read_aloud)` before exporting with the project's current `adds`.
///
/// For shortened lines (`spoken` is `Some`), only the reading file of `spoken` is checked, never `vi`:
/// the full translation often still has an older cached reading on disk, which would undercount edits to `spoken`.
pub fn lines_to_read(folder: &Path, project: &Project, words: &Words) -> (usize, usize) {
    if !project.adds.voice() {
        return (0, 0);
    }
    let spoken_lines: Vec<&Line> = project.lines.iter().filter(|line| !line.skip && line.vi.contains(char::is_alphanumeric)).collect();
    let total = spoken_lines.len();
    if project.is_finished(Step::Read) {
        return (0, total);
    }
    let to_read = spoken_lines
        .into_iter()
        .filter(|line| {
            let text = line.spoken.as_deref().unwrap_or(&line.vi);
            !reading_file(folder, project.voice_of(line), line.emotion, &words.spoken_form(text)).is_file()
        })
        .count();
    (to_read, total)
}

/// Whether some lines were read with other words than these.
pub fn reads_other_words(folder: &Path, project: &Project, words: &Words) -> bool {
    let used = fs::read_to_string(folder.join(VOICE_READINGS)).ok();
    let used: Option<HashSet<&str>> = used.as_deref().map(|names| names.lines().collect());
    let is_old = |(line, text): (&Line, &String)| {
        let file = reading_file(folder, project.voice_of(line), line.emotion, &words.spoken_form(text));
        match &used {
            Some(used) => !used.contains(&*reading_name(&file)),
            // Made before the app remembered it: then there is only the reading that was used.
            None => !file.is_file(),
        }
    };
    let read = project.lines.iter().filter(|line| line.placed.is_some()).filter_map(|line| Some((line, line.spoken.as_ref()?)));
    project.is_finished(Step::Read) && read.into_iter().any(is_old)
}

fn decode(wav: &[u8]) -> Result<Vec<i16>, String> {
    let invalid = |e: hound::Error| format!("bộ đọc trả về dữ liệu không hợp lệ: {e}");
    let reader = hound::WavReader::new(Cursor::new(wav)).map_err(invalid)?;
    if reader.spec() != SPEC {
        return Err("bộ đọc trả về âm thanh có định dạng lạ.".into());
    }
    reader.into_samples().collect::<Result<_, _>>().map_err(invalid)
}

/// Keeps only a breath of silence at both ends, which would otherwise count as reading time, and fades them.
fn without_silence(samples: &[i16]) -> Option<Vec<i16>> {
    const FRAME: usize = RATE as usize / 100;
    const MARGIN: usize = RATE as usize / 25;
    const FADE_IN: usize = RATE as usize / 200;
    const FADE_OUT: usize = RATE as usize / 40;
    /// About -42 dB.
    const QUIET: f64 = 260.0;
    let is_loud = |frame: &[i16]| (frame.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / frame.len() as f64).sqrt() > QUIET;
    let first = samples.chunks(FRAME).position(is_loud)?;
    let last = samples.chunks(FRAME).rposition(is_loud)?;
    let mut kept = samples[(first * FRAME).saturating_sub(MARGIN)..((last + 1) * FRAME + MARGIN).min(samples.len())].to_vec();
    let fade = |sample: &mut i16, i: usize, length: usize| *sample = (f64::from(*sample) * i as f64 / length as f64) as i16;
    let (fade_in, fade_out) = (FADE_IN.min(kept.len() / 4), FADE_OUT.min(kept.len() / 4));
    kept.iter_mut().take(fade_in).enumerate().for_each(|(i, s)| fade(s, i, fade_in));
    kept.iter_mut().rev().take(fade_out).enumerate().for_each(|(i, s)| fade(s, i, fade_out));
    Some(kept)
}

/// A WAV file of a fixed length that readings are added to in order.
struct Track {
    path: PathBuf,
    writer: hound::WavWriter<BufWriter<File>>,
    length: u32,
}

impl Track {
    fn new(path: &Path, seconds: f64) -> Result<Self, String> {
        let writer = hound::WavWriter::create(path.with_extension("part"), SPEC).map_err(unwritable)?;
        Ok(Self { path: path.to_path_buf(), writer, length: (seconds * f64::from(RATE)).round() as u32 })
    }

    fn add(&mut self, at: f64, reading: &Reading) -> Result<(), String> {
        self.silence_until((at * f64::from(RATE)).round() as u32)?;
        let room = self.length.saturating_sub(self.writer.duration());
        let reader = hound::WavReader::open(&reading.path).map_err(unwritable)?;
        for sample in reader.into_samples::<i16>().take(room as usize) {
            self.writer.write_sample(sample.map_err(unwritable)?).map_err(unwritable)?;
        }
        Ok(())
    }

    fn finish(mut self) -> Result<(), String> {
        self.silence_until(self.length)?;
        self.writer.finalize().map_err(unwritable)?;
        fs::rename(self.path.with_extension("part"), &self.path).map_err(unwritable)
    }

    fn silence_until(&mut self, sample: u32) -> Result<(), String> {
        for _ in self.writer.duration()..sample.min(self.length) {
            self.writer.write_sample(0_i16).map_err(unwritable)?;
        }
        Ok(())
    }
}

fn unwritable(e: impl std::fmt::Display) -> String {
    format!("Không ghi được giọng đọc: {e}")
}

#[cfg(test)]
#[path = "read_lines_tests.rs"]
mod tests;
