//! Subtitles the user already has. In the language of the video they take the place of listening, in Vietnamese also
//! that of the translation.

use super::{
    project::{Language, Line},
    sentences::{sentences, Word},
    subtitles::Cue,
};
use encoding_rs::{Encoding, GB18030, WINDOWS_1258};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Deserialize)]
pub struct SubtitleFile {
    /// `None` looks for one beside the video, and listens when there is none.
    pub path: Option<PathBuf>,
    /// Otherwise it is in the language of the video.
    pub vietnamese: bool,
}

/// Seconds between two parts of one sentence.
const CLOSE: f64 = 0.35;
/// Characters a line may get when its parts are joined.
const LONGEST: usize = 160;

impl SubtitleFile {
    /// The file to use for this video.
    pub fn find(&self, video: &Path, language: Language) -> Option<PathBuf> {
        if self.path.is_some() {
            return self.path.clone();
        }
        let marks: &[&str] = match (self.vietnamese, language) {
            (true, _) => &["vi", "vie"],
            (false, Language::English) => &["en", "eng"],
            (false, Language::Chinese) => &["zh", "chi", "zho", "chs", "cht", "zh-Hans", "zh-Hant", "zh-CN", "zh-TW"],
        };
        let names = marks.iter().map(|mark| format!("{mark}.")).chain([String::new()]);
        names.flat_map(|mark| ["srt", "vtt"].map(|kind| video.with_extension(format!("{mark}{kind}")))).find(|path| path.is_file())
    }

    /// Fails when it cannot belong to a video of this length.
    pub fn read(&self, path: &Path, language: Language, video_seconds: f64) -> Result<Vec<Line>, String> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let bytes = fs::read(path).map_err(|e| format!("Không mở được tệp phụ đề {name}: {e}"))?;
        let mut cues = parse(&decode(&bytes, !self.vietnamese && language == Language::Chinese));
        let Some(last) = cues.last() else { return Err(format!("Không đọc được câu nào trong tệp phụ đề {name}. Hãy dùng tệp SRT hoặc VTT.")) };
        if last.start > video_seconds {
            return Err(format!("Tệp phụ đề {name} dài hơn video, nên có lẽ là của video khác."));
        }
        cues.iter_mut().for_each(|cue| cue.end = cue.end.min(video_seconds));
        cues.retain(|cue| cue.end > cue.start);
        Ok(if self.vietnamese { vietnamese_lines(cues) } else { sentences(&words(&cues, language)) })
    }
}

fn decode(bytes: &[u8], chinese: bool) -> String {
    match (Encoding::for_bom(bytes), std::str::from_utf8(bytes)) {
        (Some((encoding, _)), _) => encoding.decode(bytes).0.into_owned(),
        (None, Ok(text)) => text.to_owned(),
        (None, Err(_)) => if chinese { GB18030 } else { WINDOWS_1258 }.decode(bytes).0.into_owned(),
    }
}

/// SRT and VTT differ in little that matters here: numbers, headers and notes have no times.
fn parse(text: &str) -> Vec<Cue> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut cues: Vec<Cue> = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((start, end)) = times(line) else { continue };
        let mut said = Vec::new();
        while let Some(line) = lines.next_if(|line| !line.trim().is_empty() && times(line).is_none()) {
            said.push(line);
        }
        // Without an empty line in between, the number of the next one was taken for text.
        if lines.peek().is_some_and(|line| times(line).is_some()) && said.last().is_some_and(|last| last.trim().parse::<u32>().is_ok()) {
            said.pop();
        }
        let text = plain(&said.join(" "));
        if !text.is_empty() && end > start {
            cues.push(Cue { start, end, text });
        }
    }
    cues.sort_by(|a, b| a.start.total_cmp(&b.start));
    // Translated and original text are sometimes two entries of the same time.
    cues.dedup_by(|next, kept| next.text == kept.text && next.start < kept.end);
    cues
}

/// `00:01:02,500 --> 00:01:04,000`, with settings behind it in VTT, where hours can be missing.
fn times(line: &str) -> Option<(f64, f64)> {
    let (start, rest) = line.split_once("-->")?;
    Some((seconds(start.trim())?, seconds(rest.split_whitespace().next()?)?))
}

fn seconds(time: &str) -> Option<f64> {
    let time = time.replace(',', ".");
    let parts: Vec<f64> = time.split(':').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    // "inf" and "nan" are numbers to Rust, but could not be saved.
    let is_time = (2..=3).contains(&parts.len()) && parts.iter().all(|part| part.is_finite() && *part >= 0.0);
    is_time.then(|| parts.iter().fold(0.0, |sum, part| sum * 60.0 + part))
}

