//! What the translator is asked, and how its answers are read.

use super::{
    han::{has_cjk, units},
    japanese,
    names::spellings,
    project::{Kind, Language, Line, Name, Project},
    syllables::odd_word,
};
use std::ops::Range;

/// Lines around a group that show the translator what is being talked about.
const LINES_BEFORE: usize = 6;
const LINES_AFTER: usize = 4;

/// What kind of video it is, and what the user added to that.
pub fn background(project: &Project) -> String {
    let style = match project.kind {
        Kind::Film => "Dialogue of a film for Vietnamese voice-over. Use natural spoken Vietnamese and consistent forms of address.",
        Kind::Talk => "A talk or presentation for Vietnamese voice-over. Use clear Vietnamese that is easy to follow when read aloud.",
    };
    let (source, names) = match project.language {
        Language::English => ("", written_names(&project.names)),
        Language::Chinese => (CHINESE, translated_names(&project.names)),
        Language::Japanese => (JAPANESE, translated_names(&project.names)),
    };
    [style, source, project.notes.trim(), &names].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n")
}

const CHINESE: &str = "The source is Chinese, written down by a machine, so some characters may be homophones of the right ones. \
    Write names of people and places in Sino-Vietnamese (Hán Việt), never in pinyin. Translate idioms by their meaning.";

/// Kept short on purpose: a longer one made more mistakes.
const JAPANESE: &str = "The source is Japanese, written down by a machine, so some words may be homophones of the right ones. \
    Japanese leaves out who is meant: find it out from the lines around. Write names of people and places in romaji without \
    macrons, like Tanaka. Translate idioms and set phrases by their meaning.";

/// The background for these lines: with the meaning of Japanese set phrases in them, which the model translates word by
/// word. What the user wrote about a phrase counts more.
pub fn background_for(project: &Project, background: &str, range: Range<usize>) -> String {
    if project.language != Language::Japanese {
        return background.to_owned();
    }
    let known: Vec<&str> = project.names.iter().filter(|name| !name.name.trim().is_empty()).flat_map(spellings).collect();
    let texts: Vec<&str> = project.lines[range].iter().map(|line| line.en.as_str()).collect();
    let pairs: Vec<_> = japanese::phrases_in(&texts, &known).map(|(phrase, meaning)| format!("{phrase} translates to {meaning}")).collect();
    if pairs.is_empty() { background.to_owned() } else { format!("{background}\nReference the following translations: {}.", pairs.join("; ")) }
}

fn written_names(names: &[Name]) -> String {
    let names: Vec<_> = names.iter().map(|n| n.name.trim()).filter(|name| !name.is_empty()).collect();
    if names.is_empty() { String::new() } else { format!("Names, always written exactly like this: {}.", names.join(", ")) }
}

/// In the words the authors of the model use for terms.
fn translated_names(names: &[Name]) -> String {
    let named = names.iter().filter(|name| !name.name.trim().is_empty());
    let pairs: Vec<_> = named.flat_map(|name| spellings(name).map(|original| format!("{original} translates to {}", name.name.trim()))).collect();
    if pairs.is_empty() { String::new() } else { format!("Reference the following translations: {}.", pairs.join("; ")) }
}

/// Asks for several lines at once, numbered from 1 for the whole video.
pub fn group(background: &str, lines: &[Line], range: Range<usize>) -> String {
    let before = &lines[range.start.saturating_sub(LINES_BEFORE)..range.start];
    let before: Vec<_> = before.iter().filter(|l| !l.vi.is_empty()).map(|l| format!("{} => {}", l.en, l.vi)).collect();
    let after: Vec<_> = lines[range.end..].iter().take(LINES_AFTER).map(|l| l.en.as_str()).collect();
    let source: Vec<_> = range.clone().map(|i| format!("{}| {}", i + 1, lines[i].en)).collect();
    let mut prompt = format!("[Background Information]\n{background}\n");
    if !before.is_empty() {
        prompt += &format!("Previous lines and their translation:\n{}\n", before.join("\n"));
    }
    if !after.is_empty() {
        prompt += &format!("Next lines: {}\n", after.join(" "));
    }
    prompt
        + "\nPlease translate the following numbered lines into Vietnamese, taking the provided background information into \
           consideration. Keep exactly one output line per input line, in the form `number| translation`. Only output the \
           translated result.\n\n[Source Text]\n"
        + &source.join("\n")
}

