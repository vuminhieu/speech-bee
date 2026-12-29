//! Makes words out of what the Japanese recogniser writes: pieces of one or more characters, without spaces.

use super::{
    han::{is_cjk, pieces},
    sentences::{Word, LONGEST_WORD},
};

/// Seconds the recogniser is late, measured with an anime episode and a film. Moving each line to where it gets loud was
/// no better than this.
const LATE: f64 = 0.25;

/// Every character is a word, as in Chinese. `offset` is where the recording starts.
pub fn from_tokens(tokens: &[String], starts: &[f32], lengths: &[f32], offset: f64) -> Vec<Word> {
    // Whole milliseconds keep the project file readable.
    let seconds = |time: f64| ((offset + time - LATE).max(0.0) * 1000.0).round() / 1000.0;
    let mut words: Vec<Word> = Vec::new();
    // Rare characters come byte by byte.
    let mut bytes: Vec<u8> = Vec::new();
    let mut bytes_start = 0.0;
    for (i, (token, &start)) in tokens.iter().zip(starts).enumerate() {
        let mut start = f64::from(start);
        let end = start + f64::from(*lengths.get(i).unwrap_or(&0.08)).min(LONGEST_WORD);
        let text = match byte(token) {
            Some(byte) => {
                if bytes.is_empty() {
                    bytes_start = start;
                }
                bytes.push(byte);
                match std::str::from_utf8(&bytes) {
                    Ok(character) => {
                        let character = character.to_owned();
                        bytes.clear();
                        start = bytes_start;
                        character
                    }
                    Err(_) => {
                        // What cannot become a character any more is left out.
                        if bytes.len() >= 4 {
                            bytes.clear();
                        }
                        continue;
                    }
                }
            }
            None => {
                bytes.clear();
                token.clone()
            }
        };
        add(&mut words, &text, seconds(start), seconds(end));
    }
    words
}

/// "<0xE9>" is one byte.
fn byte(token: &str) -> Option<u8> {
    let digits = token.trim_matches([' ', '▁']).strip_prefix("<0x")?.strip_suffix('>')?;
    u8::from_str_radix(digits, 16).ok()
}

fn add(words: &mut Vec<Word>, token: &str, start: f64, end: f64) {
    let is_new = token.starts_with([' ', '▁']);
    let token = token.trim_matches([' ', '▁']);
    let is_letter = |c: char| c.is_alphanumeric() && !is_cjk(c);
    let mut parts = pieces(token);
    if parts.is_empty() {
        // Marks belong to what is before them.
        if let Some(word) = words.last_mut() {
            word.text.push_str(token);
        }
        return;
    }
    // "D", "VD" and "20", "26" are one word each.
    if let Some(word) = words.last_mut().filter(|word| !is_new && token.starts_with(is_letter) && word.text.ends_with(is_letter)) {
        word.text.push_str(&parts.remove(0));
        word.end = end;
    }
    let step = (end - start) / parts.len().max(1) as f64;
    let at = |i: usize| ((start + step * i as f64) * 1000.0).round() / 1000.0;
    words.extend(parts.into_iter().enumerate().map(|(i, text)| Word::new(text, at(i), at(i + 1))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::sentences::sentences;

    /// Tokens of 0.2 seconds, one after the other from 1.25 on, which is one second after taking off the delay.
    fn heard(tokens: &[&str], offset: f64) -> Vec<Word> {
        let tokens: Vec<String> = tokens.iter().map(|token| token.to_string()).collect();
        let starts: Vec<f32> = (0..tokens.len()).map(|i| 1.25 + 0.2 * i as f32).collect();
        from_tokens(&tokens, &starts, &vec![0.2; tokens.len()], offset)
    }

    fn texts(words: &[Word]) -> Vec<&str> {
        words.iter().map(|word| word.text.as_str()).collect()
    }

    #[test]
    fn every_character_gets_its_share_of_the_time() {
        let words = heard(&[" ", "行", "ってきます", "。"], 60.0);
        assert_eq!(texts(&words), ["行", "っ", "て", "き", "ま", "す。"]);
        assert_eq!((words[0].start, words[1].start, words[5].end), (61.2, 61.4, 61.6));
        assert!(words.windows(2).all(|pair| pair[0].end <= pair[1].start + 1e-9));
    }

    #[test]
    fn characters_that_come_as_bytes_are_put_together() {
        let words = heard(&["<0xE9>", "<0xA8>", "<0x99>", "された", "。"], 0.0);
        assert_eq!(texts(&words), ["騙", "さ", "れ", "た。"]);
        assert_eq!((words[0].start, words[0].end), (1.0, 1.6));
        // Bytes that are missing something leave nothing behind.
        assert_eq!(texts(&heard(&["<0xE9>", "<0xA8>", "だ", " <0x99>", "<0xFF>", "<0xFF>", "<0xFF>", "よ", "<0xE9>"], 0.0)), ["だ", "よ"]);
    }

    #[test]
    fn letters_and_numbers_stay_together() {
        assert_eq!(texts(&heard(&["この", "D", "VD", "は", "20", "26", "年", " OK", " go"], 0.0)), ["こ", "の", "DVD", "は", "2026", "年", "OK", "go"]);
    }

    #[test]
    fn times_do_not_begin_before_the_recording() {
        let words = from_tokens(&["は".into(), "い。".into()], &[0.0, 0.1], &[0.1, 9.0], 0.0);
        assert_eq!((words[0].start, words[0].end, words[1].end), (0.0, 0.0, 1.85));
        assert!(from_tokens(&["、".into()], &[0.0], &[], 0.0).is_empty());
    }

    #[test]
    fn an_answer_is_a_line_of_its_own() {
        let words = heard(&["分", "かった", "。", "え", "?", "もう", "一回", "、"], 0.0);
        assert_eq!(sentences(&words).iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["分かった。", "え?", "もう一回、"]);
    }
}
