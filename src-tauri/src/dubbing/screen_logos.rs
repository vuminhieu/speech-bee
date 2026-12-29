//! Tells the logo that TikTok draws into its videos from subtitles: its name, and the channel below it. They change
//! their place every few seconds, so they are not always there like the name of a station.

use super::screen_rows::Rect;

/// The texts of one picture that is so wide, without those of the logo. `seen` tells what a text says and where it is.
pub fn without_logos<T>(texts: Vec<T>, width: usize, seen: impl Fn(&T) -> (&str, Rect)) -> Vec<T> {
    let seen: Vec<_> = texts.iter().map(seen).collect();
    let words: Vec<Rect> = seen.iter().filter(|(text, _)| !is_name(text) && !is_channel(text)).map(|&(_, place)| place).collect();
    // One subtitle can be found in parts, and the last word may be this one.
    let is_said = |place: Rect| words.iter().any(|&word| belong_together(word, place));
    let has_channel = seen.iter().any(|&(text, place)| is_channel(text) && !is_said(place));
    let stays = |&(text, place): &(&str, Rect)| {
        // Alone in the middle, the name may be all that somebody says.
        let is_beside = place.right * 2 < width || place.left * 2 > width;
        let is_logo = is_channel(text) || (is_name(text) && (is_beside || has_channel));
        !is_logo || is_said(place)
    };
    let stay: Vec<bool> = seen.iter().map(stays).collect();
    texts.into_iter().zip(stay).filter_map(|(text, stays)| stays.then_some(text)).collect()
}

/// Whether two texts are as near to each other as the words and rows of one subtitle.
fn belong_together(a: Rect, b: Rect) -> bool {
    let between = |from: usize, until: usize| from.saturating_sub(until);
    let beside = between(a.left, b.right).max(between(b.left, a.right));
    let above = between(a.top, b.bottom).max(between(b.top, a.bottom));
    let height = a.height().min(b.height());
    beside < height && above * 2 < height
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

    const WIDTH: usize = 688;

    /// Each with its left and right end and its top. All are 30 high.
    fn left(texts: &[(&'static str, usize, usize, usize)]) -> Vec<&'static str> {
        without_logos(texts.to_vec(), WIDTH, |&(text, left, right, top)| (text, Rect { left, top, right, bottom: top + 30 })).into_iter().map(|(text, ..)| text).collect()
    }

    #[test]
    fn the_logo_goes_and_the_subtitle_beside_it_stays() {
        // As they were read in a video.
        for name in ["TikTok", "TiKTOK", "TikTOk", "TikToK", " Tik Tok"] {
            assert_eq!(left(&[(name, 10, 106, 2), ("@hatrickr72nd", 8, 109, 33), ("14-year-old", 255, 409, 67)]), ["14-year-old"], "{name}");
        }
        // The channel was not read this time, or both were read as one.
        assert_eq!(left(&[("TikTok", 22, 106, 4), ("I saw", 289, 370, 68)]), ["I saw"]);
        assert_eq!(left(&[("TikTok", 580, 676, 4), ("你好", 289, 370, 68)]), ["你好"]);
        assert!(left(&[("TikTok @some.name_1", 10, 270, 2)]).is_empty());
        // Videos end with the logo in the middle.
        assert!(left(&[("TikTok", 280, 400, 2), ("@ hatrickr72nd", 260, 420, 33)]).is_empty());
    }

    #[test]
    fn what_somebody_says_about_it_stays() {
        for text in ["I saw it on TikTok", "TikTok?", "Meet me @ 5", "@", "@某某你在吗", "a@b.com"] {
            assert_eq!(left(&[(text, 10, 200, 60)]), [text]);
        }
        assert_eq!(left(&[("TikTok", 290, 390, 60)]), ["TikTok"]);
        // One subtitle in two parts, while the logo is there too.
        let parts = [("I saw it on", 200, 380, 60), ("TikTok", 390, 480, 61), ("TikTok", 10, 106, 2), ("@hatrickr72nd", 8, 109, 33)];
        assert_eq!(left(&parts), ["I saw it on", "TikTok"]);
        // The second row of one that starts at the left, and a channel that is talked about.
        assert_eq!(left(&[("I saw it on", 40, 220, 40), ("TikTok", 40, 130, 72)]).len(), 2);
        assert_eq!(left(&[("I follow", 200, 330, 60), ("@mrbeast", 340, 480, 60)]).len(), 2);
    }

    #[test]
    fn earlier_results_are_only_doubted_where_a_logo_may_be() {
        assert!(may_have_logo("TikTok @hatrickr72nd") && may_have_logo("TikTOk 14-year-old") && may_have_logo("@name Hello"));
        assert!(!may_have_logo("I saw") && !may_have_logo("Tik") && !may_have_logo("你好"));
    }
}
