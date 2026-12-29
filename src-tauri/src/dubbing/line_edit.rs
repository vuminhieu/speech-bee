//! Cuts lines in two, joins them, changes when they are said, and deletes them, for where the recogniser went wrong.

use super::{
    han,
    project::{Line, Project, Removed, Step},
    sentences::both,
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum LineEdit {
    /// `at` counts the characters of the translation that stay in the first line.
    Split { index: usize, at: usize },
    /// With the next one.
    Join { index: usize },
    Times { index: usize, start: f64, end: f64 },
    /// Several at once. They go to `Project::removed`.
    Remove { indices: Vec<usize> },
    /// Brings deleted lines back. `indices` count in `Project::removed`.
    Restore { indices: Vec<usize> },
}

/// Shorter ones could not be heard.
const SHORTEST: f64 = 0.2;
/// How far from the right share of the original words a mark is still preferred as the place to cut.
const NEAR: f64 = 0.2;

impl Project {
    /// Everything read stays, so only what changed is read again.
    pub fn edit_line(&mut self, edit: LineEdit) -> Result<(), String> {
        match edit {
            LineEdit::Split { index, at } => self.split_line(index, at)?,
            LineEdit::Join { index } => self.join_lines(index)?,
            LineEdit::Times { index, start, end } => self.move_line(index, start, end)?,
            LineEdit::Remove { indices } => self.remove_lines(&indices)?,
            LineEdit::Restore { indices } => self.restore_lines(&indices)?,
        }
        self.undo(&[Step::Read, Step::Mix, Step::Write]);
        Ok(())
    }

    fn split_line(&mut self, index: usize, at: usize) -> Result<(), String> {
        let line = self.lines.get(index).ok_or("Không tìm thấy câu cần sửa.")?;
        let first: String = line.vi.chars().take(at).collect();
        let second: String = line.vi.chars().skip(at).collect();
        let (first, second) = (first.trim(), second.trim());
        if !first.contains(char::is_alphanumeric) || !second.contains(char::is_alphanumeric) {
            return Err("Cả hai phần đều phải có chữ.".into());
        }
        let length = line.end - line.start;
        if length < 2.0 * SHORTEST {
            return Err("Câu này quá ngắn để tách.".into());
        }
        let share = first.chars().count() as f64 / (first.chars().count() + second.chars().count()) as f64;
        let middle = line.start + (length * share).clamp(SHORTEST, length - SHORTEST);
        let (en, rest) = split_words(&line.en, share);
        // Names were corrected in what is there now, so what the recogniser wrote is of no more use.
        let part = |start, end, en, vi: &str| Line { start, end, en, vi: vi.to_owned(), recognised: None, heard: None, on_screen: None, spoken: None, placed: None, ..line.clone() };
        let parts = [part(line.start, middle, en, first), part(middle, line.end, rest, second)];
        self.lines.splice(index..=index, parts);
        Ok(())
    }

    fn join_lines(&mut self, index: usize) -> Result<(), String> {
        if index + 1 >= self.lines.len() {
            return Err("Không có câu sau để gộp.".into());
        }
        let [line, next] = [&self.lines[index], &self.lines[index + 1]];
        if (line.needs_translation() && next.edited) || (next.needs_translation() && line.edited) {
            return Err("Một trong hai câu chưa được dịch. Hãy dịch hoặc tự viết câu đó trước, để câu bạn đã sửa không bị mất.".into());
        }
        let mut next = self.lines.remove(index + 1);
        let line = &mut self.lines[index];
        let together = |a: &str, b: &str| [a, b].into_iter().filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" ");
        if line.heard.is_some() || next.heard.is_some() {
            line.heard = Some(han::join([line.heard.as_ref().unwrap_or(&line.en).as_str(), next.heard.as_ref().unwrap_or(&next.en)]));
        }
        line.on_screen = both(line.on_screen.take(), next.on_screen.take());
        line.en = han::join([line.en.as_str(), &next.en].into_iter().filter(|text| !text.is_empty()));
        // A part without a translation would be missing from the whole.
        line.vi = if line.needs_translation() || next.needs_translation() { String::new() } else { together(&line.vi, &next.vi) };
        line.odd_word = line.odd_word.take().or(next.odd_word);
        line.end = line.end.max(next.end);
        line.edited = !line.vi.is_empty() && (line.edited || next.edited);
        line.en_edited |= next.en_edited;
        line.skip &= next.skip;
        line.only_sounds &= next.only_sounds;
        (line.recognised, line.spoken, line.placed) = (None, None, None);
        Ok(())
    }

    fn move_line(&mut self, index: usize, start: f64, end: f64) -> Result<(), String> {
        let before = index.checked_sub(1).and_then(|i| self.lines.get(i)).map_or(0.0, |line| line.start);
        let after = self.lines.get(index + 1).map(|line| line.start);
        let video = self.source.as_ref().map_or(f64::MAX, |source| source.seconds);
        let line = self.lines.get_mut(index).ok_or("Không tìm thấy câu cần sửa.")?;
        if !(start.is_finite() && end.is_finite()) || start < 0.0 || end - start < SHORTEST {
            return Err("Câu phải kết thúc sau khi bắt đầu ít nhất 0,2 giây.".into());
        }
        if end > video + 0.5 {
            return Err("Câu không được dài quá cuối video.".into());
        }
        if start < before || after.is_some_and(|after| start > after) {
            return Err("Câu phải bắt đầu sau câu trước và trước câu sau.".into());
        }
        (line.start, line.end, line.spoken, line.placed) = (start, end, None, None);
        Ok(())
    }

    fn remove_lines(&mut self, indices: &[usize]) -> Result<(), String> {
        let indices = existing(indices, self.lines.len())?;
        if indices.len() == self.lines.len() {
            return Err("Phải còn ít nhất một câu.".into());
        }
        // From the last one, so that the numbers of the others stay right.
        for index in indices.into_iter().rev() {
            let line = Line { placed: None, ..self.lines.remove(index) };
            let before = self.lines[..index].iter().rev().take_while(|other| other.start == line.start).count();
            let place = self.removed.partition_point(|other| other.line.start < line.start);
            self.removed.insert(place, Removed { line, before });
        }
        Ok(())
    }

    fn restore_lines(&mut self, indices: &[usize]) -> Result<(), String> {
        let is_settled = self.approved && self.is_finished(Step::Translate);
        // From the first one, because `before` counts lines that may be among them.
        for (restored, index) in existing(indices, self.removed.len())?.into_iter().enumerate() {
            let Removed { mut line, before } = self.removed.remove(index - restored);
            if is_settled {
                // As with the other lines when they were approved. Nothing is translated any more, so the original stays.
                line.on_screen = None;
                line.skip |= line.needs_translation();
            }
            let first = self.lines.partition_point(|other| other.start < line.start);
            let same = self.lines[first..].iter().take_while(|other| other.start == line.start).count();
            self.lines.insert(first + before.min(same), line);
        }
        Ok(())
    }
}

