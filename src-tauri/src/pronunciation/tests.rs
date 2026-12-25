use super::*;
use std::collections::BTreeMap;

fn word(written: &str, spoken: &str) -> Word {
    Word { id: format!("id-{written}"), written: written.into(), spoken: spoken.into(), english: false, enabled: true, built_in: false, changed: false }
}

fn input(written: &str, spoken: &str) -> WordInput {
    WordInput { id: None, written: written.into(), spoken: spoken.into(), english: false, enabled: true }
}

fn saved(word: Word, built_in: Option<&str>) -> SavedWord {
    SavedWord { word, built_in: built_in.map(Into::into) }
}

fn say(words: &[Word], text: &str) -> String {
    Words::new(words).spoken_form(text)
}

#[test]
fn the_words_of_the_app_are_read_as_before() {
    let before: BTreeMap<String, String> = serde_json::from_str(include_str!("../../tests/fixtures/spoken-forms.json")).unwrap();
    assert_eq!(before.len(), 32);
    let words = Words::default();
    for (written, spoken) in before {
        let spoken = match &*written {
            // The engine makes the same sounds of both.
            "USB-C" => "<en>U S B C</en>",
            // Chosen by ear: the engine says it best by itself.
            "OpenAI" => "OpenAI",
            _ => &spoken,
        };
        assert_eq!(words.spoken_form(&format!("Về {written}, và ({written}).")), format!("Về {spoken}, và ({spoken})."));
    }
    assert_eq!(words.spoken_form("ChatGPT, chatgpt, openai"), "ChatGPT, ChatGPT, OpenAI");
}

#[test]
fn the_words_of_the_app_follow_its_own_rules() {
    let all = table(Vec::new());
    for word in &all {
        let typed = WordInput { id: Some(word.id.clone()), written: word.written.clone(), spoken: word.spoken.clone(), english: false, enabled: true };
        let checked = checked(typed, &all).unwrap();
        assert_eq!((checked.written, checked.spoken), (word.written.clone(), word.spoken.clone()));
    }
}

#[test]
fn only_whole_words_are_pronounced_differently() {
    let words = Words::default();
    assert_eq!(words.spoken_form("USD, GPT-4o và GPT-4."), "đô la Mỹ, <en>GPT four O</en> và GPT 4.");
    assert_eq!(words.spoken_form("USDA APIs usd"), "USDA APIs usd");
}

#[test]
fn capitals_count() {
    assert_eq!(say(&[word("AI", "ây ai")], "AI là gì, ai biết? Ai?"), "ây ai là gì, ai biết? Ai?");
}

#[test]
fn a_word_can_have_several_spellings() {
    assert_eq!(say(&[word("ChatGPT, Chat GPT", "chát")], "ChatGPT và Chat GPT"), "chát và chát");
}

#[test]
fn signs_and_vietnamese_letters_are_taken_literally() {
    let words = [word("C++", "xê cộng cộng"), word(".NET", "đót nét"), word("Đắk Lắk", "đắc lắc")];
    assert_eq!(say(&words, "C++ và .NET ở Đắk Lắk, C+ và aNET"), "xê cộng cộng và đót nét ở đắc lắc, C+ và aNET");
}

#[test]
fn accents_typed_apart_are_the_same_letters() {
    let apart: String = "ở Đắk Lắk".nfd().collect();
    assert!(apart != "ở Đắk Lắk" && say(&[word("Đắk Lắk", "đắc lắc")], &apart) == "ở đắc lắc");
}

#[test]
fn what_was_replaced_is_not_replaced_again() {
    assert_eq!(say(&[word("A1", "B1"), word("B1", "$0 A1")], "A1 B1"), "B1 $0 A1");
}

#[test]
fn without_words_nothing_changes() {
    let off = Word { enabled: false, ..word("AI", "x") };
    assert_eq!((say(&[], "AI là gì"), say(&[off], "AI là gì")), ("AI là gì".into(), "AI là gì".into()));
}

#[test]
fn changes_replace_the_word_of_the_app() {
    let change = Word { written: "cũ".into(), ..word("OpenAI", "Open Ây Ai") };
    let all = table(vec![saved(change, Some("OpenAI")), saved(word("Zalo", "da lô"), None)]);
    assert_eq!(all.len(), BUILT_IN.len() + 1);
    assert_eq!(all[0].written, "Zalo");
    let changed = all.iter().find(|word| word.id == "OpenAI").unwrap();
    assert!(changed.built_in && changed.changed && changed.written == "OpenAI, openai" && changed.spoken == "Open Ây Ai");
    let off = Word { enabled: false, ..word("USD", "x") };
    assert_eq!(say(&table(vec![saved(off, Some("USD"))]), "USD"), "USD");
}

#[test]
fn own_words_win_over_new_ones_of_the_app() {
    // Such a line could not be added today, but may be there from before the app knew the word.
    let own = saved(word("USD", "đô"), None);
    assert_eq!(say(&table(vec![own]), "USD"), "đô");
}

#[test]
fn a_change_outlives_the_word_it_belongs_to() {
    let all = table(vec![saved(word("Cũ", "mới"), Some("gone"))]);
    assert!(!all[0].built_in && !all[0].changed && say(&all, "Cũ") == "mới");
}

#[test]
fn typed_words_are_tidied() {
    let word = checked(input("  Chat   GPT,Zalo ,, Zalo", " chát \n gi  pi "), &[]).unwrap();
    assert_eq!((&*word.written, &*word.spoken), ("Chat GPT, Zalo", "chát gi pi"));
    // Letters and accents typed apart, as some keyboards do.
    assert_eq!(checked(input("Hue\u{302}\u{301}", "x"), &[]).unwrap().written, "Huế");
}

#[test]
fn words_that_cannot_work_are_refused() {
    let refused = |written: &str, spoken: &str| checked(input(written, spoken), &table(Vec::new())).err().unwrap();
    assert!(refused(" , ", "x").contains("từ viết trong bài"));
    assert!(refused("a", " ").contains("cách đọc"));
    assert!(refused("<en>", "x").contains('<') && refused("a", "x</en>").contains('<'));
    assert!(refused("++", "x").contains("chữ hoặc số") && refused("a", "...").contains("chữ hoặc số"));
    assert!(refused(&"a".repeat(61), "x").contains("60") && refused("a", &"x".repeat(201)).contains("200"));
    assert!(refused("Zalo, openai", "x").contains("OpenAI, openai"));
}

#[test]
fn a_word_does_not_collide_with_itself() {
    let zalo = word("Zalo", "da lô");
    let again = WordInput { id: Some(zalo.id.clone()), ..input("Zalo, zalo", "da lô") };
    assert!(checked(again, std::slice::from_ref(&zalo)).is_ok() && checked(input("Zalo", "x"), &[zalo]).is_err());
}
