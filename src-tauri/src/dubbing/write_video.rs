//! Writes the finished video. The picture is copied, never encoded again.

use super::{
    cover_times::switches,
    job::Job,
    look::Look,
    video_encoder::{choose, Choice, Encoder},
};
use crate::{
    app_log,
    ffmpeg::{Container, Ffmpeg, Video},
};
use std::{ffi::OsString, path::{Path, PathBuf}};

pub struct Parts<'a> {
    pub video: &'a Video,
    /// The finished sound, as WAV. Without one the original sound stays as it is.
    pub sound: Option<&'a Path>,
    /// Vietnamese subtitles, as SRT.
    pub subtitles: Option<&'a Path>,
    /// Draws the subtitles into the picture. Only then the picture is encoded again.
    pub burn: bool,
    /// How they look then.
    pub look: Look,
    /// From when until when something is covered then. `None` for all the time.
    pub covered: Option<&'a [(f64, f64)]>,
    /// For files that are removed again.
    pub folder: &'a Path,
}

/// The subtitles of the original, which some films have in a form that MP4 cannot hold.
const ORIGINAL_SUBTITLES: &str = "-map 0:s?";
const ORIGINAL_SOUND: &str = "-map 0:a?";
/// Says when something is covered, while the video is written.
const SWITCHES: &str = "cover-times.txt";

fn pictures(container: Container, burn: bool) -> &'static str {
    // Matroska would turn a cover image into a second film, so there only real films are taken over.
    if burn || container == Container::Mkv { "-map 0:V" } else { "-map 0:v" }
}