/// Each number once, from the lowest. Fails when there is none, or no line for one.
fn existing(indices: &[usize], lines: usize) -> Result<BTreeSet<usize>, String> {
    let indices: BTreeSet<usize> = indices.iter().copied().collect();
    if indices.last().is_none_or(|&last| last >= lines) {
        return Err("Không tìm thấy câu cần sửa.".into());
    }
    Ok(indices)
}

/// Cuts the original words where about this share of them was said, at the end of a sentence or part of one if one is near.
fn split_words(text: &str, share: f64) -> (String, String) {
    let pieces = han::pieces(text);
    if pieces.len() < 2 {
        return (text.to_owned(), String::new());
    }
    let wanted = pieces.len() as f64 * share;
    let far = |i: usize| (i as f64 - wanted).abs();
    let ends = |i: &usize| pieces[i - 1].ends_with(['.', ',', '?', '!', ';', '。', '，', '？', '！', '；', '、', '…']);
    let near = |i: &usize| far(*i) <= pieces.len() as f64 * NEAR;
    let nearest = |found: Vec<usize>| found.into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b)));
    let cut = nearest((1..pieces.len()).filter(ends).filter(near).collect()).or_else(|| nearest((1..pieces.len()).collect())).unwrap_or(1);
    let join = |part: &[String]| han::join(part.iter().map(String::as_str));
    (join(&pieces[..cut]), join(&pieces[cut..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::{fit::Placed, project::{Emotion, Kind}};

    fn project() -> Project {
        let mut project = Project::new("film.mp4".into(), Kind::Film, "a".into());
        let line = |start: f64, end: f64, en: &str, vi: &str| Line {
            vi: vi.into(),
            spoken: Some("x".into()),
            placed: Some(Placed { at: start, until: end, speed: 1.0 }),
            ..Line::new(start, end, en.into())
        };
        project.lines = vec![
            line(0.0, 10.0, "I know him. He lives over there, in the old house.", "Tôi biết anh ta. Anh ta sống đằng kia, trong nhà cũ."),
            line(10.0, 12.0, "你好，我是李。", "Chào, tôi là Lý."),
            line(12.0, 14.0, "Bye.", "Tạm biệt."),
        ];
        Step::ALL.into_iter().for_each(|step| project.finish(step));
        project
    }

    #[test]
    fn a_line_is_cut_where_the_user_says_and_the_original_near_it() {
        let mut project = project();
        project.edit_line(LineEdit::Split { index: 0, at: 16 }).unwrap();
        let [a, b] = [&project.lines[0], &project.lines[1]];
        assert_eq!((a.vi.as_str(), b.vi.as_str()), ("Tôi biết anh ta.", "Anh ta sống đằng kia, trong nhà cũ."));
        assert_eq!((a.en.as_str(), b.en.as_str()), ("I know him.", "He lives over there, in the old house."));
        assert!(a.start == 0.0 && a.end == b.start && b.end == 10.0 && (a.end - 3.2).abs() < 0.3, "{}", a.end);
        assert!(a.spoken.is_none() && b.placed.is_none() && project.lines[2].spoken.is_some());
        assert_eq!((project.lines.len(), project.next_step()), (4, Some(Step::Read)));
        project.edit_line(LineEdit::Split { index: 2, at: 5 }).unwrap();
        assert_eq!((project.lines[2].en.as_str(), project.lines[3].en.as_str()), ("你好，", "我是李。"));
        for (index, at) in [(0, 0), (0, 16), (0, 99), (99, 1)] {
            assert!(project.edit_line(LineEdit::Split { index, at }).is_err(), "{index} {at}");
        }
    }

    #[test]
    fn what_was_heard_goes_along_when_lines_are_joined() {
        let mut project = project();
        (project.lines[1].heard, project.lines[2].on_screen) = (Some("你好，我是里。".into()), Some("再见".into()));
        project.edit_line(LineEdit::Join { index: 1 }).unwrap();
        assert_eq!((project.lines[1].heard.as_deref(), project.lines[1].on_screen.as_deref()), (Some("你好，我是里。Bye."), Some("再见")));
        project.edit_line(LineEdit::Split { index: 1, at: 5 }).unwrap();
        assert!(project.lines[1..].iter().all(|line| line.heard.is_none() && line.on_screen.is_none()));
    }

    #[test]
    fn joined_lines_have_the_words_and_the_time_of_both() {
        let mut project = project();
        project.lines[1].edited = true;
        project.edit_line(LineEdit::Join { index: 1 }).unwrap();
        let line = &project.lines[1];
        assert_eq!((line.vi.as_str(), line.start, line.end, line.edited), ("Chào, tôi là Lý. Tạm biệt.", 10.0, 14.0, true));
        assert!(project.edit_line(LineEdit::Join { index: 1 }).is_err());
        // Half a translation would be worse than none, but what the user wrote must not go.
        project.lines[1].vi = String::new();
        project.lines[1].edited = false;
        project.lines[0].edited = true;
        let before = project.lines.clone();
        assert!(project.edit_line(LineEdit::Join { index: 0 }).is_err() && project.lines == before);
        project.lines[0].edited = false;
        project.edit_line(LineEdit::Join { index: 0 }).unwrap();
        assert!(project.lines[0].needs_translation() && project.lines.len() == 1);
    }

    #[test]
    fn lines_stay_in_order_when_they_are_moved() {
        let mut project = project();
        project.edit_line(LineEdit::Times { index: 1, start: 9.5, end: 11.0 }).unwrap();
        assert_eq!((project.lines[1].start, project.lines[1].end, project.lines[1].spoken.is_none()), (9.5, 11.0, true));
        for (start, end) in [(12.5, 13.0), (-1.0, 1.0), (5.0, 5.1), (f64::NAN, 6.0)] {
            assert!(project.edit_line(LineEdit::Times { index: 1, start, end }).is_err(), "{start}");
        }
        assert!(project.edit_line(LineEdit::Times { index: 2, start: 9.0, end: 13.0 }).is_err());
        assert_eq!(project.lines[1].start, 9.5);
    }

    fn remove(indices: &[usize]) -> LineEdit {
        LineEdit::Remove { indices: indices.to_vec() }
    }

    fn restore(indices: &[usize]) -> LineEdit {
        LineEdit::Restore { indices: indices.to_vec() }
    }

    fn originals<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Vec<&'a str> {
        lines.into_iter().map(|line| line.en.as_str()).collect()
    }

    #[test]
    fn a_japanese_line_loses_nothing_when_it_is_cut_and_put_together() {
        let mut project = project();
        let text = "コーヒーでも、飲もうか?いいね!";
        project.lines = vec![Line { vi: "Uống cà phê nhé? Hay đấy!".into(), ..Line::new(0.0, 4.0, text.into()) }];
        project.edit_line(LineEdit::Split { index: 0, at: 16 }).unwrap();
        assert_eq!(originals(&project.lines), ["コーヒーでも、飲もうか?", "いいね!"]);
        project.edit_line(LineEdit::Join { index: 0 }).unwrap();
        assert_eq!(originals(&project.lines), [text]);
    }

    #[test]
    fn deleted_lines_are_kept_in_the_order_of_their_times() {
        let mut project = project();
        // Named twice, a line is still only one.
        project.edit_line(remove(&[2, 0, 2])).unwrap();
        assert_eq!((originals(&project.lines), originals(project.removed.iter().map(|removed| &removed.line))), (vec!["你好，我是李。"], vec!["I know him. He lives over there, in the old house.", "Bye."]));
        assert!(project.lines[0].spoken.is_some() && project.removed.iter().all(|Removed { line, .. }| line.placed.is_none() && line.spoken.is_some()));
        assert_eq!(project.next_step(), Some(Step::Read));
    }

    #[test]
    fn lines_come_back_as_they_were() {
        let mut project = project();
        (project.lines[0].voice, project.lines[0].emotion) = (Some("b".into()), Emotion::Sad);
        (project.lines[1].edited, project.lines[1].skip) = (true, true);
        let before = project.lines.clone();
        project.edit_line(remove(&[0])).unwrap();
        project.edit_line(remove(&[0])).unwrap();
        project.edit_line(restore(&[1, 0])).unwrap();
        let expected: Vec<Line> = before.iter().enumerate().map(|(i, line)| Line { placed: line.placed.filter(|_| i == 2), ..line.clone() }).collect();
        assert_eq!((project.lines, project.removed), (expected, vec![]));
    }

    #[test]
    fn a_line_finds_its_place_among_lines_that_were_changed() {
        let mut project = project();
        project.edit_line(remove(&[1])).unwrap();
        project.edit_line(LineEdit::Split { index: 0, at: 16 }).unwrap();
        project.edit_line(restore(&[0])).unwrap();
        assert_eq!(originals(&project.lines), ["I know him.", "He lives over there, in the old house.", "你好，我是李。", "Bye."]);
        project.edit_line(remove(&[1])).unwrap();
        project.edit_line(LineEdit::Join { index: 1 }).unwrap();
        project.edit_line(restore(&[0])).unwrap();
        assert_eq!(project.lines.iter().map(|line| line.end).collect::<Vec<_>>()[1..], [10.0, 14.0]);
        assert!(project.lines.is_sorted_by_key(|line| line.start));
    }

    #[test]
    fn lines_with_the_same_times_come_back_in_their_order() {
        for gone in [vec![0], vec![1], vec![2], vec![0, 1], vec![0, 2], vec![1, 2]] {
            let mut project = project();
            // Subtitles are only in the order they begin.
            project.lines.iter_mut().zip([8.0, 7.0, 7.0]).for_each(|(line, end)| (line.start, line.end) = (5.0, end));
            let before = originals(&project.lines).join("|");
            project.edit_line(remove(&gone)).unwrap();
            project.edit_line(restore(&(0..gone.len()).collect::<Vec<_>>())).unwrap();
            assert_eq!(originals(&project.lines).join("|"), before, "{gone:?}");
        }
    }

    #[test]
    fn what_cannot_be_deleted_or_brought_back_changes_nothing() {
        let mut project = project();
        project.edit_line(remove(&[2])).unwrap();
        Step::ALL.into_iter().for_each(|step| project.finish(step));
        let before = project.clone();
        for edit in [remove(&[]), remove(&[0, 2]), remove(&[0, 1]), restore(&[]), restore(&[0, 1])] {
            assert!(project.edit_line(edit.clone()).is_err() && project == before, "{edit:?}");
        }
    }

    #[test]
    fn a_line_without_a_translation_does_not_bring_the_translator_back_after_the_approval() {
        let mut waiting = project();
        waiting.approved = false;
        waiting.lines[1].forget_translation();
        waiting.lines[1].on_screen = Some("再见".into());
        waiting.edit_line(remove(&[1])).unwrap();
        let mut approved = waiting.clone();
        // While the user still looks at the translation, it can be translated like any other.
        waiting.edit_line(restore(&[0])).unwrap();
        assert!(waiting.lines[1].needs_translation() && waiting.lines[1].on_screen.is_some() && waiting.approve().is_err());
        approved.approve().unwrap();
        let mut stopped = approved.clone();
        approved.edit_line(restore(&[0])).unwrap();
        assert_eq!((approved.lines[1].skip, approved.lines[1].on_screen.as_deref(), approved.next_step()), (true, None, Some(Step::Read)));
        // The translator has not come to an end yet, and will do this one too.
        stopped.undo(&[Step::Translate]);
        stopped.edit_line(restore(&[0])).unwrap();
        assert!(stopped.lines[1].needs_translation());
    }
}
