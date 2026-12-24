//! How words are written for the voice when it reads them wrong. Subtitles keep the normal spelling.

use fancy_regex::{Captures, Regex};
use std::{collections::HashMap, sync::LazyLock};

/// Checked by ear with the channel's voice. Only add what is really read wrong: numbers, dates and most English
/// names are right by themselves, and words cut into syllables get pauses between them.
static WORDS: LazyLock<HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(include_str!("pronunciation.json")).expect("pronunciation.json is valid"));

/// Whole words only, longest first so that "GPT-4o" is not taken for "GPT-4".
static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    let mut words: Vec<_> = WORDS.keys().map(|word| regex::escape(word)).collect();
    words.sort_by_key(|word| std::cmp::Reverse(word.len()));
    Regex::new(&format!(r"(?<![^\W_])(?:{})(?![^\W_])", words.join("|"))).expect("words are escaped")
});

pub fn spoken_form(text: &str) -> String {
    PATTERN.replace_all(text, |found: &Captures| WORDS[&found[0]].clone()).into_owned()
}
