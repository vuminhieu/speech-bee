//! Corrects what was heard in Chinese with the subtitles in the picture. Many characters sound alike, and a subtitle
//! tells which one was meant.
//!
//! What was heard stays the frame: it has the times and the marks. A subtitle replaces the characters it fits, and where it
//! is something else altogether, what was said while it was there: the recogniser fails more often than the subtitle.

use super::{
    han::{is_han, join, units},
    screen_rows::Shown,
    sentences::Word,
};
use std::{collections::HashMap, fs, ops::Range, path::Path};

/// Seconds a word may be said before its subtitle comes or after it is gone. The times of words after a pause can be that wrong.
const AROUND: f64 = 1.5;
/// Words before and after these in which the text of a subtitle may still be found.
const LATE: usize = 15;
/// Part of a subtitle that has to be explained by what was heard.
const LIKE: f64 = 0.5;
/// A subtitle that does not fit is still what was said, unless it has fewer characters than this, or so many times more
/// was heard.
const SHORTEST: usize = 2;
const MUCH_LONGER: usize = 2;
/// Slightly more than replacing one character by any other, so that a subtitle does not push a wrong word aside.
const ADDED: f64 = 1.05;
/// For going on after a word that ended a sentence. Subtitles seldom do.
const NEXT_SENTENCE: f64 = 0.5;
/// Said without a meaning. Subtitles leave these out, and nobody misses them there.
const FILLERS: &str = "哎啊呀嗯哦呃唉哈嘿喂呵哼儿呢吧嘛哟";

/// How each character is said, as the aligner lists it. Several ways are possible.
pub struct Sounds(HashMap<char, Vec<Vec<String>>>);

impl Sounds {
    pub fn load(lexicon: &Path) -> Result<Self, String> {
        fs::read_to_string(lexicon).map(|list| Self::from_list(&list)).map_err(|e| e.to_string())
    }

    fn from_list(list: &str) -> Self {
        let mut sounds: HashMap<char, Vec<Vec<String>>> = HashMap::new();
        for line in list.lines() {
            let mut parts = line.split_whitespace();
            let Some(word) = parts.next() else { continue };
            let mut characters = word.chars();
            if let (Some(character), None) = (characters.next(), characters.next()) {
                sounds.entry(character).or_default().push(parts.map(str::to_owned).collect());
            }
        }
        Self(sounds)
    }

    /// 0.0 for the same character, 1.0 when it is nothing like what was heard.
    fn difference(&self, shown: char, heard: &str) -> f64 {
        let mut characters = heard.chars();
        let (Some(other), None) = (characters.next(), characters.next()) else { return 1.0 };
        if shown == other {
            return 0.0;
        }
        if FILLERS.contains(shown) && FILLERS.contains(other) {
            return 0.3;
        }
        let (Some(a), Some(b)) = (self.0.get(&shown), self.0.get(&other)) else { return 1.0 };
        let pairs = a.iter().flat_map(|a| b.iter().map(move |b| (a, b)));
        pairs.map(|(a, b)| unlike(a, b)).fold(1.0, f64::min)
    }
}

fn unlike(a: &[String], b: &[String]) -> f64 {
    if a == b {
        return 0.2;
    }
    // Sounds that many speakers do not keep apart.
    let plain = |sounds: &[String]| -> Vec<String> {
        sounds.iter().map(|s| s.replace('ʰ', "").replace("ʈʂ", "ts").replace("tɕ", "ts").replace(['ʂ', 'ɕ'], "s").replace('ŋ', "n")).collect()
    };
    let (a, b) = (plain(a), plain(b));
    if a == b {
        0.35
    } else if a.len() > 1 && b.len() > 1 && (a[1..] == b[1..] || a[..a.len() - 1] == b[..b.len() - 1]) {
        0.6
    } else {
        1.0
    }
}

/// A word without the marks around it, which stay.
struct Part {
    before: String,
    core: String,
    after: String,
    changed: bool,
    /// Said, but in no subtitle that covers this moment.
    gone: bool,
    /// A subtitle fits here.
    used: bool,
}