/// Without marks for italics, colours and places.
fn plain(text: &str) -> String {
    let mut plain = String::new();
    let mut inside = None;
    for c in text.chars() {
        match (inside, c) {
            (None, '<') => inside = Some('>'),
            (None, '{') => inside = Some('}'),
            (Some(end), c) if c == end => inside = None,
            (None, c) => plain.push(c),
            _ => {}
        }
    }
    let plain = plain.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ");
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Sentences often run over several entries. Each word gets its share of the time, so that they can be put together like
/// what is heard.
fn words(cues: &[Cue], language: Language) -> Vec<Word> {
    let split = |text: &str| -> Vec<String> {
        match language {
            Language::English => text.split_whitespace().map(str::to_owned).collect(),
            Language::Chinese => text.chars().filter(|c| !c.is_whitespace()).map(String::from).collect(),
        }
    };
    let mut words = Vec::new();
    for cue in cues {
        let parts = split(&cue.text);
        let step = (cue.end - cue.start) / parts.len() as f64;
        words.extend(parts.into_iter().enumerate().map(|(i, text)| Word { text, start: cue.start + step * i as f64, end: cue.start + step * (i + 1) as f64 }));
    }
    words
}

/// Kept as they are, but for sentences that were only cut to fit the screen.
fn vietnamese_lines(cues: Vec<Cue>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for cue in cues {
        let goes_on = cue.text.starts_with(char::is_lowercase);
        match lines.last_mut() {
            Some(line)
                if goes_on
                    && !line.vi.ends_with(['.', '?', '!', '…', '"', '”'])
                    && cue.start - line.end < CLOSE
                    && line.vi.chars().count() + cue.text.chars().count() < LONGEST =>
            {
                line.vi = format!("{} {}", line.vi, cue.text);
                line.end = cue.end;
            }
            _ => lines.push(Line { vi: cue.text, ..Line::new(cue.start, cue.end, String::new()) }),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_found_however_the_file_was_written() {
        let srt = "\u{feff}1\r\n00:00:01,500 --> 00:00:03,000\r\n<i>Chào</i> {\\an8}anh.\r\nĐi đâu đấy?\r\n\r\n2\r\n00:01:00,000 --> 00:01:02,000\r\nVề &amp; ngủ\r\n3\r\n00:01:03,000 --> 00:01:04,000\r\n2026\r\n";
        let cues = parse(&decode(srt.as_bytes(), false));
        let texts: Vec<_> = cues.iter().map(|cue| (cue.start, cue.text.as_str())).collect();
        assert_eq!(texts, [(1.5, "Chào anh. Đi đâu đấy?"), (60.0, "Về & ngủ"), (63.0, "2026")]);
        let vtt = "WEBVTT\n\nNOTE x\n\n00:05.000 --> 00:06.250 align:start\nHello\n";
        assert_eq!(parse(vtt), [Cue { start: 5.0, end: 6.25, text: "Hello".into() }]);
        assert!(parse("no subtitles\n1\n").is_empty() && parse("00:01 --> 00:inf\nx\n\n00:-1 --> 00:02\ny\n").is_empty());
    }

    #[test]
    fn old_encodings_are_read() {
        let (bytes, ..) = GB18030.encode("1\n00:00:01,000 --> 00:00:02,000\n你好\n");
        assert_eq!(parse(&decode(&bytes, true))[0].text, "你好");
    }

    #[test]
    fn a_sentence_over_two_entries_becomes_one_line() {
        let cue = |start: f64, end: f64, text: &str| Cue { start, end, text: text.into() };
        let english = sentences(&words(&[cue(1.0, 3.0, "I never thought"), cue(3.1, 5.0, "you would come. Really?"), cue(9.0, 10.0, "Yes, I did it.")], Language::English));
        let texts: Vec<_> = english.iter().map(|line| line.en.as_str()).collect();
        assert_eq!(texts, ["I never thought you would come. Really?", "Yes, I did it."]);
        assert!(english[0].start == 1.0 && english[1].start == 9.0);
        let chinese = sentences(&words(&[cue(1.0, 3.0, "你去哪里？我"), cue(3.0, 5.0, "不知道他在哪。")], Language::Chinese));
        assert_eq!(chinese.iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["你去哪里？", "我不知道他在哪。"]);
        let vietnamese = vietnamese_lines(vec![cue(1.0, 2.0, "Tôi không ngờ"), cue(2.1, 3.0, "anh lại đến."), cue(3.1, 4.0, "Thật à?"), cue(8.0, 9.0, "ừ")]);
        assert_eq!(vietnamese.iter().map(|line| line.vi.as_str()).collect::<Vec<_>>(), ["Tôi không ngờ anh lại đến.", "Thật à?", "ừ"]);
        assert!(vietnamese[0].end == 3.0 && vietnamese[0].en.is_empty() && !vietnamese[0].needs_translation());
    }

    #[test]
    fn the_file_beside_the_video_is_found_and_checked() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&folder).unwrap();
        let video = folder.join("Tập 1.mp4");
        let beside = |vietnamese| SubtitleFile { path: None, vietnamese }.find(&video, Language::Chinese);
        assert!(beside(true).is_none());
        fs::write(folder.join("Tập 1.srt"), "1\n00:10:00,000 --> 00:10:01,000\nXa quá\n").unwrap();
        assert_eq!(beside(false), beside(true));
        fs::write(folder.join("Tập 1.vi.srt"), "x").unwrap();
        assert!(beside(true).unwrap().ends_with("Tập 1.vi.srt") && beside(false).unwrap().ends_with("Tập 1.srt"));
        let read = |name: &str| SubtitleFile { path: None, vietnamese: true }.read(&folder.join(name), Language::Chinese, 60.0).unwrap_err();
        assert!(read("Tập 1.srt").contains("dài hơn video") && read("Tập 1.vi.srt").contains("Không đọc được câu nào"));
        fs::remove_dir_all(folder).unwrap();
    }
}
