//! Reads and converts videos with ffmpeg, which runs as a separate process.

use crate::{dubbing::job::Job, paths::DataRoot, sidecar::AppChild};
use serde::Deserialize;
use std::{
    ffi::OsString,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub struct Ffmpeg {
    folder: PathBuf,
}

/// The kind of file a video comes in, and so the kind the dubbed one is written as.
///
/// Others, such as TS and MPG, are refused: ffmpeg moves sound that starts late to the start of those.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    /// MP4 and M4V.
    Mp4,
    /// QuickTime, which may hold pictures that do not fit into MP4.
    Mov,
    /// MKV and WebM.
    Mkv,
}

impl Container {
    fn of(format: &ProbedFormat) -> Option<Self> {
        // ffmpeg's names for a format, such as "mov,mp4,m4a,3gp,3g2,mj2".
        format.format_name.split(',').find_map(|name| match name {
            "mp4" if format.tags.major_brand.starts_with("qt") => Some(Self::Mov),
            "mp4" => Some(Self::Mp4),
            "matroska" => Some(Self::Mkv),
            _ => None,
        })
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mov => "mov",
            Self::Mkv => "mkv",
        }
    }

    /// What ffmpeg calls it when writing.
    pub fn format(self) -> &'static str {
        match self {
            Self::Mkv => "matroska",
            other => other.extension(),
        }
    }
}

#[derive(Debug)]
pub struct Video {
    pub path: PathBuf,
    /// When its first track starts, in seconds. Slightly below zero when the sound has a run-up for the decoder.
    pub start: f64,
    pub seconds: f64,
    /// Which sound track to translate: the first one marked as English, otherwise the first one.
    pub speech_track: usize,
    /// That track has a single channel.
    pub is_mono: bool,
    /// All of them, in order.
    pub sounds: Vec<Sound>,
    pub container: Container,
    /// Its colours are for bright screens (HDR10 or HLG), and look faded where nobody converts them.
    pub is_hdr: bool,
}

#[derive(Clone, Debug)]
pub struct Sound {
    /// As the file names it; empty when it does not.
    pub language: String,
    pub is_mono: bool,
}

impl Video {
    /// Takes the first sound track marked as one of `wanted`, otherwise the first that is not marked as one of
    /// `unwanted`, otherwise the first.
    pub fn with_speech_in(mut self, wanted: &[&str], unwanted: &[&str]) -> Self {
        let marked = |sound: &Sound, codes: &[&str]| codes.contains(&sound.language.to_ascii_lowercase().as_str());
        let found = self.sounds.iter().position(|sound| marked(sound, wanted)).or_else(|| self.sounds.iter().position(|sound| !marked(sound, unwanted)));
        self.speech_track = found.unwrap_or(0);
        self.is_mono = self.sounds.get(self.speech_track).is_some_and(|sound| sound.is_mono);
        self
    }
}

#[derive(Deserialize)]
struct Probed {
    streams: Vec<ProbedStream>,
    format: ProbedFormat,
}

#[derive(Deserialize)]
struct ProbedStream {
    codec_type: Option<String>,
    channels: Option<u32>,
    color_transfer: Option<String>,
    disposition: Disposition,
    #[serde(default)]
    tags: StreamTags,
}

#[derive(Default, Deserialize)]
struct StreamTags {
    #[serde(default)]
    language: String,
}

#[derive(Deserialize)]
struct Disposition {
    /// A cover picture, not a film.
    attached_pic: u8,
}

#[derive(Deserialize)]
struct ProbedFormat {
    format_name: String,
    duration: Option<String>,
    start_time: Option<String>,
    #[serde(default)]
    tags: ProbedTags,
}

#[derive(Default, Deserialize)]
struct ProbedTags {
    #[serde(default)]
    major_brand: String,
}

impl Ffmpeg {
    pub fn in_root(root: &DataRoot) -> Self {
        Self { folder: root.path().join("engines").join("ffmpeg") }
    }

    pub fn program(&self, name: &str) -> PathBuf {
        self.folder.join(name).with_extension(std::env::consts::EXE_EXTENSION)
    }

    /// Looks into a video and refuses what cannot be dubbed.
    pub fn probe(&self, path: &Path) -> Result<Video, String> {
        let mut command = Command::new(self.program("ffprobe"));
        command
            .args(["-v", "error", "-of", "json", "-show_entries"])
            .arg("format=format_name,start_time,duration:format_tags=major_brand:stream=codec_type,channels,color_transfer:stream_disposition=attached_pic:stream_tags=language")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = AppChild::spawn(&mut command).map_err(cannot_run)?;
        let mut found = Vec::new();
        child.stdout.take().expect("stdout is piped").read_to_end(&mut found).map_err(cannot_run)?;
        let probed: Probed = serde_json::from_slice(&found).map_err(|_| "Không đọc được video này. Tệp có thể bị hỏng.")?;

        let is_film = |s: &&ProbedStream| s.codec_type.as_deref() == Some("video") && s.disposition.attached_pic == 0;
        let film = probed.streams.iter().find(is_film).ok_or("Tệp này không có hình.")?;
        let is_hdr = matches!(film.color_transfer.as_deref(), Some("smpte2084" | "arib-std-b67"));
        let sounds: Vec<_> = probed.streams.iter().filter(|s| s.codec_type.as_deref() == Some("audio")).collect();
        if sounds.is_empty() {
            return Err("Video này không có tiếng.".into());
        }
        let container = Container::of(&probed.format).ok_or("Chỉ nhận video MP4, MOV, MKV hoặc WebM.")?;
        let seconds = probed.format.duration.and_then(|d| d.parse().ok()).ok_or("Không đọc được thời lượng của video này.")?;
        let start = probed.format.start_time.and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let sounds = sounds.iter().map(|s| Sound { language: s.tags.language.clone(), is_mono: s.channels == Some(1) }).collect();
        let video = Video { path: path.to_path_buf(), start, seconds, speech_track: 0, is_mono: false, sounds, container, is_hdr };
        Ok(video.with_speech_in(&["eng", "en"], &[]))
    }

