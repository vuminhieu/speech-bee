//! Decides, from the words around it, how a run of number words is written.

use super::lexicon::*;
use super::parse::{format_value, is_two_digit, parse_number, year};
use super::segment::{classify, phone_number, repair, segment, split_before_year, split_before_year_noun, Kind, Piece};
use regex::Regex;
use std::sync::LazyLock;

/// Lowercase words around a span; empty strings at the ends of the text.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub before2: &'a str,
    pub before: &'a str,
    pub after: &'a str,
    pub after2: &'a str,
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

/// `words` are lowercase, `original` the same words as they were written.
pub fn render(words: &[&str], ctx: Context, original: &[&str]) -> Vec<String> {
    let n = words.len();
    if n == 0 {
        return Vec::new();
    }
    // A trailing "không" is the question particle: "năm hai nghìn không trăm hai mươi mốt không?".
    if n > 2 && words[n - 1] == "không" && classify(words, true).is_none() {
        let core = if words[0] == "năm" { &words[1..n - 1] } else { &words[..n - 1] };
        if parse_number(core, true).is_some() {
            let mut out = render(&words[..n - 1], Context { after: "không", after2: ctx.after, ..ctx }, &original[..n - 1]);
            out.push(original[n - 1].to_owned());
            return out;
        }
    }
    if words[0] == "năm" && n > 1 {
        if let Some(out) = render_year(words, ctx, original) {
            return out;
        }
    }
    if let Some(k) = split_before_year(words) {
        let mut out = render(&words[..k], Context { after: words[k], after2: words[k + 1], ..ctx }, &original[..k]);
        let before = out.last().map_or(ctx.before.to_owned(), |w| w.to_lowercase());
        out.extend(render(&words[k..], Context { before: &before, before2: ctx.before, ..ctx }, &original[k..]));
        return out;
    }
    // "thứ hai", "thứ ba" are weekdays.
    if ctx.before == "thứ"
        && has(KEEP_AFTER_THU, words[0])
        && (n == 1 || classify(words, false).is_none() || matches!(classify(words, true), Some(Kind::Digits(_))))
    {
        let mut out = vec![original[0].to_owned()];
        out.extend(render(&words[1..], Context { before: words[0], before2: ctx.before, ..ctx }, &original[1..]));
        return out;
    }
    if let Some(k) = split_before_year_noun(words, ctx.before) {
        let after2 = words.get(k + 1).copied().unwrap_or(ctx.after);
        let mut out = render(&words[..k], Context { after: "năm", after2, ..ctx }, &original[..k]);
        out.push(original[k].to_owned());
        out.extend(render(&words[k + 1..], Context { before: "năm", before2: words[k - 1], ..ctx }, &original[k + 1..]));
        return out;
    }
    match classify(words, true) {
        None => render_mixed(words, ctx, original),
        // "ông Mười" is a name.
        Some(Kind::Full(_)) if words == ["mười"] && has(KIN, ctx.before) => owned(original),
        Some(Kind::Full(value)) => format_value(value),
        Some(Kind::Digits(digits)) if reads_as_digits(words, &digits, ctx) => vec![digits],
        Some(_) => owned(original),
    }
}

/// A span that starts with "năm" and may be the noun year followed by a year.
fn render_year(words: &[&str], ctx: Context, original: &[&str]) -> Option<Vec<String>> {
    let (n, rest) = (words.len(), &words[1..]);
    if year(rest).is_none() && segment(rest).is_none() && phone_number(rest).is_none() {
        if let Some(value) = repair(rest).filter(|v| (1000..=2999).contains(v)) {
            return Some(vec![original[0].to_owned(), value.to_string()]);
        }
    }
    for end in (2..=n).rev() {
        let Some(value) = year(&words[1..end]) else { continue };
        // Not when the rest continues the number: that is a restart, repaired later.
        if end == n || !has(NO_START, words[end]) {
            let value = value.to_string();
            let tail = render(&words[end..], Context { before: &value, before2: "năm", ..ctx }, &original[end..]);
            let mut out = vec![original[0].to_owned(), value.clone()];
            out.extend(tail);
            return Some(out);
        }
    }
    // "đến năm hai mươi tư" is the year 24, unless a count follows ("năm hai mươi người").
    if n > 2 && !has(COUNTERS, ctx.after) && !has(NO_START, words[1]) && classify(words, true).is_none() {
        if let Some(Kind::Full(value)) = classify(rest, true) {
            let mut out = vec![original[0].to_owned()];
            out.extend(format_value(value));
            return Some(out);
        }
    }
    None
}

