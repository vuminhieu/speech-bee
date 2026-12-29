//! Tells the subtitles in a picture from everything else that is written there, and joins what was read in one picture
//! after the other. Knows nothing about pictures and models.

use super::{
    cover_times::Area,
    han::{is_cjk, is_han, is_kana},
    project::Language,
};
use std::collections::{HashMap, HashSet};

/// Different texts a row must have shown to be one of subtitles. A sign or the name of a station stays the same.
const DIFFERENT: usize = 5;
/// Height of another row and what is between them, in rows.
const ROW_AND_GAP: f64 = 1.3;
/// What is alike this much in neighbouring pictures is one text, read differently.
const SAME_TEXT: f64 = 0.6;

/// Upright, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Rect {
    pub fn width(&self) -> usize {
        self.right - self.left
    }

    pub fn height(&self) -> usize {
        self.bottom - self.top
    }
}

/// Where the finder of texts is sure enough. `sureness` has a value for each pixel, row by row.
pub fn boxes(sureness: &[f32], width: usize) -> Vec<Rect> {
    const PART_OF_TEXT: f32 = 0.2;
    const IS_TEXT: f32 = 0.45;
    const SMALLEST: usize = 4;
    /// The finder marks only the middle of a text.
    const GROWN: f32 = 1.4;
    let height = sureness.len() / width;
    let mut seen = vec![false; sureness.len()];
    let mut found = Vec::new();
    let mut waiting = Vec::new();
    for start in 0..sureness.len() {
        if seen[start] || sureness[start] <= PART_OF_TEXT {
            continue;
        }
        seen[start] = true;
        waiting.push(start);
        let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
        let (mut sum, mut count) = (0.0, 0);
        while let Some(pixel) = waiting.pop() {
            let (x, y) = (pixel % width, pixel / width);
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1));
            sum += sureness[pixel];
            count += 1;
            for y in y.saturating_sub(1)..(y + 2).min(height) {
                for x in x.saturating_sub(1)..(x + 2).min(width) {
                    let next = y * width + x;
                    if !seen[next] && sureness[next] > PART_OF_TEXT {
                        seen[next] = true;
                        waiting.push(next);
                    }
                }
            }
        }
        let (w, h) = (right - left, bottom - top);
        if w < SMALLEST || h < SMALLEST || sum / (count as f32) < IS_TEXT {
            continue;
        }
        let more = ((w * h) as f32 * GROWN / (2 * (w + h)) as f32).round() as usize;
        found.push(Rect { left: left.saturating_sub(more), top: top.saturating_sub(more), right: (right + more).min(width), bottom: (bottom + more).min(height) });
    }
    found
}

/// Whether a text is written in this language, as far as one row can tell. Vietnamese loses its accents when it is read,
/// and looks English here; see `is_spoken`.
pub fn is_written(text: &str, language: Language) -> bool {
    let han = text.chars().filter(|&c| is_han(c)).count();
    let letters = text.chars().filter(|c| c.is_alphabetic() && !is_han(*c)).count();
    match language {
        Language::Chinese => han > 0 && han >= letters,
        Language::English => letters > 0 && han == 0,
        Language::Japanese => {
            let japanese = text.chars().filter(|&c| is_cjk(c)).count();
            japanese > 0 && japanese >= text.chars().filter(|&c| c.is_alphabetic() && !is_cjk(c)).count()
        }
    }
}

/// Whether many of these texts have what the language cannot do without: common words in English, kana in Japanese. Signs
/// and Chinese subtitles have no kana.
fn is_spoken(texts: &[&String], language: Language) -> bool {
    const COMMON: [&str; 32] = [
        "you", "your", "is", "are", "was", "and", "of", "what", "that", "this", "it", "it's", "for", "with", "have", "not", "don't", "my", "we", "he", "she", "they",
        "i'm", "i", "be", "the", "me", "will", "just", "know", "there", "can",
    ];
    let has_one = |text: &&&String| text.to_lowercase().split(|c: char| !c.is_alphabetic() && c != '\'').any(|word| COMMON.contains(&word));
    let fit = match language {
        Language::Chinese => return true,
        Language::English => texts.iter().filter(has_one).count(),
        Language::Japanese => texts.iter().filter(|text| text.contains(is_kana)).count(),
    };
    fit * 3 >= texts.len()
}

