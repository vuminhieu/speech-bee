use super::*;
use crate::dubbing::{
    fit::Placed,
    project::{Kind, Source},
};
use std::time::SystemTime;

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

#[test]
fn without_a_voice_the_full_translation_follows_the_original() {
    // Read late and in other words once: that no longer counts.
    let read = Line { start: 1.0, end: 3.0, ..line(2.0, 5.0, "ngắn") };
    let cues = cues_for_original(&[read], 60.0);
    assert_eq!(cues, [Cue { start: 1.0, end: 3.0, text: "bản đầy đủ".into() }]);
}

#[test]
fn a_subtitle_stays_until_it_can_be_read_but_not_into_the_next_line() {
    let said = |start: f64, end: f64, vi: &str| Line { vi: vi.into(), ..Line::new(start, end, "English".into()) };
    // Two seconds of reading for something said in half a second.
    let text = "a".repeat(34);
    let ends = |lines: &[Line]| cues_for_original(lines, 4.5).iter().map(|cue| cue.end).collect::<Vec<_>>();
    assert_eq!(ends(&[said(1.0, 1.5, &text)]), [3.0]);
    assert_eq!(ends(&[said(1.0, 1.5, &text), said(2.0, 4.0, "b")]), [2.0, 4.0]);
    assert_eq!(ends(&[said(3.0, 3.5, &text)]), [4.5], "the end of the video");
    let long = cues_for_original(&[said(0.0, 1.0, LONG), said(5.0, 6.0, "b"), Line { skip: true, ..said(7.0, 8.0, "không hiện") }, said(9.0, 9.5, "")], 10.0);
    assert!(long.len() == 4 && long[2].end == 5.0 && long.windows(2).all(|pair| pair[0].start < pair[0].end && pair[0].end <= pair[1].start), "{long:?}");
}

fn sample_project(adds: Adds, seconds: Option<f64>, lines: Vec<Line>) -> Project {
    let mut project = Project::new("video.mp4".into(), Kind::Film, "voice".into());
    project.adds = adds;
    project.source = seconds.map(|seconds| Source { seconds, bytes: 0, modified: SystemTime::UNIX_EPOCH });
    project.lines = lines;
    project
}

#[test]
fn preview_cues_match_exported_cues_when_all_lines_are_read() {
    let lines = vec![line(0.5, 4.0, LONG), line(5.0, 7.2, "Xin chào các bạn.")];
    let project = sample_project(Adds::Both, Some(30.0), lines.clone());
    assert_eq!(cues_for_preview(&project), cues(&lines));
}

#[test]
fn preview_cues_match_original_timing_for_subtitles_only() {
    let lines = vec![
        Line { start: 1.0, end: 1.5, vi: "a".repeat(34), ..line(2.0, 5.0, "ngắn") },
        Line { vi: "Câu thứ hai.".into(), ..Line::new(2.5, 4.0, "Second.".into()) },
    ];
    let project = sample_project(Adds::Subtitles, Some(4.5), lines.clone());
    assert_eq!(cues_for_preview(&project), cues_for_original(&lines, 4.5));
}

#[test]
fn preview_cues_skip_muted_and_punctuation_only_lines() {
    let kept_skipped = Line { skip: true, ..line(1.0, 3.0, "đã đọc nhưng giữ tiếng gốc") };
    let punctuation = Line { vi: "...".into(), ..Line::new(4.0, 5.0, "hm".into()) };
    let blank = Line { vi: "   ".into(), ..Line::new(5.5, 6.0, "ah".into()) };
    let visible = line(7.0, 9.0, "Câu hiện ra.");
    let project = sample_project(Adds::Both, Some(20.0), vec![kept_skipped, punctuation, blank, visible]);
    assert_eq!(cues_for_preview(&project), [Cue { start: 7.0, end: 9.0, text: "Câu hiện ra.".into() }]);
}

#[test]
fn preview_cues_use_original_times_for_unread_lines_and_sort_by_start() {
    let read_late = Line { start: 1.0, end: 2.0, ..line(4.0, 5.5, "Đọc muộn.") };
    let unread_full = Line { vi: "Chưa đọc.".into(), ..Line::new(2.5, 3.5, "Unread.".into()) };
    let unread_short = Line { vi: "Bản đầy đủ dài hơn".into(), spoken: Some("Bản rút gọn.".into()), placed: None, ..Line::new(6.0, 7.0, "Short.".into()) };
    let project = sample_project(Adds::Voice, Some(20.0), vec![read_late, unread_full, unread_short]);
    assert_eq!(
        cues_for_preview(&project),
        [
            Cue { start: 2.5, end: 3.5, text: "Chưa đọc.".into() },
            Cue { start: 4.0, end: 5.5, text: "Đọc muộn.".into() },
            Cue { start: 6.0, end: 7.0, text: "Bản rút gọn.".into() },
        ]
    );
}

#[test]
fn cue_clones_and_serializes_with_expected_fields() {
    let cue = Cue { start: 1.5, end: 3.0, text: "Dòng một\nDòng hai".into() };
    let cloned = cue.clone();
    assert_eq!(cloned, cue);
    let json = serde_json::to_value(&cue).unwrap();
    assert_eq!(json, serde_json::json!({ "start": 1.5, "end": 3.0, "text": "Dòng một\nDòng hai" }));
}

#[test]
fn preview_cues_clamp_last_subtitles_only_line_to_video_length() {
    // 34 chars needs 2 seconds of reading, starting at 3.0 -> would reach 5.0, but video ends at 4.2.
    let lines = vec![Line { vi: "a".repeat(34), ..Line::new(3.0, 3.5, "English".into()) }];
    let project = sample_project(Adds::Subtitles, Some(4.2), lines);
    let result = cues_for_preview(&project);
    assert_eq!(result.len(), 1);
    assert_eq!((result[0].start, result[0].end), (3.0, 4.2));
}

#[test]
fn preview_cues_use_original_times_when_placed_exists_without_spoken() {
    let placed_without_spoken = Line {
        vi: "Bản dịch mới.".into(),
        spoken: None,
        placed: Some(Placed { at: 8.0, until: 10.0, speed: 1.0 }),
        ..Line::new(1.0, 2.5, "English".into())
    };
    let project = sample_project(Adds::Both, Some(20.0), vec![placed_without_spoken]);
    assert_eq!(cues_for_preview(&project), [Cue { start: 1.0, end: 2.5, text: "Bản dịch mới.".into() }]);
}
