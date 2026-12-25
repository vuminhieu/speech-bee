//! Decides when each line is read and how fast. The picture never waits: only the reading gives way.

use serde::{Deserialize, Serialize};

/// Up to this speed a reading still sounds natural; a line that needs more is worded shorter if possible.
pub const COMFORTABLE: f64 = 1.2;
pub const FASTEST: f64 = 1.35;
/// A difference this small is not worth changing the sound for.
const UNNOTICED: f64 = 1.02;
/// Seconds of silence kept between two lines.
const BEFORE_NEXT: f64 = 0.06;
const AFTER_LINE: f64 = 0.04;
/// Seconds a line that does not fit may start before the original one, when nothing is read then.
const EARLY: f64 = 0.3;

/// When a line is read, in seconds from the start of the video.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    pub at: f64,
    pub until: f64,
    pub speed: f64,
}

impl Placed {
    /// When the next line may start at the earliest.
    pub fn free_after(&self) -> f64 {
        self.until + AFTER_LINE
    }
}

/// The time a line has.
pub struct Slot {
    free_from: f64,
    at: f64,
    room: f64,
    /// How much sooner it could start.
    early: f64,
}

impl Slot {
    /// A line may use the pause after it. It starts late when the line before it is not finished at `free_from`.
    pub fn new(start: f64, next_start: f64, free_from: f64) -> Self {
        let at = start.max(free_from);
        Self { free_from, at, room: (next_start - BEFORE_NEXT - at).max(0.3), early: EARLY.min(at - free_from) }
    }

    /// By how much a reading of this length starts early: no more than it takes to fit.
    fn early_for(&self, seconds: f64) -> f64 {
        (seconds - self.room).clamp(0.0, self.early)
    }

    /// How much faster than normal a reading of this length has to be.
    pub fn need(&self, seconds: f64) -> f64 {
        seconds / (self.room + self.early_for(seconds))
    }

    /// What still does not fit runs into the next line, which then starts late and catches up in the next pause.
    pub fn place(&self, seconds: f64, video_end: f64) -> Placed {
        let need = self.need(seconds);
        let speed = if need <= UNNOTICED { 1.0 } else { ((need * 100.0).ceil() / 100.0).min(FASTEST) };
        let length = seconds / speed;
        let at = (self.at - self.early_for(seconds)).min(video_end - length).max(self.free_from).min(video_end);
        Placed { at, until: (at + length).min(video_end), speed }
    }
}

/// How many words to ask for when a reading of `words` words has to be `need` times shorter.
pub fn words_that_fit(words: usize, need: f64, attempt: usize) -> usize {
    let margin = if attempt == 0 { 1.0 } else { 0.85 };
    ((words as f64 / need * margin) as usize).max(2)
}

#[cfg(test)]
#[path = "fit_tests.rs"]
mod tests;
