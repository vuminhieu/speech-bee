//! When the subtitles of the original are in the picture, so that they are covered only then.

use super::{
    look::Cover,
    project::Language,
    screen_logos::may_have_logo,
    screen_rows::{fixed, Shown},
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

/// Part of the picture, in shares of its width and height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// From when until when, in seconds.
pub type Times = Vec<(f64, f64)>;

/// What was found in the picture of a video.
#[derive(Debug, Serialize, Deserialize)]
pub struct ScreenText {
    pub language: Language,
    /// Where the subtitles are. `None` when there are none.
    pub area: Option<Area>,
    pub shown: Vec<Shown>,
    /// From when until when anything is written there, also what could not be read well or is in another language.
    pub written: Times,
    /// Logos were left out. Earlier versions took them for subtitles.
    #[serde(default)]
    pub without_logos: bool,
}

impl ScreenText {
    /// `None` when nobody looked for this language yet, or an earlier version did, which kept less or may have read a
    /// logo. Everything else it found is still used: reading a whole film again takes long.
    pub fn open(path: &Path, language: Language) -> Option<Self> {
        let found: Self = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        let is_doubtful = !found.without_logos && found.shown.iter().any(|shown| may_have_logo(&shown.text));
        (found.language == language && !is_doubtful).then_some(found)
    }

    /// When to cover this area. `None` when that cannot be told, and it has to be covered all the time: without
    /// subtitles, or when the user covers something else, such as the name of a station.
    pub fn times_for(&self, cover: &Cover, seconds: f64) -> Option<Times> {
        let area = self.area?;
        let meet = |a: f64, a_length: f64, b: f64, b_length: f64| a < b + b_length && b < a + a_length;
        let meets = meet(cover.x, cover.width, area.x, area.width) && meet(cover.y, cover.height, area.y, area.height);
        Some(times(&self.written, seconds)).filter(|times| meets && !times.is_empty())
    }
}

/// From when until when something is written, without what always stays there. `pictures` has the texts of each picture,
/// and there is one `every` so many seconds.
pub fn written(pictures: &[Vec<String>], every: f64) -> Times {
    // Not by their place: the lines of a song can all be equally long.
    let fixed = fixed(pictures.iter().flatten(), pictures.len());
    let mut spans: Times = Vec::new();
    let mut before = false;
    for (i, texts) in pictures.iter().enumerate() {
        let is_there = texts.iter().any(|text| !fixed.contains(text));
        let until = (i + 1) as f64 * every;
        match spans.last_mut() {
            Some(last) if is_there && before => last.1 = until,
            _ if is_there => spans.push((i as f64 * every, until)),
            _ => {}
        }
        before = is_there;
    }
    spans
}

/// When to cover what is written at these times: a little longer, because there are only a few pictures for each second.
fn times(written: &[(f64, f64)], seconds: f64) -> Times {
    /// Measured: without it one of eight pictures with subtitles was not covered, and none with 0.34.
    const LONGER: f64 = 0.5;
    /// Going away for less than this would only flicker.
    const GAP: f64 = 1.0;
    let mut times: Times = Vec::new();
    for &(from, until) in written {
        let (from, until) = (from - LONGER, until + LONGER);
        match times.last_mut() {
            Some(last) if from - last.1 < GAP => last.1 = last.1.max(until),
            _ => times.push((from, until)),
        }
    }
    if let Some(first) = times.first_mut().filter(|first| first.0 < GAP) {
        first.0 = 0.0;
    }
    if let Some(last) = times.last_mut().filter(|last| seconds - last.1 < GAP) {
        // The length that a file tells is not always the exact one.
        last.1 = seconds + 60.0;
    }
    times
}

/// Turns a filter of ffmpeg on and off, for its filter `sendcmd`. All of it in the call of ffmpeg would be longer than
/// Windows allows.
pub fn switches(times: &[(f64, f64)], filter: &str) -> String {
    times.iter().map(|(from, until)| format!("{from:.3} {filter} enable 1;\n{until:.3} {filter} enable 0;\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f64, y: f64) -> Area {
        Area { x, y, width: 0.6, height: 0.1 }
    }

    fn found(area: Option<Area>) -> ScreenText {
        ScreenText { language: Language::Chinese, area, shown: Vec::new(), written: vec![(10.0, 12.0)], without_logos: true }
    }

    #[test]
    fn covers_a_little_longer_and_does_not_flicker() {
        assert_eq!(times(&[(10.0, 12.0), (13.5, 14.0), (17.0, 18.0)], 60.0), [(9.5, 14.5), (16.5, 18.5)]);
        // From the beginning, and until whatever the end is.
        assert_eq!(times(&[(1.0, 2.0), (57.0, 59.0)], 60.0), [(0.0, 2.5), (56.5, 120.0)]);
        assert!(times(&[], 60.0).is_empty());
    }

    #[test]
    fn what_cannot_be_told_is_covered_all_the_time() {
        let cover = |x, y| Cover { x, y, width: 0.5, height: 0.1, solid: false, timed: true };
        assert_eq!(found(Some(area(0.2, 0.8))).times_for(&cover(0.3, 0.85), 60.0), Some(vec![(9.5, 12.5)]));
        // The name of a station in a corner, a video without subtitles, and one where nothing was found.
        assert_eq!(found(Some(area(0.2, 0.8))).times_for(&cover(0.3, 0.0), 60.0), None);
        assert_eq!(found(None).times_for(&cover(0.3, 0.85), 60.0), None);
        assert_eq!(ScreenText { written: Vec::new(), ..found(Some(area(0.2, 0.8))) }.times_for(&cover(0.3, 0.85), 60.0), None);
    }

    #[test]
    fn what_is_always_there_does_not_count() {
        let logo = || "TV5".to_owned();
        let pictures: Vec<_> = (0..100).map(|i| if (30..36).contains(&i) { vec![logo(), "你好".into()] } else { vec![logo()] }).collect();
        assert_eq!(written(&pictures, 0.5), [(15.0, 18.0)]);
        // Too short to tell, so it is rather covered.
        assert_eq!(written(&pictures[..20], 0.5), [(0.0, 10.0)]);
        assert!(written(&[], 0.5).is_empty());
        // A song has one line after the other, at the same place and equally long.
        let song: Vec<_> = (0..200).map(|i| vec![format!("第{}句", i / 10)]).collect();
        assert_eq!(written(&song, 0.5), [(0.0, 100.0)]);
    }

    #[test]
    fn results_of_earlier_versions_and_other_languages_are_not_used() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4().simple()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("screen-text.json");
        assert!(ScreenText::open(&path, Language::Chinese).is_none());
        fs::write(&path, r#"[{"from":1.0,"until":2.0,"text":"好"}]"#).unwrap();
        assert!(ScreenText::open(&path, Language::Chinese).is_none());
        fs::write(&path, serde_json::to_vec(&found(None)).unwrap()).unwrap();
        assert!(ScreenText::open(&path, Language::Chinese).is_some() && ScreenText::open(&path, Language::English).is_none());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_results_that_may_have_a_logo_are_made_again() {
        let path = std::env::temp_dir().join(format!("speech-bee-{}.json", uuid::Uuid::new_v4().simple()));
        let is_used = |text: &str, without_logos| {
            let shown = vec![Shown { from: 1.0, until: 2.0, text: text.into() }];
            fs::write(&path, serde_json::to_vec(&ScreenText { shown, without_logos, ..found(None) }).unwrap()).unwrap();
            ScreenText::open(&path, Language::Chinese).is_some()
        };
        // The last one is a subtitle about it, and is not read again every time.
        assert_eq!([is_used("你好", false), is_used("TikTok @name", false), is_used("看TikTok", true)], [true, false, true]);
        // From a version that did not know about them.
        fs::write(&path, r#"{"language":"chinese","area":null,"shown":[{"from":1.0,"until":2.0,"text":"TikTok"}],"written":[]}"#).unwrap();
        assert!(ScreenText::open(&path, Language::Chinese).is_none());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn switches_are_what_ffmpeg_reads() {
        assert_eq!(switches(&[(0.0, 2.5)], "overlay@cover"), "0.000 overlay@cover enable 1;\n2.500 overlay@cover enable 0;\n");
    }
}
