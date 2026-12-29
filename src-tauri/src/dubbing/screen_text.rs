//! Reads the subtitles that are part of the picture: they say what the recogniser may have misheard, or make it
//! unnecessary to listen.
//!
//! Runs in a process of its own for the same reason as `remove_voice`: only one ONNX Runtime library fits into a process.

use super::{
    cover_times::{written, Area, ScreenText, Times},
    job::Job,
    remove_voice::{load_runtime, runtime},
    screen_logos::without_logos,
    screen_reader::{Picture, Reader},
    project::Language,
    screen_rows::{find_band, is_written, join, say, Band, Sample, Shown},
};
use crate::{ffmpeg::Ffmpeg, paths::DataRoot, sidecar::AppChild};
use std::{
    ffi::OsString,
    fs,
    io::Read as _,
    path::Path,
    process::{Command, ExitCode, Stdio},
};

/// First argument that makes the app's program do this instead of opening a window.
const HELPER: &str = "read-screen";
const SHARE: &str = "share ";
/// Read everything, or only find out where the subtitles are.
const READ: &str = "read";
const FIND: &str = "find";
/// Pictures that are looked at to find out where the subtitles are, and how wide they are made for it.
const SAMPLES: usize = 120;
const WIDTH: usize = 1280;
/// Pictures that are taken out of the video at the same time.
const TOGETHER: usize = 4;
/// Nothing above this share of the height is looked at.
const HIGHEST: f64 = 0.4;
/// Pictures in a second. A subtitle that nobody misses stays for longer than two of them.
const RATE: usize = 3;
/// Rows are made this high, in pixels, which the models read well.
const ROW: f64 = 36.0;
/// Part of the time that finding the subtitles takes.
const FINDING: f64 = 0.1;

pub struct ScreenReader<'a> {
    /// The app's own program file.
    pub program: &'a Path,
    pub root: &'a DataRoot,
    pub ffmpeg: &'a Ffmpeg,
    /// Keeps what was found.
    pub out: &'a Path,
}

impl ScreenReader<'_> {
    /// Reads the subtitles in this language that are in the picture, which takes a while.
    pub fn read(&self, video: &Path, seconds: f64, language: Language, job: &Job, on_share: impl Fn(f64)) -> Result<ScreenText, String> {
        self.run(READ, video, seconds, language, job, on_share)
    }

    /// Only looks where they are.
    pub fn find(&self, video: &Path, seconds: f64, language: Language, job: &Job) -> Result<Option<Area>, String> {
        self.run(FIND, video, seconds, language, job, |_| {}).map(|found| found.area)
    }

    /// Runs the helper process.
    fn run(&self, what: &str, video: &Path, seconds: f64, language: Language, job: &Job, on_share: impl Fn(f64)) -> Result<ScreenText, String> {
        // What an earlier version found is still better than nothing when this fails or is cancelled.
        let new = self.out.with_extension("new");
        let models = self.root.path().join("models").join("ocr");
        let mut command = Command::new(self.program);
        command.arg(HELPER).args([&runtime(self.root), &models, &self.ffmpeg.program("ffmpeg")]).arg(video).arg(seconds.to_string());
        command.arg(language.id()).arg(&new).arg(what);
        let work = || {
            job.run(&mut command, |line| line.strip_prefix(SHARE)?.trim().parse().ok(), on_share)?;
            let found = serde_json::from_slice(&fs::read(&new).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            fs::rename(&new, self.out).map_err(|e| e.to_string())?;
            Ok(found)
        };
        let found = work();
        if found.is_err() {
            let _ = fs::remove_file(&new);
        }
        found
    }
}

/// Does the work when this process was started for it, and returns `None` when it is the app.
pub fn run_as_helper() -> Option<ExitCode> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != HELPER {
        return None;
    }
    let args: Vec<_> = args.collect();
    Some(match work(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    })
}

fn work(args: &[OsString]) -> Result<(), String> {
    let [runtime, models, ffmpeg, video, seconds, language, out, what] = args else { return Err("sai tham số".into()) };
    let seconds: f64 = seconds.to_str().and_then(|s| s.parse().ok()).ok_or("sai tham số")?;
    let language = Language::ALL.into_iter().find(|known| language == known.id()).ok_or("sai tham số")?;
    let environment = load_runtime(Path::new(runtime))?;
    let mut reader = Reader::new(&environment, Path::new(models))?;
    let film = Film { ffmpeg: Path::new(ffmpeg), path: Path::new(video), seconds, language };
    let on_share = |share: f64| println!("{SHARE}{share}");
    let place = film.find_subtitles(&mut reader, |share| on_share(FINDING * share))?;
    let (shown, written) = match place {
        Some((band, shape)) if what == READ => film.read(&mut reader, band, shape, |share| on_share(FINDING + (1.0 - FINDING) * share))?,
        _ => Default::default(),
    };
    let found = ScreenText { language, area: place.map(|(band, shape)| band.area(shape)), shown, written, without_logos: true };
    let found = serde_json::to_vec(&found).map_err(|e| e.to_string())?;
    fs::write(out, found).map_err(|e| e.to_string())
}

struct Film<'a> {
    ffmpeg: &'a Path,
    path: &'a Path,
    seconds: f64,
    language: Language,
}

