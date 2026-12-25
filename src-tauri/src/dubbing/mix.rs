//! Puts the Vietnamese voice over the original sound. Where nothing is read, the result is the original, sample by sample.

use super::{fit::Placed, project::Line};
use std::ops::Range;

pub const RATE: usize = 44_100;
/// Left and right, -1.0..=1.0.
pub type Frame = [f32; 2];

/// What is left of the background while the new voice speaks: 4 dB less.
pub const DUCK: f32 = 0.631;
/// Seconds between two lines below which the background does not come up again.
const JOIN: f64 = 0.6;
/// Seconds in which everything is back to the original before a line that stays as it is.
const RETURN: f64 = 0.05;
/// Loudest sample while the new voice speaks. Encoding makes some samples a little louder.
const PEAK: f32 = 0.89;
/// Samples whose peak is held down together: 5 ms.
const STEP: usize = RATE / 200;
/// Steps before and after a peak where the level goes down and up again.
const SPREAD: usize = 3;

pub struct Plan {
    /// Seconds where the original voice is taken out, or made softer.
    removed: Vec<Range<f64>>,
    /// Seconds where the new voice speaks.
    speaking: Vec<Range<f64>>,
    /// Seconds of lines that are not read. Their sound is the original, however close the lines around them are.
    kept: Vec<Range<f64>>,
    voice_gain: f32,
    /// How much of the original voice is left there, 0.0..=1.0, before it becomes softer together with the background.
    left: f32,
}

impl Plan {
    pub fn new(lines: &[Line], left: f32, voice_gain: f32) -> Self {
        let read: Vec<(&Line, Placed)> = lines.iter().filter_map(|line| Some((line, line.placed?))).collect();
        let mut kept = Vec::new();
        for (i, line) in lines.iter().enumerate().filter(|(_, line)| line.placed.is_none()) {
            // A reading that is late is still heard to its end.
            let start = lines[..i].iter().rev().find_map(|before| before.placed).map_or(line.start, |before| line.start.max(before.until));
            let end = lines[i..].iter().find_map(|after| after.placed).map_or(line.end, |after| line.end.min(after.at));
            if start < end {
                kept.push(start..end);
            }
        }
        let whole_line = |(line, placed): &(&Line, Placed)| line.start.min(placed.at)..line.end.max(placed.until);
        let speaking = read.iter().map(|(_, placed)| placed.at..placed.until).collect();
        Self { removed: read.iter().map(whole_line).collect(), speaking, kept, voice_gain, left }
    }
}

/// Goes from 0 to 1 and back around spans of time. Ask for increasing times only.
struct Envelope {
    spans: Vec<Range<f64>>,
    up: f64,
    down: f64,
    current: usize,
}

/// Makes one span of those less than `gap` seconds apart.
fn joined(spans: &[Range<f64>], gap: f64) -> Vec<Range<f64>> {
    let mut joined: Vec<Range<f64>> = Vec::new();
    for span in spans {
        match joined.last_mut() {
            Some(last) if span.start - last.end < gap => last.end = last.end.max(span.end),
            _ => joined.push(span.clone()),
        }
    }
    joined
}

impl Envelope {
    /// The spans have to be further apart than both ramps together.
    fn new(spans: Vec<Range<f64>>, up: f64, down: f64) -> Self {
        Self { spans, up, down, current: 0 }
    }

    fn at(&mut self, time: f64) -> f32 {
        while self.spans.get(self.current).is_some_and(|span| span.end + self.down <= time) {
            self.current += 1;
        }
        let Some(span) = self.spans.get(self.current) else { return 0.0 };
        let up = (time - span.start) / self.up + 1.0;
        let down = (span.end - time) / self.down + 1.0;
        up.min(down).clamp(0.0, 1.0) as f32
    }
}

/// Mixes the sound piece by piece. It gives back a little less than it got, because a peak is prepared for before it comes.
pub struct Mixer {
    removed: Envelope,
    speaking: Envelope,
    kept: Envelope,
    voice_gain: f32,
    left: f32,
    /// Samples received, and samples given back.
    received: usize,
    returned: usize,
    /// Mixed samples that are not given back yet, with how much the new voice is present.
    waiting: Vec<(Frame, f32)>,
    /// For each step, by how much its peak has to come down.
    needs: Vec<f32>,
    peak: f32,
}

