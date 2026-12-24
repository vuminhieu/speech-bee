//! Downloads a video with yt-dlp, which runs as a separate process. Deno helps it to read YouTube's pages,
//! and ffmpeg puts picture and sound together.

use super::progress::{Event, Progress, Tracker, DONE, PROGRESS, START};
use crate::{dubbing::job::Job, ffmpeg::Ffmpeg, paths::DataRoot, pinned_tools};
use std::{
    cell::RefCell,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Which of the offered streams to take, the most important first: the sound as it was made and not one of YouTube's
/// automatic translations; Full HD, or the next best below it; the smoother picture; whole files, which come much
/// faster than hundreds of pieces; and what every player and the dubbing screen can read.
const BEST: &str = "lang,res:1080,fps,proto:https,vcodec:h264,acodec:aac";

/// Nothing longer than Full HD on either side, for wide films and upright videos too, and only what the author uploaded:
/// YouTube also offers pictures that its AI made larger. Both unless there is nothing else.
/// The first choice puts picture and sound together, the second one is for sites that only have both in one file.
const FORMATS: &str = "bv*[width<=?1920][height<=?1920][format_note!*=?upscaled]+ba/b[width<=?1920][height<=?1920][format_note!*=?upscaled]/bv*+ba/b";

/// Why a download did not work.
#[derive(Debug)]
pub struct Failure {
    /// For the user.
    pub message: String,
    /// What yt-dlp wrote, for whoever looks into it.
    pub detail: Option<String>,
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self { message, detail: None }
    }
}

pub struct YtDlp {
    root: PathBuf,
    ffmpeg: PathBuf,
}

impl YtDlp {
    pub fn in_root(root: &DataRoot) -> Self {
        Self { root: root.path().to_path_buf(), ffmpeg: Ffmpeg::in_root(root).program("ffmpeg") }
    }

    fn program(&self, name: &str) -> PathBuf {
        self.root.join("engines").join(name).join(name).with_extension(std::env::consts::EXE_EXTENSION)
    }

    /// Names of the tools that `npm run download-video-tools` has not installed yet.
    pub fn missing(&self) -> Vec<String> {
        let mut missing = pinned_tools::missing(include_str!("../../../download-components.json"), &self.root);
        if !self.ffmpeg.is_file() {
            missing.push("Bộ xử lý video ffmpeg".into());
        }
        missing
    }

    fn command(&self) -> Command {
        let mut command = Command::new(self.program("yt-dlp"));
        // Settings for another yt-dlp on this computer are not meant for this one.
        command.args(["--ignore-config", "--encoding", "utf-8"]);
        command
    }

    /// Changes with every update, unlike the pinned version.
    pub fn version(&self) -> Result<String, String> {
        let mut found = String::new();
        let mut command = self.command();
        Job::default().read(command.arg("--version"), |line| Some(line.trim().to_owned()), |line| found = line).map_err(cannot_run)?;
        Ok(found)
    }

    /// Replaces yt-dlp with its newest version when there is one. Not while it is in use.
    pub fn update(&self) -> Result<(), String> {
        let mut command = self.command();
        Job::default().read(command.args(["--update-to", "stable"]), |_| None::<()>, |()| {}).map_err(|e| format!("Không cập nhật được bộ tải: {}", last_error(&e)))
    }

    /// Writes the video at `url` into `folder` and returns the new file, or several when a post has more videos.
    /// What is not finished stays in `parts`, and the next call goes on from there.
    pub fn download(&self, url: &str, folder: &Path, parts: &Path, job: &Job, on_progress: impl Fn(Progress)) -> Result<Vec<PathBuf>, Failure> {
        for needed in [folder, parts] {
            fs::create_dir_all(needed).map_err(|e| format!("Không ghi được vào thư mục {}: {e}", folder.display()))?;
        }
        let with = |prefix: &str, path: &Path| {
            let mut text = OsString::from(prefix);
            text.push(path);
            text
        };
        let mut command = self.command();
        command
            .args(["--quiet", "--no-warnings", "--no-simulate", "--progress", "--newline", "--progress-delta", "0.3"])
            .arg("--progress-template")
            .arg(format!("download:{PROGRESS}%(progress.{{status,downloaded_bytes,total_bytes,total_bytes_estimate,speed,filename}})j"))
            .arg("--print")
            .arg(format!("before_dl:{START}%(.{{title,width,height,duration,playlist_index,playlist_count}})j %(requested_formats.:.filesize)j"))
            .arg("--print")
            .arg(format!("after_move:{DONE}%(filepath)j"))
            .args(["--no-js-runtimes", "--js-runtimes"])
            .arg(with("deno:", &self.program("deno")))
            .arg("--ffmpeg-location")
            .arg(&self.ffmpeg)
            // A video that is still being broadcast has no end.
            .args(["--no-playlist", "--match-filters", "!is_live & !is_upcoming"])
            .args(["-f", FORMATS, "-S", BEST, "--merge-output-format", "mp4"])
            // For videos that only come in pieces.
            .args(["-N", "8"])
            .arg("--paths")
            .arg(with("home:", folder))
            .arg("--paths")
            .arg(with("temp:", parts))
            .args(["--windows-filenames", "--output", "%(title).80s [%(id)s].%(ext)s", "--", url]);

        let tracker = RefCell::new(Tracker::default());
        let read = job.read(&mut command, Event::parse, |event| {
            if let Some(progress) = tracker.borrow_mut().take(event) {
                on_progress(progress);
            }
        });
        read.map_err(|e| if job.is_cancelled() { e.into() } else { Failure { message: explain(&e), detail: Some(e) } })?;
        let files = tracker.into_inner().files;
        if files.is_empty() {
            return Err("Video này đang hoặc sắp phát trực tiếp. Hãy thử lại khi đã phát xong.".to_owned().into());
        }
        // Empty now. The folder around it goes too unless another download uses it.
        let _ = fs::remove_dir_all(parts);
        let _ = parts.parent().map(fs::remove_dir);
        Ok(files)
    }
}