/// A text in one of the pictures that were looked at first, in shares of the width and height.
#[derive(Clone, Debug)]
pub struct Sample {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub text: String,
}

/// Where the subtitles are, in shares of the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub top: f64,
    pub bottom: f64,
    /// Height of one row.
    pub row: f64,
    /// Top and bottom of the rows that were seen, without room for one more.
    pub seen: (f64, f64),
    /// Left and right end of all that was seen there.
    pub sides: (f64, f64),
}

impl Band {
    /// What to cover, so that the subtitles cannot be seen. `shape` is the height of the picture for a width of one.
    pub fn area(&self, shape: f64) -> Area {
        const ABOVE_AND_BELOW: f64 = 0.3;
        /// The longest one is hardly among those that were seen. In heights of a row.
        const BESIDE: f64 = 1.5;
        /// Of the width, on each side of the middle.
        const LEAST: f64 = 0.3;
        let (left, right) = self.sides;
        let more = BESIDE * self.row * shape;
        // Nearly all subtitles are in the middle. Others start at the same place and end anywhere.
        let (left, right) = if ((left + right) / 2.0 - 0.5).abs() < 0.05 {
            let half = (0.5 - left).max(right - 0.5) + more;
            (0.5 - half.max(LEAST), 0.5 + half.max(LEAST))
        } else {
            (left - more, right + 3.0 * more)
        };
        let (left, right) = (left.max(0.0), right.min(1.0));
        let (top, bottom) = ((self.seen.0 - ABOVE_AND_BELOW * self.row).max(0.0), (self.seen.1 + ABOVE_AND_BELOW * self.row).min(1.0));
        Area { x: left, y: top, width: right - left, height: bottom - top }
    }
}

/// `None` when nothing looks like subtitles.
pub fn find_band(mut samples: Vec<Sample>, language: Language) -> Option<Band> {
    samples.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut rows: Vec<Vec<Sample>> = Vec::new();
    for sample in samples.iter().cloned() {
        let fits = |row: &&mut Vec<Sample>| {
            let (top, bottom) = middle_of(row);
            let height = bottom - top;
            let away = ((sample.top + sample.bottom) - (top + bottom)).abs() / 2.0;
            let larger = (sample.bottom - sample.top) / height;
            away < 0.35 * height && larger > 0.6 && larger < 1.6
        };
        match rows.iter_mut().find(fits) {
            Some(row) => row.push(sample),
            None => rows.push(vec![sample]),
        }
    }
    let mut foreign = Vec::new();
    let mut own = Vec::new();
    for row in &rows {
        let mut texts: Vec<_> = row.iter().map(|sample| &sample.text).collect();
        texts.sort();
        texts.dedup();
        if texts.len() >= DIFFERENT {
            if is_spoken(&texts, language) { &mut own } else { &mut foreign }.push((middle_of(row), texts.len()));
        }
    }
    own.sort_by_key(|&(_, texts)| std::cmp::Reverse(texts));
    let (&((top, bottom), most), others) = own.split_first()?;
    let row = bottom - top;
    let mut band = Band { top, bottom, row, seen: (top, bottom), sides: (1.0, 0.0) };
    for &((top, bottom), texts) in others {
        // The other one of two rows is there less often.
        let gap = (top - band.bottom).abs().min((band.top - bottom).abs());
        if texts * 5 >= most && gap < bottom - top {
            (band.top, band.bottom) = (band.top.min(top), band.bottom.max(bottom));
        }
    }
    band.seen = (band.top, band.bottom);
    if band.bottom - band.top < 1.5 * row {
        // A second row can be so rare that none of the pictures had one, and would be missed. Not where another language is.
        let is_free = |from: f64, until: f64| !foreign.iter().any(|&((top, bottom), _): &((f64, f64), usize)| top < until && bottom > from);
        let (above, below) = (band.top - ROW_AND_GAP * row, band.bottom + ROW_AND_GAP * row);
        if is_free(above, band.top) {
            band.top = above.max(0.0);
        }
        if is_free(band.bottom, below) {
            band.bottom = below.min(1.0);
        }
    }
    for sample in &samples {
        let middle = (sample.top + sample.bottom) / 2.0;
        if band.top < middle && middle < band.bottom {
            band.sides = (band.sides.0.min(sample.left), band.sides.1.max(sample.right));
            // Also a second row that was there only once.
            band.seen = (band.seen.0.min(sample.top), band.seen.1.max(sample.bottom));
        }
    }
    Some(band)
}

