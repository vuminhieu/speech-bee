//! Tells the logo that TikTok draws into its videos from subtitles: its name, and the channel below it. They change
//! their place every few seconds, so they are not always there like the name of a station.

/// The texts of one picture without those of the logo. `seen` tells what a text says, and its left and right end in
/// shares of the width.
pub fn without_logos<T>(mut texts: Vec<T>, seen: impl Fn(&T) -> (&str, f64, f64)) -> Vec<T> {
    let has_channel = texts.iter().any(|text| is_channel(seen(text).0));
    texts.retain(|text| {
        let (text, left, right) = seen(text);
        // Alone in the middle, the name may be all that somebody says.
        let is_beside = right < 0.5 || left > 0.5;
        !(is_channel(text) || (is_name(text) && (is_beside || has_channel)))
    });
    texts
}

/// Letters are read as large or small ones by chance.
fn is_name(text: &str) -> bool {
    text.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).eq("tiktok".chars())
}

/// "@somebody", also right behind the name.
fn is_channel(text: &str) -> bool {
    let Some((name, channel)) = text.split_once('@') else { return false };
    let channel = channel.trim();
    (name.trim().is_empty() || is_name(name)) && channel.len() >= 2 && channel.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

/// Whether some of it may be from a logo. Also true for a subtitle about TikTok.
pub fn may_have_logo(text: &str) -> bool {
    text.to_lowercase().contains("tiktok") || text.split_whitespace().any(|word| word.starts_with('@'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(texts: &[(&'static str, f64, f64)]) -> Vec<&'static str> {
        without_logos(texts.to_vec(), |&(text, left, right)| (text, left, right)).into_iter().map(|(text, ..)| text).collect()
    }

    #[test]
    fn the_logo_goes_and_the_subtitle_beside_it_stays() {
        // As they were read in a video.
        for name in ["TikTok", "TiKTOK", "TikTOk", "TikToK", " Tik Tok"] {
            assert_eq!(left(&[(name, 0.01, 0.15), ("@hatrickr72nd", 0.01, 0.16), ("14-year-old", 0.37, 0.59)]), ["14-year-old"], "{name}");
        }
        // The channel was not read this time, or both were read as one.
        assert_eq!(left(&[("TikTok", 0.03, 0.15), ("I saw", 0.42, 0.54)]), ["I saw"]);
        assert_eq!(left(&[("TikTok", 0.85, 0.98), ("你好", 0.42, 0.54)]), ["你好"]);
        assert!(left(&[("TikTok @some.name_1", 0.02, 0.4)]).is_empty());
        // Videos end with the logo in the middle.
        assert!(left(&[("TikTok", 0.4, 0.6), ("@ hatrickr72nd", 0.38, 0.62)]).is_empty());
    }

    #[test]
    fn what_somebody_says_about_it_stays() {
        let said = [("I saw it on TikTok", 0.3, 0.7), ("TikTok?", 0.1, 0.2), ("TikTok", 0.42, 0.58), ("Meet me @ 5", 0.3, 0.6), ("@", 0.5, 0.52), ("@某某你在吗", 0.1, 0.3), ("a@b.com", 0.1, 0.3)];
        for one in said {
            assert_eq!(left(&[one]), [one.0]);
        }
    }

    #[test]
    fn earlier_results_are_only_doubted_where_a_logo_may_be() {
        assert!(may_have_logo("TikTok @hatrickr72nd") && may_have_logo("TikTOk 14-year-old") && may_have_logo("@name Hello"));
        assert!(!may_have_logo("I saw") && !may_have_logo("Tik") && !may_have_logo("你好"));
    }
}
