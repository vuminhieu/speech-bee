//! Finds out when each piece of a text is said, from what the aligner knows about some of its characters.

use super::han::is_han;

/// A character and when it is said, in seconds.
pub struct Timed {
    pub text: String,
    pub start: f64,
    pub end: f64,
}

/// Start and end of every piece. The aligner knows neither digits nor words of other languages, and sometimes nothing
/// at all: such pieces share the time between their neighbours evenly. `seconds` is the length of the recording.
pub fn times(pieces: &[String], aligned: &[Timed], seconds: f64) -> Vec<(f64, f64)> {
    let mut rest = aligned.iter();
    let known: Vec<Option<(f64, f64)>> = pieces
        .iter()
        .map(|piece| {
            let character = piece.chars().find(|c| c.is_alphanumeric()).filter(|&c| is_han(c))?;
            let mut ahead = rest.clone();
            let found = ahead.find(|timed| timed.text.contains(character))?;
            rest = ahead;
            Some((found.start, found.end))
        })
        .collect();
    let mut times = Vec::with_capacity(pieces.len());
    let mut i = 0;
    while i < known.len() {
        if let Some(time) = known[i] {
            times.push(time);
            i += 1;
            continue;
        }
        let count = known[i..].iter().take_while(|time| time.is_none()).count();
        let from = times.last().map_or(0.0, |&(_, end)| end);
        let until = known.get(i + count).copied().flatten().map_or(seconds, |(start, _)| start).max(from);
        let each = (until - from) / count as f64;
        times.extend((0..count).map(|k| (from + each * k as f64, from + each * (k + 1) as f64)));
        i += count;
    }
    times
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::han::pieces;

    /// Characters of half a second each, the first at `start`.
    fn aligned(text: &str, start: f64) -> Vec<Timed> {
        text.chars().enumerate().map(|(i, c)| Timed { text: c.into(), start: start + 0.5 * i as f64, end: start + 0.5 * (i + 1) as f64 }).collect()
    }

    #[test]
    fn characters_get_the_time_of_the_aligner() {
        assert_eq!(times(&pieces("好，好的。"), &aligned("好好的", 1.0), 9.0), [(1.0, 1.5), (1.5, 2.0), (2.0, 2.5)]);
    }

    #[test]
    fn what_the_aligner_does_not_know_goes_between_its_neighbours() {
        let mut known = aligned("您是", 1.0);
        known.extend(aligned("是吧", 4.0));
        assert_eq!(times(&pieces("您是Britain 2是吧？"), &known, 9.0), [(1.0, 1.5), (1.5, 2.0), (2.0, 3.0), (3.0, 4.0), (4.0, 4.5), (4.5, 5.0)]);
        assert_eq!(times(&pieces("OK好的OK"), &aligned("好的", 1.0), 3.0), [(0.0, 1.0), (1.0, 1.5), (1.5, 2.0), (2.0, 3.0)]);
    }

    #[test]
    fn without_the_aligner_the_time_is_shared_evenly() {
        assert_eq!(times(&pieces("好的好的"), &[], 2.0), [(0.0, 0.5), (0.5, 1.0), (1.0, 1.5), (1.5, 2.0)]);
        assert!(times(&[], &aligned("好", 0.0), 2.0).is_empty());
    }
}