/// A span that is not one number: a phone number, several numbers, or a restart.
fn render_mixed(words: &[&str], ctx: Context, original: &[&str]) -> Vec<String> {
    let n = words.len();
    if let Some(phone) = phone_number(words) {
        return vec![phone];
    }
    let (head, last) = (&words[..n - 1], words[n - 1]);
    let with_last = |mut out: Vec<String>| {
        out.push(original[n - 1].to_owned());
        out
    };
    // "ba nghìn tám | một ký" = 3.800 and "một ký".
    if n >= 3 && digit(last).is_some() && !is_structure(words[n - 2]) && parse_number(head, false).is_none() {
        if let Some(value) = parse_number(head, true) {
            return with_last(format_value(value));
        }
    }
    if let Some(pieces) = segment(words).filter(|p| p.len() > 1) {
        return render_pieces(&pieces, ctx, original);
    }
    if let Some(value) = repair(words) {
        return format_value(value);
    }
    if n > 2 && last == "năm" {
        return with_last(render(head, Context { after: "năm", after2: ctx.after, ..ctx }, &original[..n - 1]));
    }
    owned(original)
}

/// "tám chín triệu" -> "8-9 triệu": a range before one scale word.
fn render_range(pieces: &[Piece], original: &[&str]) -> Option<Vec<String>> {
    let (pieces, original, tail) = match pieces {
        // "ba lăm bốn mươi nghìn | một cân"
        [_, _, Piece { kind: Kind::Word, .. }] => (&pieces[..2], &original[..original.len() - 1], original.last()),
        _ => (pieces, original, None),
    };
    let [low, high] = pieces else { return None };
    let Kind::Full(high_value) = high.kind else { return None };
    let (unit, count) = high.words.split_last()?;
    let unit = scale(unit)?;
    let lead = high_value / unit;
    if high_value % unit != 0 || lead >= 1000 || count.iter().any(|w| scale(w).is_some()) {
        return None;
    }
    let low = match low.kind {
        Kind::Word => digit(low.words[0])?,
        Kind::Full(value) if !low.words.iter().any(|w| scale(w).is_some()) => value,
        _ => return None,
    };
    if !(low < lead && lead <= low + 3.max(low / 2)) {
        return None;
    }
    let mut out = vec![format!("{low}-{lead}"), original.last()?.to_string()];
    out.extend(tail.map(|w| w.to_string()));
    Some(out)
}

fn render_pieces(pieces: &[Piece], ctx: Context, original: &[&str]) -> Vec<String> {
    if let Some(range) = render_range(pieces, original) {
        return range;
    }
    let mut out: Vec<String> = Vec::new();
    let mut position = 0;
    for (i, piece) in pieces.iter().enumerate() {
        let next = pieces.get(i + 1);
        let before = out.last().map_or(ctx.before.to_owned(), |w| w.to_lowercase());
        let before2 = match out.len() {
            0 => ctx.before2.to_owned(),
            1 => ctx.before.to_owned(),
            n => out[n - 2].to_lowercase(),
        };
        let span = &original[position..position + piece.words.len()];
        position += piece.words.len();
        if piece.kind == Kind::Word {
            let word = piece.words[0];
            if next.is_some_and(|p| p.words[0] == word && matches!(p.kind, Kind::Full(_))) {
                continue; // a stutter: "hai hai mươi" -> 20
            }
            if i == 0 && next.is_some() && word != "không" {
                return owned(original); // a range in words ("năm sáu trăm ngàn") stays as spoken
            }
            if (i > 0 && matches!(pieces[i - 1].kind, Kind::Full(_))) || word == "không" {
                out.extend(owned(span)); // the noun after a number, or the word "not" before one
                continue;
            }
        }
        let around = Context {
            before2: &before2,
            before: &before,
            after: next.map_or(ctx.after, |p| p.words[0]),
            after2: next.map_or(ctx.after2, |p| p.words.get(1).copied().unwrap_or("")),
        };
        out.extend(render(piece.words, around, span));
    }
    out
}

