//! Reads the Chinese subtitles that are part of the picture, because they say what the recogniser may have misheard.
//!
//! Runs in a process of its own for the same reason as `remove_voice`: only one ONNX Runtime library fits into a process.

use super::{
    job::Job,
    remove_voice::{load_runtime, runtime},
    screen_reader::{Picture, Reader},
    screen_rows::{chinese, find_band, join, Band, Read, Sample, Shown},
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

/// Runs the helper process. Empty when the video has no Chinese subtitles in its picture. `program` is the app's own
/// program file, and `out` keeps what was found.
pub fn read_screen(program: &Path, root: &DataRoot, ffmpeg: &Ffmpeg, video: &Path, seconds: f64, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Shown>, String> {
    let _ = fs::remove_file(out);
    let models = root.path().join("models").join("ocr");
    let mut command = Command::new(program);
    command.arg(HELPER).args([&runtime(root), &models, &ffmpeg.program("ffmpeg")]).arg(video).arg(seconds.to_string()).arg(out);
    job.run(&mut command, |line| line.strip_prefix(SHARE)?.trim().parse().ok(), on_share)?;
    let found = fs::read(out).map_err(|e| e.to_string())?;
    serde_json::from_slice(&found).map_err(|e| e.to_string())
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
    let [runtime, models, ffmpeg, video, seconds, out] = args else { return Err("sai tham số".into()) };
    let seconds: f64 = seconds.to_str().and_then(|s| s.parse().ok()).ok_or("sai tham số")?;
    let environment = load_runtime(Path::new(runtime))?;
    let mut reader = Reader::new(&environment, Path::new(models))?;
    let film = Film { ffmpeg: Path::new(ffmpeg), path: Path::new(video), seconds };
    let on_share = |share: f64| println!("{SHARE}{share}");
    let shown = match film.find_subtitles(&mut reader, |share| on_share(FINDING * share))? {
        Some((band, shape)) => film.read(&mut reader, band, shape, |share| on_share(FINDING + (1.0 - FINDING) * share))?,
        None => Vec::new(),
    };
    let found = serde_json::to_vec(&shown).map_err(|e| e.to_string())?;
    fs::write(out, found).map_err(|e| e.to_string())
}

struct Film<'a> {
    ffmpeg: &'a Path,
    path: &'a Path,
    seconds: f64,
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
                for place in reader.find(&lower)? {
                    if place.width() * 5 < place.height() * 6 {
                        continue;
                    }
                    let (text, sureness) = reader.read(&lower.part(place.left, place.top, place.right, place.bottom))?;
                    if let Some(text) = chinese(&text).filter(|text| sureness > 0.8 && text.chars().count() >= 2) {
                        samples.push(Sample { top: (top + place.top) as f64 / height, bottom: (top + place.bottom) as f64 / height, text });
                    }
                }
            }
            on_share(((i + 1) * TOGETHER) as f64 / SAMPLES as f64);
        }
        let shape = shape.ok_or("không đọc được hình nào")?;
        Ok(find_band(samples).map(|band| (band, shape)))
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

    fn read(&self, reader: &mut Reader, band: Band, shape: f64, on_share: impl Fn(f64)) -> Result<Vec<Shown>, String> {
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
        let mut picture = Picture::new(width, height);
        let mut read = Vec::new();
        for i in 0.. {
            if pictures.read_exact(&mut picture.pixels).is_err() {
                break;
            }
            let seconds = i as f64 / RATE as f64;
            let mut texts = Vec::new();
            for place in reader.find(&picture)? {
                let size = place.height() as f64 / ROW;
                if !(0.5..=1.95).contains(&size) {
                    continue;
                }
                let (text, sureness) = reader.read(&picture.part(place.left, place.top, place.right, place.bottom))?;
                if let Some(text) = chinese(&text).filter(|_| sureness > 0.75) {
                    let row = ((place.top + place.bottom) as f64 / 2.0 / ROW).round() as usize;
                    texts.push((row, place.left, text, sureness));
                }
            }
            texts.sort_by_key(|&(row, left, ..)| (row, left));
            let sureness = texts.iter().map(|text| text.3).fold(1.0, f32::min);
            read.push(Read { seconds, text: texts.into_iter().map(|text| text.2).collect(), sureness });
            if i % RATE == 0 {
                on_share((seconds / self.seconds).min(1.0));
            }
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("ffmpeg không đọc hết được hình".into());
        }
        Ok(join(read, 1.0 / RATE as f64))
    }
}

#[cfg(test)]
#[path = "screen_text_tests.rs"]
mod tests;
