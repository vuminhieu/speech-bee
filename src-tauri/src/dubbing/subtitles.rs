//! Vietnamese subtitles, timed by the Vietnamese voice, or by the original one when nothing is read.

use super::project::{Adds, Line, Project};
use serde::Serialize;

/// Characters shown at once: two rows.
const LONGEST: usize = 84;
const ROW: usize = LONGEST / 2;
/// What can be read along without hurry. Keep in step with `READ_ALONG` in `src/lib/dub-lines.ts`.
const CHARS_PER_SECOND: f64 = 17.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// For a video with the Vietnamese voice: what is read, while it is read.
pub fn cues(lines: &[Line]) -> Vec<Cue> {
    lines.iter().filter_map(|line| Some((line.placed?, line.spoken.as_ref()?))).flat_map(|(placed, text)| split(placed.at, placed.until, text)).collect()
}

/// For a video that keeps its sound: the full translation, while the original is said. It stays for as long as reading
/// it takes, but never into the next line or beyond the video.
pub fn cues_for_original(lines: &[Line], video_seconds: f64) -> Vec<Cue> {
    let mut cues = Vec::new();
    for (i, line) in lines.iter().enumerate().filter(|(_, line)| !line.skip && !line.vi.trim().is_empty()) {
        let read = line.start + line.vi.chars().count() as f64 / CHARS_PER_SECOND;
        let next = lines.get(i + 1).map_or(video_seconds, |next| next.start);
        cues.extend(split(line.start, line.end.max(read).min(next).max(line.start), &line.vi));
    }
    cues
}

/// For the player preview: matches exported cues for lines that were already read, and shows unread lines at their
/// original times. Skipped lines and lines without letters or digits are omitted.
pub fn cues_for_preview(project: &Project) -> Vec<Cue> {
    if project.adds == Adds::Subtitles {
        let video_seconds = project.source.as_ref().map_or(f64::INFINITY, |source| source.seconds);
        return cues_for_original(&project.lines, video_seconds);
    }
    let mut result = Vec::new();
    for line in &project.lines {
        if line.skip {
            continue;
        }
        let (at, until, text) = match (line.placed, line.spoken.as_deref()) {
            (Some(placed), Some(spoken)) => (placed.at, placed.until, spoken),
            _ => (line.start, line.end, line.spoken.as_deref().unwrap_or(&line.vi)),
        };
        if !text.contains(char::is_alphanumeric) {
            continue;
        }
        result.extend(split(at, until, text));
    }
    result.sort_by(|a, b| a.start.total_cmp(&b.start));
    result
}

/// A long line is shown in several parts of similar length, each for its share of the time.
fn split(at: f64, until: f64, text: &str) -> Vec<Cue> {
    let parts = split_evenly(text, LONGEST);
    let length = |part: &String| part.chars().count() as f64;
    let total: f64 = parts.iter().map(length).sum();
    let mut start = at;
    let cue = |part: String| {
        let end = start + (until - at) * length(&part) / total;
        Cue { start: std::mem::replace(&mut start, end), end, text: split_evenly(&part, ROW).join("\n") }
    };
    parts.into_iter().map(cue).collect()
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
