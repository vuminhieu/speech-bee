//! Subtitles the user already has. In the language of the video they take the place of listening, in Vietnamese also
//! that of the translation.

use super::{
    han::{has_cjk, has_han, is_kana, pieces},
    project::{Language, Line},
    screen_rows::Shown,
    sentences::{sentences, Word},
    subtitles::Cue,
};
use encoding_rs::{Encoding, GB18030, SHIFT_JIS, WINDOWS_1258};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleFile {
    /// `None` looks for one beside the video, and listens when there is none.
    pub path: Option<PathBuf>,
    /// Otherwise it is in the language of the video.
    pub vietnamese: bool,
    /// It is no file: the video itself has them, in its own language. They are taken out when the work begins.
    #[serde(default)]
    pub in_video: bool,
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
        let marks: &[&str] = if self.vietnamese { &["vi", "vie"] } else { marks(language) };
        let names = marks.iter().map(|mark| format!("{mark}.")).chain([String::new()]);
        names.flat_map(|mark| ["srt", "vtt"].map(|kind| video.with_extension(format!("{mark}{kind}")))).find(|path| path.is_file())
    }

    /// Fails when it cannot belong to a video of this length.
    pub fn read(&self, path: &Path, language: Language, video_seconds: f64) -> Result<Vec<Line>, String> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let bytes = fs::read(path).map_err(|e| format!("Không mở được tệp phụ đề {name}: {e}"))?;
        let mut cues = parse(&decode(&bytes, Some(language).filter(|_| !self.vietnamese)));
        let Some(last) = cues.last() else { return Err(format!("Không đọc được câu nào trong tệp phụ đề {name}. Hãy dùng tệp SRT hoặc VTT.")) };
        if last.start > video_seconds {
            return Err(format!("Tệp phụ đề {name} dài hơn video, nên có lẽ là của video khác."));
        }
        cues.iter_mut().for_each(|cue| cue.end = cue.end.min(video_seconds));
        cues.retain(|cue| cue.end > cue.start);
        Ok(if self.vietnamese { vietnamese_lines(cues) } else { original_lines(&cues, language) })
    }
}

/// How files and tracks tell their language.
pub fn marks(language: Language) -> &'static [&'static str] {
    match language {
        Language::English => &["en", "eng"],
        Language::Chinese => &["zh", "chi", "zho", "chs", "cht", "zh-Hans", "zh-Hant", "zh-CN", "zh-TW"],
        Language::Japanese => &["ja", "jpn", "jp"],
    }
}

/// Subtitles that were taken out of a video, as an SRT file.
pub fn read_srt(text: &str, language: Language) -> Vec<Line> {
    original_lines(&parse(text), language)
}

/// Whether they are in this language, for tracks that do not say.
pub fn is_in(text: &str, language: Language) -> bool {
    let cues = parse(text);
    let chinese = cues.iter().filter(|cue| has_han(&cue.text)).count() * 2 > cues.len();
    // Japanese also has Chinese characters, and single lines without anything else, but Chinese has no kana.
    let has_kana = cues.iter().filter(|cue| cue.text.contains(is_kana)).count() * 5 > cues.len();
    match language {
        Language::Chinese => chinese && !has_kana,
        Language::Japanese => has_kana && cues.iter().filter(|cue| has_cjk(&cue.text)).count() * 2 > cues.len(),
        Language::English => !chinese && !has_kana && !is_vietnamese(&cues) && cues.iter().any(|cue| cue.text.contains(|c: char| c.is_ascii_alphabetic())),
    }
}

/// Subtitles that were read in the picture.
pub fn from_screen(shown: Vec<Shown>, language: Language) -> Vec<Line> {
    original_lines(&only_said(shown.into_iter().map(|line| (line.from, line.until, vec![line.text])).collect()), language)
}

/// Chinese and Japanese subtitles often omit periods while still using `?`, `!`, or `…`, so only declarative stops or
/// commas count as evidence that the track is punctuated. Without them, nobody can tell where a sentence ends or another
/// person speaks, and each entry stays a line of its own.
fn original_lines(cues: &[Cue], language: Language) -> Vec<Line> {
    let stops: &[char] = match language {
        Language::English => &['.', '?', '!', '…', '。', '？', '！', ',', '，'],
        Language::Chinese | Language::Japanese => &['。', '.', '，', ','],
    };
    let ended = cues.iter().filter(|cue| cue.text.trim_end_matches(['"', '”', '」', ')', '）']).ends_with(stops)).count();
    if ended * 5 < cues.len() {
        cues.iter().map(|cue| Line::new(cue.start, cue.end, cue.text.clone())).collect()
    } else {
        sentences(&words(cues, language))
    }
}

