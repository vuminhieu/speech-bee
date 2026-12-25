//! Vietnamese subtitles, timed by the Vietnamese voice.

use super::project::Line;

/// Characters shown at once: two rows.
const LONGEST: usize = 84;
const ROW: usize = LONGEST / 2;

#[derive(Debug, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// A long line is shown in several parts of similar length, each for its share of the time.
pub fn cues(lines: &[Line]) -> Vec<Cue> {
    let mut cues = Vec::new();
    for line in lines {
        let (Some(placed), Some(text)) = (line.placed, &line.spoken) else { continue };
        let parts = split_evenly(text, LONGEST);
        let length = |part: &String| part.chars().count() as f64;
        let total: f64 = parts.iter().map(length).sum();
        let mut start = placed.at;
        for part in parts {
            let end = start + (placed.until - placed.at) * length(&part) / total;
            cues.push(Cue { start, end, text: split_evenly(&part, ROW).join("\n") });
            start = end;
        }
    }
    cues
}

pub fn to_srt(cues: &[Cue]) -> String {
    let cue = |(i, cue): (usize, &Cue)| format!("{}\n{} --> {}\n{}\n\n", i + 1, time(cue.start), time(cue.end), cue.text);
    cues.iter().enumerate().map(cue).collect()
}

fn time(seconds: f64) -> String {
    let ms = (seconds * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Cuts between words into as few parts as `longest` allows, all about as long, so that no single word is left over.
fn split_evenly(text: &str, longest: usize) -> Vec<String> {
    let length = text.chars().count();
    let parts = length.div_ceil(longest);
    let goal = length as f64 / parts.max(1) as f64;
    let mut done = Vec::new();
    let mut part = String::new();
    for word in text.split_whitespace() {
        if !part.is_empty() {
            part.push(' ');
        }
        part.push_str(word);
        // A comma or full stop is a good place even when it comes a little early.
        let enough = if word.ends_with([',', '.', ';', ':', '?', '!']) { 0.8 * goal } else { goal - 3.0 };
        if done.len() + 1 < parts && part.chars().count() as f64 >= enough {
            done.push(std::mem::take(&mut part));
        }
    }
    if !part.is_empty() {
        done.push(part);
    }
    done
}

#[cfg(test)]
#[path = "subtitles_tests.rs"]
mod tests;