    /// Writes the sound track with the speech as a 16-bit WAV file that starts together with the video, whichever time that is.
    pub fn extract_audio(&self, video: &Video, rate: u32, channels: u16, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        let (rate, channels) = (rate.to_string(), channels.to_string());
        // ffmpeg moves everything so that the first track starts at zero. For a run-up of the sound that would be too far:
        // it is not heard, and zero is where the picture starts.
        let mut args: Vec<OsString> = vec!["-itsoffset".into(), format!("{:.6}", video.start.min(0.0)).into(), "-i".into(), video.path.clone().into()];
        // Sound that starts later than the picture, or has gaps, is filled up with silence. Otherwise it would move forward.
        let track = format!("0:a:{}", video.speech_track);
        // ffmpeg would make a single channel 3 dB softer when it is spread to two.
        let filter = if video.is_mono && channels == "2" { "aresample=async=1:first_pts=0,pan=stereo|c0=c0|c1=c0" } else { "aresample=async=1:first_pts=0" };
        args.extend(["-map", &track, "-af", filter].map(Into::into));
        args.extend(["-ar", &rate, "-ac", &channels, "-c:a", "pcm_s16le", "-f", "wav"].map(Into::into));
        self.run(&args, video.seconds, out, job, on_share)
    }

    /// Writes a faster copy of a WAV file with the same pitch.
    pub fn speed_up(&self, from: &Path, to: &Path, speed: f64, job: &Job) -> Result<(), String> {
        let filter = format!("rubberband=tempo={speed:.2}");
        let mut args: Vec<OsString> = vec!["-i".into(), from.into()];
        args.extend(["-af", &filter, "-c:a", "pcm_s16le", "-f", "wav"].map(Into::into));
        self.run(&args, 1.0, to, job, |_| {})
    }

    /// Writes one frame as a small JPEG, for the screen.
    pub fn picture(&self, video: &Video, out: &Path) -> Result<(), String> {
        // Films begin with black frames and titles.
        let mut args: Vec<OsString> = vec!["-ss".into(), format!("{:.2}", video.seconds * 0.15).into(), "-i".into(), video.path.clone().into()];
        args.extend("-map 0:V:0 -frames:v 1 -vf scale=640:-2 -c:v mjpeg -q:v 4 -f mjpeg".split(' ').map(Into::into));
        self.run(&args, 1.0, out, &Job::default(), |_| {})
    }

    /// Runs ffmpeg to write `out`, which takes `seconds` to play. `args` name the output format, but not the file.
    /// After a failure or when the job is cancelled there is no output.
    pub fn run(&self, args: &[OsString], seconds: f64, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        self.run_in(None, args, seconds, out, job, on_share)
    }

    /// Like `run`, with a folder for files that filters read by their bare name.
    pub fn run_in(&self, folder: Option<&Path>, args: &[OsString], seconds: f64, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        let mut part = out.as_os_str().to_owned();
        part.push(".part");
        let written = self
            .write_part(folder, args, seconds, Path::new(&part), job, on_share)
            .and_then(|()| fs::rename(&part, out).map_err(|e| format!("Không ghi được {}: {e}", out.display())));
        if written.is_err() {
            let _ = fs::remove_file(&part);
        }
        written
    }

    fn write_part(&self, folder: Option<&Path>, args: &[OsString], seconds: f64, part: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        let mut command = Command::new(self.program("ffmpeg"));
        command
            .args(["-nostdin", "-hide_banner", "-v", "error", "-progress", "pipe:1", "-y"])
            .args(args)
            .arg(part);
        if let Some(folder) = folder {
            command.current_dir(folder);
        }
        let position = move |line: &str| Some(line.strip_prefix("out_time_us=")?.trim().parse::<f64>().ok()? / 1e6 / seconds);
        let named = |e: String| if job.is_cancelled() { e } else { format!("ffmpeg báo lỗi: {e}") };
        job.run(&mut command, position, on_share).map_err(named)
    }
}

fn cannot_run(e: impl std::fmt::Display) -> String {
    format!("Không chạy được ffmpeg: {e}")
}

#[cfg(test)]
#[path = "ffmpeg_tests.rs"]
pub mod tests;
