//! Writes the finished video. The picture is copied, never encoded again.

use super::job::Job;
use crate::ffmpeg::{Container, Ffmpeg, Video};
use std::path::Path;

pub struct Parts<'a> {
    pub video: &'a Video,
    /// The finished sound, as WAV. Without one the original sound stays as it is.
    pub sound: Option<&'a Path>,
    /// Vietnamese subtitles, as SRT.
    pub subtitles: Option<&'a Path>,
    /// Draws the subtitles into the picture. Only then the picture is encoded again.
    pub burn: bool,
    /// For a file that is removed again.
    pub folder: &'a Path,
}

/// The subtitles of the original, which some films have in a form that MP4 cannot hold.
const ORIGINAL_SUBTITLES: &str = "-map 0:s?";
const ORIGINAL_SOUND: &str = "-map 0:a?";

fn pictures(container: Container, burn: bool) -> &'static str {
    // Matroska would turn a cover image into a second film, so there only real films are taken over.
    if burn || container == Container::Mkv { "-map 0:V" } else { "-map 0:v" }
}

/// Writes the first moment of a video again as it is, with `tracks` besides the picture.
fn try_copy(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job, tracks: &str) -> Result<(), String> {
    let trial = folder.join(format!("trial-{}", uuid::Uuid::new_v4().simple()));
    let options = [pictures(video.container, false), tracks, "-map 0:t? -c copy -t 0.1 -f", video.container.format()].join(" ");
    let args: Vec<_> = ["-i".into(), video.path.clone().into()].into_iter().chain(options.split_whitespace().map(Into::into)).collect();
    let copied = ffmpeg.run(&args, 0.1, &trial, job, |_| {});
    let _ = std::fs::remove_file(&trial);
    copied
}

/// Fails when the file has a picture that ffmpeg can read, but not write into the same kind of file. Returns the
/// options for the subtitles that can be kept.
fn copyable_subtitles(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job) -> Result<&'static str, String> {
    let copy = |subtitles: &str| try_copy(ffmpeg, video, folder, job, subtitles);
    if copy(ORIGINAL_SUBTITLES).is_ok() {
        return Ok(ORIGINAL_SUBTITLES);
    }
    job.check()?;
    copy("").map(|()| "").map_err(|e| format!("Không xuất lại được video này mà vẫn giữ nguyên hình. Hãy đổi nó sang MKV rồi thử lại. ({e})"))
}

/// Notices a video that could not be exported before hours of work go into it. `folder` is for a file that is removed again.
pub fn check_copy(ffmpeg: &Ffmpeg, video: &Video, folder: &Path) -> Result<(), String> {
    copyable_subtitles(ffmpeg, video, folder, &Job::default()).map(|_| ())
}

/// Replaces the sound with the Vietnamese one, which already has the original in it, and adds the Vietnamese subtitles
/// in front of those of the original. Sound that is shorter or longer than the picture changes nothing about the picture.
///
/// Beside the Vietnamese sound, the original one must not come along as a second track: Windows Media Player plays that one, whichever is marked as
/// default, and websites and video editors may do so too.
pub fn write_video(ffmpeg: &Ffmpeg, parts: &Parts, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    let Parts { video, sound, subtitles, folder, .. } = *parts;
    let burn = subtitles.filter(|_| parts.burn);
    if is_same_file(out, &video.path) {
        return Err("Không ghi đè lên video gốc. Hãy chọn tên khác.".into());
    }
    let subtitle_codec = if video.container == Container::Mkv { "srt" } else { "mov_text" };
    // The original is opened with exactly its own times. Sound and subtitles count from its first picture or sound.
    let mut args = Vec::new();
    // Subtitles are drawn by the time of the picture, so that one has to count from zero then.
    let start = if burn.is_some() { video.start.min(0.0) } else { video.start };
    let inputs = [Some((&*video.path, start)), sound.map(|sound| (sound, start.max(0.0))), subtitles.map(|subtitles| (subtitles, start.max(0.0)))];
    for (input, start) in inputs.into_iter().flatten() {
        args.extend(["-itsoffset".into(), format!("{start:.6}").into(), "-i".into(), input.into()]);
    }
    let mut kept_subtitles = copyable_subtitles(ffmpeg, video, folder, job)?;
    // None may be shown besides those in the picture, or besides the voice when only that is wanted. MP4 and MOV cannot
    // say so: ffmpeg marks the first one as default when no other is.
    let layer = subtitles.filter(|_| burn.is_none() || video.container == Container::Mkv);
    if video.container != Container::Mkv && layer.is_none() {
        kept_subtitles = "";
    }
    let new_subtitles = match (sound, layer) {
        (_, None) => "",
        (None, _) => "-map 1:s",
        (Some(_), _) => "-map 2:s",
    };
    let sounds = if sound.is_some() { "-map 1:a" } else { ORIGINAL_SOUND };
    // Players start with the tracks marked as default, so of the subtitles only the Vietnamese ones may be.
    let maps = format!("{} {sounds} {new_subtitles} {kept_subtitles} -map 0:t? -map_chapters 0 -c copy -disposition:s 0", pictures(video.container, burn.is_some()));
    args.extend(maps.split_whitespace().map(Into::into));
    if sound.is_some() {
        args.extend("-c:a:0 aac -b:a:0 192k -disposition:a:0 default -metadata:s:a:0 language=vie -metadata:s:a:0".split(' ').map(Into::into));
        args.push("title=Tiếng Việt".into());
    } else if try_copy(ffmpeg, video, folder, job, ORIGINAL_SOUND).is_err() {
        job.check()?;
        // Phones write sound that ffmpeg cannot put into an MP4 again.
        args.extend("-c:a aac -b:a 192k".split(' ').map(Into::into));
    }
    if layer.is_some() {
        let default = if burn.is_some() { "0" } else { "default" };
        args.extend(["-c:s:0", subtitle_codec, "-disposition:s:0", default, "-metadata:s:s:0", "language=vie", "-metadata:s:s:0", "title=Tiếng Việt"].map(Into::into));
    }
    if let Some(subtitles) = burn {
        // A bare name, read from the folder ffmpeg runs in: full paths would need three kinds of quoting here.
        let name = subtitles.file_name().unwrap_or_default().to_string_lossy();
        // Times as fine as in the original. Rounded to the frame rate, some frames would share one moment.
        let encode = "-pix_fmt yuv420p -c:v h264_nvenc -preset p7 -cq 18 -b:v 0 -fps_mode passthrough -enc_time_base:v demux";
        args.extend(["-filter:v:0".into(), format!("subtitles={name}").into()]);
        args.extend(encode.split(' ').map(Into::into));
    }
    args.extend(["-f", video.container.format()].map(Into::into));
    ffmpeg.run_in(Some(folder), &args, video.seconds, out, job, on_share)
}

pub fn is_same_file(a: &Path, b: &Path) -> bool {
    a.canonicalize().is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}

#[cfg(test)]
#[path = "write_video_tests.rs"]
mod tests;
