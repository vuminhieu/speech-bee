use super::*;

/// Words of 0.3 seconds each, spoken without pauses.
fn said(text: &str, start: f64) -> Vec<Word> {
    let word = |(i, text): (usize, &str)| Word::new(text.into(), start + 0.3 * i as f64, start + 0.3 * (i + 1) as f64);
    text.split(' ').enumerate().map(word).collect()
}

fn texts(words: &[Word]) -> Vec<String> {
    sentences(words).into_iter().map(|line| line.en).collect()
}

#[test]
fn tokens_become_words_with_times() {
    let tokens = [" Hel", "lo", ",", " wor", "ld", "."].map(String::from);
    let words = from_tokens(&tokens, &[0.0, 0.1, 0.2, 0.5, 0.6, 0.7], &[0.1, 0.1, 0.08, 0.1, 0.1, 0.08], 60.0);
    let got: Vec<_> = words.iter().map(|w| (w.text.as_str(), (w.start * 100.0).round(), (w.end * 100.0).round())).collect();
    assert_eq!(got, [("Hello,", 6000.0, 6028.0), ("world.", 6050.0, 6078.0)]);
    // The first token starts a word even without the mark for it; a missing length is a short one.
    assert_eq!(from_tokens(&["yes".into()], &[1.0], &[], 0.0)[0].text, "yes");
    assert!(from_tokens(&[], &[], &[], 0.0).is_empty());
}

#[test]
fn a_silence_does_not_belong_to_the_word_before_it() {
    let tokens = [" So", " big", ".", " Go", "."].map(String::from);
    let lines = sentences(&from_tokens(&tokens, &[1.0, 1.4, 1.6, 14.0, 14.3], &[0.4, 0.2, 12.4, 0.3, 0.1], 0.0));
    let got: Vec<_> = lines.iter().map(|line| (line.en.as_str(), line.start, line.end)).collect();
    assert_eq!(got, [("So big.", 1.0, 3.4), ("Go.", 14.0, 14.4)]);
}

#[test]
fn sentences_end_at_marks_and_keep_their_times() {
    let lines = sentences(&said("Where are you going now? I am going home today!", 2.0));
    let got: Vec<_> = lines.iter().map(|l| (l.en.as_str(), l.start, l.end)).collect();
    assert_eq!(got, [("Where are you going now?", 2.0, 3.5), ("I am going home today!", 3.5, 5.0)]);
}

#[test]
fn the_u_s_does_not_end_a_sentence() {
    let text = "He stayed for 371 days, breaking the U.S. consecutive record.";
    assert_eq!(texts(&said(text, 0.0)), [text]);
}

#[test]
fn mr_and_decimals_do_not_end_a_sentence() {
    for text in ["I met Mr. Smith near St. John's today.", "It is about 3.5 miles from here.", "This is No. 5 on the list."] {
        assert_eq!(texts(&said(text, 0.0)), [text]);
    }
    // The answer "no" is a sentence of its own.
    assert_eq!(texts(&said("Will you come with me? No. We are staying right here.", 0.0)).len(), 2);
}

#[test]
fn a_long_pause_ends_a_sentence_without_a_mark() {
    let mut words = said("groundbreaking research every day", 0.0);
    words.extend(said("and exploration on the way", 2.1));
    assert_eq!(texts(&words), ["groundbreaking research every day", "and exploration on the way"]);
}

#[test]
fn a_very_long_sentence_is_cut_at_a_comma() {
    let clause = "word ".repeat(17) + "word,";
    let text = [clause.as_str(); 4].join(" ");
    let lines = sentences(&said(&text, 0.0));
    assert!(lines.len() > 1 && lines.iter().all(|l| l.en.ends_with(',') && l.end - l.start < 14.0), "{lines:?}");
    // Without any comma it is cut anyway.
    let lines = sentences(&said("word ".repeat(100).trim(), 0.0));
    assert!(lines.iter().all(|l| l.end - l.start < 14.5), "{lines:?}");
}

#[test]
fn one_word_answers_join_the_line_before() {
    let mut words = said("Do you like it here?", 0.0);
    words.extend(said("Yes.", 1.6));
    words.extend(said("Good.", 3.5));
    assert_eq!(texts(&words), ["Do you like it here? Yes.", "Good."]);
}

#[test]
fn nothing_said_gives_no_lines() {
    assert!(sentences(&[]).is_empty());
    assert_eq!(texts(&said("Husband.", 0.0)), ["Husband."]);
}

/// Words the recogniser found in a talk of twenty minutes, with several speakers.
#[test]
fn twenty_minutes_give_about_two_hundred_lines() {
    let words: Vec<Word> = include_str!("../../tests/fixtures/dubbing/words-20-minutes.tsv")
        .lines()
        .map(|line| {
            let mut fields = line.split('\t');
            let mut next = || fields.next().unwrap();
            let (start, end) = (next().parse().unwrap(), next().parse().unwrap());
            Word::new(next().into(), start, end)
        })
        .collect();
    let lines = sentences(&words);
    assert!((190..=220).contains(&lines.len()), "{} lines", lines.len());
    assert!(lines.windows(2).all(|pair| pair[0].start < pair[1].start));
    let all = |mut parts: Vec<&str>| { parts.retain(|p| !p.is_empty()); parts.join(" ") };
    assert_eq!(all(lines.iter().map(|l| l.en.as_str()).collect()), all(words.iter().map(|w| w.text.as_str()).collect()));
}

/// Chinese characters of 0.2 seconds each.
fn said_in_chinese(text: &str) -> Vec<Word> {
    let word = |(i, text)| Word::new(text, 0.2 * i as f64, 0.2 * (i + 1) as f64);
    han::pieces(text).into_iter().enumerate().map(word).collect()
}

#[test]
fn chinese_sentences_end_at_their_own_marks() {
    let text = "妈，我回来了。你还知道回来？你看看现在都几点了！公司临时加班，我不是给您发微信了吗？我没看见。";
    assert_eq!(texts(&said_in_chinese(text)), ["妈，我回来了。", "你还知道回来？", "你看看现在都几点了！", "公司临时加班，我不是给您发微信了吗？", "我没看见。"]);
    // A long one ends at a comma, and words of other languages keep their spaces.
    let lines = texts(&said_in_chinese(&format!("{}用 Claude Code 写", "很长的一句话没有停顿，".repeat(6))));
    assert!(lines.len() == 2 && lines[0].ends_with('，') && lines[1].ends_with("用Claude Code写"), "{lines:?}");
}

#[test]
fn an_unfinished_chinese_sentence_ends_too() {
    assert_eq!(texts(&said_in_chinese("我真的不知道……你先走吧。")), ["我真的不知道……", "你先走吧。"]);
}

#[test]
fn a_short_japanese_answer_is_a_line_of_its_own() {
    let text = "今日はどこへ行くの?え?ちょっと東京へ。はい。";
    assert_eq!(texts(&said_in_chinese(text)), ["今日はどこへ行くの?", "え?", "ちょっと東京へ。", "はい。"]);
    // In the middle of a sentence it still belongs to what is before it.
    let mut words = said_in_chinese("それは");
    words.extend(said_in_chinese("ね。").into_iter().map(|word| Word { start: word.start + 0.9, end: word.end + 0.9, ..word }));
    assert_eq!(texts(&words), ["それはね。"]);
    // As before in Chinese.
    assert_eq!(texts(&said_in_chinese("你去哪里？啊？")), ["你去哪里？啊？"]);
}
