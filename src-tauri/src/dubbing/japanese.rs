//! What the translator needs to be told about Japanese, and what it leaves behind in Vietnamese.

use fancy_regex::{Captures, Regex};
use std::sync::LazyLock;

/// Set phrases with all their usual spellings, and what they mean. The model translates them word by word otherwise.
/// Only what has the same meaning everywhere: "部長" is the head of a department or of a school club.
const PHRASES: &[(&[&str], &str)] = &[
    (&["お疲れ様", "お疲れさま", "おつかれさま"], "Vất vả rồi"),
    (&["お邪魔します", "おじゃまします"], "Xin phép vào nhà"),
    (&["お邪魔しました", "おじゃましました"], "Xin phép về"),
    (&["先輩"], "anh/chị khóa trên, tiền bối"),
    (&["行ってらっしゃい", "いってらっしゃい"], "Đi cẩn thận nhé"),
    (&["お世話になりました"], "Cảm ơn đã giúp đỡ"),
    (&["いただきます", "頂きます"], "Mời cả nhà ăn cơm"),
    (&["ごちそうさま", "ご馳走様", "ごちそう様"], "Cảm ơn vì bữa ăn"),
    (&["失礼します"], "Xin phép"),
    (&["お大事に"], "Giữ gìn sức khỏe nhé"),
    (&["お待たせ"], "Xin lỗi đã để chờ"),
    (&["仇", "かたき"], "kẻ thù"),
];

/// The phrases in `texts`, without those the user `known`.
pub fn phrases_in<'a>(texts: &'a [&str], known: &'a [&str]) -> impl Iterator<Item = (&'static str, &'static str)> + 'a {
    let found = |spellings: &[&'static str]| spellings.iter().copied().find(|phrase| texts.iter().any(|text| text.contains(phrase)));
    let is_known = |phrase: &str| known.iter().any(|known| phrase.contains(known) || known.contains(phrase));
    PHRASES.iter().filter_map(move |&(spellings, meaning)| Some((found(spellings)?, meaning))).filter(move |(phrase, _)| !is_known(phrase))
}

/// Coughs, cries, laughter and animals. In hiragana, without marks.
static SOUNDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        "^(?:[ごげけこ]ほん?|はくしょん|くしゅん|わん|にゃ[あぁ]*|ふ[うぅ]+|[くうぐ]っ|う[うぅ]+|[きぎひ]ゃ[あぁ]*|うわ[あぁ]*|\
         あは{2,}|は{3,}|う?ふ{2,}|え?へ{2,}|ひ{2,}|っ|ー)+$",
    )
    .expect("is valid")
});

/// Nothing that could be translated: the original sound says it better. "え?" and "うん" are words.
pub fn is_only_sounds(text: &str) -> bool {
    let to_hiragana = |c: char| if ('ァ'..='ヶ').contains(&c) { char::from_u32(c as u32 - 0x60).unwrap_or(c) } else { c };
    let letters: String = text.chars().filter(|c| c.is_alphanumeric()).map(to_hiragana).collect();
    !text.contains(['?', '？']) && SOUNDS.is_match(&letters).unwrap_or(false)
}

static LONG_VOWELS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{L}*[āēīōūĀĒĪŌŪ]\p{L}*").expect("is valid"));
static HONORIFICS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\p{L}+)-(?i:san|kun|chan|sama)(?![\p{L}-])").expect("is valid"));

/// Takes away what a Vietnamese voice cannot read, like "Shō", and what Vietnamese says with forms of address, like
/// "-kun". What the user wrote in `names` stays.
pub fn tidy(vi: &str, names: &[&str]) -> String {
    let is_wanted = |found: &str| names.iter().any(|name| name.contains(found));
    let plain = |c: char| match c {
        'ā' => 'a', 'ē' => 'e', 'ī' => 'i', 'ō' => 'o', 'ū' => 'u',
        'Ā' => 'A', 'Ē' => 'E', 'Ī' => 'I', 'Ō' => 'O', 'Ū' => 'U',
        _ => c,
    };
    let short = LONG_VOWELS.replace_all(vi, |found: &Captures| if is_wanted(&found[0]) { found[0].to_owned() } else { found[0].chars().map(plain).collect() });
    HONORIFICS.replace_all(&short, |found: &Captures| if is_wanted(&found[0]) { found[0].to_owned() } else { found[1].to_owned() }).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_phrases_that_are_said_are_explained() {
        let said = |texts: &[&str], known: &[&str]| phrases_in(texts, known).map(|(phrase, _)| phrase).collect::<Vec<_>>();
        assert_eq!(said(&["先輩、お疲れさまです。", "はい。"], &[]), ["お疲れさま", "先輩"]);
        assert_eq!(said(&["先輩、お疲れ様です。"], &["先輩"]), ["お疲れ様"]);
        assert!(said(&["行くぞ!"], &[]).is_empty());
    }

    #[test]
    fn sounds_are_told_from_words() {
        for text in ["ゴホッ!", "ふぅ", "くっ", "ワンワン!", "きゃあっ!", "うわっ!", "あははは", "ううっ…", "ふふふ"] {
            assert!(is_only_sounds(text), "{text}");
        }
        for text in ["え?", "うん", "うん?", "ううん", "はい!", "あれ?", "よーし!", "あっ", "はは", "はあ?", "ふん", "うわ、すごい!", "犬がワンワン", "", "…", "Hả?", "你好"] {
            assert!(!is_only_sounds(text), "{text}");
        }
    }

    #[test]
    fn what_cannot_be_read_in_vietnamese_goes() {
        assert_eq!(tidy("Này Shō-kun, Conan-kun ơi! Ayumi-chan? Ông Satō-san.", &[]), "Này Sho, Conan ơi! Ayumi? Ông Sato.");
        assert_eq!(tidy("Shō và Conan-kun, còn Ran-chan", &["Shō", "Conan-kun"]), "Shō và Conan-kun, còn Ran");
        // Vietnamese stays as it is.
        for text in ["Ừ, tũm, mĩ, bữa tối: Cô-lôm-bi-a, Hà Nội-Sài Gòn, a-san-hô.", "Mệt quá!"] {
            assert_eq!(tidy(text, &[]), text);
        }
    }
}