impl Film<'_> {
    fn command(&self) -> Command {
        let mut command = Command::new(self.ffmpeg);
        command.args(["-nostdin", "-v", "error"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        command
    }

    /// Where the subtitles are, and how high a picture is that is one wide.
    fn find_subtitles(&self, reader: &mut Reader, on_share: impl Fn(f64)) -> Result<Option<(Band, f64)>, String> {
        let mut samples = Vec::new();
        let mut shape = None;
        let moments: Vec<_> = (0..SAMPLES).map(|i| self.seconds * (i as f64 + 0.5) / SAMPLES as f64).collect();
        for (i, moments) in moments.chunks(TOGETHER).enumerate() {
            let programs = moments.iter().map(|at| self.take_picture(*at)).collect::<Result<Vec<_>, _>>()?;
            for mut program in programs {
                let mut file = Vec::new();
                program.stdout.take().expect("stdout is piped").read_to_end(&mut file).map_err(|e| e.to_string())?;
                // Near the end there may be no picture left.
                let Some(picture) = Picture::from_ppm(&file) else { continue };
                let height = picture.height as f64;
                shape = Some(height / WIDTH as f64);
                let top = (HIGHEST * height) as usize;
                let lower = picture.part(0, top, picture.width, picture.height);
                let mut found = Vec::new();
                for place in reader.find(&lower)? {
                    if place.width() * 5 < place.height() * 6 {
                        continue;
                    }
                    let (text, sureness) = reader.read(&lower.part(place.left, place.top, place.right, place.bottom))?;
                    found.push((place, text, sureness));
                }
                for (place, text, sureness) in without_logos(found, picture.width, |(place, text, _)| (text, *place)) {
                    if sureness > 0.8 && text.chars().filter(|c| c.is_alphabetic()).count() >= 2 && is_written(&text, self.language) {
                        let across = |x: usize| x as f64 / picture.width as f64;
                        samples.push(Sample { left: across(place.left), right: across(place.right), top: (top + place.top) as f64 / height, bottom: (top + place.bottom) as f64 / height, text });
                    }
                }
            }
            on_share(((i + 1) * TOGETHER) as f64 / SAMPLES as f64);
        }
        let shape = shape.ok_or("không đọc được hình nào")?;
        Ok(find_band(samples, self.language).map(|band| (band, shape)))
    }

    /// Starts to write the picture at this time to the output of the program.
    fn take_picture(&self, seconds: f64) -> Result<AppChild, String> {
        let mut command = self.command();
        // Pixels are not square in every film. The format tells the size in its first bytes, and would have 16 bits for
        // each colour of a video with 10.
        let scale = format!("scale={WIDTH}:trunc({WIDTH}/dar/2)*2");
        command.args(["-threads", "2", "-ss", &format!("{seconds:.2}"), "-i"]).arg(self.path);
        command.args(["-map", "0:V:0", "-frames:v", "1", "-vf", &scale, "-pix_fmt", "rgb24", "-c:v", "ppm", "-f", "image2pipe", "-"]);
        AppChild::spawn(&mut command)
    }

    /// The subtitles, and when anything is written where they are.
    fn read(&self, reader: &mut Reader, band: Band, shape: f64, on_share: impl Fn(f64)) -> Result<(Vec<Shown>, Times), String> {
        let margin = 0.45 * band.row;
        let (top, bottom) = ((band.top - margin).max(0.0), (band.bottom + margin).min(1.0));
        let even = |size: f64| (size / 2.0).round() as usize * 2;
        let (width, height) = (even(ROW / (band.row * shape)), even((bottom - top) / band.row * ROW));
        let mut command = self.command();
        command.arg("-i").arg(self.path);
        let filter = format!("fps={RATE},crop=iw:ih*{:.5}:0:ih*{top:.5},scale={width}:{height}", bottom - top);
        command.args(["-map", "0:V:0", "-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "bgr24", "-"]);
        let mut child = AppChild::spawn(&mut command)?;
        let mut pictures = child.stdout.take().expect("stdout is piped");
        let edge = |at: f64| (at - top) / band.row * ROW;
        let edges = (edge(band.top), edge(band.bottom));
        let mut picture = Picture::new(width, height);
        let mut read = Vec::new();
        let mut marks = Vec::new();
        for i in 0.. {
            if pictures.read_exact(&mut picture.pixels).is_err() {
                break;
            }
            let mut found = Vec::new();
            for place in reader.find(&picture)? {
                let size = place.height() as f64 / ROW;
                // Above Japanese characters there may be small ones that tell how to say them.
                let smallest = if self.language == Language::Japanese { 0.6 } else { 0.5 };
                // Rather a part of what is written above or below.
                let middle = (place.top + place.bottom) as f64 / 2.0;
                if !(smallest..=1.95).contains(&size) || middle < edges.0 || middle > edges.1 {
                    continue;
                }
                let (text, sureness) = reader.read(&picture.part(place.left, place.top, place.right, place.bottom))?;
                found.push((place, middle, text, sureness));
            }
            let mut texts = Vec::new();
            let mut anything = Vec::new();
            for (place, middle, text, sureness) in without_logos(found, width, |(place, _, text, _)| (text, *place)) {
                // Enough to be covered, even when it is not enough to be translated.
                if sureness > 0.5 && text.chars().any(char::is_alphanumeric) {
                    anything.push(text.clone());
                }
                if sureness > 0.75 && is_written(&text, self.language) {
                    texts.push(((middle / ROW).round() as usize, place.left, text, sureness));
                }
            }
            read.push(texts);
            marks.push(anything);
            if i % RATE == 0 {
                on_share((i as f64 / RATE as f64 / self.seconds).min(1.0));
            }
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("ffmpeg không đọc hết được hình".into());
        }
        let every = 1.0 / RATE as f64;
        Ok((join(say(read, every, self.language), every), written(&marks, every)))
    }
}

#[cfg(test)]
#[path = "screen_text_tests.rs"]
mod tests;
