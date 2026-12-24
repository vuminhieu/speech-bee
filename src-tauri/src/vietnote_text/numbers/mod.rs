//! Turns spoken Vietnamese numbers back into digits: "hai không hai lăm" -> "2025", "ba triệu tư" -> "3,4 triệu".
//!
//! Ported from VietNote ASR (`src/vnasr/itn.py`, https://github.com/kaisye/vietnote-asr, commit aacfa6c,
//! Apache-2.0). `tests/fixtures/spoken-numbers.tsv` holds output of the original to keep the port faithful.

mod lexicon;
mod parse;
mod render;
mod segment;
mod spans;

use fancy_regex::{Captures, Regex};
use lexicon::*;
use parse::{digit_string, parse_number};
use render::{render, Context};
use spans::Mark;
use std::sync::LazyLock;

/// Word joiner: words glued with it are not read as numbers.
const PROTECT: &str = "\u{2060}";

fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("valid pattern")
}

fn alternatives(words: impl Iterator<Item = &'static str>) -> String {
    words.collect::<Vec<_>>().join("|").replace(' ', r"\s")
}

pub fn spoken_to_digits(text: &str) -> String {
    static FIXED_PHRASE: LazyLock<Regex> =
        LazyLock::new(|| pattern(&format!(r"(?i)(?<!\S)({})(?!\S)", alternatives(FIXED.iter().copied()))));
    let text = rewrite_scores(text);
    let text = FIXED_PHRASE.replace_all(&text, |m: &Captures| {
        format!("{PROTECT}{}{PROTECT}", m[0].replace(' ', &format!("{PROTECT} {PROTECT}")))
    });
    let tokens = text.split_whitespace().map(str::to_owned).collect();
    let tokens = join_fractions(join_decimals(expand_contractions(tokens)));
    tidy(rewrite_spans(&tokens).join(" ")).replace(PROTECT, "")
}

fn rewrite_spans(tokens: &[String]) -> Vec<String> {
    let lower: Vec<String> = tokens.iter().map(|t| t.to_lowercase()).collect();
    let word_at = |i: usize| lower.get(i).map_or("", String::as_str);
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let word = word_at(i);
        let before = |out: &[String], back: usize| {
            out.len().checked_sub(back).map(|k| out[k].to_lowercase()).unwrap_or_default()
        };
        let starts = (is_number_word(word) && !has(NO_START, word))
            || (word == "tư" && has(TU_CONTEXT, &before(&out, 1)) && !has(TU_COMPOUND, word_at(i + 1)));
        if !starts {
            out.push(tokens[i].clone());
            i += 1;
            continue;
        }
        let (end, marks) = spans::collect(tokens, i);
        let (after, after2) = (word_at(end), word_at(end + 1));
        if marks.iter().all(|m| matches!(m, Mark::Word(_))) {
            let words: Vec<&str> = lower[i..end].iter().map(String::as_str).collect();
            let original: Vec<&str> = tokens[i..end].iter().map(String::as_str).collect();
            let (b1, b2) = (before(&out, 1), before(&out, 2));
            out.extend(render(&words, Context { before2: &b2, before: &b1, after, after2 }, &original));
        } else {
            let (groups, fillers) = spans::groups(marks);
            for (g, group) in groups.iter().enumerate() {
                let words: Vec<&str> = group.iter().map(String::as_str).collect();
                let next = groups.get(g + 1);
                let (b1, b2) = (before(&out, 1), before(&out, 2));
                let ctx = Context {
                    before2: &b2,
                    before: &b1,
                    after: next.map_or(after, |n| &n[0]),
                    after2: next.map_or(after2, |n| n.get(1).map_or("", String::as_str)),
                };
                out.extend(render(&words, ctx, &words));
                out.extend(fillers.get(g).cloned());
            }
        }
        i = end;
    }
    out
}

