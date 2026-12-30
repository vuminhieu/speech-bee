//! Looks into a finished video once more, because a film that was made overnight should not have to be watched to know
//! that it is whole. It only tells; nothing is changed or made again.

use super::{
    compare::{hear, is_other_picture, joined, loudness, missing_lines, moment_near, moments, other_sound, uncovered, Fault, Heard, Problem, COLUMNS, MARGIN, RATE, ROWS, WINDOW},
    job::Job,
    look::Cover,
    project::Line,
    subtitles::Cue,
    write_video::long_path,
};
use crate::ffmpeg::{Ffmpeg, Video};
use std::{
    cell::Cell,
    ffi::OsString,
    fs::{self, File},
    io::BufReader,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

pub struct Finished<'a> {
    pub original: &'a Video,
    pub path: &'a Path,
    /// What was made for it. `None` when it has the original sound.
    pub sound: Option<Sound<'a>>,
    /// Subtitles that are part of the picture, in the order of time.
    pub drawn: &'a [Cue],
    /// What is hidden in the picture.
    pub cover: Option<Cover>,
    /// For files that are removed again.
    pub folder: &'a Path,
}

pub struct Sound<'a> {
    /// All that is heard, as WAV.
    pub whole: &'a Path,
    /// Only the readings, as WAV.
    pub voice: &'a Path,
    pub lines: &'a [Line],
}

