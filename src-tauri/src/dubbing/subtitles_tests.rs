use super::*;
use crate::dubbing::fit::Placed;

fn line(at: f64, until: f64, text: &str) -> Line {
    let placed = Some(Placed { at, until, speed: 1.0 });
    Line { vi: "bản đầy đủ".into(), spoken: Some(text.into()), placed, ..Line::new(at, until, "English".into()) }
}

const LONG: &str = "Ban đầu ông ấy dự kiến lên Trạm khoảng một nhiệm kỳ sáu tháng, nhưng cuối cùng ở lại 371 ngày, phá kỷ lục \
                    liên tục của Mỹ; thật khó tin khi nghĩ đến số thời gian ông ấy đã ở đó cùng với chúng ta.";

#[test]
fn a_short_line_is_shown_while_it_is_read() {
    let cues = cues(&[line(1.0, 3.5, "Xin chào các bạn.")]);
    assert_eq!(cues, [Cue { start: 1.0, end: 3.5, text: "Xin chào các bạn.".into() }]);
}

#[test]
fn no_cue_is_a_single_leftover_word() {
    // Every length, so that every possible leftover comes up.
    let words: Vec<_> = LONG.split(' ').collect();
    for count in 1..=words.len() {
        let text = words[..count].join(" ");
        let cues = cues(&[line(0.0, 20.0, &text)]);
        assert_eq!(cues.iter().map(|c| c.text.replace('\n', " ")).collect::<Vec<_>>().join(" "), text);
        assert!(cues.iter().all(|c| c.text.chars().count() <= 90), "{cues:?}");
        assert!(cues.len() == 1 || cues.iter().all(|c| c.text.split_whitespace().count() > 3), "{cues:?}");
    }
}

#[test]
fn long_cues_are_two_rows_of_similar_length() {
    let cues = cues(&[line(0.0, 20.0, LONG)]);
    assert!(cues.len() > 1);
    for cue in cues {
        let rows: Vec<_> = cue.text.lines().map(|row| row.chars().count()).collect();
        assert!(rows.len() == 2 && rows.iter().all(|&row| row <= 50) && rows[0].abs_diff(rows[1]) < 20, "{cue:?}");
    }
}

#[test]
fn cues_are_in_order_and_do_not_overlap() {
    let skipped = Line { skip: true, placed: None, ..line(9.0, 11.0, "không hiện") };
    let cues = cues(&[line(0.0, 8.0, LONG), skipped, line(12.0, 13.0, "Vâng.")]);
    assert!(cues.windows(2).all(|pair| pair[0].start < pair[0].end && pair[0].end <= pair[1].start), "{cues:?}");
    assert_eq!((cues[0].start, cues.last().unwrap().end), (0.0, 13.0));
    assert!(!cues.iter().any(|c| c.text.contains("không hiện")));
}

#[test]
fn srt_times_and_vietnamese_letters_are_right() {
    let cues = [Cue { start: 0.0, end: 1.0405, text: "Ừ, đúng rồi.".into() }, Cue { start: 3661.9996, end: 3725.5, text: "Hai\nhàng".into() }];
    assert_eq!(to_srt(&cues), "1\n00:00:00,000 --> 00:00:01,041\nỪ, đúng rồi.\n\n2\n01:01:02,000 --> 01:02:05,500\nHai\nhàng\n\n");
}
