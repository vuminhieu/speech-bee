//! Groups recognised words into lines: sentences that are translated and read one at a time.

use super::{han, project::Line};

/// Seconds of silence that end a line even without a mark.
const LONG_PAUSE: f64 = 0.8;
/// A line this long, in seconds, ends at the next comma, and at the latest when it reaches `LONGEST`.
const LONG: f64 = 9.0;
const LONGEST: f64 = 14.0;
/// Nobody says a word for longer. The recogniser gives the last one before a silence all of that time.
pub const LONGEST_WORD: f64 = 2.0;
/// One or two words, or Chinese or Japanese characters, have no time of their own: they join the line before when it is this close and stays this short.
const CLOSE: f64 = 0.4;
const SHORT: f64 = 7.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    /// Seconds. The end is less reliable: it often reaches to the next word.
    pub start: f64,
    pub end: f64,
    /// What the recogniser wrote, when a subtitle in the picture corrected it.
    pub heard: Option<String>,
    /// What a subtitle says at this time, when it is something else altogether.
    pub on_screen: Option<String>,
}

impl Word {
    pub fn new(text: String, start: f64, end: f64) -> Self {
        Self { text, start, end, heard: None, on_screen: None }
    }
}

/// Joins the recogniser's tokens, where a leading space starts a new word. `offset` is where the recording starts.
pub fn from_tokens(tokens: &[String], starts: &[f32], lengths: &[f32], offset: f64) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    // Whole milliseconds: the recogniser is far less exact, and the project file stays readable.
    let seconds = |time: f32| ((offset + f64::from(time)) * 1000.0).round() / 1000.0;
    for (i, (token, &start)) in tokens.iter().zip(starts).enumerate() {
        let end = seconds(start + lengths.get(i).unwrap_or(&0.08));
        let start = seconds(start);
        match words.last_mut() {
            Some(word) if !token.starts_with([' ', '▁']) => {
                word.text.push_str(token);
                word.end = end;
            }
            _ => words.push(Word::new(token.trim_matches([' ', '▁']).to_owned(), start, end)),
        }
    }
    words.iter_mut().for_each(|word| word.end = word.end.min(word.start + LONGEST_WORD));
    words
}

pub fn sentences(words: &[Word]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut first = 0;
    for (i, word) in words.iter().enumerate() {
        let next = words.get(i + 1);
        let length = word.end - words[first].start;
        let ends = next.is_none_or(|next| next.start - word.end > LONG_PAUSE || ends_sentence(&word.text, &next.text))
            || length > LONGEST
            || (length > LONG && word.text.ends_with([',', '，', '、', '；']));
        if !ends {
            continue;
        }
        let said = &words[first..=i];
        let text = han::join(said.iter().map(|w| w.text.as_str()));
        let is_corrected = said.iter().any(|w| w.heard.is_some());
        let heard = is_corrected.then(|| han::join(said.iter().map(|w| w.heard.as_ref().unwrap_or(&w.text).as_str())));
        let on_screen = said.iter().filter_map(|w| w.on_screen.as_deref()).collect::<Vec<_>>().join("，");
        let on_screen = Some(on_screen).filter(|text| !text.is_empty());
        match lines.last_mut() {
            Some(line) if said.len() <= 2 && said[0].start - line.end < CLOSE && word.end - line.start < SHORT && !is_reply(&line.en, &text) => {
                if line.heard.is_some() || heard.is_some() {
                    line.heard = Some(han::join([line.heard.as_ref().unwrap_or(&line.en).as_str(), heard.as_ref().unwrap_or(&text)]));
                }
                line.on_screen = both(line.on_screen.take(), on_screen);
                line.en = han::join([line.en.as_str(), &text]);
                line.end = word.end;
            }
            _ => lines.push(Line { heard, on_screen, ..Line::new(said[0].start, word.end, text) }),
        }
        first = i + 1;
    }
    lines
}

/// Japanese answers are often one or two characters long, like "え?" and "はい。": after a whole sentence they are what
/// somebody else says.
fn is_reply(before: &str, text: &str) -> bool {
    before.ends_with(['。', '？', '！', '?', '!', '…']) && [before, text].iter().any(|text| text.contains(han::is_kana))
}

/// Of two texts that may be missing, for lines that become one.
pub fn both(first: Option<String>, second: Option<String>) -> Option<String> {
    match (first, second) {
        (Some(first), Some(second)) => Some(format!("{first}，{second}")),
        (first, second) => first.or(second),
    }
}

fn ends_sentence(word: &str, next: &str) -> bool {
    let word = word.trim_end_matches(['"', '”', ')', '」', '）', '》']);
    let Some(stem) = word.strip_suffix('.') else { return word.ends_with(['?', '!', '。', '？', '！', '…']) };
    let initials = stem.split('.').all(|part| part.len() == 1 && part.starts_with(|c: char| c.is_ascii_uppercase()));
    let title = ["Mr", "Mrs", "Ms", "Dr", "St", "Jr", "Sr", "vs"].contains(&stem);
    // "No. 5" is a number, while "No." alone is an answer.
    let number = stem == "No" && next.starts_with(|c: char| c.is_ascii_digit());
    !(initials || title || number)
}

#[cfg(test)]
#[path = "sentences_tests.rs"]
mod tests;
