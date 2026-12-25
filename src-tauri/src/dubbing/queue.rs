//! Which of the waiting videos is worked on next.

use super::project::{Line, Project, Step};

/// What can be done with a video in the queue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Has to be listened to or translated.
    New,
    /// The translation waits for the user. `unread`: it can be read meanwhile.
    Waiting { unread: bool },
    /// Only the voice and the video are left.
    Approved,
    Done,
    /// It failed, or its project cannot be opened.
    LeftOut,
}

/// `was_read`: the translation was read ahead, and not changed since.
pub fn state_of(project: &Project, was_read: bool) -> State {
    match project.next_step() {
        None => State::Done,
        // Lines the user corrected are translated again when they ask for it, after all corrections.
        Some(_) if project.waits_for_review() => {
            State::Waiting { unread: !was_read && project.adds.voice() && !project.lines.iter().any(Line::needs_translation) }
        }
        Some(Step::Listen | Step::Translate) => State::New,
        Some(_) => State::Approved,
    }
}

#[derive(Debug, PartialEq)]
pub enum Task {
    /// One step of this video.
    Work(String),
    ReadAhead(String),
}

/// A video the user approved comes first, because they may be waiting for it. Then more is made ready for them, and only
/// when nothing else is left the computer reads ahead.
pub fn next_task(queue: &[(String, State)]) -> Option<Task> {
    let first = |wanted: State| queue.iter().find(|(_, state)| *state == wanted).map(|(id, _)| id.clone());
    first(State::Approved)
        .or_else(|| first(State::New))
        .map(Task::Work)
        .or_else(|| first(State::Waiting { unread: true }).map(Task::ReadAhead))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::project::{Adds, Kind};

    fn project(finished: &[Step], approved: bool, adds: Adds) -> Project {
        let mut project = Project::new("film.mp4".into(), Kind::Film, "voice".into());
        project.lines = vec![Line { vi: "một".into(), ..Line::new(0.0, 1.0, "One.".into()) }];
        (project.approved, project.adds) = (approved, adds);
        finished.iter().for_each(|&step| project.finish(step));
        project
    }

    #[test]
    fn the_state_follows_from_the_project() {
        use Step::{Listen, Read, Translate};
        let state = |finished: &[Step], approved, adds| state_of(&project(finished, approved, adds), false);
        assert_eq!(state(&[], false, Adds::Both), State::New);
        assert_eq!(state(&[Listen], false, Adds::Both), State::New);
        assert_eq!(state(&[Listen, Translate], false, Adds::Both), State::Waiting { unread: true });
        assert_eq!(state(&[Listen, Translate], false, Adds::Subtitles), State::Waiting { unread: false });
        assert_eq!(state(&[Listen, Translate], true, Adds::Both), State::Approved);
        assert_eq!(state(&[Listen, Translate], true, Adds::Subtitles), State::Approved);
        assert_eq!(state(&[Listen, Translate, Read], true, Adds::Voice), State::Approved);
        assert_eq!(state(&Step::ALL, true, Adds::Both), State::Done);
        let mut waiting = project(&[Listen, Translate], false, Adds::Both);
        assert_eq!(state_of(&waiting, true), State::Waiting { unread: false });
        waiting.lines.push(Line::new(1.0, 2.0, "Two.".into()));
        assert_eq!(state_of(&waiting, false), State::Waiting { unread: false });
    }

    #[test]
    fn approved_videos_come_first_and_reading_ahead_last() {
        let waiting = State::Waiting { unread: true };
        let next = |states: &[State]| next_task(&states.iter().enumerate().map(|(i, &state)| (i.to_string(), state)).collect::<Vec<_>>());
        let work = |id: &str| Some(Task::Work(id.into()));
        assert_eq!(next(&[State::Done, State::New, State::New]), work("1"));
        assert_eq!(next(&[waiting, State::New, State::Approved]), work("2"));
        assert_eq!(next(&[waiting, State::LeftOut, State::New]), work("2"));
        assert_eq!(next(&[State::Done, State::Waiting { unread: false }, waiting]), Some(Task::ReadAhead("2".into())));
        assert_eq!(next(&[State::Done, State::LeftOut, State::Waiting { unread: false }]), None);
        assert_eq!(next(&[]), None);
    }
}