fn middle_of(row: &[Sample]) -> (f64, f64) {
    let median = |value: fn(&Sample) -> f64| {
        let mut values: Vec<_> = row.iter().map(value).collect();
        values.sort_by(f64::total_cmp);
        values[values.len() / 2]
    };
    (median(|sample| sample.top), median(|sample| sample.bottom))
}

/// A text in the band: its row, where it starts, what it says, and how sure that is.
pub type Place = (usize, usize, String, f32);

/// Those of these texts, which were read in `count` pictures, stay there all the time, like the name of a station.
pub fn fixed<'a>(texts: impl Iterator<Item = &'a String>, count: usize) -> HashSet<String> {
    /// Part of all pictures. No subtitle stays that long.
    const ALWAYS: usize = 4;
    /// Pictures. In a short video a subtitle may be there for much of it.
    const FEWEST: usize = 60;
    let mut seen: HashMap<&String, usize> = HashMap::new();
    for text in texts {
        *seen.entry(text).or_default() += 1;
    }
    seen.into_iter().filter(|&(_, times)| times >= FEWEST && times * ALWAYS > count).map(|(text, _)| text.clone()).collect()
}

/// What each picture says, without what always stays there.
pub fn say(pictures: Vec<Vec<Place>>, every: f64, language: Language) -> Vec<Read> {
    let fixed = fixed(pictures.iter().flatten().map(|(.., text, _)| text), pictures.len());
    let one = |(i, mut places): (usize, Vec<Place>)| {
        places.retain(|(.., text, _)| !fixed.contains(text));
        places.sort_by_key(|&(row, left, ..)| (row, left));
        let texts: Vec<_> = places.iter().map(|(.., text, _)| text.trim()).collect();
        Read { seconds: i as f64 * every, sureness: places.iter().map(|place| place.3).fold(1.0, f32::min), text: texts.join(if language == Language::English { " " } else { "" }) }
    };
    pictures.into_iter().enumerate().map(one).collect()
}

/// What one picture says.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub seconds: f64,
    pub text: String,
    pub sureness: f32,
}

/// A subtitle in the picture.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shown {
    pub from: f64,
    pub until: f64,
    pub text: String,
}

/// Texts that were read one after the other, `every` so many seconds. Of different readings of one subtitle the one
/// that was made most often wins: while it appears it is often read wrong.
pub fn join(read: Vec<Read>, every: f64) -> Vec<Shown> {
    let mut groups: Vec<Vec<Read>> = Vec::new();
    for read in read.into_iter().filter(|read| !read.text.is_empty()) {
        match groups.last_mut() {
            Some(group) if group.last().is_some_and(|last| read.seconds - last.seconds < 1.7 * every && likeness(&last.text, &read.text) >= SAME_TEXT) => group.push(read),
            _ => groups.push(vec![read]),
        }
    }
    let mut shown = Vec::new();
    for group in groups {
        let votes = |text: &str| group.iter().filter(|read| read.text == text).map(|read| read.sureness).sum::<f32>();
        // The first of equals.
        let best = group.iter().rev().max_by(|a, b| votes(&a.text).total_cmp(&votes(&b.text))).expect("no group is empty");
        // Something in the picture that happens to look like a character.
        if group.len() == 1 && best.text.chars().count() == 1 {
            continue;
        }
        let rounded = |seconds: f64| (seconds * 100.0).round() / 100.0;
        shown.push(Shown { from: rounded(group[0].seconds), until: rounded(group[group.len() - 1].seconds + every), text: best.text.clone() });
    }
    shown
}

/// For when the subtitles are all there is: one that was not read in some of its pictures is still one.
pub fn heal(shown: Vec<Shown>) -> Vec<Shown> {
    const GAP: f64 = 1.0;
    const SAME: f64 = 0.8;
    let mut healed: Vec<Shown> = Vec::new();
    for line in shown {
        match healed.last_mut() {
            Some(last) if line.from - last.until < GAP && likeness(&last.text, &line.text) >= SAME => {
                if line.until - line.from > last.until - last.from {
                    last.text = line.text;
                }
                last.until = line.until;
            }
            _ => healed.push(line),
        }
    }
    healed
}