/// Two numbers below 100 after a score word: "tỷ số sáu sáu" -> "tỷ số 6-6".
fn rewrite_scores(text: &str) -> String {
    static SCORE: LazyLock<Regex> = LazyLock::new(|| {
        let unit = "(?:không|một|mốt|hai|ba|bốn|tư|năm|lăm|nhăm|sáu|bảy|bẩy|tám|chín)";
        let number =
            format!("(?:(?:hai|ba|bốn|năm|sáu|bảy|bẩy|tám|chín) mươi(?: {unit})?|mười(?: {unit})?|{unit})");
        // Atomic groups read each number whole, so "hai mươi chín" is never split into 20 and 9.
        pattern(&format!(
            r"(?i)(?<!\S)(tỷ số|tỉ số|hòa|hoà|(?:thắng|thua|dẫn)(?: với)?) ((?>{number})) ((?>{number}))(?!\S)"
        ))
    });
    static COUNT_AFTER: LazyLock<Regex> = LazyLock::new(|| {
        pattern(r"(?i)^ (?:trận|bàn|điểm|ván|séc|set|game|lần|người|năm|tuổi|ngày|tháng|giờ|phút|giây|đội)\b")
    });
    static YEAR_AFTER: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?i)^\s*(?:qua|nay|trước|sau|ngoái|tới|rồi|liền|liên tiếp)\b"));
    let value = |phrase: &str| {
        let phrase = phrase.to_lowercase();
        let words: Vec<&str> = phrase.split_whitespace().collect();
        match words[..] {
            [single] if single != "mười" => digit(single),
            _ => parse_number(&words, true),
        }
    };
    SCORE
        .replace_all(text, |m: &Captures| {
            let whole = m.get(0).expect("group 0 always matches");
            let rest = &text[whole.end()..];
            let follows = |p: &Regex| p.is_match(rest).unwrap_or(false);
            if !matches!(m[1].to_lowercase().as_str(), "tỷ số" | "tỉ số") {
                let title = text[..whole.start()].split_whitespace().last().unwrap_or("").to_lowercase();
                // "anh Thắng ba hai" is a name; "thắng hai ba trận" is a range of matches.
                if has(TITLES, &title) || follows(&COUNT_AFTER) {
                    return whole.as_str().to_owned();
                }
            }
            if m[3].to_lowercase().ends_with("năm") && follows(&YEAR_AFTER) {
                return whole.as_str().to_owned(); // "hòa hai năm qua"
            }
            match (value(&m[2]), value(&m[3])) {
                (Some(a), Some(b)) => format!("{} {a}-{b}", &m[1]),
                _ => whole.as_str().to_owned(),
            }
        })
        .into_owned()
}

/// Southern contractions: "hăm ba" = hai mươi ba, "băm sáu" = ba mươi sáu.
fn expand_contractions(tokens: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(tokens.len());
    for (i, token) in tokens.iter().enumerate() {
        let after = tokens.get(i + 1).map(|t| t.to_lowercase()).unwrap_or_default();
        let joins = digit(&after).is_some() && !matches!(after.as_str(), "không" | "linh" | "lẻ" | "năm");
        match token.to_lowercase().as_str() {
            "hăm" if joins => out.extend(["hai".to_owned(), "mươi".to_owned()]),
            "băm" if joins => out.extend(["ba".to_owned(), "mươi".to_owned()]),
            _ => out.push(token.clone()),
        }
    }
    out
}

/// "ba phẩy bốn triệu" -> "3,4 triệu"; "hai chấm không" -> "2.0".
fn join_decimals(tokens: Vec<String>) -> Vec<String> {
    fn value(words: &[String]) -> Option<String> {
        let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        if words == ["không"] {
            return Some("0".to_owned());
        }
        parse_number(&words, true).map(|v| v.to_string()).or_else(|| digit_string(&words))
    }
    let lower: Vec<String> = tokens.iter().map(|t| t.to_lowercase()).collect();
    let is_mark = |i: usize| lower.get(i).is_some_and(|w| matches!(w.as_str(), "phẩy" | "chấm"));
    let in_fraction = |w: &str| digit(w).is_some() || matches!(w, "mười" | "mươi" | "trăm");
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if !is_mark(i) || out.is_empty() {
            out.push(tokens[i].clone());
            i += 1;
            continue;
        }
        // Integer part: the longest run before the mark that reads as one number.
        let mut k = out.len();
        while k > 0 && is_number_word(&out[k - 1].to_lowercase()) {
            k -= 1;
        }
        while k < out.len() && value(&out[k..]).is_none() {
            k += 1;
        }
        let mut j = i + 1;
        while j < tokens.len() && in_fraction(&lower[j]) {
            j += 1;
        }
        // "hai chấm không ba chấm không" is 2.0 and 3.0.
        if j - i > 2 && is_mark(j) {
            j -= 1;
        }
        // "ba phẩy bốn năm" is 3,4 years.
        if j - i == 3 && lower[j - 1] == "năm" && !lower.get(j).is_some_and(|w| is_number_word(w)) {
            j -= 1;
        }
        match (value(&out[k..]), value(&tokens[i + 1..j])) {
            (Some(left), Some(right)) => {
                let mark = if lower[i] == "phẩy" { ',' } else { '.' };
                out.truncate(k);
                out.push(format!("{left}{mark}{right}"));
                i = j;
            }
            _ => {
                out.push(tokens[i].clone());
                i += 1;
            }
        }
    }
    out
}

