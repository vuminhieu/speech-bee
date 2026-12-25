//! Chinese writing has no spaces, so what counts as a word has to be found out from the characters.

pub fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}')
}

pub fn has_han(text: &str) -> bool {
    text.contains(is_han)
}

/// Length of a text: each Chinese character says about as much as a Vietnamese word. The same as the number of words
/// where there are none.
pub fn units(text: &str) -> usize {
    text.chars().filter(|&c| is_han(c)).count() + text.split(|c: char| c.is_whitespace() || is_han(c)).filter(|part| !part.is_empty()).count()
}

/// Cuts a text into what is said at one time each: Chinese characters and words of other languages. Marks stay with
/// what is before them, opening ones with what comes next.
pub fn pieces(text: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    let mut opening = String::new();
    // Whether the next letter goes on with a word that is not Chinese.
    let mut in_word = false;
    for c in text.chars() {
        if c.is_whitespace() {
            in_word = false;
        } else if c.is_alphanumeric() && !(in_word && !is_han(c)) {
            pieces.push(std::mem::take(&mut opening) + c.encode_utf8(&mut [0; 4]));
            in_word = !is_han(c);
        } else if matches!(c, '《' | '“' | '「' | '『' | '（' | '(' | '【') || pieces.is_empty() {
            opening.push(c);
            in_word = false;
        } else {
            pieces.last_mut().expect("there is one").push(c);
            // "3.5" and "don't" are one word, "是，A" are two.
            in_word &= c.is_alphanumeric() || ['.', '\'', '’', '-', '%'].contains(&c);
        }
    }
    pieces
}

/// The other way round: spaces only where there are words of other languages on both sides.
pub fn join<'a>(pieces: impl IntoIterator<Item = &'a str>) -> String {
    let is_wide = |c: char| is_han(c) || matches!(c, '\u{3000}'..='\u{303F}' | '\u{FF00}'..='\u{FFEF}');
    let mut text = String::new();
    for piece in pieces {
        if !text.is_empty() && !text.ends_with(is_wide) && !piece.starts_with(is_wide) {
            text.push(' ');
        }
        text.push_str(piece);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_words_or_characters() {
        assert_eq!(units("Where are you  going?"), 4);
        assert_eq!(units("你去哪儿"), 4);
        assert_eq!((units("英文叫RAG 模型"), units("")), (6, 0));
    }

    #[test]
    fn a_text_is_cut_and_joined_again() {
        assert_eq!(pieces("嗯。How much?哪件儿？"), ["嗯。", "How", "much?", "哪", "件", "儿？"]);
        assert_eq!(pieces("《汉武》涨了3.5%，好"), ["《汉", "武》", "涨", "了", "3.5%，", "好"]);
    assert_eq!(pieces("好。“你《汉》"), ["好。", "“你", "《汉》"]);
    assert!(pieces("……").is_empty(), "nothing is said");
        for text in ["用RAG模型，好吗？", "How much? 全部。", "I don't know."] {
            let pieces = pieces(text);
            assert_eq!(join(pieces.iter().map(String::as_str)).replace(' ', ""), text.replace(' ', ""));
        }
        assert_eq!(join(["How", "much?", "全", "部。"]), "How much?全部。");
        assert!(pieces("").is_empty() && join([]).is_empty());
    }
}
