//! Splits a run of number words into the numbers it holds.

use super::lexicon::{digit, has, is_structure, scale, ID_PREV, SHORT_ONLY};
use super::parse::{colloquial_year, digit_string, parse_below_thousand, parse_number, year};

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Read with structure words: "hai mươi lăm".
    Full(i64),
    /// Read digit by digit: "hai không hai lăm".
    Digits(String),
    /// A lone word next to a number, usually a noun ("hai mươi | năm").
    Word,
}

#[derive(Clone, Debug)]
pub struct Piece<'a> {
    pub words: &'a [&'a str],
    pub kind: Kind,
}

pub fn classify(words: &[&str], short: bool) -> Option<Kind> {
    if words.iter().any(|w| is_structure(w)) {
        return parse_number(words, short).or_else(|| colloquial_year(words)).map(Kind::Full);
    }
    if let &[a, b] = words {
        if has(SHORT_ONLY, b) && !has(SHORT_ONLY, a) {
            if let Some(tens) = digit(a).filter(|&d| d >= 2) {
                return Some(Kind::Full(tens * 10 + digit(b)?)); // "hai mốt" = 21
            }
        }
    }
    digit_string(words).map(Kind::Digits)
}

/// The split with the fewest pieces, or None when there is no clean one. A lone digit word may only stand at
/// either end; one in the middle means the speaker restarted, which `repair` handles.
pub fn segment<'a>(words: &'a [&'a str]) -> Option<Vec<Piece<'a>>> {
    let n = words.len();
    let mut best: Vec<Option<(f64, Vec<Piece<'a>>)>> = vec![None; n + 1];
    best[0] = Some((0.0, Vec::new()));
    for end in 1..=n {
        for start in (0..end).rev() {
            let Some((cost_before, before)) = &best[start] else { continue };
            let piece = &words[start..end];
            let (kind, cost) = match classify(piece, false) {
                Some(Kind::Full(value)) => (Kind::Full(value), 1.0),
                Some(Kind::Digits(digits)) if piece.len() > 1 => (Kind::Digits(digits), 1.2 + 0.05 * piece.len() as f64),
                _ => {
                    // Also the noun "năm" right after a full number: "một trăm hai mươi | năm | một trăm ...".
                    let after_full = matches!(before.last(), Some(Piece { kind: Kind::Full(_), .. }));
                    let at_edge = start == 0 || end == n || (piece[0] == "năm" && after_full);
                    if piece.len() != 1 || digit(piece[0]).is_none() || has(SHORT_ONLY, piece[0]) || !at_edge {
                        continue;
                    }
                    (Kind::Word, 1.1)
                }
            };
            let total = cost_before + cost;
            if best[end].as_ref().is_none_or(|(current, _)| total < current - 1e-9) {
                let mut pieces = before.clone();
                pieces.push(Piece { words: piece, kind });
                best[end] = Some((total, pieces));
            }
        }
    }
    best.pop().flatten().map(|(_, pieces)| pieces)
}

/// Phone numbers read in groups, accepted only at 9 to 11 digits starting with 0.
pub fn phone_number(words: &[&str]) -> Option<String> {
    if words.first() != Some(&"không") || words.iter().any(|w| scale(w).is_some() || *w == "rưỡi") {
        return None;
    }
    let mut digits = String::new();
    let mut i = 0;
    while i < words.len() {
        let (value, end) = (i + 1..=words.len().min(i + 7)).rev().find_map(|end| {
            let group = &words[i..end];
            let full = group.iter().any(|w| is_structure(w)).then(|| parse_below_thousand(group, false, false)).flatten();
            let single = || match group {
                [w] if !matches!(*w, "linh" | "lẻ") => digit(w),
                _ => None,
            };
            full.or_else(single).map(|value| (value, end))
        })?;
        digits += &value.to_string();
        i = end;
    }
    (9..=11).contains(&digits.len()).then_some(digits)
}

/// A restart inside a number: "một nghìn chín trăm bốn bảy mươi lăm" = 1975, "bốn" was abandoned.
pub fn repair(words: &[&str]) -> Option<i64> {
    (1..words.len().saturating_sub(1)).find_map(|k| {
        let next = words[k + 1];
        if digit(words[k]).is_none() || !is_structure(words[k - 1]) || digit(next).is_none() || has(SHORT_ONLY, next) {
            return None;
        }
        parse_number(&[&words[..k], &words[k + 1..]].concat(), false)
    })
}

/// Where a span ends before "năm" and a year: "tháng mười hai | năm hai nghìn không trăm mười ba".
pub fn split_before_year(words: &[&str]) -> Option<usize> {
    let n = words.len();
    if n > 6 && digit_string(words).is_some() {
        return None; // a long digit run is a phone number or code
    }
    (1..n.saturating_sub(1)).find(|&k| words[k] == "năm" && (k + 2..=n).rev().any(|end| year(&words[k + 1..end]).is_some()))
}

/// Short digit runs where "năm" is the noun year: "tháng năm năm nay", "hai ba năm".
pub fn split_before_year_noun(words: &[&str], prev: &str) -> Option<usize> {
    if !(2..=4).contains(&words.len()) || !words[1..].contains(&"năm") || words.iter().any(|w| is_structure(w)) {
        return None;
    }
    if matches!(prev, "tháng" | "ngày" | "mùng" | "mồng") && words[1] == "năm" {
        return Some(1);
    }
    (words.last() == Some(&"năm") && !has(ID_PREV, prev)).then(|| words.len() - 1)
}
