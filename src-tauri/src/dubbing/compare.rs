//! Finds where a finished video is not what it should be. Films have black pictures and silence of their own, so nothing
//! is wrong by itself, only what differs from the original picture and from the sound that was made.

use super::{look::Cover, subtitles::Cue};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Of the sound that is compared. Enough for speech.
pub const RATE: u32 = 8_000;
/// Samples whose loudness is measured together: half a second.
pub const WINDOW: usize = RATE as usize / 2;
/// Small grey copies of the pictures are compared.
pub const COLUMNS: usize = 64;
pub const ROWS: usize = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fault {
    /// The file cannot be opened at all.
    Unreadable,
    /// The picture ends too early.
    Shorter,
    OtherPicture,
    OtherSound,
    /// The voice is not heard where it should read a line.
    LineMissing,
}

/// Seconds from the start of the video. Both are the same when only a moment was looked at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub fault: Fault,
    pub from: f64,
    pub until: f64,
}

/// More would not be looked at one by one.
const MOST: usize = 20;
/// Problems of one kind this close to each other, in seconds, are shown as one.
const CLOSE: f64 = 5.0;

/// In the order of time, with those next to each other joined.
pub fn joined(mut problems: Vec<Problem>) -> Vec<Problem> {
    problems.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut found: Vec<Problem> = Vec::new();
    for problem in problems {
        match found.iter_mut().rev().find(|known| known.fault == problem.fault) {
            // Each line has its own place in the list on the screen.
            Some(known) if problem.fault != Fault::LineMissing && problem.from - known.until <= CLOSE => known.until = known.until.max(problem.until),
            _ => found.push(problem),
        }
    }
    found.truncate(MOST);
    found
}

/// In decibels below the loudest possible.
pub fn loudness(samples: &[i16]) -> f32 {
    const SILENCE: f32 = -120.0;
    let power = samples.iter().map(|&s| (f64::from(s) / 32_768.0).powi(2)).sum::<f64>() / samples.len().max(1) as f64;
    (10.0 * power.log10() as f32).max(SILENCE)
}

/// Where the sound of the video is louder or softer than the one that was made for it. Both have one value for each
/// `WINDOW`. A missing end counts as silence.
pub fn other_sound(video: &[f32], made: &[f32]) -> Vec<Problem> {
    /// Encoding changes far less.
    const DIFFERENCE: f32 = 6.0;
    /// Nobody hears what is softer.
    const HEARD: f32 = -50.0;
    /// Windows in a row. One alone may be cut off by the end of the file.
    const LEAST: usize = 2;
    let at = |levels: &[f32], i: usize| levels.get(i).copied().unwrap_or(-120.0);
    let differs = |i: usize| {
        let (a, b) = (at(video, i), at(made, i));
        (a - b).abs() > DIFFERENCE && a.max(b) > HEARD
    };
    let seconds = |window: usize| (window * WINDOW) as f64 / f64::from(RATE);
    let (count, mut i, mut found) = (video.len().max(made.len()), 0, Vec::new());
    while i < count {
        let end = (i..count).find(|&j| !differs(j)).unwrap_or(count);
        if end - i >= LEAST {
            found.push(Problem { fault: Fault::OtherSound, from: seconds(i), until: seconds(end) });
        }
        i = end.max(i + 1);
    }
    found
}

/// How a line is found in the sound of the video.
#[derive(Clone, Debug)]
pub struct Heard {
    pub at: Range<f64>,
    /// 1.0 when nothing else is heard, 0.0 when the line is not there.
    likeness: f32,
    /// How loud it is there compared with the reading. Unlike the likeness, loud music hardly changes it.
    gain: f32,
}

/// Samples before and after the right place where a line is looked for: 5 ms. Filters move it by one.
pub const MARGIN: usize = RATE as usize / 200;

/// `video` begins `MARGIN` samples before `reading` should be heard.
pub fn hear(at: Range<f64>, reading: &[i16], video: &[i16]) -> Heard {
    let power = |samples: &[i16]| samples.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>();
    let of_reading = power(reading).max(1.0);
    let places = video.windows(reading.len().max(1));
    let best = places.map(|there| (reading.iter().zip(there).map(|(&a, &b)| f64::from(a) * f64::from(b)).sum::<f64>(), there)).max_by(|a, b| a.0.total_cmp(&b.0));
    let (product, there) = best.unwrap_or((0.0, &[]));
    Heard { at, likeness: (product / (of_reading * power(there).max(1.0)).sqrt()) as f32, gain: (product / of_reading) as f32 }
}

