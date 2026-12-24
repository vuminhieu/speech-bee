//! Turns what yt-dlp prints into how far a download is.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// yt-dlp is told to begin its lines with these.
pub const START: &str = "@START ";
pub const PROGRESS: &str = "@PROGRESS ";
pub const DONE: &str = "@DONE ";

/// Only a video that is in its place counts as finished.
const ALMOST: f64 = 0.99;

/// What is known of a video once its page is read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Info {
    pub title: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    #[serde(alias = "duration")]
    pub seconds: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub step: DownloadStep,
    pub info: Option<Info>,
    /// Finished fraction of everything behind the link, 0.0..=1.0.
    pub share: f64,
    /// Of this video: picture and sound together.
    pub bytes: u64,
    pub total: Option<u64>,
    /// Bytes in a second.
    pub speed: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStep {
    /// Reading the page of the video.
    Reading,
    Downloading,
    /// Putting picture and sound together.
    Joining,
}

impl Progress {
    pub fn reading() -> Self {
        Self { step: DownloadStep::Reading, info: None, share: 0.0, bytes: 0, total: None, speed: None }
    }
}

/// One line of yt-dlp.
#[derive(Debug)]
pub enum Event {
    Start(Start),
    Part(Part),
    Done(PathBuf),
}

#[derive(Debug)]
pub struct Start {
    info: Info,
    /// Counted from one, for a post with several videos.
    video: usize,
    videos: usize,
    /// Sizes of picture and sound. Empty when both come in one file.
    parts: Vec<Option<u64>>,
}

/// How much of one file is there.
#[derive(Debug, Deserialize)]
pub struct Part {
    status: String,
    downloaded_bytes: Option<u64>,
    total_bytes: Option<u64>,
    total_bytes_estimate: Option<f64>,
    speed: Option<f64>,
    filename: String,
}

impl Event {
    pub fn parse(line: &str) -> Option<Self> {
        if let Some(json) = line.strip_prefix(PROGRESS) {
            return serde_json::from_str(json).ok().map(Self::Part);
        }
        if let Some(json) = line.strip_prefix(DONE) {
            return serde_json::from_str(json).ok().map(Self::Done);
        }
        #[derive(Deserialize)]
        struct Place {
            playlist_index: Option<usize>,
            playlist_count: Option<usize>,
        }
        let mut values = serde_json::Deserializer::from_str(line.strip_prefix(START)?).into_iter::<serde_json::Value>();
        let about = values.next()?.ok()?;
        let place = Place::deserialize(&about).ok()?;
        let parts = values.next().and_then(Result::ok).and_then(|sizes| serde_json::from_value(sizes).ok()).unwrap_or_default();
        Some(Self::Start(Start { info: Info::deserialize(&about).ok()?, video: place.playlist_index.unwrap_or(1), videos: place.playlist_count.unwrap_or(1), parts }))
    }
}

#[derive(Default)]
pub struct Tracker {
    pub files: Vec<PathBuf>,
    now: Option<Start>,
    /// The file being downloaded, and its place in `Start::parts`.
    file: String,
    part: usize,
    /// Size of the files before it.
    before: u64,
}

impl Tracker {
    pub fn take(&mut self, event: Event) -> Option<Progress> {
        match event {
            Event::Start(start) => {
                *self = Self { files: std::mem::take(&mut self.files), now: Some(start), ..Self::default() };
                self.progress(DownloadStep::Downloading, 0, None, None)
            }
            Event::Part(part) => {
                if self.file != part.filename && !self.file.is_empty() {
                    self.before += self.now.as_ref()?.parts.get(self.part).copied().flatten().unwrap_or(0);
                    self.part += 1;
                }
                let total = part.total_bytes.or(part.total_bytes_estimate.map(|bytes| bytes as u64));
                let is_done = part.status == "finished";
                // A file that was there already is only reported with its size.
                let bytes = part.downloaded_bytes.or(total.filter(|_| is_done)).unwrap_or(0);
                self.file = part.filename;
                let is_last = self.part + 1 >= self.now.as_ref()?.parts.len();
                let step = if is_done && is_last { DownloadStep::Joining } else { DownloadStep::Downloading };
                self.progress(step, bytes, total, part.speed)
            }
            Event::Done(file) => {
                self.files.push(file);
                None
            }
        }
    }

