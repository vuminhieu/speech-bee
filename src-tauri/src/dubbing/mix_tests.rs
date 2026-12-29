use super::*;
use crate::dubbing::{line_edit::LineEdit, project::{Kind, Project}};

const SECONDS: usize = 12;

struct Example {
    original: Vec<Frame>,
    voiceless: Vec<Frame>,
    voice: Vec<f32>,
}

/// The original is music and speech, the voiceless one only the music. The new voice speaks from 3 to 5 seconds.
fn example() -> Example {
    let n = SECONDS * RATE;
    let tone = |i: usize, hz: f32, level: f32| (i as f32 * hz * std::f32::consts::TAU / RATE as f32).sin() * level;
    let whole = |sample: f32| (sample * 32_768.0).round() / 32_768.0;
    let music = |i| [whole(tone(i, 110.0, 0.2)), whole(tone(i, 130.0, 0.2))];
    Example {
        original: (0..n).map(|i| music(i).map(|s| whole(s + tone(i, 700.0, 0.3)))).collect(),
        voiceless: (0..n).map(music).collect(),
        voice: (0..n).map(|i| if (3 * RATE..5 * RATE).contains(&i) { tone(i, 440.0, 0.4) } else { 0.0 }).collect(),
    }
}

/// One line, whose original was spoken from 2.8 to 4.6 seconds.
fn plan() -> Plan {
    Plan { removed: vec![2.8..5.0], speaking: vec![3.0..5.0], kept: Vec::new(), voice_gain: 1.0, left: 0.0 }
}

fn mix(example: &Example, plan: &Plan, block: usize) -> Vec<Frame> {
    let mut mixer = Mixer::new(plan);
    let mut out = Vec::new();
    for start in (0..example.voice.len()).step_by(block) {
        let range = start..(start + block).min(example.voice.len());
        out.extend(mixer.add(&example.original[range.clone()], &example.voiceless[range.clone()], &example.voice[range]));
    }
    out.extend(mixer.finish());
    out
}

fn at(seconds: f64) -> usize {
    (seconds * RATE as f64) as usize
}

/// How much of a tone is in the sound.
fn level(sound: &[Frame], hz: f32) -> f32 {
    let angle = |i: usize| i as f32 * hz * std::f32::consts::TAU / RATE as f32;
    let (sin, cos) = sound.iter().enumerate().fold((0.0, 0.0), |(s, c), (i, f)| (s + f[0] * angle(i).sin(), c + f[0] * angle(i).cos()));
    2.0 * f32::hypot(sin, cos) / sound.len() as f32
}

#[test]
fn outside_dubbed_lines_the_sound_is_the_original() {
    let example = example();
    let out = mix(&example, &plan(), 4096);
    assert_eq!(out.len(), example.original.len());
    // The ramps are 0.12 seconds before and 0.35 seconds after.
    for range in [0..at(2.67), at(5.36)..out.len()] {
        assert!(out[range.clone()] == example.original[range]);
    }
}

#[test]
fn inside_a_line_the_original_voice_is_gone() {
    let example = example();
    let out = mix(&example, &plan(), 4096);
    let inside = at(3.0)..at(5.0);
    assert!((level(&example.original[inside.clone()], 700.0) - 0.3).abs() < 0.01);
    assert!(level(&out[inside.clone()], 700.0) < 0.001);
    assert!((level(&out[inside.clone()], 440.0) - 0.4).abs() < 0.01);
    // The music stays, 4 dB quieter.
    assert!((level(&out[inside], 110.0) - 0.2 * 0.631).abs() < 0.01);
}

#[test]
fn a_skipped_line_keeps_its_original_voice() {
    let placed = |at, until| Some(Placed { at, until, speed: 1.0 });
    let lines = [
        Line { placed: placed(3.0, 5.0), ..Line::new(2.8, 4.6, "Hello.".into()) },
        Line { skip: true, ..Line::new(6.0, 8.0, "La la la.".into()) },
        Line { placed: placed(9.0, 9.5), ..Line::new(9.0, 10.0, "Bye.".into()) },
    ];
    let plan = Plan::new(&lines, 0.0, 1.0);
    assert_eq!((plan.removed.clone(), plan.speaking.clone()), (vec![2.8..5.0, 9.0..10.0], vec![3.0..5.0, 9.0..9.5]));
    let example = example();
    let out = mix(&example, &plan, 4096);
    assert!(out[at(5.5)..at(8.5)] == example.original[at(5.5)..at(8.5)]);
}

#[test]
fn where_a_line_was_deleted_the_sound_is_the_original() {
    let placed = |at, until| Some(Placed { at, until, speed: 1.0 });
    let mut project = Project::new("film.mp4".into(), Kind::Film, "a".into());
    project.lines = vec![
        Line { placed: placed(3.0, 5.0), ..Line::new(2.8, 4.6, "Hello.".into()) },
        Line { placed: placed(6.0, 8.0), ..Line::new(6.0, 8.0, "TikTok".into()) },
        Line { placed: placed(9.0, 9.5), ..Line::new(9.0, 10.0, "Bye.".into()) },
    ];
    project.edit_line(LineEdit::Remove { indices: vec![1] }).unwrap();
    let example = example();
    let out = mix(&example, &Plan::new(&project.lines, 0.0, 1.0), 4096);
    assert!(out[at(5.5)..at(8.5)] == example.original[at(5.5)..at(8.5)]);
}