/// Writes the first moment of a video again as it is, with `tracks` besides the picture.
fn try_copy(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job, tracks: &str) -> Result<(), String> {
    let trial = folder.join(format!("trial-{}", uuid::Uuid::new_v4().simple()));
    let options = [pictures(video.container, false), tracks, "-map 0:t? -c copy -t 0.1 -f", video.container.format()].join(" ");
    let args: Vec<_> = ["-i".into(), long_path(&video.path).into()].into_iter().chain(options.split_whitespace().map(Into::into)).collect();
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

/// Turns HDR colours into the ones every screen and website shows. White letters would otherwise be as bright as HDR
/// allows, and the picture would lose the fine steps HDR needs: the encoder below only writes 8 bits.
/// `gamut_mode` and `tonemapping` keep red from turning orange, which the ones ffmpeg chooses itself do. The last two
/// options keep pictures with very bright spots from becoming much too dark.
const TO_USUAL_COLOURS: &str =
    "libplacebo=colorspace=bt709:color_primaries=bt709:color_trc=bt709:range=tv:format=yuv420p:gamut_mode=relative:tonemapping=bt.2390:peak_detect=0:tonemapping_param=0.5";

fn usual_colours(video: &Video) -> Option<String> {
    video.is_hdr.then(|| TO_USUAL_COLOURS.to_owned())
}

/// Writes the frame at `seconds` as a JPEG, looking like the finished video would with `text` as a subtitle.
pub fn draw_sample(ffmpeg: &Ffmpeg, video: &Video, look: &Look, seconds: f64, text: &str, out: &Path) -> Result<(), String> {
    let folder = std::env::temp_dir();
    let name = format!("speech-bee-{}.srt", uuid::Uuid::new_v4().simple());
    let subtitles = folder.join(&name);
    let cue = super::subtitles::to_srt(&[super::subtitles::Cue { start: 0.0, end: 10.0, text: text.to_owned() }]);
    std::fs::write(&subtitles, cue).map_err(|e| format!("Không ghi được {}: {e}", subtitles.display()))?;
    let filters: Vec<_> = usual_colours(video).into_iter().chain(look.filters(&name, None)).chain(["scale=960:-2".to_owned()]).collect();
    let mut args: Vec<OsString> = vec!["-ss".into(), format!("{:.2}", seconds.clamp(0.0, (video.seconds - 0.5).max(0.0))).into(), "-i".into(), video.path.clone().into()];
    args.extend(["-map".into(), "0:V:0".into(), "-frames:v".into(), "1".into(), "-filter:v:0".into(), filters.join(",").into()]);
    args.extend("-c:v mjpeg -q:v 3 -f mjpeg".split(' ').map(Into::into));
    let drawn = ffmpeg.run_in(Some(&folder), &args, 1.0, out, &Job::default(), |_| {});
    let _ = std::fs::remove_file(&subtitles);
    drawn
}

/// Options that encode the picture again, after `filters`.
fn encode(video: &Video, encoder: Encoder, filters: Vec<String>) -> Vec<OsString> {
    let filters: Vec<_> = usual_colours(video).into_iter().chain(filters).collect();
    let mut args = Vec::new();
    if !filters.is_empty() {
        args.extend(["-filter:v:0".into(), filters.join(",").into()]);
    }
    // Times as fine as in the original. Rounded to the frame rate, some frames would share one moment.
    args.extend(
        ["-pix_fmt", "yuv420p"]
            .into_iter()
            .chain(encoder.args().iter().copied())
            .chain(["-fps_mode", "passthrough", "-enc_time_base:v", "demux"])
            .map(Into::into),
    );
    if video.is_hdr {
        args.extend("-colorspace bt709 -color_primaries bt709 -color_trc bt709".split(' ').map(Into::into));
    }
    args
}

/// Encodes one frame with `encoder` to verify it works on this video and computer.
fn try_draw(ffmpeg: &Ffmpeg, video: &Video, encoder: Encoder, folder: &Path, job: &Job) -> Result<(), String> {
    let trial = folder.join(format!("trial-{}", uuid::Uuid::new_v4().simple()));
    let mut args = vec!["-i".into(), long_path(&video.path).into()];
    args.extend("-map 0:V:0 -frames:v 1".split(' ').map(Into::into));
    args.extend(encode(video, encoder, Vec::new()));
    args.extend(["-f", video.container.format()].map(Into::into));
    let drawn = ffmpeg.run(&args, 0.1, &trial, job, |_| {});
    let _ = std::fs::remove_file(&trial);
    drawn
}

fn choose_encoder(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job) -> Result<Choice, String> {
    choose(job, |encoder| try_draw(ffmpeg, video, encoder, folder, job))
}

fn note_fallback(choice: &Choice) {
    if choice.encoder == Encoder::X264 {
        let reason = choice.skipped.iter().map(|(encoder, error)| format!("{}: {error}", encoder.name())).collect::<Vec<_>>().join("; ");
        let message = if reason.is_empty() {
            format!("using {}", choice.encoder.name())
        } else {
            format!("using {} ({reason})", choice.encoder.name())
        };
        app_log::note("encoder", &message);
    }
}

/// Notices that subtitles cannot be drawn on this computer before hours of work go into the video: encodes one frame.
pub fn check_drawing(ffmpeg: &Ffmpeg, video: &Video, folder: &Path, job: &Job) -> Result<Encoder, String> {
    choose_encoder(ffmpeg, video, folder, job).map(|choice| choice.encoder)
}

/// Replaces the sound with the Vietnamese one, which already has the original in it, and adds the Vietnamese subtitles
/// in front of those of the original. Sound that is shorter or longer than the picture changes nothing about the picture.
///
/// Beside the Vietnamese sound, the original one must not come along as a second track: Windows Media Player plays that one, whichever is marked as
/// default, and websites and video editors may do so too.
#[cfg(test)]
pub fn write_video(ffmpeg: &Ffmpeg, parts: &Parts, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    write_video_with(ffmpeg, parts, None, out, job, on_share)
}

#[cfg(test)]
pub(super) fn write_video_with(
    ffmpeg: &Ffmpeg,
    parts: &Parts,
    encoder: Option<Encoder>,
    out: &Path,
    job: &Job,
    on_share: impl Fn(f64),
) -> Result<(), String> {
    let part = crate::ffmpeg::unique_part_path(out);
    write_video_to(ffmpeg, parts, encoder, out, &part, job, on_share, |part| {
        std::fs::rename(long_path(part), long_path(out))
            .map(|()| out.to_path_buf())
            .map_err(|e| format!("Không ghi được {}: {e}", out.display()))
    })
    .map(drop)
}

pub(super) fn write_video_to(
    ffmpeg: &Ffmpeg,
    parts: &Parts,
    encoder: Option<Encoder>,
    out: &Path,
    part: &Path,
    job: &Job,
    on_share: impl Fn(f64),
    finish: impl FnOnce(&Path) -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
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
    let video_in = long_path(&video.path);
    let inputs = [Some((video_in.as_path(), start)), sound.map(|sound| (sound, start.max(0.0))), subtitles.map(|subtitles| (subtitles, start.max(0.0)))];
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
        let encoder = match encoder {
            Some(encoder) => encoder,
            None => {
                let choice = choose_encoder(ffmpeg, video, folder, job)?;
                note_fallback(&choice);
                choice.encoder
            }
        };
        // A bare name, read from the folder ffmpeg runs in: full paths would need three kinds of quoting here.
        let name = subtitles.file_name().unwrap_or_default().to_string_lossy();
        let switched = match parts.look.cover.zip(parts.covered) {
            Some((cover, times)) => {
                std::fs::write(folder.join(SWITCHES), switches(times, cover.switched())).map_err(|e| format!("Không ghi được vào {}: {e}", folder.display()))?;
                Some(SWITCHES)
            }
            None => None,
        };
        args.extend(encode(video, encoder, parts.look.filters(&name, switched)));
    }
    args.extend(["-f", video.container.format()].map(Into::into));
    let written = ffmpeg.run_to_part(Some(folder), &args, video.seconds, part, job, on_share, finish);
    let _ = std::fs::remove_file(folder.join(SWITCHES));
    written
}