fn cannot_run(e: String) -> String {
    format!("Không chạy được bộ tải: {e}")
}

/// yt-dlp puts "ERROR:" and where it happened before the message, and warnings before that.
fn last_error(output: &str) -> &str {
    output.rsplit("ERROR: ").next().unwrap_or(output).trim()
}

/// Says in the user's words what went wrong and what helps.
fn explain(output: &str) -> String {
    const KNOWN: [(&[&str], &str); 9] = [
        (&["No video could be found in this tweet"], "Bài viết này không có video, đã bị xóa, hoặc phải đăng nhập mới xem được."),
        (&["Private video", "members-only", "Join this channel"], "Video này để riêng tư hoặc chỉ dành cho hội viên."),
        (&["confirm your age", "NSFW", "requires authentication", "age-restricted"], "Video này phải đăng nhập mới xem được. Speech Bee chưa hỗ trợ đăng nhập."),
        (&["not a bot", "HTTP Error 429"], "Trang web đang tạm chặn vì tải nhiều. Hãy đợi một lúc rồi thử lại."),
        (&["Premieres in", "live event will begin", "live stream recording is not available"], "Video này chưa phát xong hoặc không có bản ghi lại."),
        (&["This video is unavailable", "Video unavailable", "not available in your country", "has been removed"], "Video này không còn nữa hoặc không xem được từ Việt Nam."),
        (&["No space left", "Errno 28"], "Ổ đĩa đã đầy. Hãy dọn bớt hoặc đổi thư mục lưu, rồi thử lại."),
        (
            &["getaddrinfo", "Failed to resolve", "timed out", "Connection", "Unable to connect", "Network is unreachable", "SSL"],
            "Không kết nối được. Hãy kiểm tra mạng rồi thử lại, phần đã tải vẫn được giữ.",
        ),
        (
            &["HTTP Error 403", "Requested format is not available", "Unable to extract", "please report this issue"],
            "Bộ tải có thể đã cũ so với trang web. Hãy bấm Cập nhật bộ tải rồi thử lại.",
        ),
    ];
    let known = KNOWN.iter().find(|(signs, _)| signs.iter().any(|sign| output.contains(sign)));
    known.map_or_else(|| format!("Không tải được: {}", last_error(output)), |(_, meaning)| (*meaning).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn errors_are_explained() {
        for (output, meaning) in [
            ("ERROR: [twitter] 20: No video could be found in this tweet", "không có video"),
            ("ERROR: [youtube] aaaaaaaaaaa: This video is unavailable", "không còn nữa"),
            ("ERROR: [youtube] a: Sign in to confirm you’re not a bot. Use --cookies", "tạm chặn"),
            ("ERROR: [youtube] a: Sign in to confirm your age. This video may be inappropriate", "đăng nhập"),
            ("WARNING: Unknown codec … ERROR: unable to download video data: HTTP Error 403: Forbidden", "Cập nhật bộ tải"),
            ("ERROR: [youtube] a: Unable to download webpage: [Errno 11001] getaddrinfo failed", "kiểm tra mạng"),
        ] {
            assert!(explain(output).contains(meaning), "{output}: {}", explain(output));
        }
        assert_eq!(explain("WARNING: one … ERROR: [x] 1: Something new"), "Không tải được: [x] 1: Something new");
    }

    #[test]
    fn missing_tools_are_named() {
        let missing = YtDlp::in_root(&DataRoot::at(Path::new("nowhere"))).missing();
        assert!(missing.len() == 3 && missing.iter().any(|name| name.contains("yt-dlp")), "{missing:?}");
    }

    /// Which of these pictures, written as "width x height codec note", yt-dlp takes. There is one sound.
    fn chosen(pictures: &[&str]) -> String {
        let root = DataRoot::at(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
        let mut formats = vec![serde_json::json!({ "format_id": "sound", "url": "https://example.com/s", "ext": "m4a", "vcodec": "none", "acodec": "mp4a.40.2" })];
        formats.extend(pictures.iter().map(|picture| {
            let (size, about) = picture.split_once(' ').unwrap();
            let (codec, note) = about.split_once(' ').map_or((about, None), |(codec, note)| (codec, Some(note)));
            let (width, height) = size.split_once('x').unwrap();
            let number = |text: &str| text.parse::<u32>().unwrap();
            serde_json::json!({ "format_id": size, "url": "https://example.com/v", "ext": "mp4", "vcodec": codec, "acodec": "none", "width": number(width), "height": number(height), "format_note": note })
        }));
        let info = serde_json::json!({ "id": "a", "title": "a", "extractor": "a", "extractor_key": "A", "webpage_url": "https://example.com", "formats": formats });
        let file = std::env::temp_dir().join(format!("speech-bee-{}.json", uuid::Uuid::new_v4()));
        fs::write(&file, info.to_string()).unwrap();
        let mut command = YtDlp::in_root(&root).command();
        command.args(["--quiet", "--simulate", "-f", FORMATS, "-S", BEST, "--print", "%(width)sx%(height)s %(vcodec)s", "--load-info-json"]).arg(&file);
        let mut found = String::new();
        Job::default().read(&mut command, |line| Some(line.trim().to_owned()), |line| found = line).unwrap();
        fs::remove_file(file).unwrap();
        found
    }

    #[test]
    #[ignore = "needs the tools"]
    fn the_best_picture_up_to_full_hd_is_taken() {
        for (offered, best) in [
            (&["3840x2160 av01", "1920x1080 av01", "1920x1080 avc1", "1280x720 avc1"][..], "1920x1080 avc1"),
            (&["640x360 avc1", "1280x720 avc1"], "1280x720 avc1"),
            (&["2160x3840 av01", "1080x1920 avc1", "720x1280 avc1"], "1080x1920 avc1"),
            (&["3840x1600 av01", "2560x1066 vp9", "1920x800 avc1", "1280x534 avc1"], "1920x800 avc1"),
            // What the author uploaded, not what an AI made of it.
            (&["1920x1080 vp9 1080p, AI-upscaled", "1280x720 avc1 720p", "854x480 avc1 480p"], "1280x720 avc1"),
            // Better too large than nothing.
            (&["3840x2160 av01"], "3840x2160 av01"),
        ] {
            assert_eq!(chosen(offered), best, "{offered:?}");
        }
    }

    /// Downloads the links in `SPEECH_BEE_LINKS`, separated by spaces, all at the same time.
    /// Each one is stopped once on the way.
    #[test]
    #[ignore = "needs the tools and the internet"]
    fn real_links() {
        let links = std::env::var("SPEECH_BEE_LINKS").expect("set SPEECH_BEE_LINKS");
        let root = DataRoot::at(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
        let folder = std::env::temp_dir().join(format!("speech-bee-{} tải", uuid::Uuid::new_v4()));
        let tools = YtDlp::in_root(&root);
        println!("yt-dlp {}", tools.version().unwrap());
        std::thread::scope(|scope| {
            for text in links.split_whitespace() {
                let link = super::super::link::Link::parse(text).unwrap();
                let (tools, folder) = (&tools, &folder);
                scope.spawn(move || {
                    let parts = folder.join(".dang-tai").join(&link.id);
                    let job = Job::default();
                    let got = std::cell::Cell::new(0);
                    let stopped = tools.download(&link.url, folder, &parts, &job, |p| {
                        if p.share > 0.4 {
                            got.set(p.bytes);
                            job.cancel();
                        }
                    });
                    assert!(job.is_cancelled() && stopped.is_err() && parts.is_dir(), "{stopped:?}");

                    let (start, first, last) = (Instant::now(), RefCell::new(None), RefCell::new(None));
                    let files = tools
                        .download(&link.url, folder, &parts, &Job::default(), |p| {
                            if p.bytes > 0 {
                                first.borrow_mut().get_or_insert(p.bytes);
                            }
                            if let Some(before) = last.replace(Some(p.clone())) {
                                assert!(p.share >= before.share, "{} after {}", p.share, before.share);
                            }
                        })
                        .unwrap();
                    let last = last.into_inner().unwrap();
                    println!("{text}\n  {:?}\n  stopped at {}, went on at {:?}, {} of {:?} bytes in {:?}", last.info, got.get(), first.borrow(), last.bytes, last.total, start.elapsed());
                    assert!(first.borrow().unwrap() >= got.get() / 2, "started again");
                    for file in files {
                        println!("  {} {}", fs::metadata(&file).unwrap().len(), file.display());
                    }
                });
            }
        });
        let left: Vec<_> = fs::read_dir(&folder).unwrap().flatten().map(|entry| entry.path()).collect();
        assert!(left.iter().all(|path| path.is_file()), "{left:?}");
        if std::env::var_os("SPEECH_BEE_KEEP").is_none() {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}