impl Part {
    fn new(text: &str) -> Self {
        let start = text.find(char::is_alphanumeric).unwrap_or(text.len());
        let end = text.rfind(char::is_alphanumeric).map_or(start, |at| at + text[at..].chars().next().map_or(0, char::len_utf8));
        Self { before: text[..start].into(), core: text[start..end].into(), after: text[end..].into(), changed: false, gone: false, used: false }
    }

    fn is_filler(&self) -> bool {
        self.core.is_empty() || self.core.chars().all(|c| FILLERS.contains(c))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// The character of the subtitle belongs to this word.
    Put(usize),
    /// It was not heard.
    Add,
    /// The word is not in the subtitle.
    Skip(usize),
}

/// Words keep what was heard. Those said while a much shorter text was there that does not fit are marked. Nothing changes when the
/// texts in the picture are not what is said, such as news running below.
pub fn correct(words: Vec<Word>, shown: &[Shown], sounds: &Sounds) -> Vec<Word> {
    let mut parts: Vec<_> = words.iter().map(|word| Part::new(&word.text)).collect();
    // What was heard in place of words that are gone now, for the word before them.
    let mut lost: HashMap<usize, String> = HashMap::new();
    let lines = near(&words, shown);
    let explained = explain(&lines, &words, &parts, sounds);
    let (mut fitting, mut others) = (0, Vec::new());
    for (line, (steps, cost)) in lines.iter().zip(explained) {
        let fits = 1.0 - cost / line.text.len() as f64 >= LIKE && steps.iter().any(|step| matches!(step, Step::Put(_)));
        if !fits {
            others.push(line);
            continue;
        }
        fitting += 1;
        let mut waiting = String::new();
        let mut last = None;
        let mut characters = line.text.iter();
        for step in steps {
            match (step, last) {
                (Step::Put(at), _) => {
                    let core = std::mem::take(&mut waiting) + &characters.next().expect("one for each").to_string();
                    let part = &mut parts[at];
                    part.used = true;
                    if part.core != core {
                        (part.core, part.changed) = (core, true);
                    }
                    last = Some(at);
                }
                (Step::Add, None) => waiting.extend(characters.next()),
                (Step::Add, Some(at)) => {
                    parts[at].core.extend(characters.next());
                    parts[at].changed = true;
                }
                (Step::Skip(at), Some(before)) if !parts[at].is_filler() => {
                    let marks = std::mem::take(&mut parts[at].after);
                    parts[at].gone = true;
                    parts[before].after += &marks;
                    parts[before].changed = true;
                    lost.entry(before).or_default().push_str(&words[at].text);
                }
                (Step::Skip(_), _) => {}
            }
        }
    }
    if fitting * 3 < fitting + others.len() {
        return words;
    }
    let mut marks: HashMap<usize, String> = HashMap::new();
    // Words that now say what several did.
    let mut ends: HashMap<usize, f64> = HashMap::new();
    for line in others {
        // The times can be so wrong that the same words are not found where the subtitle is.
        let around = line.words.start.saturating_sub(LATE)..(line.words.end + LATE).min(parts.len());
        let said: String = parts[around].iter().map(|part| part.core.as_str()).collect();
        let text: String = line.text.iter().collect();
        if said.contains(&text) {
            continue;
        }
        // What nobody else explains and was said while it was there, up to a word that belongs to another subtitle.
        let during = |at: usize| {
            let middle = (words[at].start + words[at].end) / 2.0;
            let there = line.from - 0.3..line.until;
            there.contains(&words[at].start) || there.contains(&middle)
        };
        let free = |&at: &usize| !parts[at].used && !parts[at].gone && !parts[at].is_filler() && during(at);
        let Some(at) = line.words.clone().find(free) else { continue };
        let instead: Vec<_> = (at..line.words.end).take_while(|&at| !parts[at].used && during(at)).filter(|&at| !parts[at].gone).collect();
        let last = instead[instead.len() - 1];
        let heard: usize = instead.iter().filter(|&at| free(at)).map(|&at| units(&words[at].text)).sum();
        if line.text.len() < SHORTEST || heard > MUCH_LONGER * line.text.len() {
            // Rather the name of a place, while somebody speaks.
            marks.insert(at, text);
            continue;
        }
        for &other in &instead[1..] {
            parts[other].gone = true;
            let heard = lost.entry(at).or_default();
            *heard = join([heard.as_str(), &words[other].text]);
        }
        let after = std::mem::take(&mut parts[last].after);
        let part = &mut parts[at];
        (part.core, part.after, part.changed, part.used) = (text, after, true, true);
        ends.insert(at, words[last].end);
    }
    let corrected = words.into_iter().zip(parts).enumerate().filter(|(_, (_, part))| !part.gone);
    corrected
        .map(|(at, (word, part))| Word {
            heard: part.changed.then(|| lost.remove(&at).map_or(word.text.clone(), |more| join([word.text.as_str(), &more]))),
            text: part.before + &part.core + &part.after,
            on_screen: marks.remove(&at),
            end: ends.remove(&at).unwrap_or(word.end),
            ..word
        })
        .collect()
}

/// A subtitle and the words that were said around it.
struct Near {
    text: Vec<char>,
    from: f64,
    until: f64,
    words: Range<usize>,
}

/// Without subtitles while nobody speaks.
fn near(words: &[Word], shown: &[Shown]) -> Vec<Near> {
    let mut lines = Vec::new();
    let (mut first, mut end) = (0, 0);
    for line in shown {
        while words.get(first).is_some_and(|word| word.end < line.from - AROUND) {
            first += 1;
        }
        end = end.max(first);
        while words.get(end).is_some_and(|word| word.start < line.until + AROUND) {
            end += 1;
        }
        let text: Vec<char> = simplified(&line.text).chars().filter(|&c| is_han(c)).collect();
        if first < end && !text.is_empty() {
            lines.push(Near { text, from: line.from, until: line.until, words: first..end });
        }
    }
    lines
}

/// The cheapest costs of explaining the subtitles up to one character by the words up to each one in `from..`.
struct Row {
    from: usize,
    costs: Vec<f64>,
    steps: Vec<Step>,
}

impl Row {
    fn cost(&self, words: usize) -> f64 {
        words.checked_sub(self.from).and_then(|i| self.costs.get(i)).copied().unwrap_or(f64::INFINITY)
    }
}

/// The cheapest way to explain all subtitles, one after the other, by what was said: together, because two of them
/// that follow each other may both want a word. Gives the steps and the cost of each. Words between two subtitles
/// cost nothing, unless they were said while one was there.
fn explain(lines: &[Near], words: &[Word], parts: &[Part], sounds: &Sounds) -> Vec<(Vec<Step>, f64)> {
    let Some(first) = lines.first() else { return Vec::new() };
    let mut unexplained = vec![0.0; words.len()];
    for line in lines {
        for i in line.words.clone().filter(|&i| !parts[i].is_filler()) {
            let middle = (words[i].start + words[i].end) / 2.0;
            if middle > line.from + 0.2 && middle < line.until - 0.2 {
                unexplained[i] = 0.5;
            }
        }
    }
    let ended = |i: usize| i > 0 && words[i - 1].text.ends_with(['。', '？', '！', '…', '?', '!']);
    let mut start = Row { from: first.words.start, costs: vec![0.0], steps: vec![Step::Add] };
    for i in first.words.clone() {
        start.costs.push(start.costs[start.costs.len() - 1] + unexplained[i]);
        start.steps.push(Step::Skip(i));
    }
    let mut rows = vec![start];
    for (number, line) in lines.iter().enumerate() {
        let away = |i: usize| 0.3 * (line.from - 0.3 - words[i].end).max(words[i].start - line.until - 0.1).max(0.0);
        for (at, &character) in line.text.iter().enumerate() {
            let is_last = at + 1 == line.text.len();
            // Between two subtitles the way goes on to the words of the next one.
            let next = lines.get(number + 1).filter(|_| is_last);
            let from = line.words.start;
            let until = next.map_or(line.words.end, |next| next.words.end.max(line.words.end));
            let before = &rows[rows.len() - 1];
            let mut row = Row { from, costs: Vec::new(), steps: Vec::new() };
            for j in from..=until {
                let mut best = (before.cost(j) + ADDED, Step::Add);
                if j > from {
                    let word = j - 1;
                    let skipping = if is_last { unexplained[word] } else if parts[word].is_filler() { 0.3 } else { 1.0 };
                    let skip = row.costs[row.costs.len() - 1] + skipping;
                    if skip < best.0 {
                        best = (skip, Step::Skip(word));
                    }
                    if word < line.words.end {
                        let crossing = if at > 0 && ended(word) { NEXT_SENTENCE } else { 0.0 };
                        let put = before.cost(word) + sounds.difference(character, &parts[word].core) + away(word) + crossing;
                        if put <= best.0 {
                            best = (put, Step::Put(word));
                        }
                    }
                }
                row.costs.push(best.0);
                row.steps.push(best.1);
            }
            rows.push(row);
        }
    }
    let row = &rows[rows.len() - 1];
    // What was said after the last subtitle.
    let mut at = (0..row.costs.len()).min_by(|&a, &b| row.costs[a].total_cmp(&row.costs[b])).map_or(row.from, |i| row.from + i);
    let mut number = rows.len() - 1;
    let mut explained = Vec::new();
    for line in lines.iter().rev() {
        let mut steps = Vec::new();
        let end = number;
        number -= line.text.len();
        let mut row = end;
        while row > number {
            let step = rows[row].steps[at - rows[row].from];
            // After its last character come the words between this subtitle and the next one.
            if !(row == end && matches!(step, Step::Skip(_))) {
                steps.push(step);
            }
            match step {
                Step::Put(_) => (row, at) = (row - 1, at - 1),
                Step::Add => row -= 1,
                Step::Skip(_) => at -= 1,
            }
        }
        steps.reverse();
        let mut characters = line.text.iter();
        let cost = steps.iter().map(|step| match *step {
            Step::Put(word) => sounds.difference(*characters.next().expect("one for each"), &parts[word].core),
            Step::Add => {
                characters.next();
                ADDED
            }
            Step::Skip(word) if parts[word].is_filler() => 0.3,
            Step::Skip(_) => 1.0,
        });
        let cost = cost.sum();
        explained.push((steps, cost));
    }
    explained.reverse();
    explained
}

/// What was heard is written in the simplified way, and films from Taiwan and Hong Kong have the other one.
#[cfg(windows)]
fn simplified(text: &str) -> String {
    // Windows leaves these as they are, because they are also written in simplified texts, though seldom.
    let text: String = text.chars().map(|c| match c { '後' => '后', '於' => '于', '麼' | '麽' => '么', '乾' => '干', _ => c }).collect();
    use windows::{
        core::w,
        Win32::{Foundation::LPARAM, Globalization::{LCMapStringEx, LCMAP_SIMPLIFIED_CHINESE}},
    };
    let from: Vec<u16> = text.encode_utf16().collect();
    let mut to = vec![0; 2 * from.len() + 1];
    // SAFETY: both buffers live through the call, and it is told how large they are.
    let length = unsafe { LCMapStringEx(w!("zh-CN"), LCMAP_SIMPLIFIED_CHINESE, &from, Some(&mut to), None, None, LPARAM(0)) };
    match usize::try_from(length) {
        Ok(length) if length > 0 => String::from_utf16_lossy(&to[..length]),
        _ => text,
    }
}

#[cfg(not(windows))]
fn simplified(text: &str) -> String {
    text.to_owned()
}

#[cfg(test)]
#[path = "screen_correct_tests.rs"]
mod tests;