/// Converts an absolute Windows path to extended-length (`\\?\` or `\\?\UNC\`) form so Win32 APIs and ffmpeg
/// work reliably past the 260-character legacy MAX_PATH limit.
#[cfg(windows)]
pub(crate) fn long_path(path: &Path) -> PathBuf {
    use std::path::{Component, Prefix};

    let raw = path.as_os_str().to_string_lossy();
    if raw.starts_with(r"\\?\") || raw.starts_with(r"\\.\") {
        return path.to_path_buf();
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(path),
            Err(_) => return path.to_path_buf(),
        }
    };
    let mut prefix_part: Option<String> = None;
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for component in abs.components() {
        match component {
            Component::Prefix(p) => match p.kind() {
                Prefix::Verbatim(_) | Prefix::VerbatimUNC(..) | Prefix::VerbatimDisk(_) | Prefix::DeviceNS(_) => {
                    return abs;
                }
                Prefix::UNC(server, share) => {
                    prefix_part = Some(format!(r"\\?\UNC\{}\{}", server.to_string_lossy(), share.to_string_lossy()));
                }
                Prefix::Disk(letter) => {
                    prefix_part = Some(format!(r"\\?\{}:", letter as char));
                }
            },
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(seg) => parts.push(seg.to_os_string()),
        }
    }
    let Some(mut out) = prefix_part else {
        return abs;
    };
    if parts.is_empty() {
        out.push('\\');
        return PathBuf::from(out);
    }
    for seg in parts {
        out.push('\\');
        out.push_str(&seg.to_string_lossy());
    }
    PathBuf::from(out)
}

#[cfg(not(windows))]
pub(crate) fn long_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}

#[cfg(windows)]
pub(crate) fn windows_wide_path(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    long_path(path).as_os_str().encode_wide().chain(Some(0)).collect()
}

pub fn is_same_file(a: &Path, b: &Path) -> bool {
    if long_path(a).canonicalize().is_ok_and(|a| long_path(b).canonicalize().is_ok_and(|b| a == b)) {
        return true;
    }
    same_file_id(a, b)
}

#[cfg(windows)]
fn same_file_id(a: &Path, b: &Path) -> bool {
    file_id(a).zip(file_id(b)).is_some_and(|(a, b)| a == b)
}

#[cfg(windows)]
pub(crate) fn file_id(path: &Path) -> Option<(u32, u32, u32)> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let wide = windows_wide_path(path);
    // Metadata-only access (0) succeeds even when another program holds the file open exclusively.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }
    .ok()?;
    if handle == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    let ok = unsafe { GetFileInformationByHandle(handle, &mut info) }.is_ok();
    unsafe {
        let _ = CloseHandle(handle);
    }
    if !ok {
        return None;
    }
    // Some virtual or network filesystems return a zero file index for every file; treat that as unknown.
    file_id_from_parts(info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow)
}

#[cfg(windows)]
pub(crate) fn file_id_from_parts(volume: u32, high: u32, low: u32) -> Option<(u32, u32, u32)> {
    if high == 0 && low == 0 {
        return None;
    }
    Some((volume, high, low))
}

#[cfg(not(windows))]
fn same_file_id(_: &Path, _: &Path) -> bool {
    false
}

#[cfg(test)]
#[path = "write_video_tests.rs"]
mod tests;
