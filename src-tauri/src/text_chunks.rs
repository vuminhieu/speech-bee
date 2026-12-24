//! Cuts long text into parts short enough to report progress and to cancel quickly.

/// The engine reads about 76 characters per second, so a part takes about five seconds.
const MAX_CHARS: usize = 400;

/// What separates a part from the one before it, which decides the pause between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gap {
    /// The first part, or a cut inside a sentence.
    None,
    Sentence,
    Paragraph,
}

#[derive(Debug, PartialEq)]
pub struct Chunk {
    pub text: String,
    pub gap_before: Gap,
}

/// Parts without any letter or digit are dropped: the engine makes noise for them.
pub fn split(text: &str) -> Vec<Chunk> {
    let chars: Vec<char> = text.trim().replace("\r\n", "\n").chars().collect();
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut start = 0;
    let mut gap = Gap::None;
    while start < chars.len() {
        let end = if chars.len() - start <= MAX_CHARS { chars.len() } else { start + cut(&chars[start..]) };
        let part: String = chars[start..end].iter().collect();
        if part.chars().any(char::is_alphanumeric) {
            let gap_before = if chunks.is_empty() { Gap::None } else { gap };
            chunks.push(Chunk { text: part.trim().to_owned(), gap_before });
        }
        let next = (end..chars.len()).find(|&i| !chars[i].is_whitespace()).unwrap_or(chars.len());
        gap = if chars[end..next].contains(&'\n') {
            Gap::Paragraph
        } else if ends_sentence(&chars[start..], end - start) {
            Gap::Sentence
        } else {
            Gap::None
        };
        start = next;
    }
    chunks
}

/// Where to end the first part of `rest`, which is longer than one part.
/// Prefers the end of a paragraph, then of a sentence, then of a clause, then of a word.
fn cut(rest: &[char]) -> usize {
    let last = |fits: &dyn Fn(usize) -> bool| (1..=MAX_CHARS).rev().find(|&i| fits(i));
    let paragraph = last(&|i| rest[i] == '\n');
    paragraph
        .filter(|&i| i >= MAX_CHARS / 2)
        .or_else(|| last(&|i| ends_sentence(rest, i)))
        .or(paragraph)
        .or_else(|| last(&|i| rest[i].is_whitespace() && matches!(rest[i - 1], ',' | ';' | ':')))
        .or_else(|| last(&|i| rest[i].is_whitespace()))
        .unwrap_or(MAX_CHARS)
}

/// Whether a sentence ends right before `end`, not counting "TP. HCM" or "1. Mở đầu".
fn ends_sentence(text: &[char], end: usize) -> bool {
    if text.get(end).is_some_and(|c| !c.is_whitespace()) {
        return false;
    }
    let closers = text[..end].iter().rev().take_while(|c| matches!(c, '"' | '\'' | '”' | '’' | '»' | ')' | ']')).count();
    let Some(mark) = (end - closers).checked_sub(1) else { return false };
    match text[mark] {
        '!' | '?' | '…' => true,
        '.' => {
            let mut word: Vec<char> = text[..mark].iter().rev().take_while(|c| c.is_alphanumeric()).copied().collect();
            word.reverse();
            let list_number = !word.is_empty() && word.len() <= 2 && word.iter().all(char::is_ascii_digit);
            let abbreviation = word.len() <= 3 && word.first().is_some_and(|c| c.is_uppercase());
            !list_number && !abbreviation
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENTENCE: &str = "Buổi sáng ở làng quê thường bắt đầu bằng tiếng gà gáy và mùi khói bếp. ";

    fn letters(text: &str) -> String {
        text.chars().filter(|c| !c.is_whitespace()).collect()
    }

    /// Every part fits, and together they are the original text.
    fn check(text: &str) -> Vec<Chunk> {
        let chunks = split(text);
        assert!(chunks.iter().all(|c| (1..=MAX_CHARS).contains(&c.text.chars().count())));
        assert_eq!(chunks.iter().map(|c| letters(&c.text)).collect::<String>(), letters(text));
        chunks
    }

    #[test]
    fn short_text_is_one_part() {
        assert_eq!(check(" Xin chào.\r\n\r\nTạm biệt. "), [Chunk { text: "Xin chào.\n\nTạm biệt.".into(), gap_before: Gap::None }]);
    }

    #[test]
    fn text_without_words_gives_nothing() {
        assert!(split("").is_empty());
        assert!(split(" *** \n - - - ").is_empty());
    }

    #[test]
    fn long_text_is_cut_after_sentences() {
        let chunks = check(&SENTENCE.repeat(20));
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| c.text.ends_with('.')));
        assert!(chunks[1..].iter().all(|c| c.gap_before == Gap::Sentence));
    }

    #[test]
    fn paragraph_ends_are_preferred() {
        let paragraph = SENTENCE.repeat(4);
        let chunks = check(&format!("{paragraph}\n\n{paragraph}\r\n{paragraph}"));
        assert_eq!(chunks.len(), 3);
        assert!(chunks[1..].iter().all(|c| c.gap_before == Gap::Paragraph));
    }

    #[test]
    fn text_without_sentence_ends_is_cut_at_clauses_then_words() {
        let clauses = check(&"mùa xuân, hoa nở ".repeat(60));
        assert!(clauses[0].text.ends_with(',') && clauses[1].gap_before == Gap::None);
        let words = check(&"một hai ba ".repeat(60));
        assert!(words.iter().all(|c| ["một", "hai", "ba"].iter().any(|w| c.text.ends_with(w))));
        assert_eq!(check(&"a".repeat(MAX_CHARS * 2 + 5)).len(), 3);
    }

    #[test]
    fn abbreviations_and_numbers_do_not_end_a_sentence() {
        let ends = |text: &str| {
            let chars: Vec<char> = text.chars().collect();
            ends_sentence(&chars, chars.len())
        };
        assert!(ends("Trời lạnh.") && ends("“Đi thôi!”") && ends("năm 2026.") && ends("Thế à?"));
        assert!(!ends("ở TP.") && !ends("1.") && !ends("ThS.") && !ends("xin chào"));
        let decimal: Vec<char> = "tăng 3.5 lần".chars().collect();
        assert!(!ends_sentence(&decimal, 7));
    }

    #[test]
    fn a_part_of_symbols_is_skipped() {
        let paragraph = SENTENCE.repeat(5);
        let chunks = split(&format!("{paragraph}\n{}\n{paragraph}", "*".repeat(MAX_CHARS)));
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[1].gap_before, Gap::Paragraph);
    }
}
