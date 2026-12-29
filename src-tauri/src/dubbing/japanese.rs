//! What the translator needs to be told about Japanese, and what it leaves behind in Vietnamese.

use super::han::is_cjk;
use fancy_regex::Regex;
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
    (&[MEAL, "頂きます"], "Mời cả nhà ăn cơm"),
    (&["ごちそうさま", "ご馳走様", "ごちそう様"], "Cảm ơn vì bữa ăn"),
    (&["失礼します"], "Xin phép"),
    (&["お大事に"], "Giữ gìn sức khỏe nhé"),
    (&["お待たせ"], "Xin lỗi đã để chờ"),
    (&["仇"], "kẻ thù"),
];

/// Only at a meal when nothing goes before it: "説明させていただきます" is a polite way to say that one explains.
const MEAL: &str = "いただきます";

/// The phrases in `texts`, without those the user `known`.
pub fn phrases_in<'a>(texts: &'a [&str], known: &'a [&str]) -> impl Iterator<Item = (&'static str, &'static str)> + 'a {
    let found = |spellings: &[&'static str]| spellings.iter().copied().find(|phrase| texts.iter().any(|text| is_said(text, phrase, spellings[0] == MEAL)));
    let is_known = |phrase: &str| known.iter().any(|known| phrase.contains(known) || known.contains(phrase));
    PHRASES.iter().filter_map(move |&(spellings, meaning)| Some((found(spellings)?, meaning))).filter(move |(phrase, _)| !is_known(phrase))
}

fn is_said(text: &str, phrase: &str, alone: bool) -> bool {
    text.match_indices(phrase).any(|(at, _)| !alone || !text[..at].ends_with(is_cjk))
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

/// Part of the word itself: "Onii" alone means nothing.
const KIN: [&str; 12] = ["onii", "nii", "onee", "nee", "otou", "tou", "okaa", "kaa", "ojii", "oji", "obaa", "oba"];

/// Takes away what a Vietnamese voice cannot read, like "Shō", and what Vietnamese says with forms of address, like
/// "-kun". What the user wrote in `names` stays.
pub fn tidy(vi: &str, names: &[&str]) -> String {
    let is_wanted = |found: &str| names.iter().any(|name| name.contains(found));
    let short = |c: char| match c {
        'ā' => 'a', 'ē' => 'e', 'ī' => 'i', 'ō' => 'o', 'ū' => 'u',
        'Ā' => 'A', 'Ē' => 'E', 'Ī' => 'I', 'Ō' => 'O', 'Ū' => 'U',
        _ => c,
    };
    let mut tidied = String::with_capacity(vi.len());
    // By hand, because answers can go on and on, and patterns would give up on them.
    let mut before = "";
    let mut rest = vi;
    while let Some(start) = rest.find(char::is_alphabetic) {
        let (between, from_word) = rest.split_at(start);
        let (word, after) = from_word.split_at(from_word.find(|c: char| !c.is_alphabetic()).unwrap_or(from_word.len()));
        let is_honorific = between == "-" && !before.is_empty() && !after.starts_with('-') && ["san", "kun", "chan", "sama"].contains(&&*word.to_lowercase());
        if !is_honorific || KIN.contains(&&*before.to_lowercase()) || is_wanted(&format!("{before}-{word}")) {
            tidied += between;
            if is_wanted(word) { tidied += word } else { tidied.extend(word.chars().map(short)) }
        }
        (before, rest) = (word, after);
    }
    tidied + rest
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
        assert_eq!((said(&["わあ、いただきます!"], &[]), said(&["頂きます。"], &[])), (vec!["いただきます"], vec!["頂きます"]));
        assert!(said(&["それでは説明させていただきます。", "見せて頂きます。", "これをいただきます。"], &[]).is_empty());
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
        assert_eq!(tidy("Onii-chan ơi, Onee-san! Kaa-chan. Shō-SAN-", &[]), "Onii-chan ơi, Onee-san! Kaa-chan. Sho-SAN-");
        assert_eq!(tidy(&"A".repeat(5_000), &[]).len(), 5_000);
        // Vietnamese stays as it is.
        for text in ["Ừ, tũm, mĩ, bữa tối: Cô-lôm-bi-a, Hà Nội-Sài Gòn, a-san-hô.", "Mệt quá!"] {
            assert_eq!(tidy(text, &[]), text);
        }
    }
}
