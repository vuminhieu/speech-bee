use super::*;
use crate::dubbing::sentences::sentences;

fn sounds() -> Sounds {
    let list = "掩 j ɛ n\n验 j ɛ n\n护 x u\n货 x w o\n公 k o ŋ\n工 k o ŋ\n主 ʈʂ u\n煮 ʈʂ u\n沁 tɕʰ i n\n浸 tɕ i n\n湖 x u\n壶 x u\n他 tʰ a\n吗 m a\n拿走 n a\n";
    Sounds::from_list(list)
}

/// Each character takes 0.2 seconds; marks stay with the one before.
fn said(start: f64, text: &str) -> Vec<Word> {
    let pieces = crate::dubbing::han::pieces(text);
    pieces.into_iter().enumerate().map(|(i, text)| Word::new(text, start + 0.2 * i as f64, start + 0.2 * (i + 1) as f64)).collect()
}

fn shown(from: f64, text: &str) -> Shown {
    Shown { from, until: from + 0.2 * text.chars().count() as f64, text: text.into() }
}

fn text(words: &[Word]) -> String {
    words.iter().map(|word| word.text.as_str()).collect()
}

fn corrected(words: Vec<Word>, lines: &[Shown]) -> String {
    text(&correct(words, lines, &sounds()))
}

#[test]
fn characters_that_sound_alike_are_replaced() {
    let words = correct(said(1.0, "先交钱，后掩护。"), &[shown(1.0, "先交钱"), shown(1.6, "后验货")], &sounds());
    assert_eq!(text(&words), "先交钱，后验货。");
    assert_eq!((words[5].start, words[5].heard.as_deref()), (2.0, Some("护。")));
    assert!(words[0].heard.is_none());
    let line = &sentences(&words)[0];
    assert_eq!((line.en.as_str(), line.heard.as_deref()), ("先交钱，后验货。", Some("先交钱，后掩护。")));
}

#[test]
fn what_was_not_heard_is_added_before_the_marks() {
    assert_eq!(corrected(said(1.0, "知道什么叫内务府？"), &[shown(1.0, "知道什么叫内务府造办处吗")]), "知道什么叫内务府造办处吗？");
    assert_eq!(corrected(said(1.0, "鉴宝手段多。"), &[shown(1.0, "这鉴宝手段多")]), "这鉴宝手段多。");
}

#[test]
fn fillers_stay_and_other_words_too_many_go() {
    assert_eq!(corrected(said(1.0, "哎，这件儿是真的。"), &[shown(1.4, "这件是真的")]), "哎，这件儿是真的。");
    let words = correct(said(1.0, "用上老年头的蜡"), &[shown(1.0, "用上年头的蜡")], &sounds());
    assert_eq!((text(&words).as_str(), words[1].heard.as_deref()), ("用上年头的蜡", Some("上老")));
}

#[test]
fn words_of_somebody_else_are_left_alone() {
    // The subtitle ends with a word that was not heard, and somebody answers at once.
    let lines = [shown(1.0, "您知道为什么吗"), shown(2.4, "他要拿这个")];
    assert_eq!(corrected(said(1.0, "您知道为什么？他要拿这个。"), &lines), "您知道为什么吗？他要拿这个。");
}

#[test]
fn two_subtitles_do_not_take_words_from_each_other() {
    let lines = [shown(1.0, "用软布擦拭几个时辰"), shown(2.6, "这包浆自然")];
    assert_eq!(corrected(said(1.0, "用软布擦拭几日，这包浆自然。"), &lines), "用软布擦拭几个时辰，这包浆自然。");
}

#[test]
fn a_subtitle_that_says_something_else_is_what_was_said() {
    let mut words = said(1.0, "先交钱。");
    words.extend(said(4.8, "哎，烧人呀！"));
    let words = correct(words, &[shown(1.0, "先交钱"), Shown { until: 6.0, ..shown(5.0, "三千") }], &sounds());
    assert_eq!(text(&words), "先交钱。哎，三千！");
    let line = &sentences(&words)[1];
    assert_eq!((line.heard.as_deref(), line.on_screen.as_ref(), line.end), (Some("哎，烧人呀！"), None, 5.6));
}

#[test]
fn a_short_text_while_somebody_speaks_only_marks_the_words() {
    let mut words = said(1.0, "先交钱。");
    words.extend(said(5.0, "我们走吧好不好你说呢。"));
    let words = correct(words, &[shown(1.0, "先交钱"), Shown { until: 8.0, ..shown(5.0, "北京站") }], &sounds());
    assert_eq!(text(&words), "先交钱。我们走吧好不好你说呢。");
    assert_eq!(sentences(&words)[1].on_screen.as_deref(), Some("北京站"));
}

#[test]
fn the_same_words_at_another_time_are_not_marked() {
    let mut words = said(1.0, "先交钱。你烧人。");
    words[3].start = 1.6;
    words[3].end = 4.0;
    words[4..].iter_mut().for_each(|word| (word.start, word.end) = (word.start + 6.0, word.end + 6.0));
    let words = correct(words, &[shown(1.0, "先交钱"), shown(3.0, "烧人")], &sounds());
    assert!(words.iter().all(|word| word.on_screen.is_none()));
}

#[test]
fn texts_that_are_not_what_is_said_change_nothing() {
    let words = said(1.0, "先交钱后掩护我们走吧好不好");
    let news = [shown(1.0, "北京明天有雨"), shown(2.2, "股市大跌")];
    assert_eq!(correct(words.clone(), &news, &sounds()), words);
    assert_eq!(correct(words.clone(), &[], &sounds()), words);
    assert!(correct(Vec::new(), &news, &sounds()).is_empty());
}

#[test]
fn subtitles_far_away_in_time_do_not_count() {
    assert_eq!(corrected(said(1.0, "后掩护。"), &[shown(9.0, "后验货")]), "后掩护。");
}

#[cfg(windows)]
#[test]
fn traditional_characters_become_simplified_ones() {
    assert_eq!(simplified("正經蘇工的手藝"), "正经苏工的手艺");
    assert_eq!(corrected(said(1.0, "后掩护。"), &[shown(1.0, "後驗貨")]), "后验货。");
}
