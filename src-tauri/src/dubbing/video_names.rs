//! What dubbed videos and the episodes of a film are called. The window shows these names before the work begins, so
//! `src/lib/video-names.ts` follows the same rules, and both are checked with `tests/fixtures/video-names.json`.

use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};
use unicode_normalization::UnicodeNormalization;

/// A name that Windows takes, to be followed by more, such as ` (tiếng Việt).mp4`. `None` when nothing of it is left.
pub fn safe_file_name(name: &str) -> Option<String> {
    let is_refused = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    let spaced = name.replace(is_refused, " ").split_whitespace().collect::<Vec<_>>().join(" ");
    // Letters with accents typed apart look the same, but would be another file.
    let composed: String = spaced.nfc().collect();
    let name = composed.trim_end_matches(['.', ' ']);
    // Windows only looks at what is before the first dot.
    let first = name.split('.').next().unwrap_or_default().trim_end();
    let marked = if is_reserved(first) { format!("{first}_{}", &name[first.len()..]) } else { name.to_owned() };
    Some(marked).filter(|name| !name.is_empty())
}

/// Names of devices, which no file can have.
pub(super) fn is_reserved(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let is_port = |rest: &str| rest.chars().count() == 1 && rest.contains(['1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³']);
    ["CON", "PRN", "AUX", "NUL"].contains(&&*name) || ["COM", "LPT"].iter().any(|port| name.strip_prefix(port).is_some_and(is_port))
}

/// Which part of a film a video is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Episode {
    One(u16),
    /// Several in one video.
    Several(u16, u16),
    /// One between two others, such as `7.5`. What is after the dot stays as it was typed.
    Between(u16, String),
}

impl FromStr for Episode {
    type Err = String;

    fn from_str(typed: &str) -> Result<Self, String> {
        let number = |digits: &str| Some(digits).filter(|digits| (1..=4).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()))?.parse::<u16>().ok();
        let typed = typed.trim();
        let found = if let Some((first, last)) = typed.split_once('-') {
            number(first).zip(number(last)).filter(|(first, last)| first < last).map(|(first, last)| Self::Several(first, last))
        } else if let Some((before, part)) = typed.split_once('.') {
            number(before).zip(number(part)).map(|(before, value)| if value == 0 { Self::One(before) } else { Self::Between(before, part.to_owned()) })
        } else {
            number(typed).map(Self::One)
        };
        found.ok_or_else(|| "Số tập phải là số như 7, hoặc 7-8 khi một tệp có hai tập.".into())
    }
}

impl TryFrom<String> for Episode {
    type Error = String;

    fn try_from(saved: String) -> Result<Self, String> {
        saved.parse()
    }
}

impl From<Episode> for String {
    fn from(episode: Episode) -> Self {
        episode.to_string()
    }
}

/// As it is saved: `7`, `7-8` or `7.5`.
impl fmt::Display for Episode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.padded(1))
    }
}

impl Episode {
    /// Both have the same part of the film.
    pub fn clashes(&self, other: &Self) -> bool {
        match (self.whole(), other.whole()) {
            (Some((first, last)), Some((other_first, other_last))) => first <= other_last && other_first <= last,
            _ => self == other,
        }
    }

    fn whole(&self) -> Option<(u16, u16)> {
        match *self {
            Self::One(number) => Some((number, number)),
            Self::Several(first, last) => Some((first, last)),
            Self::Between(..) => None,
        }
    }

    fn padded(&self, digits: usize) -> String {
        match self {
            Self::One(number) => format!("{number:0digits$}"),
            Self::Several(first, last) => format!("{first:0digits$}-{last:0digits$}"),
            Self::Between(before, part) => format!("{before:0digits$}.{part}"),
        }
    }
}

/// How many digits numbers of a film with these episodes get, so that files are sorted right everywhere.
pub fn digits_for(episodes: &[Episode]) -> usize {
    let largest = episodes.iter().map(|episode| match *episode {
        Episode::One(number) | Episode::Several(_, number) | Episode::Between(number, _) => number,
    });
    largest.max().map_or(0, |number| number.to_string().len()).max(2)
}

/// `Đường Về - Tập 07`
pub fn episode_title(film: &str, episode: &Episode, digits: usize) -> String {
    format!("{film} - Tập {}", episode.padded(digits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn cases(kind: &str) -> Vec<Value> {
        let all: Value = serde_json::from_str(include_str!("../../tests/fixtures/video-names.json")).unwrap();
        all[kind].as_array().unwrap().clone()
    }

    fn episode(case: &Value) -> Episode {
        case.as_str().unwrap().parse().unwrap()
    }

    #[test]
    fn a_name_becomes_one_that_windows_takes() {
        for case in cases("safe") {
            assert_eq!(safe_file_name(case["typed"].as_str().unwrap()).as_deref(), case["safe"].as_str(), "{case}");
        }
    }

    #[test]
    fn what_is_typed_as_an_episode_is_understood_or_refused() {
        for case in cases("episodes") {
            let typed: Result<Episode, _> = case["typed"].as_str().unwrap().parse();
            assert_eq!(typed.ok().map(|episode| episode.to_string()).as_deref(), case["episode"].as_str(), "{case}");
        }
    }

    #[test]
    fn episodes_that_share_a_number_clash() {
        for case in cases("clashes") {
            let (a, b) = (episode(&case["a"]), episode(&case["b"]));
            assert!([a.clashes(&b), b.clashes(&a)].iter().all(|&clash| Some(clash) == case["clash"].as_bool()), "{case}");
        }
    }

    #[test]
    fn episodes_are_called_by_their_film_and_number() {
        for case in cases("digits") {
            let episodes: Vec<_> = case["episodes"].as_array().unwrap().iter().map(episode).collect();
            assert_eq!(Some(digits_for(&episodes) as u64), case["digits"].as_u64(), "{case}");
        }
        for case in cases("titles") {
            let title = episode_title(case["film"].as_str().unwrap(), &episode(&case["episode"]), case["digits"].as_u64().unwrap() as usize);
            assert_eq!(Some(&*title), case["title"].as_str());
        }
    }
}
