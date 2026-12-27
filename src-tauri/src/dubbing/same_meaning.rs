//! Finds shorter wordings that say something else. The translation model drops small words to save time, and then
//! "không bán cho ông" (not sell to him) becomes "không bán ông" (not sell him).

use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

const NEGATIONS: [&str; 6] = ["không", "chẳng", "chả", "chưa", "đừng", "chớ"];
/// Say who does something to whom. Without them the words around them mean something else.
const LINKS: [&str; 6] = ["cho", "với", "từ", "bị", "được", "bởi"];
/// May follow the "không" that ends a question.
const PARTICLES: [&str; 8] = ["ạ", "à", "hả", "nhỉ", "nhé", "vậy", "thế", "đây"];

/// Whether `shorter` still says what `text` says, as far as that can be seen from the words. `false` may be wrong: then
/// the line is only read faster.
pub fn keeps_meaning(text: &str, shorter: &str) -> bool {
    let (text, shorter) = (words(text), words(shorter));
    let has = |words: &[String], word: &str| words.iter().any(|w| w == word);
    let keeps_question = !has(&text, "?") || has(&shorter, "?");
    let keeps_numbers = text.iter().filter(|word| word.contains(|c: char| c.is_ascii_digit())).all(|number| has(&shorter, number));
    keeps_question && keeps_numbers && is_negative(&text) == is_negative(&shorter) && !lost_a_link(&text, &shorter)
}

/// In small letters. A question mark is a word.
fn words(text: &str) -> Vec<String> {
    let text = text.nfc().collect::<String>().to_lowercase().replace('?', " ? ");
    text.split(|c: char| !c.is_alphanumeric() && c != '?').filter(|word| !word.is_empty()).map(str::to_owned).collect()
}

fn is_negative(words: &[String]) -> bool {
    let ends_question = |rest: &[String]| match rest {
        [mark, ..] if mark == "?" => true,
        [particle, mark, ..] => mark == "?" && PARTICLES.contains(&&**particle),
        _ => false,
    };
    words.iter().enumerate().any(|(i, word)| NEGATIONS.contains(&&**word) && !ends_question(&words[i + 1..]))
}

/// Whether a word after a link now directly follows one from in front of it, like in "nói chuyện với anh" and "nói anh".
fn lost_a_link(text: &[String], shorter: &[String]) -> bool {
    /// More words than this in front of a link rarely belong to it.
    const IN_FRONT: usize = 3;
    let pairs = |words: &[String]| words.windows(2).map(|pair| (pair[0].clone(), pair[1].clone())).collect::<HashSet<_>>();
    let (before, after) = (pairs(text), pairs(shorter));
    let links = text.iter().enumerate().filter(|(_, word)| LINKS.contains(&&***word));
    links.filter_map(|(i, _)| Some((&text[i.saturating_sub(IN_FRONT)..i], text.get(i + 1)?))).any(|(front, next)| {
        front.iter().map(|word| (word.clone(), next.clone())).any(|joined| after.contains(&joined) && !before.contains(&joined))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wording_that_says_something_else_is_found() {
        for (text, shorter) in [
            // Not sold to him, and not sold him.
            ("Tôi nhất quyết không bán cho ông ấy.", "Tôi không bán ông."),
            ("Tôi nói chuyện với anh ta rồi.", "Tôi nói anh ta rồi."),
            ("Anh ta bị đánh hôm qua đấy.", "Anh ta đánh hôm qua."),
            ("Này, ông là người Anh phải không? Bảng Anh.", "Ông là người Anh!"),
            ("Tôi chưa từng gặp người này bao giờ.", "Tôi từng gặp người này."),
            ("Năm mươi, cứ giữ lại tiền thừa nhé.", "Năm mươi, không trả lại."),
            ("Có 42.000 người đến xem hôm đó.", "Nhiều người đến xem."),
        ] {
            assert!(!keeps_meaning(text, shorter), "{shorter}");
        }
    }

    #[test]
    fn wordings_that_only_leave_words_out_are_fine() {
        for (text, shorter) in [
            ("Tôi nhất quyết không bán cho ông ấy.", "Tôi không bán cho ông ấy."),
            ("Tôi nhất quyết không bán cho ông ấy.", "Tôi chẳng bán."),
            ("Vậy nên tôi sẽ chuyển sang cho Christian để anh ấy nói.", "Tôi sẽ chuyển sang cho Christian nói."),
            // This "không" only asks.
            ("Ấm Ngọc Phương, biết đã từng do ai sưu tầm không?", "Ấm Ngọc Phương, ai từng sưu tầm?"),
            ("Anh có đi cùng chúng tôi không ạ?", "Anh đi cùng chứ?"),
            ("Có 42.000 người đến xem hôm đó.", "42.000 người đến xem."),
            ("A, những vân nhỏ rõ ràng hơi lồi lên.", "Vân nhỏ hơi lồi lên."),
        ] {
            assert!(keeps_meaning(text, shorter), "{shorter}");
        }
    }

    #[test]
    fn accents_written_in_two_ways_are_the_same() {
        let apart: String = "Tôi không bán.".nfd().collect();
        assert!(keeps_meaning("Tôi nhất quyết không bán.", &apart));
    }
}