    fn progress(&self, step: DownloadStep, bytes: u64, size: Option<u64>, speed: Option<f64>) -> Option<Progress> {
        let start = self.now.as_ref()?;
        let in_file = size.filter(|&size| size > 0).map_or(0.0, |size| bytes as f64 / size as f64);
        // The sum is missing when one of the sizes is.
        let sum: Option<u64> = start.parts.iter().copied().sum();
        let (total, share) = match sum.filter(|&sum| sum > 0) {
            Some(sum) => (Some(sum), (self.before + bytes) as f64 / sum as f64),
            None if start.parts.is_empty() => (size, in_file),
            None => (None, (self.part as f64 + in_file) / start.parts.len() as f64),
        };
        let videos = start.videos.max(1) as f64;
        let share = ((start.video.max(1) - 1) as f64 + share.clamp(0.0, 1.0)) / videos;
        Some(Progress { step, info: Some(start.info.clone()), share: share.clamp(0.0, ALMOST), bytes: self.before + bytes, total, speed })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn follow(lines: &[&str]) -> (Vec<Progress>, Vec<PathBuf>) {
        let mut tracker = Tracker::default();
        let progress = lines.iter().filter_map(|line| Event::parse(line)).filter_map(|event| tracker.take(event)).collect();
        (progress, tracker.files)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn picture_and_sound_make_one_bar() {
        let (progress, files) = follow(&[
            r#"@START {"title": "Phim \uff5c hay", "width": 1920, "height": 1080, "duration": 1492} [800, 200]"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 400, "total_bytes": 800, "speed": 100.5, "filename": "a.f299.mp4"}"#,
            r#"@PROGRESS {"status": "finished", "downloaded_bytes": 800, "total_bytes": 800, "speed": 90, "filename": "a.f299.mp4"}"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 100, "total_bytes": 200, "speed": null, "filename": "a.f140.m4a"}"#,
            r#"@PROGRESS {"status": "finished", "downloaded_bytes": 200, "total_bytes": 200, "filename": "a.f140.m4a"}"#,
            r#"@DONE "D:\\Phim\\a.mp4""#,
        ]);
        let shares: Vec<f64> = progress.iter().map(|p| p.share).collect();
        assert!(shares.iter().zip([0.0, 0.4, 0.8, 0.9, ALMOST]).all(|(a, b)| close(*a, b)), "{shares:?}");
        assert!(progress[1..].iter().all(|p| p.total == Some(1000)) && progress[3].bytes == 900);
        use DownloadStep::*;
        assert_eq!(progress.iter().map(|p| p.step).collect::<Vec<_>>(), [Downloading, Downloading, Downloading, Downloading, Joining]);
        assert_eq!(progress[0].info, Some(Info { title: "Phim ｜ hay".into(), width: Some(1920), height: Some(1080), seconds: Some(1492.0) }));
        assert_eq!(files, [PathBuf::from(r"D:\Phim\a.mp4")]);
    }

    #[test]
    fn a_picture_that_was_there_already_still_counts() {
        let (progress, _) = follow(&[
            r#"@START {"title": "a"} [800, 200]"#,
            r#"@PROGRESS {"status": "finished", "total_bytes": 800, "filename": "a.f299.mp4"}"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 0, "total_bytes": 200, "filename": "a.f140.m4a"}"#,
        ]);
        assert!(close(progress[1].share, 0.8) && close(progress[2].share, 0.8), "{progress:?}");
    }

    #[test]
    fn a_single_file_tells_its_own_size() {
        // The size X names beforehand is several times too large, so it is not asked for.
        let (progress, _) = follow(&[
            r#"@START {"title": "a", "width": 1280, "height": 720, "duration": 2003.968} []"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 50, "total_bytes": 200, "filename": "a.mp4"}"#,
        ]);
        assert!(progress[0].total.is_none() && progress[1].total == Some(200) && close(progress[1].share, 0.25), "{progress:?}");
    }

    #[test]
    fn unknown_sizes_still_move_the_bar_forward() {
        let (progress, _) = follow(&[
            r#"@START {"title": "a"} [null, 200]"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 30, "total_bytes_estimate": 60.7, "filename": "a.f1.mp4"}"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 100, "total_bytes": 200, "filename": "a.f2.m4a"}"#,
        ]);
        assert!(close(progress[1].share, 0.25) && close(progress[2].share, 0.75) && progress[2].total.is_none(), "{progress:?}");
    }

    #[test]
    fn several_videos_of_a_post_share_the_bar() {
        let (progress, files) = follow(&[
            r#"@START {"title": "a", "playlist_index": 1, "playlist_count": 2} []"#,
            r#"@PROGRESS {"status": "finished", "downloaded_bytes": 9, "total_bytes": 9, "filename": "a.mp4"}"#,
            r#"@DONE "a.mp4""#,
            r#"@START {"title": "b", "playlist_index": 2, "playlist_count": 2} []"#,
            r#"@PROGRESS {"status": "downloading", "downloaded_bytes": 1, "total_bytes": 2, "filename": "b.mp4"}"#,
            r#"@DONE "b.mp4""#,
        ]);
        let shares: Vec<f64> = progress.iter().map(|p| p.share).collect();
        assert!(shares.iter().zip([0.0, 0.5, 0.5, 0.75]).all(|(a, b)| close(*a, b)), "{shares:?}");
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn other_output_is_ignored() {
        for line in ["", "[youtube] reading", "@START", "@START NA", "@PROGRESS {", "@DONE NA"] {
            assert!(Event::parse(line).is_none(), "{line}");
        }
    }
}
