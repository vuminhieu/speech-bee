//! Reads one spoken number into a value.

use super::lexicon::{digit, has, is_structure, scale, SHORT_ONLY};

fn is_link(word: &str) -> bool {
    matches!(word, "linh" | "lẻ")
}

fn is_short(word: &str) -> bool {
    has(SHORT_ONLY, word)
}

/// "hai tám" = 28: two digits read without "mươi" that are neither neighbours (a range) nor repeats.
pub fn is_two_digit(words: &[&str]) -> bool {
    let &[a, b] = words else { return false };
    // Not after "năm": "năm ba cái" (a few), "năm bảy lần" (several times).
    if matches!(a, "không" | "một" | "mốt" | "linh" | "lẻ" | "năm") || matches!(b, "không" | "linh" | "lẻ") {
        return false;
    }
    matches!((digit(a), digit(b)), (Some(a), Some(b)) if (a - b).abs() > 1)
}

/// A reading below 1000. `head` marks the group before a scale word, where "sáu tư" is 64.
pub fn parse_below_thousand(words: &[&str], short: bool, head: bool) -> Option<i64> {
    let (&first, n) = (words.first()?, words.len());
    let (mut value, mut used) = (0, 0);
    if n > 1 && !is_short(first) && words[1] == "trăm" && digit(first).is_some() {
        value = digit(first)? * 100;
        used = 2;
        if n > 2 && is_link(words[2]) {
            return (n == 4 && !is_short(words[3])).then(|| digit(words[3])).flatten().map(|d| value + d);
        }
    } else if first == "trăm" && short && n > 1 {
        value = 100; // "trăm hai" = 120: the "một" dropped
        used = 1;
    }
    if used == n {
        return Some(value);
    }
    let rest = &words[used..];
    let after_hundred = used > 0;
    if after_hundred && short && rest.len() == 1 {
        // "một trăm hai" = 120. Not "năm" (a hundred years) nor "một"/"không" (too often the next word).
        if rest[0] == "rưỡi" {
            return Some(value + 50);
        }
        if let Some(d) = digit(rest[0]) {
            if !matches!(rest[0], "không" | "một" | "năm" | "linh" | "lẻ") {
                return Some(value + d * 10);
            }
        }
    }
    if let &[a, b] = rest {
        let digits = digit(a).zip(digit(b));
        if let Some((x, y)) = digits {
            // "một trăm bốn lăm" = 145: "mươi" dropped after "trăm".
            if after_hundred
                && (short || is_short(b))
                && !matches!(a, "không" | "linh" | "lẻ" | "lăm" | "mốt")
                && !matches!(b, "linh" | "lẻ" | "không")
            {
                return Some(value + x * 10 + y);
            }
            if head && !after_hundred && short && (is_two_digit(rest) || (is_short(b) && x >= 2)) {
                return Some(x * 10 + y); // "sáu tư nghìn" = 64.000
            }
        }
        if b == "chục" && !is_short(a) {
            if let Some(x) = digit(a).filter(|&x| x != 0) {
                return Some(value + x * 10);
            }
        }
    }
    let (tens, next) = if rest[0] == "mười" {
        (10, 1)
    } else if rest.len() >= 2 && rest[1] == "mươi" && !is_short(rest[0]) && digit(rest[0]).is_some_and(|d| d >= 2) {
        (digit(rest[0])? * 10, 2)
    } else if rest.len() == 1 && !is_link(rest[0]) && !is_short(rest[0]) {
        // "một trăm năm" is 100 years: a bare digit after "trăm" is not part of the number.
        return if after_hundred { None } else { digit(rest[0]) };
    } else {
        return None;
    };
    if next == rest.len() {
        return Some(value + tens);
    }
    // "hai mươi năm" is twenty years; five after tens is "lăm".
    let last = rest[next];
    if next + 1 == rest.len() && !matches!(last, "linh" | "lẻ" | "năm" | "không") && !(last == "mốt" && tens == 10) {
        return digit(last).map(|d| value + tens + d);
    }
    None
}

const SCALE_ORDER: [&[&str]; 3] = [&["tỷ", "tỉ"], &["triệu"], &["nghìn", "ngàn"]];