/// Whether a digit-by-digit run is written as digits.
fn reads_as_digits(words: &[&str], digits: &str, ctx: Context) -> bool {
    // One word, or two that may be a range ("hai ba người"), needs context to be a numeral.
    if words.len() <= 2
        && !has(SHORT_ONLY, words[words.len() - 1])
        && !(is_two_digit(words) && !has(COUNTERS, ctx.after))
        && !is_numeral_here(words, ctx)
    {
        return false;
    }
    if words.iter().all(|w| *w == "không") && !has(ID_PREV, ctx.before) {
        return false;
    }
    // "một hai ba" is counting, not a code.
    !(matches!(words.len(), 3 | 4) && is_counting(digits) && !is_numeral_here(words, ctx))
}

fn is_counting(digits: &str) -> bool {
    let steps = |by: i16| digits.as_bytes().windows(2).all(|p| i16::from(p[1]) - i16::from(p[0]) == by);
    steps(1) || steps(-1)
}

fn is_digits(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit())
}

/// Whether a lone small number or a two-digit run is a numeral in this context.
fn is_numeral_here(words: &[&str], ctx: Context) -> bool {
    let Context { before2, before, after, after2 } = ctx;
    let is_one = words == ["một"];
    if words.len() == 1 && has(KIN, before) && !has(AFTER, after) {
        return false; // "anh Tư", "chị Ba"
    }
    if words == ["không"] && before != "phẩy" {
        return false; // "không" alone is "not"
    }
    if words.iter().all(|w| *w == "không") && !has(ID_PREV, before) {
        return false;
    }
    if words == ["năm"] && has(YEAR_NOUN_NEXT, after) {
        return false; // "cùng kỳ năm trước"
    }
    if has(TIME_NOUN, before) && has(RATE, before2) && (has(RATE_UNITS, after) || before2 == "mỗi") {
        return false; // "mỗi ngày một lần"
    }
    const BETWEEN: &[&str] = &["đến", "tới", "và", "hoặc", "hay", "với", "xẹt", "xoẹt", "xuyệt", "xuộc", "chéo", "ngang", "nối"];
    if has(BETWEEN, before) && before2.starts_with(|c: char| c.is_ascii_digit()) {
        return true; // the second end of a range: "2 đến bốn"
    }
    if before == "ngày" && is_one && !matches!(after, "tháng" | "") {
        return false; // "ngày một phát triển"
    }
    if before == "tháng" && before2 == "ngày" && words == ["năm"] {
        return false; // "ngày tháng năm sinh"
    }
    if has(STRONG_BEFORE, before) || (before == "giờ" && is_digits(before2)) {
        return true;
    }
    if is_one && has(MOT_ARTICLE, after) {
        return false; // "một số", "một vài"
    }
    let counted = has(COUNTERS, after) && after != before; // "lớp một lớp hai" is a list, not a count
    let pair = format!("{before2} {before}");
    if (has(BEFORE_PAIR, &pair) || has(BEFORE, before)) && !counted && !has(NOT_BEFORE_PAIR, &pair) {
        return true;
    }
    if has(AFTER, after) && !has(unit_compound(after), after2) {
        return true;
    }
    if has(UNIT_STARTS, &format!("{after} {after2}")) || matches!(after, "oát" | "vôn") {
        return true;
    }
    if after == "phần" && after2 == "trăm" {
        return true;
    }
    // "pi bốn", "python ba". "một" after an English word is mostly the article.
    is_foreign(before) && !has(EN_FUNCTION, before) && !counted && (!(is_one || words == ["năm"]) || after.is_empty() || after == before)
}

static VIETNAMESE_ASCII_SYLLABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(?:ngh|ng|nh|ch|gh|gi|kh|ph|qu|th|tr|b|c|d|g|h|k|l|m|n|r|s|t|v|x)?",
        r"(?:oai|oay|oao|oeo|uya|uyu|uay|ai|ao|au|ay|eo|ia|iu|oa|oe|oi|ua|ui|uy|a|e|i|o|u|y)",
        r"(?:ch|ng|nh|c|m|n|p|t)?$"
    ))
    .expect("valid pattern")
});

/// True for a word that cannot be a Vietnamese syllable by spelling ("pi", "iphone", "task").
fn is_foreign(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_alphabetic()) && !VIETNAMESE_ASCII_SYLLABLE.is_match(word)
}