/// `language` is unknown for files that may be Vietnamese.
fn decode(bytes: &[u8], language: Option<Language>) -> String {
    match (Encoding::for_bom(bytes), std::str::from_utf8(bytes)) {
        (Some((encoding, _)), _) => encoding.decode(bytes).0.into_owned(),
        (None, Ok(text)) => text.to_owned(),
        (None, Err(_)) => {
            let usual = match language {
                Some(Language::Chinese) => GB18030,
                Some(Language::Japanese) => SHIFT_JIS,
                Some(Language::English) | None => WINDOWS_1258,
            };
            usual.decode(bytes).0.into_owned()
        }
    }
}

/// SRT and VTT differ in little that matters here: numbers, headers and notes have no times.
fn parse(text: &str) -> Vec<Cue> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut found: Vec<(f64, f64, Vec<String>)> = Vec::new();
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
        if end > start {
            found.push((start, end, said.into_iter().map(plain).collect()));
        }
    }
    only_said(found)
}

/// Entries with nothing but what is said, in the order of their times.
fn only_said(found: Vec<(f64, f64, Vec<String>)>) -> Vec<Cue> {
    // Where everything is in capitals, they do not tell who speaks from what is said.
    let has_small_letters = found.iter().flat_map(|(.., said)| said).any(|line| line.contains(char::is_lowercase));
    let cue = |(start, end, said): (f64, f64, Vec<String>)| {
        let text = only_speech(&said, has_small_letters);
        (!text.is_empty()).then_some(Cue { start, end, text })
    };
    let mut cues: Vec<Cue> = found.into_iter().filter_map(cue).collect();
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
    let mut rest = text;
    while let Some(at) = rest.find(['<', '{']) {
        let (before, mark) = rest.split_at(at);
        plain.push_str(before);
        let end = if mark.starts_with('<') { '>' } else { '}' };
        // "I <3 you" and "5 < 6" are words. Marks start with a letter, a slash, or in VTT with a time.
        let is_mark = end == '}' || mark[1..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '/');
        let length = mark.find(end).filter(|&length| is_mark && !(mark[1..].starts_with(|c: char| c.is_ascii_digit()) && seconds(&mark[1..length]).is_none()));
        let skipped = length.map_or(1, |length| length + 1);
        if length.is_none() {
            plain.push_str(&mark[..1]);
        }
        rest = &mark[skipped..];
    }
    plain.push_str(rest);
    let plain = plain.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ");
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What is said in one entry. Files for people who cannot hear also tell about noises, music and who speaks, and all of
/// that would be read aloud.
fn only_speech(lines: &[String], names_in_capitals: bool) -> String {
    let kept: Vec<_> = lines.iter().map(|line| without_speaker(line, names_in_capitals)).collect();
    let mut text = kept.join(" ");
    // A note may go over two rows.
    for (open, close) in [('[', ']'), ('【', '】')] {
        while let Some((start, length)) = text.find(open).and_then(|start| Some((start, text[start..].find(close)?))) {
            text.replace_range(start..start + length + close.len_utf8(), " ");
        }
    }
    // In round brackets only when there is nothing else: people also say what is written in them.
    let text = text.replace(['♪', '♫', '♬'], " ");
    // What is left of "[MAN]: Stop!".
    let text = text.trim_start_matches([':', ' ']);
    let is_note = |text: &str| [('(', ')'), ('（', '）')].iter().any(|&(open, close)| text.starts_with(open) && text.find(close) == Some(text.len() - close.len_utf8()));
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if is_note(&text) || !text.contains(char::is_alphanumeric) { String::new() } else { without_speaker(&text, names_in_capitals) }
}

/// Without the name in "ANNA: Come here."
fn without_speaker(line: &str, in_capitals: bool) -> String {
    /// Longer ones are part of a sentence.
    const LONGEST_NAME: usize = 30;
    let (dash, said) = match line.trim_start().strip_prefix(['-', '–', '—']) {
        Some(said) => ("- ", said.trim_start()),
        None => ("", line.trim_start()),
    };
    let is_name = |name: &str| name.chars().count() <= LONGEST_NAME && name.chars().filter(|c| c.is_uppercase()).count() >= 2 && !name.contains(char::is_lowercase) && !name.contains(['.', '?', '!', ',']);
    match said.split_once(':') {
        // The colon in "10:30" has no space behind it.
        Some((name, rest)) if in_capitals && is_name(name) && (rest.is_empty() || rest.starts_with(char::is_whitespace)) => format!("{dash}{}", rest.trim_start()),
        _ => line.to_owned(),
    }
}

/// Whether the text is Vietnamese, by letters that no other language here has.
fn is_vietnamese(cues: &[Cue]) -> bool {
    const LETTERS: &str = "ăđơưạảấầẩẫậắằẳẵặẹẻẽếềểễệỉịọỏốồổỗộớờởỡợụủứừửữựỳỵỷỹ";
    let text: Vec<char> = cues.iter().flat_map(|cue| cue.text.to_lowercase().chars().collect::<Vec<_>>()).filter(|c| c.is_alphabetic()).collect();
    // They are about one letter in five there. A name or two in a text of another language does not count.
    text.iter().filter(|&&c| LETTERS.contains(c)).count() * 20 > text.len()
}

/// The same for a file the user chose. Fails when nothing in it can be read.
pub fn is_vietnamese_file(path: &Path) -> Result<bool, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let bytes = fs::read(path).map_err(|e| format!("Không mở được tệp phụ đề {name}: {e}"))?;
    let cues = parse(&decode(&bytes, None));
    if cues.is_empty() { Err(format!("Không đọc được câu nào trong tệp phụ đề {name}. Hãy dùng tệp SRT hoặc VTT.")) } else { Ok(is_vietnamese(&cues) && !is_old_cjk(&bytes)) }
}