/// Usually lines touch, and a short one is surrounded closely.
#[test]
fn a_short_skipped_line_between_dubbed_ones_is_untouched() {
    let placed = |at, until| Some(Placed { at, until, speed: 1.0 });
    let lines = [
        Line { placed: placed(3.0, 5.0), ..Line::new(3.0, 5.0, "Do you like it?".into()) },
        Line { skip: true, ..Line::new(5.0, 5.4, "Oui.".into()) },
        Line { placed: placed(5.4, 7.0), ..Line::new(5.4, 7.0, "Good.".into()) },
    ];
    let example = example();
    let out = mix(&example, &Plan::new(&lines, 0.0, 1.0), 4096);
    assert!(out[at(5.0) + 1..at(5.4)] == example.original[at(5.0) + 1..at(5.4)]);
    // Right before and after it the original voices are still gone.
    assert!(level(&out[at(4.0)..at(4.9)], 700.0) < 0.001 && level(&out[at(5.5)..at(6.9)], 700.0) < 0.001);
    let steps = out.windows(2).map(|pair| (pair[0][0] - pair[1][0]).abs()).fold(0.0, f32::max);
    assert!(steps < 0.1, "a jump of {steps}");
}

/// Numbers with few digits lose their precision when they count the samples of a whole film.
#[test]
fn levels_change_smoothly_late_in_a_long_film() {
    for start in [0, 100 * 60 * RATE, 5 * 3600 * RATE].map(|sample| sample / STEP * STEP) {
        let shares: Vec<_> = (start + STEP / 2 + 1..start + STEP + STEP / 2).map(between_steps).collect();
        assert!(shares.windows(2).all(|pair| pair[0].0 == pair[1].0 && ((pair[1].1 - pair[0].1) * STEP as f32 - 1.0).abs() < 0.01), "{start}");
    }
}

#[test]
fn an_original_voice_that_stays_is_only_quieter() {
    let example = example();
    let out = mix(&example, &Plan { left: 0.25, ..plan() }, 4096);
    let inside = &out[at(3.0)..at(5.0)];
    assert!((level(inside, 700.0) - 0.3 * 0.25 * DUCK).abs() < 0.003);
    // The music is as loud as without it.
    assert!((level(inside, 110.0) - 0.2 * DUCK).abs() < 0.003);
    assert!(out[..at(2.67)] == example.original[..at(2.67)] && out[at(5.36)..] == example.original[at(5.36)..]);
}

#[test]
fn lines_close_together_are_joined() {
    // 0.5 seconds apart: the background would pump up and down.
    let mut envelope = Envelope::new(joined(&[1.0..2.0, 2.5..3.0, 4.0..5.0], JOIN), 0.1, 0.2);
    let levels: Vec<f32> = [0.5, 0.95, 1.0, 2.2, 3.0, 3.1, 3.5, 3.95, 4.5, 5.1, 6.0].iter().map(|&t| envelope.at(t)).collect();
    let want = [0.0, 0.5, 1.0, 1.0, 1.0, 0.5, 0.0, 0.5, 1.0, 0.5, 0.0];
    assert!(levels.iter().zip(want).all(|(got, want)| (got - want).abs() < 1e-4), "{levels:?}");
}

#[test]
fn ramps_have_no_steps() {
    let mut envelope = Envelope::new(vec![1.0..2.0], 0.12, 0.25);
    let levels: Vec<f32> = (0..3 * RATE).map(|i| envelope.at(i as f64 / RATE as f64)).collect();
    assert!(levels.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.001));
}

#[test]
fn blocks_join_without_a_seam() {
    let mut example = example();
    example.voice.iter_mut().for_each(|s| *s *= 2.4); // Loud enough for the peaks to be held down.
    let whole = mix(&example, &plan(), usize::MAX / 2);
    for block in [1000, 220, 77, 50_000] {
        assert!(mix(&example, &plan(), block) == whole, "{block}");
    }
}

#[test]
fn a_loud_line_does_not_make_the_rest_quieter() {
    let mut example = example();
    example.voice.iter_mut().for_each(|s| *s *= 2.4);
    let out = mix(&example, &plan(), 4096);
    for range in [0..at(2.67), at(5.36)..out.len()] {
        assert!(out[range.clone()] == example.original[range]);
    }
}

#[test]
fn nothing_is_clipped() {
    let mut example = example();
    example.voice.iter_mut().for_each(|s| *s *= 2.4);
    let out = mix(&example, &plan(), 4096);
    let loudest = out[at(3.0)..at(5.0)].iter().flatten().fold(0.0_f32, |max, s| max.max(s.abs()));
    assert!(loudest <= 0.891 && loudest > 0.8, "{loudest}");
}