pub fn single(background: &str, line: &Line) -> String {
    format!(
        "{background}\n\nTranslate the following text into Vietnamese. Note that you should only output the translated result \
         without any additional explanation:\n\n{}",
        line.en
    )
}

/// For when the answer to `single` was partly left in Chinese or Japanese.
pub fn single_without_original(background: &str, line: &Line, language: Language) -> String {
    let original = if language == Language::Japanese { "Japanese" } else { "Chinese" };
    format!("Every word has to be translated: the answer must not contain any {original} characters.\n{}", single(background, line))
}

/// For when the answer had a `word` that does not exist.
pub fn single_without_word(background: &str, line: &Line, word: &str) -> String {
    format!("Every word of the answer has to be real Vietnamese. \"{word}\" is not a word: say what is meant instead.\n{}", single(background, line))
}

/// Asks for another wording of `current`, the translation of `line`, that takes less time to say. Told to
/// reword freely, the model says other things: it may only leave words out.
pub fn shorter(background: &str, line: &Line, current: &str, words: usize) -> String {
    format!(
        "[Background Information]\n{background}\n\n[Source Text]\n{}\n\n[Current translation]\n{current}\n\n[Translation Tasks]\n\
         1. The current translation has {} Vietnamese words and is too long to be spoken in time. Shorten it to about {words} words.\n\
         2. Shorten it by leaving out fillers, repetition and polite padding. Keep the other words of the current translation as they are.\n\
         3. The meaning must not change: who does what to whom, negations, names and numbers stay, and a question stays a question. \
         Rather use a few more words than change the meaning.\n\
         4. Write complete, natural Vietnamese that is easy to understand by ear. Do not introduce abbreviations.\n\
         5. Only output the shorter Vietnamese line.",
        line.en,
        current.split_whitespace().count()
    )
}

/// The answer to `shorter`, or `None` when it is no improvement.
pub fn read_shorter(answer: &str, line: &Line, current: &str) -> Option<String> {
    let text = answer.lines().map(str::trim).find(|text| !text.is_empty())?;
    let is_abbreviation = |word: &&str| word.chars().count() > 1 && word.chars().all(char::is_uppercase);
    let split = |text| str::split(text, |c: char| !c.is_alphanumeric());
    let known: Vec<_> = split(&line.en).chain(split(&line.vi)).collect();
    let is_new = split(text).filter(is_abbreviation).any(|word| !known.contains(&word));
    let has_odd_word = odd_word(text, &[&line.en, &line.vi]).is_some();
    let is_shorter = text.split_whitespace().count() < current.split_whitespace().count();
    (is_shorter && !is_new && !has_odd_word && !has_cjk(text) && text.contains(char::is_alphanumeric)).then(|| text.to_owned())
}

/// The translations for `range`, or `None` when one is missing, came twice or cannot be right.
pub fn read_answer(answer: &str, range: Range<usize>, sources: &[&str]) -> Option<Vec<String>> {
    let mut found = vec![None; range.len()];
    for line in answer.lines() {
        let line = line.trim_start();
        let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (number, rest) = line.split_at(digits);
        let Some(text) = rest.trim_start().strip_prefix(['|', '.', ':', ')']).map(str::trim) else { continue };
        let Some(i) = number.parse::<usize>().ok().and_then(|n| n.checked_sub(range.start + 1)).filter(|&i| i < found.len()) else { continue };
        if found[i].is_some() || !is_plausible(text, sources[i]) {
            return None;
        }
        found[i] = Some(text.to_owned());
    }
    found.into_iter().collect()
}

/// The answer to `single`, or `None` when it cannot be a translation.
pub fn read_single(answer: &str, source: &str) -> Option<String> {
    let text = answer.lines().map(str::trim).find(|line| !line.is_empty())?;
    is_plausible(text, source).then(|| text.to_owned())
}

/// Models sometimes do not stop: a short line comes back as a paragraph. They also leave single Chinese and Japanese characters as
/// they are, which nobody could read aloud.
fn is_plausible(text: &str, source: &str) -> bool {
    let words = text.split_whitespace().count();
    !text.is_empty() && !has_cjk(text) && (words <= 40 || words <= 4 * units(source))
}