/// Whether the bytes are Chinese or Japanese in an encoding from before UTF-8. Read as Vietnamese, they are full of
/// accents. In real Vietnamese most letters have none.
fn is_old_cjk(bytes: &[u8]) -> bool {
    let is_old = Encoding::for_bom(bytes).is_none() && std::str::from_utf8(bytes).is_err();
    // Marks like "<font color=…>" are the same everywhere. Neither encoding has "<" inside a character.
    let mut in_mark = false;
    let (mut others, mut letters) = (0, 0);
    for &byte in bytes {
        in_mark = byte == b'<' || in_mark && byte != b'>' && byte != b'\n';
        others += usize::from(!in_mark && !byte.is_ascii());
        letters += usize::from(!in_mark && byte.is_ascii_alphabetic());
    }
    is_old && others > letters
}

/// Sentences often run over several entries. Each word gets its share of the time, so that they can be put together like
/// what is heard.
fn words(cues: &[Cue], language: Language) -> Vec<Word> {
    let split = |text: &str| -> Vec<String> {
        match language {
            Language::English => text.split_whitespace().map(str::to_owned).collect(),
            Language::Japanese => pieces(text),
            Language::Chinese => text.chars().filter(|c| !c.is_whitespace()).map(String::from).collect(),
        }
    };
    let mut words = Vec::new();
    for cue in cues {
        let parts = split(&cue.text);
        let step = (cue.end - cue.start) / parts.len() as f64;
        words.extend(parts.into_iter().enumerate().map(|(i, text)| Word::new(text, cue.start + step * i as f64, cue.start + step * (i + 1) as f64)));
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
        let cues = parse(&decode(srt.as_bytes(), None));
        let texts: Vec<_> = cues.iter().map(|cue| (cue.start, cue.text.as_str())).collect();
        assert_eq!(texts, [(1.5, "Chào anh. Đi đâu đấy?"), (60.0, "Về & ngủ"), (63.0, "2026")]);
        let vtt = "WEBVTT\n\nNOTE x\n\n00:05.000 --> 00:06.250 align:start\nHello\n";
        assert_eq!(parse(vtt), [Cue { start: 5.0, end: 6.25, text: "Hello".into() }]);
        assert!(parse("no subtitles\n1\n").is_empty() && parse("00:01 --> 00:inf\nx\n\n00:-1 --> 00:02\ny\n").is_empty());
    }

    fn texts(srt: &str) -> Vec<String> {
        parse(srt).into_iter().map(|cue| cue.text).collect()
    }

    /// Entries of a second each.
    fn srt(said: &[&str]) -> String {
        said.iter().enumerate().map(|(i, text)| format!("{}\n00:00:{i:02},000 --> 00:00:{:02},000\n{text}\n\n", i + 1, i + 1)).collect()
    }

    #[test]
    fn only_real_marks_are_taken_out() {
        let said = ["I <3 the moon so much.", "5 < 6 and 7 > 6", "<i>Go</i> <font color=\"#ff0\">now</font>", "<00:00:01.500>One <c.x>two</c>", "a { b", "x <3> y"];
        assert_eq!(texts(&srt(&said)), ["I <3 the moon so much.", "5 < 6 and 7 > 6", "Go now", "One two", "a { b", "x <3> y"]);
    }

    #[test]
    fn noises_and_speakers_are_not_read() {
        let said = [
            "DIEGO: Look, that's my home.", "[engine humming]", "(door\nslams)", "♪ One small step ♪", "♪♪", "- ANNA: Hi.\n- BOB: [laughs] Hello.",
            "ÔNG BA: Vào đi.", "It is 10:30 now (I think).", "Listen: we go.", "[sad\nmusic] Goodbye.", "【音乐】你好", "[MAN]: Stop!",
        ];
        let wanted = ["Look, that's my home.", "One small step", "- Hi. - Hello.", "Vào đi.", "It is 10:30 now (I think).", "Listen: we go.", "Goodbye.", "你好", "Stop!"];
        assert_eq!(texts(&srt(&said)), wanted);
        // Without small letters nobody can tell.
        assert_eq!(texts(&srt(&["HE SAID: GO"])), ["HE SAID: GO"]);
    }

    #[test]
    fn vietnamese_is_known_by_its_letters() {
        let is = |said: &str| is_vietnamese(&parse(&srt(&[said])));
        assert!(is("Sáng sớm, ong mật rời tổ đi tìm hoa.") && is("Tôi yêu Mặt Trăng"));
        assert!(!is("Early in the morning, bees leave the hive with Nguyễn.") && !is("你去哪里？") && !is("Où êtes-vous allé, élève?"));
    }

    #[test]
    fn old_encodings_are_read() {
        let (bytes, ..) = GB18030.encode("1\n00:00:01,000 --> 00:00:02,000\n你好\n");
        assert_eq!(parse(&decode(&bytes, Some(Language::Chinese)))[0].text, "你好");
        let japanese = "1\n00:00:01,000 --> 00:00:02,000\n行くぞ、コナン!\n";
        let (bytes, ..) = SHIFT_JIS.encode(japanese);
        let utf16: Vec<u8> = "\u{feff}".encode_utf16().chain(japanese.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        for bytes in [&bytes[..], &utf16, japanese.as_bytes()] {
            assert_eq!(parse(&decode(bytes, Some(Language::Japanese)))[0].text, "行くぞ、コナン!");
        }
    }

    #[test]
    fn old_files_in_other_languages_are_not_taken_for_vietnamese() {
        let path = std::env::temp_dir().join(format!("speech-bee-{}.srt", uuid::Uuid::new_v4()));
        for (encoding, said) in [(SHIFT_JIS, ["<font color=\"#ffff00\">今日はどこへ行くの?</font>", "<font color=\"#ffff00\">ちょっと東京まで。</font>", "気をつけてね。"]), (GB18030, ["你去哪里？", "我不知道他在哪。", "没有人，回家吧。"])] {
            fs::write(&path, encoding.encode(&srt(&said)).0).unwrap();
            assert_eq!(is_vietnamese_file(&path), Ok(false), "{said:?}");
        }
        // Accents of their own, as the old encoding has them.
        fs::write(&path, WINDOWS_1258.encode(&srt(&["Đươ\u{300}ng vê\u{300} nha\u{300} xa qua\u{301}, đi thôi.", "Tôi không biêt."])).0).unwrap();
        assert_eq!(is_vietnamese_file(&path), Ok(true));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn japanese_and_chinese_are_told_apart() {
        let japanese = srt(&["北京", "今日はどこへ行くの", "東京駅", "ちょっと待って", "はい"]);
        let chinese = srt(&["北京", "你去哪里？", "我不知道", "卡拉OK", "没有人"]);
        let english = srt(&["Who are you?", "Go home.", "Yes."]);
        for (text, language) in [(&japanese, Language::Japanese), (&chinese, Language::Chinese), (&english, Language::English)] {
            assert_eq!(Language::ALL.into_iter().filter(|&language| is_in(text, language)).collect::<Vec<_>>(), [language]);
        }
        // Without marks nobody can tell where a sentence ends.
        assert_eq!(read_srt(&japanese, Language::Japanese).len(), 5);
        let marked = read_srt(&srt(&["今日はどこへ", "行くの?え?", "東京へ。"]), Language::Japanese);
        assert_eq!(marked.iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["今日はどこへ行くの?", "え?", "東京へ。"]);
        let marked = read_srt(&srt(&["なに!?", "え……", "「行くぞ!」", "DVDを見る。", "2026年に?"]), Language::Japanese);
        assert_eq!(marked.iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["なに!?", "え……", "「行くぞ!」", "DVDを見る。", "2026年に?"]);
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
        let beside = |vietnamese| SubtitleFile { vietnamese, ..Default::default() }.find(&video, Language::Chinese);
        assert!(beside(true).is_none());
        fs::write(folder.join("Tập 1.srt"), "1\n00:10:00,000 --> 00:10:01,000\nXa quá\n").unwrap();
        assert_eq!(beside(false), beside(true));
        fs::write(folder.join("Tập 1.vi.srt"), "x").unwrap();
        assert!(beside(true).unwrap().ends_with("Tập 1.vi.srt") && beside(false).unwrap().ends_with("Tập 1.srt"));
        let read = |name: &str| SubtitleFile { vietnamese: true, ..Default::default() }.read(&folder.join(name), Language::Chinese, 60.0).unwrap_err();
        assert!(read("Tập 1.srt").contains("dài hơn video") && read("Tập 1.vi.srt").contains("Không đọc được câu nào"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn japanese_without_periods_keeps_each_entry_separate_despite_question_marks() {
        let entries = ["誰だ?", "誰もいない", "帰れ", "ここに住んでる", "本当?", "はい"];
        let text: String = entries
            .iter()
            .enumerate()
            .map(|(i, line)| format!("{}\n00:00:{:02},000 --> 00:00:{:02},500\n{line}\n\n", i + 1, i + 1, i + 1))
            .collect();
        let lines = read_srt(&text, Language::Japanese);
        let got: Vec<_> = lines.iter().map(|line| (line.start, line.end, line.en.as_str())).collect();
        let want: Vec<_> = entries.iter().enumerate().map(|(i, &text)| ((i + 1) as f64, (i + 1) as f64 + 0.5, text)).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn chinese_without_periods_keeps_each_entry_separate_despite_questions_and_exclamations() {
        let entries = ["你是谁？", "没有人", "快跑！", "我住在这儿", "真的吗？", "是的"];
        let text: String = entries
            .iter()
            .enumerate()
            .map(|(i, line)| format!("{}\n00:00:{:02},000 --> 00:00:{:02},500\n{line}\n\n", i + 1, i + 1, i + 1))
            .collect();
        let lines = read_srt(&text, Language::Chinese);
        let got: Vec<_> = lines.iter().map(|line| (line.start, line.end, line.en.as_str())).collect();
        let want: Vec<_> = entries.iter().enumerate().map(|(i, &text)| ((i + 1) as f64, (i + 1) as f64 + 0.5, text)).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn japanese_and_chinese_with_periods_still_merge_split_sentences() {
        let cue = |start: f64, end: f64, text: &str| Cue { start, end, text: text.into() };
        let ja = original_lines(&[cue(1.0, 2.0, "今日はどこへ"), cue(2.1, 3.0, "行くつもりですか。"), cue(4.0, 5.0, "東京へ行きます。")], Language::Japanese);
        assert_eq!(ja.iter().map(|l| (l.start, l.end, l.en.as_str())).collect::<Vec<_>>(), [(1.0, 3.0, "今日はどこへ行くつもりですか。"), (4.0, 5.0, "東京へ行きます。")]);

        let zh = original_lines(&[cue(1.0, 2.0, "我以为"), cue(2.1, 3.0, "你不会来了。"), cue(4.0, 5.0, "我来了。")], Language::Chinese);
        assert_eq!(zh.iter().map(|l| (l.start, l.end, l.en.as_str())).collect::<Vec<_>>(), [(1.0, 3.0, "我以为你不会来了。"), (4.0, 5.0, "我来了。")]);
    }

    #[test]
    fn english_punctuation_detection_is_unchanged() {
        let cue = |start: f64, end: f64, text: &str| Cue { start, end, text: text.into() };
        let punctuated = original_lines(&[cue(1.0, 2.0, "Do you really"), cue(2.1, 3.0, "want to go?"), cue(4.0, 5.0, "Run now!")], Language::English);
        assert_eq!(punctuated.iter().map(|l| (l.start, l.end, l.en.as_str())).collect::<Vec<_>>(), [(1.0, 3.0, "Do you really want to go?"), (4.0, 5.0, "Run now!")]);

        let plain = original_lines(&[cue(1.0, 2.0, "Hello there"), cue(2.1, 3.0, "How are you")], Language::English);
        assert_eq!(plain.iter().map(|l| (l.start, l.end, l.en.as_str())).collect::<Vec<_>>(), [(1.0, 2.0, "Hello there"), (2.1, 3.0, "How are you")]);
    }
}