/// Lines that are neither like the reading nor nearly as loud as the others.
pub fn missing_lines(heard: &[Heard]) -> Vec<Problem> {
    /// Measured: 0.62 and more for lines that are there, 0.24 and less for other places.
    const LIKENESS: f32 = 0.3;
    const GAIN: f32 = 0.3;
    // Those that are certainly there tell how loud the voice is. Without any, all are missing.
    let mut gains: Vec<_> = heard.iter().filter(|line| line.likeness >= LIKENESS).map(|line| line.gain).collect();
    gains.sort_by(f32::total_cmp);
    let usual = gains.get(gains.len() / 2).copied();
    let is_missing = |line: &&Heard| line.likeness < LIKENESS && usual.is_none_or(|usual| line.gain < GAIN * usual);
    heard.iter().filter(is_missing).map(|line| Problem { fault: Fault::LineMissing, from: line.at.start, until: line.at.end }).collect()
}

/// Which parts of the small pictures may be compared: not what is covered, nor what is next to it.
pub fn uncovered(cover: Option<Cover>) -> Vec<bool> {
    let hidden = cover.map(|cover| {
        let cells = |from: f64, length: f64, count: usize| {
            let count = count as f64;
            ((from * count).floor() - 1.0)..((from + length).max(from + 0.02) * count).ceil() + 1.0
        };
        (cells(cover.x, cover.width, COLUMNS), cells(cover.y, cover.height, ROWS))
    });
    let is_free = |i: usize| {
        let (x, y) = ((i % COLUMNS) as f64, (i / COLUMNS) as f64);
        !hidden.as_ref().is_some_and(|(columns, rows)| columns.contains(&x) && rows.contains(&y))
    };
    (0..COLUMNS * ROWS).map(is_free).collect()
}