impl Mixer {
    pub fn new(plan: &Plan) -> Self {
        Self {
            removed: Envelope::new(joined(&plan.removed, JOIN), 0.12, 0.25),
            speaking: Envelope::new(joined(&plan.speaking, JOIN), 0.15, 0.35),
            kept: Envelope::new(joined(&plan.kept, 2.0 * RETURN), RETURN, RETURN),
            voice_gain: plan.voice_gain,
            left: plan.left,
            received: 0,
            returned: 0,
            waiting: Vec::new(),
            needs: Vec::new(),
            peak: 0.0,
        }
    }

    /// All three have the same length.
    pub fn add(&mut self, original: &[Frame], voiceless: &[Frame], voice: &[f32]) -> Vec<Frame> {
        for ((original, voiceless), voice) in original.iter().zip(voiceless).zip(voice) {
            let time = self.received as f64 / RATE as f64;
            let free = 1.0 - self.kept.at(time);
            let (removed, speaking) = (self.removed.at(time).min(free) * (1.0 - self.left), self.speaking.at(time).min(free));
            let voice = if speaking > 0.0 { voice * self.voice_gain } else { 0.0 };
            let level = 1.0 - speaking * (1.0 - DUCK);
            let mixed: Frame = std::array::from_fn(|side| (original[side] * (1.0 - removed) + voiceless[side] * removed) * level + voice);
            self.peak = self.peak.max(mixed[0].abs()).max(mixed[1].abs());
            self.waiting.push((mixed, speaking));
            self.received += 1;
            if self.received % STEP == 0 {
                self.end_step();
            }
        }
        // The level inside a step also depends on the step after it, and that one on `SPREAD` more.
        let ready = (self.needs.len().saturating_sub(SPREAD + 1) * STEP).saturating_sub(self.returned);
        self.give_back(ready)
    }

    /// The rest, after everything was added.
    pub fn finish(mut self) -> Vec<Frame> {
        self.end_step();
        self.give_back(self.waiting.len())
    }

    fn end_step(&mut self) {
        self.needs.push((PEAK / self.peak.max(PEAK)).min(1.0));
        self.peak = 0.0;
    }

    fn give_back(&mut self, count: usize) -> Vec<Frame> {
        let first = self.returned;
        self.returned += count;
        let last_step = self.needs.len() - usize::from(!self.needs.is_empty());
        let lowest = |step: usize| {
            let step = step.min(last_step);
            self.needs[step.saturating_sub(SPREAD)..=(step + SPREAD).min(last_step)].iter().fold(1.0_f32, |low, &need| low.min(need))
        };
        // Neighbouring samples need the same two steps.
        let mut levels = (usize::MAX, 1.0, 1.0);
        let mut limit = |sample: usize| {
            let (from, share) = between_steps(sample);
            if levels.0 != from {
                levels = (from, lowest(from), lowest(from + 1));
            }
            levels.1 + (levels.2 - levels.1) * share
        };
        let finished = self.waiting.drain(..count).enumerate().map(|(i, (frame, speaking))| {
            // Only as far as the new voice is there: loud music alone is none of our business.
            let level = 1.0 - speaking * (1.0 - limit(first + i));
            frame.map(|sample| (sample * level).clamp(-1.0, 1.0))
        });
        finished.collect()
    }
}

/// The step whose middle comes before a sample, and how far the sample is on the way to the middle of the next one.
fn between_steps(sample: usize) -> (usize, f32) {
    let from = (2 * sample / STEP).saturating_sub(1) / 2;
    // Small numbers first: the count of samples in a film is too large to be exact in 32 bits.
    (from, ((sample - from * STEP) as f32 / STEP as f32 - 0.5).max(0.0))
}

#[cfg(test)]
#[path = "mix_tests.rs"]
mod tests;
