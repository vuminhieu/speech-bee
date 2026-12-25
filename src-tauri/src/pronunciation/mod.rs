//! How words are written for the voice when it reads them wrong, or not the way the user wants.
//! Texts and subtitles keep the normal spelling.

use fancy_regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

const LONGEST_WRITTEN: usize = 60;
const LONGEST_SPOKEN: usize = 200;

/// Checked by ear with the channel's voice. Only add what is really read wrong: numbers, dates and most English
/// names are right by themselves, and words cut into syllables get pauses between them.
/// Ids never change: what the user did to a word is saved under them.
static BUILT_IN: LazyLock<Vec<BuiltIn>> =
    LazyLock::new(|| serde_json::from_str(include_str!("built_in.json")).expect("built_in.json is valid"));

#[derive(Deserialize)]
struct BuiltIn {
    id: String,
    written: String,
    spoken: String,
    english: bool,
}

/// One line of the table.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Word {
    pub id: String,
    /// One or more spellings with commas between them.
    pub written: String,
    pub spoken: String,
    /// Read `spoken` by the rules of English.
    pub english: bool,
    pub enabled: bool,
    /// Comes with the app.
    pub built_in: bool,
    /// Comes with the app, but the user changed it.
    pub changed: bool,
}

/// What the user typed for a line of the table. Without an id it is a new one.
#[derive(Clone, Deserialize)]
pub struct WordInput {
    pub id: Option<String>,
    pub written: String,
    pub spoken: String,
    pub english: bool,
    pub enabled: bool,
}

/// A line as it is saved.
pub struct SavedWord {
    pub word: Word,
    /// Which word of the app it stands for.
    pub built_in: Option<String>,
}

fn built_in() -> impl Iterator<Item = Word> {
    BUILT_IN.iter().map(|word| Word {
        id: word.id.clone(),
        written: word.written.clone(),
        spoken: word.spoken.clone(),
        english: word.english,
        enabled: true,
        built_in: true,
        changed: false,
    })
}

/// The word as it comes with the app.
pub fn original(id: &str) -> Option<Word> {
    built_in().find(|word| word.id == id)
}

/// The whole table: the user's own words first, in the order given, then those of the app with the user's changes.
pub fn table(saved: Vec<SavedWord>) -> Vec<Word> {
    let mut changes = HashMap::new();
    let mut words = Vec::new();
    for SavedWord { word, built_in } in saved {
        match built_in.filter(|id| original(id).is_some()) {
            Some(id) => drop(changes.insert(id, word)),
            // Also what stood for a word that newer versions of the app no longer have.
            None => words.push(Word { built_in: false, changed: false, ..word }),
        }
    }
    words.extend(built_in().map(|word| match changes.remove(&word.id) {
        Some(change) => Word { spoken: change.spoken, english: change.english, enabled: change.enabled, changed: true, ..word },
        None => word,
    }));
    words
}

fn spellings(written: &str) -> impl Iterator<Item = String> + '_ {
    written.split(',').map(tidy).filter(|spelling| !spelling.is_empty())
}

fn tidy(text: &str) -> String {
    text.nfc().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Brings what the user typed into its final form, or says what is wrong with it.
pub fn checked(input: WordInput, table: &[Word]) -> Result<WordInput, String> {
    let mut written: Vec<String> = Vec::new();
    for spelling in spellings(&input.written) {
        if !written.contains(&spelling) {
            written.push(spelling);
        }
    }
    let spoken = checked_spoken(&input.spoken)?;
    if written.is_empty() {
        return Err("Hãy nhập từ viết trong bài.".into());
    }
    for spelling in &written {
        check_text(spelling)?;
        if spelling.chars().count() > LONGEST_WRITTEN {
            return Err(format!("“{spelling}” quá dài, tối đa {LONGEST_WRITTEN} ký tự."));
        }
        let taken = table.iter().filter(|word| Some(&word.id) != input.id.as_ref()).find(|word| spellings(&word.written).any(|other| other == *spelling));
        if let Some(word) = taken {
            return Err(format!("“{spelling}” đã có ở dòng “{}”. Hãy sửa dòng đó.", word.written));
        }
    }
    Ok(WordInput { written: written.join(", "), spoken, ..input })
}

pub fn checked_spoken(spoken: &str) -> Result<String, String> {
    let spoken = tidy(spoken);
    if spoken.is_empty() {
        return Err("Hãy nhập cách đọc.".into());
    }
    if spoken.chars().count() > LONGEST_SPOKEN {
        return Err(format!("Cách đọc quá dài, tối đa {LONGEST_SPOKEN} ký tự."));
    }
    check_text(&spoken).map(|()| spoken)
}

fn check_text(text: &str) -> Result<(), String> {
    if text.contains(['<', '>']) {
        // The engine would take it for one of its own marks.
        return Err("Không dùng được dấu < và >.".into());
    }
    if !text.contains(char::is_alphanumeric) {
        return Err(format!("“{text}” cần có ít nhất một chữ hoặc số."));
    }
    Ok(())
}

/// What the engine is given for `spoken`.
pub fn marked(spoken: &str, english: bool) -> String {
    if english { format!("<en>{spoken}</en>") } else { spoken.to_owned() }
}

/// The words in use, ready to be put into texts.
pub struct Words {
    spoken: HashMap<String, String>,
    pattern: Option<Regex>,
}

impl Words {
    pub fn new(table: &[Word]) -> Self {
        let mut spoken = HashMap::new();
        // The user's own words last: they win over words that a newer version of the app brings.
        for own in [false, true] {
            for word in table.iter().filter(|word| word.enabled && word.built_in != own) {
                spoken.extend(spellings(&word.written).map(|spelling| (spelling, marked(&word.spoken, word.english))));
            }
        }
        // Longest first so that "GPT-4o" is not taken for "GPT-4".
        let mut words: Vec<_> = spoken.keys().collect();
        words.sort_by_key(|word| (std::cmp::Reverse(word.len()), *word));
        let words: Vec<_> = words.into_iter().map(|word| regex::escape(word)).collect();
        // Whole words only. Nothing to look for would be found everywhere.
        let pattern = (!words.is_empty()).then(|| Regex::new(&format!(r"(?<![^\W_])(?:{})(?![^\W_])", words.join("|"))).expect("words are escaped"));
        Self { spoken, pattern }
    }

    /// Capitals count: "AI" must leave "ai" alone.
    pub fn spoken_form(&self, text: &str) -> String {
        // The words are in this form too. Text copied from elsewhere may have its accents as letters of their own.
        let text: String = text.nfc().collect();
        match &self.pattern {
            Some(pattern) => pattern.replace_all(&text, |found: &Captures| self.spoken[&found[0]].clone()).into_owned(),
            None => text,
        }
    }
}

/// The words of the app without any change by the user.
impl Default for Words {
    fn default() -> Self {
        Self::new(&table(Vec::new()))
    }
}

#[cfg(test)]
mod tests;