/// "hai phần ba" -> "2/3": a small numerator below a small denominator.
fn join_fractions(tokens: Vec<String>) -> Vec<String> {
    let part = |word: Option<&String>| match word?.to_lowercase().as_str() {
        "mười" => Some(10),
        "không" | "mốt" | "lăm" | "nhăm" | "bẩy" | "linh" | "lẻ" => None,
        word => digit(word),
    };
    let is_number = |word: Option<&String>| word.is_some_and(|w| is_number_word(&w.to_lowercase()));
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens.get(i + 1).is_some_and(|w| w.to_lowercase() == "phần") {
            if let (Some(a), Some(b)) = (part(tokens.get(i)), part(tokens.get(i + 2))) {
                if a < b && !is_number(tokens.get(i + 3)) && !is_number(out.last()) {
                    out.push(format!("{a}/{b}"));
                    i += 3;
                    continue;
                }
            }
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}

/// Joins codes, addresses, units, year ranges, negatives, decimals and percentages.
fn tidy(text: String) -> String {
    static CODE: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?<!\S)(?<!(?<!\S)\w )(?<!\d )([b-df-hj-np-tvwz]) (\d{1,2})(?!\S)"));
    static SLASH: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?<![\d/])(\d+) (?:gạch )?(?:xẹt|xoẹt|xuyệt|xuộc|chéo) (\d+)\b"));
    static DASH: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b(\d+) gạch (?:ngang|nối) (\d+)\b"));
    static UNIT: LazyLock<Regex> = LazyLock::new(|| {
        pattern(&format!(r"(?i)(?<!\S)(\d+(?:[.,]\d+)?) ({})(?!\S)", alternatives(UNITS.iter().map(|u| u.0))))
    });
    static YEAR_RANGE: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?<!\S)((?:19|20)\d\d)( đến | tới |-| )(\d\d)(?![\d,.%]|\S)"));
    static TERM: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:đoạn|kỳ|kì|khóa|khoá|niên)\s$"));
    static NEGATIVE: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)(?<!\S)âm (\d)"));
    static DECIMAL: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?<![\d,])\b(\d+) phẩy (\d+)\b"));
    static PERCENT: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b(\d+(?:[.,]\d+)?) phần trăm\b"));

    let text = CODE.replace_all(&text, "${1}${2}");
    let text = SLASH.replace_all(&text, "${1}/${2}");
    let text = DASH.replace_all(&text, "${1}-${2}");
    let text = UNIT.replace_all(&text, |m: &Captures| {
        let name = m[2].to_lowercase();
        let symbol = UNITS.iter().find(|u| u.0 == name).map_or(name.as_str(), |u| u.1);
        format!("{} {symbol}", &m[1])
    });
    // "từ 2020 đến 25" -> "2020 đến 2025", "giai đoạn 2021 25" -> "2021-2025".
    let text = YEAR_RANGE.replace_all(&text, |m: &Captures| {
        let (first, separator, short) = (&m[1], &m[2], &m[3]);
        let whole = m.get(0).expect("group 0 always matches");
        // Without "đến" only after a term word: "năm 2020 25 người" is a year and a count.
        let two_numbers = separator == " " && !TERM.is_match(&text[..whole.start()]).unwrap_or(false);
        if short <= &first[2..] || two_numbers {
            return whole.as_str().to_owned();
        }
        let separator = if separator == " " { "-" } else { separator };
        format!("{first}{separator}{}{short}", &first[..2])
    });
    let text = NEGATIVE.replace_all(&text, "-${1}");
    let text = DECIMAL.replace_all(&text, "${1},${2}");
    PERCENT.replace_all(&text, "${1}%").into_owned()
}

#[cfg(test)]
mod tests {
    use super::spoken_to_digits;

    /// Set SPOKEN_NUMBERS_TSV to compare against a larger file of original output.
    #[test]
    fn matches_the_original_implementation() {
        let path = std::env::var("SPOKEN_NUMBERS_TSV")
            .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/spoken-numbers.tsv").into());
        let cases = std::fs::read_to_string(path).unwrap();
        let mut total = 0;
        let mut wrong = Vec::new();
        for line in cases.lines() {
            let (spoken, written) = line.split_once('\t').unwrap();
            let got = spoken_to_digits(spoken);
            total += 1;
            if got != written {
                wrong.push(format!("  spoken: {spoken}\n  want:   {written}\n  got:    {got}"));
            }
        }
        assert!(wrong.is_empty(), "{} of {total} differ:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n\n"));
        assert!(total > 100);
    }
}
