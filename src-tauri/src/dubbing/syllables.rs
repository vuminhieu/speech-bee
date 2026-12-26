//! Finds words that look Vietnamese but are not. The translation model sometimes mixes a half translated name into its
//! answer, like "Diên Quánguyên", and the voice would read that aloud.

use std::{collections::HashSet, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

const ONSETS: &str = "ngh ng nh ch gh gi kh ph qu th tr b c d đ g h k l m n p q r s t v x";

const RIMES: &str = "a ac ach ai am an ang anh ao ap at au ay ăc ăm ăn ăng ăp ăt âc âm ân âng âp ât âu ây \
    e ec em en eng eo ep et ê êch êm ên êng ênh êp êt êu i ia ich iêc iêm iên iêng iêp iêt iêu im in inh ip it iu \
    o oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăt oc oe oen oeo oet oi om on ong ooc oong op ot \
    ô ôc ôi ôm ôn ông ôp ôt ơ ơi ơm ơn ơp ơt u ua uân uâng uât uây uc uê uêch uênh ui um un ung uơ uôc uôi uôm uôn uông uôt \
    up ut uy uya uych uyên uyêt uynh uyp uyt uyu ư ưa ưc ưi ưm ưn ưng ươc ươi ươm ươn ương ươp ươt ươu ưt ưu y yêm yên yêng yêt yêu";

/// Written with Vietnamese letters by everybody, though they do not follow the rules: places and words from other languages.
const USUAL: &str = "đăk đắk lắk lăk krông đrông ôtô môtô rôbốt rôbôt ôxy ôxi kilômét kilôgam centimét xentimét milimét mêtan prôtêin êi";

static KNOWN: LazyLock<[HashSet<&str>; 3]> = LazyLock::new(|| [ONSETS, RIMES, USUAL].map(|words| words.split_whitespace().collect()));

/// The first word of `text` with Vietnamese accents that nobody could say in Vietnamese. Words in `sources` are right:
/// "Beyoncé" comes from the original.
pub fn odd_word(text: &str, sources: &[&str]) -> Option<String> {
    let words = |text: &str| text.nfc().collect::<String>().split(|c: char| !c.is_alphabetic()).map(str::to_owned).collect::<Vec<_>>();
    let odd = words(text).into_iter().find(|word| {
        let word = word.to_lowercase();
        // Without a vowel it is a unit or an abbreviation, like "đ" and "HĐQT".
        !word.is_ascii() && word.nfd().any(|c| "aeiouy".contains(c)) && !is_syllable(&word) && !KNOWN[2].contains(&*word) && !sources.iter().any(|source| words(&source.to_lowercase()).contains(&word))
    })?;
    Some(odd)
}

/// `word` is in small letters.
fn is_syllable(word: &str) -> bool {
    // Only the marks for tones go. Those of "ă", "ê" and "ơ" make other letters.
    let plain: String = word.nfd().filter(|c| !matches!(c, '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}')).nfc().collect();
    let fits = |word: &str| (0..=word.len()).filter(|&at| word.is_char_boundary(at)).any(|at| (at == 0 || KNOWN[0].contains(&word[..at])) && KNOWN[1].contains(&word[at..]));
    // Drawn out like "Trờiii".
    let mut short: Vec<char> = plain.chars().collect();
    short.dedup();
    fits(&plain) || fits(&short.into_iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_half_translated_name_is_found() {
        assert_eq!(odd_word("Liên quân tám nước đốt Diên Quánguyên.", &["火烧圆明园"]).as_deref(), Some("Quánguyên"));
        assert_eq!(odd_word("Diên QUÁNGUYÊN", &[]).as_deref(), Some("QUÁNGUYÊN"));
        let apart: String = "Quánguyên".nfd().collect();
        assert_eq!(odd_word(&apart, &[]).as_deref(), Some("Quánguyên"));
    }

    #[test]
    fn vietnamese_is_left_alone() {
        for text in [
            "Ngoằn ngoèo khúc khuỷu, huỳnh huỵch, nguệch ngoạc, tuềnh toàng, khuya khoắt, thuở xưa.",
            "Giếng gì thế, giặt giũ, quốc gia, quý quyền, quýt, quả quyết, quắc mắt, quở trách, huơ tay.",
            "Ừ! Ồ, ỷ lại, ọp ẹp, eng éc, xoong, rơ moóc, đàn oóc, tuýp, uỵch một cái, suỵt!",
            "NGHĨA LÀ ĐƯỜNG VỀ, Đắk Lắk, Krông Pắc, ôtô, 5 kilômét, Ả Rập Xê Út, Cô-lôm-bi-a",
            "Trờiii ơi! Khôôông! Ừmmm, êi",
            "Giá 500 đ, theo NĐ-CP, HĐQT, BĐS",
            include_str!("../../tests/fixtures/long-text.txt"),
        ] {
            assert_eq!(odd_word(text, &[]), None);
        }
    }

    #[test]
    fn other_languages_and_words_of_the_original_are_left_alone() {
        assert_eq!(odd_word("Hahaha, Houston gọi Final Whoa", &[]), None);
        assert_eq!(odd_word("Tôi thích Beyoncé.", &["I like BEYONCÉ."]), None);
        assert_eq!(odd_word("Tôi thích Beyoncé.", &["I like her."]).as_deref(), Some("Beyoncé"));
        assert_eq!(odd_word("", &[]), None);
    }
}
