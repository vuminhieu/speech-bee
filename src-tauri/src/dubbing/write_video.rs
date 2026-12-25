//! Writes the dubbed video. The picture is copied, never encoded again.

use super::job::Job;
use crate::ffmpeg::{Container, Ffmpeg, Video};
use std::path::Path;

pub struct Parts<'a> {
    pub video: &'a Video,
    /// The finished sound, as WAV.
    pub sound: &'a Path,
    /// Vietnamese subtitles, as SRT.
    pub subtitles: &'a Path,
    /// Draws the subtitles into the picture. Only then the picture is encoded again.
    pub burn: bool,
}

/// The subtitles of the original, which some films have in a form that MP4 cannot hold.
const ORIGINAL_SUBTITLES: &str = "-map 0:s?";

fn pictures(container: Container, burn: bool) -> &'static str {
    // Matroska would turn a cover image into a second film, so there only real films are taken over.
    if burn || container == Container::Mkv { "-map 0:V" } else { "-map 0:v" }
}

/// Writes the first moment of a video again as it is. Fails when the file has a picture that ffmpeg can read,
/// but not write into the same kind of file. Returns the options for the subtitles that can be kept.
fn copyable_subtitles(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job) -> Result<&'static str, String> {
    let trial = folder.join(format!("trial-{}", uuid::Uuid::new_v4().simple()));
    let copy = |subtitles: &str| {
        let options = [pictures(video.container, false), subtitles, "-map 0:t? -c copy -t 0.1 -f", video.container.format()].join(" ");
        let args: Vec<_> = ["-i".into(), video.path.clone().into()].into_iter().chain(options.split_whitespace().map(Into::into)).collect();
        let copied = ffmpeg.run(&args, 0.1, &trial, job, |_| {});
        let _ = std::fs::remove_file(&trial);
        copied
    };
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
/// The original sound must not come along as a second track: Windows Media Player plays that one, whichever is marked as
/// default, and websites and video editors may do so too.
pub fn write_video(ffmpeg: &Ffmpeg, parts: &Parts, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    let Parts { video, sound, subtitles, burn } = *parts;
    if is_same_file(out, &video.path) {
        return Err("Không ghi đè lên video gốc. Hãy chọn tên khác.".into());
    }
    let subtitle_codec = if video.container == Container::Mkv { "srt" } else { "mov_text" };
    // The original is opened with exactly its own times. Sound and subtitles count from its first picture or sound.
    let mut args = Vec::new();
    // Subtitles are drawn by the time of the picture, so that one has to count from zero then.
    let start = if burn { video.start.min(0.0) } else { video.start };
    for (input, start) in [(&*video.path, start), (sound, start.max(0.0)), (subtitles, start.max(0.0))] {
        args.extend(["-itsoffset".into(), format!("{start:.6}").into(), "-i".into(), input.into()]);
    }
    let kept_subtitles = copyable_subtitles(ffmpeg, video, subtitles.parent().unwrap_or(Path::new("")), job)?;
    let maps = format!("-map 1:a -map 2:s {kept_subtitles} -map 0:t? -map_chapters 0 -c copy -c:a:0 aac -b:a:0 192k");
    // Players start with the tracks marked as default, so only the Vietnamese ones may be.
    let defaults = "-disposition:a:0 default -disposition:s 0 -disposition:s:0 default";
    let languages = "-metadata:s:a:0 language=vie -metadata:s:s:0 language=vie";
    args.extend([pictures(video.container, burn), &maps, defaults, languages].iter().flat_map(|options| options.split_whitespace()).map(Into::into));
    args.extend(["-c:s:0", subtitle_codec, "-metadata:s:a:0", "title=Tiếng Việt", "-metadata:s:s:0", "title=Tiếng Việt"].map(Into::into));
    if burn {
        // The subtitles inside the file would be shown on top of the drawn ones.
        args.extend(["-disposition:s:0", "0"].map(Into::into));
        // A bare name, read from the folder ffmpeg runs in: full paths would need three kinds of quoting here.
        let name = subtitles.file_name().unwrap_or_default().to_string_lossy();
        // Times as fine as in the original. Rounded to the frame rate, some frames would share one moment.
        let encode = "-pix_fmt yuv420p -c:v h264_nvenc -preset p7 -cq 18 -b:v 0 -fps_mode passthrough -enc_time_base:v demux";
        args.extend(["-filter:v:0".into(), format!("subtitles={name}").into()]);
        args.extend(encode.split(' ').map(Into::into));
    }
    args.extend(["-f", video.container.format()].map(Into::into));
    ffmpeg.run_in(subtitles.parent(), &args, video.seconds, out, job, on_share)
}

pub fn is_same_file(a: &Path, b: &Path) -> bool {
    a.canonicalize().is_ok_and(|a| b.canonicalize().is_ok_and(|b| a == b))
}

#[cfg(test)]
#[path = "write_video_tests.rs"]
mod tests;
