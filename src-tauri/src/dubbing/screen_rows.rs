//! Tells the subtitles in a picture from everything else that is written there, and joins what was read in one picture
//! after the other. Knows nothing about pictures and models.

use super::han::is_han;

/// Different texts a row must have shown to be one of subtitles. A sign or the name of a station stays the same.
const DIFFERENT: usize = 5;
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

/// Only the Chinese characters, if the text is mostly Chinese.
pub fn chinese(text: &str) -> Option<String> {
    let han: String = text.chars().filter(|&c| is_han(c)).collect();
    let count = han.chars().count();
    (count > 0 && count * 2 > text.chars().count()).then_some(han)
}

/// A text in one of the pictures that were looked at first. Top and bottom are shares of the height.
#[derive(Clone, Debug)]
pub struct Sample {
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
}

/// `None` when nothing looks like subtitles.
pub fn find_band(mut samples: Vec<Sample>) -> Option<Band> {
    samples.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut rows: Vec<Vec<Sample>> = Vec::new();
    for sample in samples {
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
    let different = |row: &[Sample]| {
        let mut texts: Vec<_> = row.iter().map(|sample| &sample.text).collect();
        texts.sort();
        texts.dedup();
        texts.len()
    };
    let mut rows: Vec<_> = rows.iter().map(|row| (middle_of(row), different(row))).filter(|&(_, texts)| texts >= DIFFERENT).collect();
    rows.sort_by_key(|&(_, texts)| std::cmp::Reverse(texts));
    let (&((top, bottom), most), others) = rows.split_first()?;
    let mut band = Band { top, bottom, row: bottom - top };
    for &((top, bottom), texts) in others {
        // The other one of two rows is there less often.
        let gap = (top - band.bottom).abs().min((band.top - bottom).abs());
        if texts * 5 >= most && gap < bottom - top {
            (band.top, band.bottom) = (band.top.min(top), band.bottom.max(bottom));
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
        Sample { top, bottom: top + 0.06, text: text.into() }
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
        let band = find_band(samples).unwrap();
        assert!((band.top - 0.902).abs() < 0.003 && (band.row - 0.06).abs() < 1e-9 && band.bottom < 0.97, "{band:?}");
        assert_eq!(find_band((0..60).map(|_| sample(0.9, "北京站")).collect()), None);
        assert_eq!(find_band(many(0.9, 4)), None);
        assert_eq!(find_band(Vec::new()), None);
    }

    #[test]
    fn two_rows_are_one_band() {
        let mut samples = many(0.9, 20);
        samples.extend(many(0.83, 6));
        // Too far away to belong to them.
        samples.extend(many(0.5, 6));
        let band = find_band(samples).unwrap();
        assert!(band.top < 0.84 && band.bottom > 0.95 && band.row < 0.061, "{band:?}");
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
    fn only_mostly_chinese_texts_count() {
        assert_eq!(chinese("How much?全"), None);
        assert_eq!(chinese("您是A吧？").as_deref(), Some("您是吧"));
        assert_eq!(chinese("ro rang"), None);
    }
}