fn parse_scaled(words: &[&str], level: usize, short: bool) -> Option<i64> {
    for (index, names) in SCALE_ORDER.iter().enumerate().skip(level) {
        let Some(at) = words.iter().position(|w| has(names, w)) else { continue };
        if at == 0 {
            return None;
        }
        let size = scale(names[0])?;
        let left = &words[..at];
        // "mười một nghìn sáu trăm tỷ" = 11.600 tỷ
        let left = if index == 0 && left.iter().any(|w| matches!(*w, "nghìn" | "ngàn")) {
            parse_scaled(left, 2, short)?
        } else {
            parse_below_thousand(left, short, true)?
        };
        if left == 0 && level == 0 && index == 0 {
            return None;
        }
        let right = &words[at + 1..];
        return match right {
            [] => Some(left * size),
            [last] if !is_structure(last) => {
                if !short {
                    return None;
                }
                if *last == "rưỡi" {
                    return Some(left * size + size / 2);
                }
                // "ba triệu tư" = 3,4 triệu. Not "năm" (years) nor "một" ("hai triệu một tháng").
                if matches!(*last, "không" | "một" | "năm" | "linh" | "lẻ") {
                    return None;
                }
                digit(last).map(|d| left * size + d * size / 10)
            }
            _ => parse_scaled(right, index + 1, short).map(|rest| left * size + rest),
        };
    }
    parse_below_thousand(words, short, false)
}

/// A full spoken number. `short = false` refuses shortened readings ("trăm hai"); years use it.
pub fn parse_number(words: &[&str], short: bool) -> Option<i64> {
    if !words.iter().any(|w| is_structure(w)) {
        return None;
    }
    parse_scaled(words, 0, short)
}

/// Digits read one by one: "hai không hai lăm" -> "2025".
pub fn digit_string(words: &[&str]) -> Option<String> {
    if words.is_empty() {
        return None;
    }
    let last = words.len() - 1;
    words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            // "tư", "lăm", "mốt" only follow a tens digit.
            let misplaced = last > 0 && is_short(w) && (i == 0 || i != last);
            if is_link(w) || misplaced {
                return None;
            }
            digit(w).map(|d| char::from(b'0' + d as u8))
        })
        .collect()
}

fn with_separators(value: i64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Writes a value the Vietnamese way: "3,4 triệu", "250.000", "2025".
pub fn format_value(value: i64) -> Vec<String> {
    for (size, word) in [(1_000_000_000, "tỷ"), (1_000_000, "triệu")] {
        if value >= size {
            let (whole, rest) = (value / size, value % size);
            if rest % (size / 1000) != 0 {
                return vec![with_separators(value)];
            }
            let fraction = format!("{:03}", rest / (size / 1000));
            let fraction = fraction.trim_end_matches('0');
            let head = with_separators(whole);
            let number = if fraction.is_empty() { head } else { format!("{head},{fraction}") };
            return vec![number, word.to_owned()];
        }
    }
    // 1000 to 2100 stay plain because they are usually years.
    vec![if value > 2100 { with_separators(value) } else { value.to_string() }]
}

/// Years the way people say them: "hai nghìn hai mốt" = 2021, "hai không năm mươi" = 2050.
pub fn colloquial_year(words: &[&str]) -> Option<i64> {
    let is_thousand = |w: &str| matches!(w, "nghìn" | "ngàn");
    let two_digits = |words: &[&str]| digit_string(words).filter(|d| d.len() == 2);
    if words.len() == 4 && words[0] == "hai" && is_thousand(words[1]) && words[2] != "không" {
        if let Some(tail) = two_digits(&words[2..]) {
            return Some(2000 + tail.parse::<i64>().ok()?);
        }
    }
    if words.len() == 6 && matches!(words[0], "một" | "hai") && is_thousand(words[1]) && words[2..4] == ["không", "trăm"] {
        if let Some(tail) = two_digits(&words[4..]).filter(|d| !d.starts_with('0')) {
            return Some(digit(words[0])? * 1000 + tail.parse::<i64>().ok()?);
        }
    }
    if words.len() >= 3 && (words[..2] == ["hai", "không"] || words[..2] == ["một", "chín"]) {
        if let Some(rest) = parse_number(&words[2..], false).filter(|r| (10..=99).contains(r)) {
            return Some(if words[0] == "hai" { 2000 } else { 1900 } + rest);
        }
    }
    None
}

/// A year from 1000 to 2999, read in full or digit by digit.
pub fn year(words: &[&str]) -> Option<i64> {
    let n = words.len();
    let mut value = parse_number(words, false);
    if value.is_none() && n >= 4 && words[n - 3] == "trăm" && words[n - 2..].iter().all(|w| digit(w).is_some()) {
        value = parse_number(words, true); // "một nghìn ba trăm ba ba" = 1333
    }
    value
        .or_else(|| colloquial_year(words))
        .or_else(|| digit_string(words).filter(|d| d.len() == 4 && !d.starts_with('0'))?.parse().ok())
        .filter(|v| (1000..=2999).contains(v))
}