/// 1.0 for the same text, 0.0 when no character is the same.
fn likeness(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<_>, Vec<_>) = (a.chars().collect(), b.chars().collect());
    // Longest common subsequence.
    let mut lengths = vec![0; b.len() + 1];
    for x in &a {
        let mut before = 0;
        for (j, y) in b.iter().enumerate() {
            let above = lengths[j + 1];
            lengths[j + 1] = if x == y { before + 1 } else { above.max(lengths[j]) };
            before = above;
        }
    }
    2.0 * lengths[b.len()] as f64 / (a.len() + b.len()).max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(top: f64, text: impl Into<String>) -> Sample {
        Sample { left: 0.3, right: 0.7, top, bottom: top + 0.06, text: text.into() }
    }

    fn many(top: f64, count: usize) -> Vec<Sample> {
        (0..count).map(|i| sample(top + 0.002 * (i % 3) as f64, format!("句{i}"))).collect()
    }

    #[test]
    fn a_text_is_found_with_a_margin() {
        let (width, height) = (40, 20);
        let mut sureness = vec![0.0; width * height];
        for y in 8..12 {
            sureness[y * width + 10..y * width + 30].fill(0.9);
        }
        // Too small, and not sure enough.
        sureness[0] = 0.9;
        for y in 15..20 {
            sureness[y * width..y * width + 6].fill(0.3);
        }
        assert_eq!(boxes(&sureness, width), [Rect { left: 8, top: 6, right: 32, bottom: 14 }]);
        assert!(boxes(&[0.0; 64], 8).is_empty());
    }

    #[test]
    fn subtitles_are_a_row_with_many_texts() {
        let mut samples = many(0.9, 8);
        samples.extend((0..30).map(|_| sample(0.5, "北京站")));
        let band = find_band(samples, Language::Chinese).unwrap();
        assert!((band.top - 0.824).abs() < 0.003 && (band.row - 0.06).abs() < 1e-9 && band.bottom == 1.0, "{band:?}");
        assert_eq!(find_band((0..60).map(|_| sample(0.9, "北京站")).collect(), Language::Chinese), None);
        assert_eq!(find_band(many(0.9, 4), Language::Chinese), None);
        assert_eq!(find_band(Vec::new(), Language::Chinese), None);
    }

    #[test]
    fn two_rows_are_one_band() {
        let mut samples = many(0.9, 20);
        samples.extend(many(0.83, 6));
        // Too far away to belong to them.
        samples.extend(many(0.5, 6));
        let band = find_band(samples, Language::Chinese).unwrap();
        assert!(band.top < 0.84 && band.bottom > 0.95 && band.row < 0.061, "{band:?}");
    }

    #[test]
    fn what_is_covered_leaves_room_for_longer_subtitles() {
        let near = |a: Area, b: [f64; 4]| [a.x, a.y, a.width, a.height].iter().zip(b).all(|(a, b)| (a - b).abs() < 0.005);
        let band = find_band(many(0.8, 20), Language::Chinese).unwrap();
        assert!(near(band.area(0.5625), [0.2, 0.782, 0.6, 0.1]), "{:?}", band.area(0.5625));
        // One of them had two rows.
        let two = find_band([many(0.8, 20), vec![sample(0.73, "你好")]].concat(), Language::Chinese).unwrap();
        assert!(near(two.area(0.5625), [0.2, 0.712, 0.6, 0.17]), "{:?}", two.area(0.5625));
        // All start at the left.
        let samples = many(0.8, 20).into_iter().enumerate().map(|(i, sample)| Sample { left: 0.1, right: 0.2 + 0.01 * i as f64, ..sample });
        let area = find_band(samples.collect(), Language::Chinese).unwrap().area(0.5625);
        assert!(near(area, [0.049, 0.782, 0.493, 0.1]), "{area:?}");
        // Nothing leaves the picture.
        let samples = many(0.93, 20).into_iter().map(|sample| Sample { left: 0.01, right: 0.99, ..sample });
        let area = find_band(samples.collect(), Language::Chinese).unwrap().area(0.5625);
        assert!(area.x == 0.0 && area.width == 1.0 && area.y + area.height <= 1.0, "{area:?}");
    }

    #[test]
    fn the_reading_made_most_often_wins() {
        let read = |i: usize, text: &str| Read { seconds: i as f64 / 3.0, text: text.into(), sureness: 0.9 };
        let every = 1.0 / 3.0;
        let shown = join(vec![read(0, "说自了"), read(1, "说白了"), read(2, "说白了"), read(3, ""), read(4, "说白了"), read(9, "一"), read(12, "好"), read(13, "好")], every);
        let shown: Vec<_> = shown.iter().map(|s| (s.from, s.until, s.text.as_str())).collect();
        assert_eq!(shown, [(0.0, 1.0, "说白了"), (1.33, 1.67, "说白了"), (4.0, 4.67, "好")]);
        // Another subtitle right after it.
        assert_eq!(join(vec![read(0, "先交钱"), read(1, "后验货")], every).len(), 2);
    }

    #[test]
    fn rows_are_told_apart_by_their_language() {
        let is_chinese = |text| is_written(text, Language::Chinese);
        assert!(is_chinese("您是A吧？") && is_chinese("3个") && !is_chinese("How much?全") && !is_chinese("1998"));
        assert!(is_written("I'm 30.", Language::English) && !is_written("您是A吧", Language::English) && !is_written("...", Language::English));
        // Vietnamese above English, as it is read.
        let row = |top: f64, texts: &[&str]| texts.iter().map(|text| sample(top, *text)).collect::<Vec<_>>();
        let vietnamese = row(0.8, &["co biet the nao", "ro rang dung cach", "neu ho phat hien ra", "se la vo dich", "gian thuong", "trung tam", "am ngoc phuong"]);
        let english = row(0.9, &["Who are you?", "Nobody.", "That is mine.", "I live here.", "Do you know it?", "Go home."]);
        let band = find_band([vietnamese.clone(), english].concat(), Language::English).unwrap();
        assert!((band.top - 0.9).abs() < 1e-9 && band.bottom == 1.0, "{band:?}");
        assert_eq!(find_band(vietnamese, Language::English), None);
        let is_japanese = |text| is_written(text, Language::Japanese);
        assert!(is_japanese("行くぞ!") && is_japanese("コーヒー") && is_japanese("北京") && is_japanese("DVDを見る") && !is_japanese("How much?全") && !is_japanese("1998"));
        // Japanese and Chinese subtitles have characters in common.
        let japanese = row(0.8, &["今日はどこへ", "東京", "ちょっと待って", "お帰り", "大丈夫", "行ってきます"]);
        let chinese = row(0.9, &["你去哪里", "东京", "等一下", "回来了", "没关系", "我走了"]);
        let both = [japanese.clone(), chinese.clone()].concat();
        let band = find_band(both.clone(), Language::Japanese).unwrap();
        assert!(band.seen.0 < 0.81 && band.seen.1 < 0.9, "{band:?}");
        assert_eq!(find_band(chinese, Language::Japanese), None);
        assert_eq!(find_band(japanese, Language::English), None);
    }

    #[test]
    fn what_is_always_there_is_left_out() {
        let place = |left, text: &str| (0, left, text.to_owned(), 0.9);
        let pictures: Vec<_> = (0..100).map(|i| if i % 10 < 5 { vec![place(900, "TV5"), place(300, &format!("Line {}", i / 10))] } else { vec![place(900, "TV5")] }).collect();
        let read = say(pictures, 1.0, Language::English);
        assert_eq!((read[0].text.as_str(), read[7].text.as_str(), read[12].seconds), ("Line 0", "", 12.0));
        let short = vec![vec![place(300, "I am"), place(100, "Yes,")]; 3];
        assert_eq!(say(short, 1.0, Language::English)[2].text, "Yes, I am");
        assert_eq!(say(vec![vec![place(300, "コナン"), place(100, "行くぞ")]], 1.0, Language::Japanese)[0].text, "行くぞコナン");
    }

    #[test]
    fn a_subtitle_with_a_gap_is_one() {
        let shown = |from, until, text: &str| Shown { from, until, text: text.into() };
        let healed = heal(vec![shown(1.0, 1.3, "We are gettin a divorce"), shown(2.0, 4.0, "We are getting a divorce"), shown(4.0, 5.0, "No."), shown(9.0, 10.0, "No.")]);
        assert_eq!(healed, [shown(1.0, 4.0, "We are getting a divorce"), shown(4.0, 5.0, "No."), shown(9.0, 10.0, "No.")]);
    }
}