/// Where something seems wrong, or nothing. Fails when it could not look, which says nothing about the video.
pub fn check(ffmpeg: &Ffmpeg, video: &Finished, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Problem>, String> {
    // Not to be mistaken for a check that failed: nobody can play it.
    if long_path(video.path).is_file() && ffmpeg.probe(video.path).is_err() {
        job.check()?;
        return Ok(vec![Problem { fault: Fault::Unreadable, from: 0.0, until: video.original.seconds }]);
    }
    let work = WorkFolder::new(video.folder.join("check"))?;
    let mut problems = shorter(ffmpeg, video, job)?;
    on_share(0.1);
    problems.extend(compare_sound(ffmpeg, video, &work.0, job)?);
    on_share(0.4);
    problems.extend(compare_pictures(ffmpeg, video, &work.0, job, |share| on_share(0.4 + 0.6 * share))?);
    Ok(joined(problems))
}

/// Goes away with everything in it.
struct WorkFolder(PathBuf);

impl WorkFolder {
    fn new(path: PathBuf) -> Result<Self, String> {
        // One may be left from when the app was closed.
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|e| format!("Không tạo được thư mục {}: {e}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs both at the same time.
fn both<A: Send, B: Send>(a: impl FnOnce() -> Result<A, String> + Send, b: impl FnOnce() -> Result<B, String>) -> Result<(A, B), String> {
    thread::scope(|scope| {
        let a = scope.spawn(a);
        let b = b();
        Ok((a.join().map_err(|_| "Không kiểm được video.")??, b?))
    })
}

/// The picture ends with that of the original. Frames are not counted: how many there are depends on how a file stores them.
fn shorter(ffmpeg: &Ffmpeg, video: &Finished, job: &Job) -> Result<Vec<Problem>, String> {
    const TOLERANCE: f64 = 1.0;
    let (original, new) = both(|| last_picture(ffmpeg, &video.original.path, job), || last_picture(ffmpeg, video.path, job))?;
    let from = video.original.start.max(0.0);
    let is_shorter = original - new > TOLERANCE;
    Ok(is_shorter.then(|| Problem { fault: Fault::Shorter, from: (new - from).max(0.0), until: original - from }).into_iter().collect())
}

/// When the last frame is shown, as the file says, to within a quarter of a second.
fn last_picture(ffmpeg: &Ffmpeg, path: &Path, job: &Job) -> Result<f64, String> {
    let mut command = Command::new(ffmpeg.program("ffprobe"));
    command.args(["-v", "error", "-select_streams", "V:0", "-show_entries", "packet=pts_time", "-of", "csv=p=0"]).arg(long_path(path));
    // A film has more than a hundred thousand frames, and not each one has to be told.
    let told = Cell::new(f64::MIN);
    let later = move |line: &str| {
        let time: f64 = line.trim().trim_end_matches(',').parse().ok()?;
        (time > told.get() + 0.25).then(|| told.set(time))?;
        Some(time)
    };
    let mut last = 0.0;
    job.read(&mut command, later, |time| last = time)?;
    Ok(last)
}

fn compare_sound(ffmpeg: &Ffmpeg, video: &Finished, work: &Path, job: &Job) -> Result<Vec<Problem>, String> {
    let small = |name: &str| work.join(name).with_extension("wav");
    let (of_video, made, voice) = (small("video"), small("made"), small("voice"));
    let from_file = |from: &Path, to: &Path| {
        let args: Vec<OsString> = vec!["-i".into(), from.into(), "-ac".into(), "1".into(), "-ar".into(), RATE.to_string().into()];
        ffmpeg.run(&[args, ["-c:a", "pcm_s16le", "-f", "wav"].map(Into::into).to_vec()].concat(), 1.0, to, job, |_| {})
    };
    let from_video = |video: &Video, to: &Path| ffmpeg.extract_audio(video, RATE, 1, to, job, |_| {});
    let new = || {
        let mut new = ffmpeg.probe(video.path)?;
        if video.sound.is_none() {
            // The same one of several.
            new.speech_track = video.original.speech_track;
        }
        from_video(&new, &of_video)
    };
    both(new, || match &video.sound {
        Some(sound) => from_file(sound.whole, &made).and_then(|()| from_file(sound.voice, &voice)),
        None => from_video(video.original, &made),
    })?;
    let (new, made) = both(|| loudness_of(&of_video, job), || loudness_of(&made, job))?;
    let mut problems = other_sound(&new, &made);
    if let Some(sound) = &video.sound {
        problems.extend(missing_lines(&find_lines(sound.lines, &voice, &of_video, job)?));
    }
    Ok(problems)
}

type Wav = hound::WavReader<BufReader<File>>;

fn open(path: &Path) -> Result<Wav, String> {
    hound::WavReader::open(path).map_err(cannot_read)
}

fn cannot_read(e: hound::Error) -> String {
    format!("Không đọc được tiếng của video: {e}")
}

/// One value for each `WINDOW`.
fn loudness_of(path: &Path, job: &Job) -> Result<Vec<f32>, String> {
    let mut wav = open(path)?;
    let mut levels = Vec::new();
    loop {
        job.check()?;
        let window = wav.samples::<i16>().take(WINDOW).collect::<Result<Vec<_>, _>>().map_err(cannot_read)?;
        if window.is_empty() {
            return Ok(levels);
        }
        levels.push(loudness(&window));
    }
}

/// `count` samples from `start` on, with silence before the start and after the end of the file.
fn piece(wav: &mut Wav, start: i64, count: usize) -> Result<Vec<i16>, String> {
    let before = (-start).clamp(0, count as i64) as usize;
    let mut samples = vec![0; before];
    let from = start.max(0) as u32;
    if from < wav.duration() {
        wav.seek(from).map_err(|e| cannot_read(e.into()))?;
        for sample in wav.samples::<i16>().take(count - before) {
            samples.push(sample.map_err(cannot_read)?);
        }
    }
    samples.resize(count, 0);
    Ok(samples)
}

fn find_lines(lines: &[Line], voice: &Path, video: &Path, job: &Job) -> Result<Vec<Heard>, String> {
    /// Shorter ones are too much like other sounds.
    const SHORTEST: f64 = 0.5;
    /// The beginning of a line is enough.
    const LONGEST: f64 = 3.0;
    let (mut voice, mut video) = (open(voice)?, open(video)?);
    let mut heard = Vec::new();
    for placed in lines.iter().filter(|line| !line.skip).filter_map(|line| line.placed).filter(|placed| placed.until - placed.at >= SHORTEST) {
        job.check()?;
        let sample = |seconds: f64| (seconds * f64::from(RATE)) as usize;
        let start = sample(placed.at) as i64;
        let count = sample((placed.until - placed.at).min(LONGEST));
        let reading = piece(&mut voice, start, count)?;
        // A reading of silence cannot be heard anywhere.
        if loudness(&reading) > -60.0 {
            heard.push(hear(placed.at..placed.until, &reading, &piece(&mut video, start - MARGIN as i64, count + 2 * MARGIN)?));
        }
    }
    Ok(heard)
}

fn compare_pictures(ffmpeg: &Ffmpeg, video: &Finished, work: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Problem>, String> {
    /// Opened by one ffmpeg.
    const TOGETHER: usize = 6;
    let (seconds, compared) = (video.original.seconds, uncovered(video.cover));
    let suspicious = |moments: &[f64]| -> Result<Vec<f64>, String> {
        let (original, new) = both(|| pictures(ffmpeg, &video.original.path, moments, &work.join("original"), job), || pictures(ffmpeg, video.path, moments, &work.join("new"), job))?;
        let wrong = |original: &Option<Vec<u8>>, new: &Option<Vec<u8>>| match (original, new) {
            // The original has none there, so nothing can be said.
            (None, _) => false,
            (Some(_), None) => true,
            (Some(original), Some(new)) => is_other_picture(original, new, &compared),
        };
        Ok(moments.iter().zip(original.iter().zip(&new)).filter(|(_, (original, new))| wrong(original, new)).map(|(&moment, _)| moment).collect())
    };
    let moments = moments(seconds, video.drawn);
    let mut found = Vec::new();
    for (i, some) in moments.chunks(TOGETHER).enumerate() {
        for moment in suspicious(some)? {
            let is_sure = moment_near(moment, seconds, video.drawn).map(|near| suspicious(&[near])).transpose()?.is_some_and(|again| !again.is_empty());
            if is_sure {
                found.push(Problem { fault: Fault::OtherPicture, from: moment, until: moment });
            }
        }
        on_share(((i + 1) * TOGETHER) as f64 / moments.len().max(1) as f64);
    }
    Ok(found)
}

/// Small grey pictures of these moments; `None` where the video has none.
fn pictures(ffmpeg: &Ffmpeg, path: &Path, moments: &[f64], folder: &Path, job: &Job) -> Result<Vec<Option<Vec<u8>>>, String> {
    let _ = fs::remove_dir_all(folder);
    fs::create_dir_all(folder).map_err(|e| format!("Không tạo được thư mục {}: {e}", folder.display()))?;
    let mut command = Command::new(ffmpeg.program("ffmpeg"));
    command.args(["-nostdin", "-hide_banner", "-v", "error", "-y"]);
    for moment in moments {
        // Many threads would need gigabytes for large pictures.
        command.args(["-threads", "2", "-ss", &format!("{moment:.3}"), "-i"]).arg(long_path(path));
    }
    let file = |i: usize| folder.join(format!("{i}.gray"));
    for i in 0..moments.len() {
        command.args(["-map", &format!("{i}:V:0"), "-frames:v", "1", "-vf", &format!("scale={COLUMNS}:{ROWS},format=gray"), "-f", "rawvideo"]).arg(file(i));
    }
    // Where it cannot be read there is no picture, which is what counts.
    let _ = job.run(&mut command, |_| None, |_| {});
    job.check()?;
    Ok((0..moments.len()).map(|i| fs::read(file(i)).ok().filter(|picture| picture.len() == COLUMNS * ROWS)).collect())
}

#[cfg(test)]
#[path = "check_video_tests.rs"]
mod tests;
