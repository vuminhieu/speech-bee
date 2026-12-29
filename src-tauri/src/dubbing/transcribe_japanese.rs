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
    // A space between words of other languages comes alone.
    let mut is_new = false;
    for (i, (token, &start)) in tokens.iter().zip(starts).enumerate() {
        let mut start = f64::from(start);
        let end = start + f64::from(*lengths.get(i).unwrap_or(&0.08)).min(LONGEST_WORD);
        let text = match byte(token) {
            Some(byte) => {
                if bytes.is_empty() {
                    bytes_start = start;
                }
                bytes.push(byte);
                // What cannot become a character any more is left out, but not what comes after it.
                while let Some(wrong) = std::str::from_utf8(&bytes).err().and_then(|e| e.error_len()) {
                    bytes.drain(..wrong);
                    bytes_start = start;
                }
                let Some(character) = String::from_utf8(bytes.clone()).ok().filter(|character| !character.is_empty()) else { continue };
                bytes.clear();
                start = bytes_start;
                character
            }
            None => {
                bytes.clear();
                token.clone()
            }
        };
        is_new |= text.starts_with([' ', '▁']);
        let text = text.trim_matches([' ', '▁']);
        if !text.is_empty() {
            add(&mut words, text, is_new, seconds(start), seconds(end));
            is_new = false;
        }
    }
    words
}

/// "<0xE9>" is one byte.
fn byte(token: &str) -> Option<u8> {
    let digits = token.trim_matches([' ', '▁']).strip_prefix("<0x")?.strip_suffix('>')?;
    u8::from_str_radix(digits, 16).ok()
}

/// Whether a token goes on with the word before it: "D", "VD" and "20", "26" are one word each, and so is "3", ".", "5".
fn goes_on(word: &str, token: &str) -> bool {
    let is_letter = |c: char| c.is_alphanumeric() && !is_cjk(c);
    let is_number = |text: &str| text.ends_with(|c: char| c.is_ascii_digit());
    token.starts_with(is_letter) && word.ends_with(is_letter)
        || token.starts_with(|c: char| c.is_ascii_digit()) && word.strip_suffix(['.', ',', ':']).is_some_and(is_number)
}

fn add(words: &mut Vec<Word>, token: &str, is_new: bool, start: f64, end: f64) {
    let mut parts = pieces(token);
    if parts.is_empty() {
        // Marks belong to what is before them.
        if let Some(word) = words.last_mut() {
            word.text.push_str(token);
        }
        return;
    }
    if let Some(word) = words.last_mut().filter(|word| !is_new && goes_on(&word.text, token)) {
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
        assert_eq!(texts(&heard(&["<0xFF>", "<0xE9>", "<0xA8>", "<0x99>", "<0xE9>", "<0xE9>", "<0xAB>", "<0xAD>"], 0.0)), ["騙", "髭"]);
    }

    #[test]
    fn letters_and_numbers_stay_together() {
        assert_eq!(texts(&heard(&["この", "D", "VD", "は", "20", "26", "年", " ", "o", "k", " ", "go"], 0.0)), ["こ", "の", "DVD", "は", "2026", "年", "ok", "go"]);
        let words = heard(&["約", "3", ".", "5", "倍", "、", "1", ",", "000", "人", "、", "10", ":", "30", "。"], 0.0);
        assert_eq!(texts(&words), ["約", "3.5", "倍、", "1,000", "人、", "10:30。"]);
        assert_eq!(sentences(&words).iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["約3.5倍、1,000人、10:30。"]);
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