/// Whether two small pictures of the same moment show something else. Colours may differ: those of HDR videos are
/// changed on purpose.
pub fn is_other_picture(original: &[u8], video: &[u8], compared: &[bool]) -> bool {
    /// Measured: 0.86 and more for the same picture, 0.25 and less for others.
    const LIKENESS: f64 = 0.5;
    /// Below this a picture has nothing to compare, such as black between two scenes.
    const FLAT: f64 = 4.0;
    /// Something is seen where the original is flat.
    const LIVELY: f64 = 12.0;
    let of = |picture: &[u8]| picture.iter().zip(compared).filter(|(_, &free)| free).map(|(&v, _)| f64::from(v)).collect::<Vec<_>>();
    let (a, b) = (of(original), of(video));
    // Nearly everything is covered.
    if a.len() < COLUMNS * ROWS / 8 || a.len() != b.len() {
        return false;
    }
    let count = a.len() as f64;
    let mean = |v: &[f64]| v.iter().sum::<f64>() / count;
    let (ma, mb) = (mean(&a), mean(&b));
    let spread = |v: &[f64], mean: f64| (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / count).sqrt();
    let (sa, sb) = (spread(&a, ma), spread(&b, mb));
    if sa < FLAT {
        return sb > LIVELY;
    }
    let shared = a.iter().zip(&b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>() / count;
    shared / (sa * sb.max(0.1)) < LIKENESS
}

/// Whether a subtitle is drawn into the picture at this time, or nearly.
fn is_written_on(seconds: f64, drawn: &[Cue]) -> bool {
    const NEARLY: f64 = 0.15;
    let next = drawn.partition_point(|cue| cue.end + NEARLY < seconds);
    drawn.get(next).is_some_and(|cue| cue.start - NEARLY <= seconds)
}

/// When to compare pictures: every half minute, and at least 20 times. Large letters hide so much of the picture that
/// only moments without subtitles are used; a part of the film without any is left out.
pub fn moments(seconds: f64, drawn: &[Cue]) -> Vec<f64> {
    const EVERY: f64 = 30.0;
    const LEAST: f64 = 20.0;
    const STEP: f64 = 0.25;
    /// The last frame may be shown for longer than the others.
    const END: f64 = 1.0;
    let every = EVERY.min(seconds / LEAST).max(STEP);
    let (mut start, mut found) = (every / 2.0, Vec::new());
    while start < seconds - END {
        let until = (start + every).min(seconds - END);
        let free = std::iter::successors(Some(start), |t| Some(t + STEP)).take_while(|&t| t < until).find(|&t| !is_written_on(t, drawn));
        found.extend(free);
        start += every;
    }
    found
}

/// Another moment close to one where the picture seemed wrong: at a cut, the two videos may be a frame apart.
pub fn moment_near(moment: f64, seconds: f64, drawn: &[Cue]) -> Option<f64> {
    [0.4, -0.4, 0.7, -0.7].map(|by| moment + by).into_iter().find(|&t| t > 0.0 && t < seconds - 0.5 && !is_written_on(t, drawn))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem(fault: Fault, from: f64, until: f64) -> Problem {
        Problem { fault, from, until }
    }

    /// Noise that is always the same, different for each `seed`.
    fn noise(seed: u32, count: usize, loud: f32) -> Vec<i16> {
        let mut state = seed.wrapping_mul(2_654_435_761) | 1;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state as f32 / u32::MAX as f32 - 0.5) * 2.0
        };
        (0..count).map(|_| (next() * loud) as i16).collect()
    }

    #[test]
    fn problems_next_to_each_other_are_one_but_lines_stay_apart() {
        use Fault::{LineMissing, OtherPicture, OtherSound};
        let found = joined(vec![problem(OtherSound, 20.0, 21.0), problem(OtherSound, 10.0, 12.0), problem(OtherPicture, 13.0, 13.0), problem(OtherSound, 14.0, 15.0), problem(LineMissing, 30.0, 31.0), problem(LineMissing, 31.5, 33.0)]);
        assert_eq!(found, [problem(OtherSound, 10.0, 21.0), problem(OtherPicture, 13.0, 13.0), problem(LineMissing, 30.0, 31.0), problem(LineMissing, 31.5, 33.0)]);
        assert_eq!(joined((0..50).map(|i| problem(LineMissing, f64::from(i), f64::from(i))).collect()).len(), MOST);
        assert!(joined(Vec::new()).is_empty());
    }

    #[test]
    fn sound_that_differs_long_enough_is_found() {
        let made = [-20.0, -20.0, -20.0, -20.0, -20.0, -80.0, -80.0, -20.0];
        assert!(other_sound(&made, &made).is_empty());
        let mut video = made;
        video[1] = -120.0;
        assert!(other_sound(&video, &made).is_empty(), "half a second is not enough");
        video[2] = -120.0;
        assert_eq!(other_sound(&video, &made), [problem(Fault::OtherSound, 0.5, 1.5)]);
        // What is silent in both, or hardly heard, is no difference.
        assert!(other_sound(&[-60.0; 4], &[-120.0; 4]).is_empty());
        assert!(other_sound(&[-25.0; 4], &[-20.0; 4]).is_empty());
        // The video ends too early.
        assert_eq!(other_sound(&made[..2], &made[..5]), [problem(Fault::OtherSound, 1.0, 2.5)]);
        assert_eq!(other_sound(&[-5.0; 6], &[-20.0; 6]), [problem(Fault::OtherSound, 0.0, 3.0)]);
    }

    #[test]
    fn loudness_is_measured_below_the_loudest() {
        assert!(loudness(&[32_767; 100]).abs() < 0.01 && loudness(&[0; 100]) == -120.0 && loudness(&[]) == -120.0);
        assert!((loudness(&[3_277; 100]) + 20.0).abs() < 0.01);
    }

    /// Lines of `count` samples in music of a given loudness; `None` where the voice is missing.
    fn listen(lines: &[Option<f32>], late: usize) -> Vec<Problem> {
        const COUNT: usize = 8_000;
        let heard = lines.iter().enumerate().map(|(i, music)| {
            let reading = noise(i as u32 + 1, COUNT, 8_000.0);
            let mut video = noise(i as u32 + 100, COUNT + 2 * MARGIN, music.unwrap_or(4_000.0));
            if music.is_some() {
                for (there, voice) in video.iter_mut().skip(MARGIN + late).zip(&reading) {
                    *there = there.saturating_add(voice / 2);
                }
            }
            hear(i as f64..i as f64 + 1.0, &reading, &video)
        });
        missing_lines(&heard.collect::<Vec<_>>())
    }

    #[test]
    fn a_line_that_is_not_heard_is_found_and_loud_music_hides_none() {
        assert!(listen(&[Some(0.0), Some(4_000.0), Some(1_000.0)], 8).is_empty());
        assert_eq!(listen(&[Some(500.0), None, Some(1_000.0)], 0), [problem(Fault::LineMissing, 1.0, 2.0)]);
        assert!(listen(&[Some(500.0), Some(500.0), Some(30_000.0)], 0).is_empty(), "music four times as loud as the voice");
        assert_eq!(listen(&[None, None], 0).len(), 2);
        assert_eq!(listen(&[Some(0.0), Some(0.0)], MARGIN + 800).len(), 2, "a tenth of a second late");
        assert!(missing_lines(&[]).is_empty() && missing_lines(&[hear(0.0..1.0, &[], &[]), hear(0.0..1.0, &[5; 10], &[])]).len() == 2);
    }

    #[test]
    fn pictures_are_compared_by_what_they_show() {
        let picture: Vec<u8> = (0..COLUMNS * ROWS).map(|i| ((i % COLUMNS) * 3 + (i / COLUMNS) * 2) as u8).collect();
        let all = uncovered(None);
        let paler: Vec<u8> = picture.iter().map(|v| v / 2 + 90).collect();
        let turned: Vec<u8> = picture.iter().rev().copied().collect();
        let black = vec![0; COLUMNS * ROWS];
        assert!(!is_other_picture(&picture, &picture, &all) && !is_other_picture(&picture, &paler, &all));
        assert!(is_other_picture(&picture, &black, &all) && is_other_picture(&picture, &turned, &all));
        // A black moment of the film itself is right, also when it is not quite as black.
        assert!(!is_other_picture(&black, &black, &all) && !is_other_picture(&black, &[3; COLUMNS * ROWS], &all));
        assert!(is_other_picture(&black, &picture, &all));
    }

    #[test]
    fn what_is_covered_is_not_compared() {
        let cover = Cover { x: 0.0, y: 0.5, width: 1.0, height: 0.5, solid: true, timed: false };
        let free = uncovered(Some(cover));
        let bars: Vec<u8> = (0..COLUMNS * ROWS).map(|i| if i % 7 < 3 { 200 } else { 30 }).collect();
        let covered: Vec<u8> = bars.iter().enumerate().map(|(i, &v)| if i / COLUMNS >= ROWS / 2 { 0 } else { v }).collect();
        assert!(!is_other_picture(&bars, &covered, &free) && free[0] && !free[COLUMNS * ROWS - 1]);
        // Where all of it is covered nothing can be said.
        let everything = uncovered(Some(Cover { y: 0.0, height: 1.0, ..cover }));
        assert!(!is_other_picture(&bars, &[0; COLUMNS * ROWS], &everything));
    }

    #[test]
    fn moments_avoid_subtitles() {
        let cue = |start: f64, end: f64| Cue { start, end, text: "x".into() };
        let long = moments(6_000.0, &[]);
        assert!(long.len() == 200 && long[0] == 15.0 && long[199] < 5_999.0, "{}", long.len());
        assert!((19..=20).contains(&moments(60.0, &[]).len()) && moments(0.5, &[]).is_empty());
        let drawn = [cue(10.0, 16.0), cue(40.0, 80.0)];
        let found = moments(600.0, &drawn);
        assert!(found[0] == 16.25 && found.iter().all(|&t| !is_written_on(t, &drawn)), "{found:?}");
        // Subtitles all the time leave nothing to compare.
        assert!(moments(600.0, &[cue(0.0, 600.0)]).is_empty());
        assert_eq!((moment_near(100.0, 600.0, &drawn), moment_near(39.7, 600.0, &drawn)), (Some(100.4), Some(39.7 - 0.4)));
        assert_eq!(moment_near(60.0, 600.0, &drawn), None);
    }
}
