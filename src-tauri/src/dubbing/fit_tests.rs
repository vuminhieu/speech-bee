use super::*;

const VIDEO: f64 = 1000.0;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_short_line_keeps_its_speed_and_start() {
    let placed = Slot::new(10.0, 15.0, 0.0).place(3.0, VIDEO);
    assert!(close(placed.at, 10.0) && close(placed.until, 13.0) && placed.speed == 1.0, "{placed:?}");
}

#[test]
fn a_line_may_use_the_pause_after_it() {
    // Whoever speaks next only starts at 18; how long the original line took does not matter.
    let placed = Slot::new(10.0, 18.0, 0.0).place(7.5, VIDEO);
    assert!(placed.speed == 1.0 && placed.until < 18.0, "{placed:?}");
}

#[test]
fn a_long_line_is_sped_up_but_never_beyond_the_limit() {
    let placed = Slot::new(10.0, 15.0, 10.0).place(6.0, VIDEO);
    assert!(placed.speed > 1.2 && placed.speed < 1.25 && placed.until <= 15.0 - 0.05, "{placed:?}");
    let placed = Slot::new(10.0, 15.0, 0.0).place(20.0, VIDEO);
    assert!(placed.speed == FASTEST && close(placed.until, placed.at + 20.0 / FASTEST), "{placed:?}");
}

#[test]
fn a_long_line_starts_a_little_early_when_nobody_speaks_before_it() {
    // Only as early as it has to be.
    let placed = Slot::new(10.0, 15.0, 5.0).place(5.1, VIDEO);
    assert!(placed.speed == 1.0 && close(placed.until, 15.0 - 0.06), "{placed:?}");
    let placed = Slot::new(10.0, 15.0, 5.0).place(20.0, VIDEO);
    assert!(close(placed.at, 9.7), "{placed:?}");
    // The line before it is still being read until 9.9.
    let placed = Slot::new(10.0, 15.0, 9.9).place(20.0, VIDEO);
    assert!(close(placed.at, 9.9), "{placed:?}");
    let placed = Slot::new(0.1, 2.0, 0.0).place(20.0, VIDEO);
    assert!(close(placed.at, 0.0), "{placed:?}");
}

#[test]
fn lines_never_overlap() {
    let mut seed = 7_u32;
    let mut random = |from: f64, to: f64| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        from + (to - from) * f64::from(seed >> 16) / 65_536.0
    };
    for _ in 0..500 {
        let starts: Vec<f64> = (0..30).scan(0.0, |at, _| { *at += random(0.2, 6.0); Some(*at) }).collect();
        let video = starts[29] + random(0.5, 5.0);
        let mut free = 0.0;
        for i in 0..30 {
            let next = starts.get(i + 1).copied().unwrap_or(video);
            let placed = Slot::new(starts[i], next, free).place(random(0.3, 8.0), video);
            assert!(placed.at >= free && placed.until > placed.at || placed.at >= video, "{placed:?} free from {free}");
            assert!((1.0..=FASTEST).contains(&placed.speed) && placed.until <= video + 1e-9, "{placed:?} in {video}");
            free = placed.free_after();
        }
    }
}

#[test]
fn lateness_is_caught_up_in_the_next_pause() {
    let mut free = 0.0;
    let mut late = Vec::new();
    // Five lines of 2 seconds that take 4 to read, seven quiet seconds, then a short one.
    for (start, next, seconds) in [(0.0, 2.0, 4.0), (2.0, 4.0, 4.0), (4.0, 6.0, 4.0), (6.0, 8.0, 4.0), (8.0, 17.0, 4.0), (17.0, 21.0, 2.0)] {
        let placed = Slot::new(start, next, free).place(seconds, VIDEO);
        late.push(placed.at - start);
        free = placed.free_after();
    }
    assert!(late[4] > 3.0 && late[5] == 0.0, "{late:?}");
}

#[test]
fn the_last_line_ends_with_the_video() {
    // Too long to fit: it starts a little earlier, in the pause before it.
    let placed = Slot::new(98.0, 100.0, 90.0).place(4.0, 100.0);
    assert!(close(placed.until, 100.0) && placed.at < 98.0 && placed.at > 96.0, "{placed:?}");
    // Without a pause its end is cut off, because the video does not get longer.
    let placed = Slot::new(98.0, 100.0, 98.0).place(4.0, 100.0);
    assert!(close(placed.until, 100.0) && close(placed.at, 98.0), "{placed:?}");
}

#[test]
fn fewer_words_are_asked_for_when_the_first_try_was_too_long() {
    assert_eq!((words_that_fit(12, 1.5, 1.0), words_that_fit(12, 1.5, 0.85)), (8, 6));
    assert_eq!(words_that_fit(3, 9.0, 0.85), 2);
}
