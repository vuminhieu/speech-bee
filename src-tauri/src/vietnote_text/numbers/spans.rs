//! Finds runs of number words, allowing fillers and self-corrections inside them.

use super::lexicon::*;

pub enum Mark {
    Word(String),
    /// Filler sounds as written ("ờ").
    Filler(String),
    /// "à không", "nhầm": the number after it replaces the one before.
    Correction,
}

fn lower(tokens: &[String], i: usize) -> String {
    tokens.get(i).map(|t| t.to_lowercase()).unwrap_or_default()
}

/// Collects the span starting at `start`; returns its end and contents.
pub fn collect(tokens: &[String], start: usize) -> (usize, Vec<Mark>) {
    let mut marks: Vec<Mark> = Vec::new();
    let mut j = start;
    while j < tokens.len() {
        let (word, after) = (lower(tokens, j), lower(tokens, j + 1));
        if is_number_word(&word) {
            let after_tens = matches!(marks.last(), Some(Mark::Word(w)) if w == "mươi");
            if (scale(&word).is_some() && has(SCALE_COMPOUND, &after)) // "tỷ lệ"
                || (word == "tư" && has(TU_COMPOUND, &after) && !after_tens) // "tư vấn"
                || (!marks.is_empty() && word == "năm" && has(YEAR_NOUN_NEXT, &after))
            {
                break;
            }
            marks.push(Mark::Word(word));
            j += 1;
            continue;
        }
        if marks.is_empty() {
            break;
        }
        let correction = CORRECTIONS.iter().find(|m| m.iter().enumerate().all(|(k, w)| lower(tokens, j + k) == *w));
        if let Some(correction) = correction {
            let follow = lower(tokens, j + correction.len());
            if is_number_word(&follow) && !has(NO_START, &follow) {
                marks.push(Mark::Correction);
                j += correction.len();
                continue;
            }
        }
        let mut k = j;
        while has(FILLERS, &lower(tokens, k)) {
            k += 1;
        }
        if k == j || !is_number_word(&lower(tokens, k)) {
            break;
        }
        marks.push(Mark::Filler(tokens[j..k].join(" ")));
        j = k;
    }
    // A span never ends on a mark: the number after it was cut off, as in "ờ năm nay".
    while matches!(marks.last(), Some(Mark::Filler(_) | Mark::Correction)) {
        marks.pop();
        j -= 1;
        while j > start && has(FILLERS, &lower(tokens, j - 1)) {
            j -= 1;
        }
    }
    (j, marks)
}

/// Splits a marked span into number groups and the fillers between them.
pub fn groups(mut marks: Vec<Mark>) -> (Vec<Vec<String>>, Vec<String>) {
    if let Some(last) = marks.iter().rposition(|m| matches!(m, Mark::Correction)) {
        marks.drain(..=last);
    }
    let mut groups: Vec<Vec<String>> = vec![Vec::new()];
    let mut fillers: Vec<String> = Vec::new();
    for mark in marks {
        match mark {
            Mark::Word(word) => {
                let joins = fillers.len() == groups.len();
                if joins {
                    // Number parts around a filler read as one: "hai nghìn | ờ | hai mươi hai".
                    groups.push(Vec::new());
                }
                groups.last_mut().expect("starts with one group").push(word);
            }
            Mark::Filler(filler) => fillers.push(filler),
            Mark::Correction => {}
        }
    }
    join_unfinished(groups, fillers)
}

fn join_unfinished(groups: Vec<Vec<String>>, fillers: Vec<String>) -> (Vec<Vec<String>>, Vec<String>) {
    let mut groups = groups.into_iter();
    let mut out = vec![groups.next().unwrap_or_default()];
    let mut kept = Vec::new();
    for (filler, group) in fillers.into_iter().zip(groups) {
        let current = out.last_mut().expect("starts with one group");
        let unfinished = current.last().is_some_and(|w| scale(w).is_some() || matches!(w.as_str(), "trăm" | "mươi" | "mười"));
        let continues = has(NO_START, &group[0]) || (group[0] == "không" && group.get(1).is_some_and(|w| w == "trăm"));
        if unfinished || continues {
            current.extend(group);
        } else {
            out.push(group);
            kept.push(filler);
        }
    }
    (out, kept)
}
