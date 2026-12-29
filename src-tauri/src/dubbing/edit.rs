//! What the user changes in a project, and which steps that makes necessary again.

use super::{
    look::Look,
    project::{Adds, Emotion, Kind, Language, Line, Name, OriginalVoice, Project, Step},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
pub struct LineChange {
    pub index: usize,
    /// New words to read.
    pub vi: Option<String>,
    pub skip: Option<bool>,
    /// What is really said, when it was recognised wrong. Only before the translation is approved.
    pub en: Option<String>,
    /// Id of the voice that reads it. Empty for the one of the video.
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub emotion: Option<Emotion>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub kind: Kind,
    pub notes: String,
    pub names: Vec<Name>,
    pub voice: String,
    pub original_voice: OriginalVoice,
    pub adds: Adds,
    pub burn_subtitles: bool,
    #[serde(default)]
    pub look: Look,
}

impl Project {
    pub fn settings(&self) -> Settings {
        Settings {
            kind: self.kind,
            notes: self.notes.clone(),
            names: self.names.clone(),
            voice: self.voice.clone(),
            original_voice: self.original_voice,
            adds: self.adds,
            burn_subtitles: self.burn_subtitles,
            look: self.look,
        }
    }

    /// Only reading and writing are done again, and reading only takes time for the changed lines.
    pub fn change_lines(&mut self, changes: Vec<LineChange>) -> Result<(), String> {
        if changes.iter().any(|change| change.index >= self.lines.len()) {
            return Err("Không tìm thấy câu cần sửa.".into());
        }
        let mut english = changes.iter().filter_map(|change| change.en.as_deref()).peekable();
        if english.peek().is_some() && !self.waits_for_review() {
            return Err("Chỉ sửa được lời gốc khi bản dịch đang chờ duyệt.".into());
        }
        if english.any(|en| en.trim().is_empty()) {
            return Err("Lời gốc không được để trống.".into());
        }
        for change in changes {
            let line = &mut self.lines[change.index];
            if let Some(en) = change.en.map(|en| en.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|en| *en != line.en) {
                line.en = en;
                line.only_sounds = false;
                (line.recognised, line.heard, line.on_screen) = (None, None, None);
                line.en_edited = true;
                // `Translate` still counts as finished: the user may correct more lines before all are translated together.
                line.forget_translation();
            }
            if let Some(vi) = change.vi {
                // A line without a translation was left out because there was nothing to read.
                line.skip &= !line.vi.is_empty();
                line.vi = vi.trim().to_owned();
                line.spoken = None;
                line.placed = None;
                line.edited = true;
            }
            line.skip = change.skip.unwrap_or(line.skip);
            if let Some(voice) = change.voice.map(|voice| Some(voice).filter(|voice| !voice.is_empty())).filter(|voice| *voice != line.voice) {
                // It speaks faster or slower, so the wording is found anew. What the user wrote stays.
                (line.voice, line.spoken, line.placed) = (voice, None, None);
            }
            if let Some(emotion) = change.emotion.filter(|emotion| *emotion != line.emotion) {
                // Just like another voice, it takes longer or shorter.
                (line.emotion, line.spoken, line.placed) = (emotion, None, None);
            }
        }
        self.undo(&[Step::Read, Step::Mix, Step::Write]);
        Ok(())
    }

    /// Lines whose sound is still right are not really read again. A finished video keeps its file.
    pub fn read_again(&mut self) -> Result<(), String> {
        self.check_approved()?;
        self.undo(&[Step::Read, Step::Mix, Step::Write]);
        Ok(())
    }

    /// Only the video is written again. What a voice still needs is found out by `next_step`.
    pub fn change_result(&mut self, adds: Adds, burn_subtitles: bool) {
        let drawn = |adds: Adds, burn: bool| adds.subtitles() && burn;
        if self.adds != adds || drawn(self.adds, self.burn_subtitles) != drawn(adds, burn_subtitles) {
            self.undo(&[Step::Write]);
        }
        (self.adds, self.burn_subtitles) = (adds, burn_subtitles);
    }

    /// `translate_again` keeps only the lines the user wrote or left out. The new translation has to be approved.
    pub fn change_settings(&mut self, settings: Settings, translate_again: bool) {
        if self.voice != settings.voice {
            // Another voice speaks faster or slower, so other lines have to be worded shorter.
            // Deleted lines may come back.
            self.lines.iter_mut().chain(self.removed.iter_mut().map(|removed| &mut removed.line)).filter(|line| line.voice.is_none()).for_each(|line| line.spoken = None);
            self.undo(&[Step::Read, Step::Mix, Step::Write]);
        }
        if self.original_voice != settings.original_voice {
            self.undo(&[Step::Mix, Step::Write]);
        }
        self.change_result(settings.adds, settings.burn_subtitles);
        if self.look != settings.look && self.draws_subtitles() {
            self.undo(&[Step::Write]);
        }
        self.look = settings.look;
        if Self::told(self.kind, &self.names, &self.notes) != Self::told(settings.kind, &settings.names, &settings.notes) {
            // What the user wrote does not come from the translator.
            self.translation_is_old |= self.lines.iter().any(|line| !line.vi.is_empty() && !line.edited && !line.en.is_empty());
        }
        (self.kind, self.notes, self.names) = (settings.kind, settings.notes, settings.names);
        (self.voice, self.original_voice) = (settings.voice, settings.original_voice);
        if translate_again {
            self.lines.iter_mut().for_each(Line::forget_translation);
            self.approved = false;
            self.translation_is_old = false;
            self.undo(&[Step::Translate, Step::Read, Step::Mix, Step::Write]);
        }
    }

    /// The video turned out to be in another language. All lines go, also what the user wrote: they belong to words
    /// that were never said. The steps for the sound go too, because the video may have a track for each language.
    pub fn listen_again(&mut self, language: Language) {
        self.language = language;
        self.lines.clear();
        self.removed.clear();
        // Everything is made anew, so nothing is missing.
        self.trimmed = false;
        self.translation_is_old = false;
        self.approved = false;
        self.undo(&Step::ALL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::{fit::Placed, project::Removed};

    fn finished_project() -> Project {
        let mut project = Project::new("film.mp4".into(), Kind::Film, "a".into());
        let line = |en: &str, vi: &str| Line { vi: vi.into(), spoken: Some("ngắn".into()), ..Line::new(0.0, 1.0, en.into()) };
        project.lines = vec![line("One.", "một"), line("Two.", "hai"), Line { skip: true, spoken: None, ..line("???", "") }];
        Step::ALL.into_iter().for_each(|step| project.finish(step));
        project
    }

    fn settings(project: &Project) -> Settings {
        Settings { kind: project.kind, notes: project.notes.clone(), names: project.names.clone(), voice: project.voice.clone(), original_voice: project.original_voice, adds: project.adds, burn_subtitles: project.burn_subtitles, look: project.look }
    }

    #[test]
    fn reading_again_keeps_the_words_and_the_earlier_video() {
        let mut project = finished_project();
        project.output = Some("film (tiếng Việt).mp4".into());
        project.read_again().unwrap();
        assert_eq!(project.next_step(), Some(Step::Read));
        assert!(project.lines[0].spoken.as_deref() == Some("ngắn") && project.output.is_some());
        project.approved = false;
        assert!(project.read_again().is_err());
    }

    #[test]
    fn changing_a_line_only_undoes_reading_and_export() {
        let mut project = finished_project();
        project.change_lines(vec![LineChange { index: 1, vi: Some(" số hai ".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        assert_eq!(project.next_step(), Some(Step::Read));
        project.finish(Step::Read);
        assert_eq!(project.next_step(), Some(Step::Mix));
        let line = &project.lines[1];
        assert_eq!((line.vi.as_str(), line.spoken.as_ref(), line.edited), ("số hai", None, true));
        assert_eq!(project.lines[0].spoken.as_deref(), Some("ngắn"));
    }

    #[test]
    fn another_emotion_only_concerns_its_line() {
        let mut project = finished_project();
        let change = |emotion| LineChange { index: 1, vi: None, skip: None, en: None, voice: None, emotion: Some(emotion) };
        // Chosen again, it changes no line.
        let lines = project.lines.clone();
        project.change_lines(vec![change(Emotion::Usual)]).unwrap();
        assert_eq!(project.lines, lines);
        project.change_lines(vec![change(Emotion::Sad)]).unwrap();
        assert_eq!(project.lines[1], Line { emotion: Emotion::Sad, spoken: None, ..lines[1].clone() });
        assert!(project.lines[0] == lines[0] && project.next_step() == Some(Step::Read));
        // Other changes leave it.
        project.change_lines(vec![LineChange { index: 1, vi: Some("khác".into()), skip: None, en: None, voice: Some("b".into()), emotion: None }]).unwrap();
        assert_eq!((project.lines[1].emotion, project.lines[1].edited), (Emotion::Sad, true));
    }

    #[test]
    fn a_line_that_does_not_exist_changes_nothing() {
        let mut project = finished_project();
        let before = project.clone();
        let change = |index| LineChange { index, vi: Some("x".into()), skip: None, en: None, voice: None, emotion: None };
        assert!(project.change_lines(vec![change(0), change(3)]).is_err());
        assert_eq!(project, before);
    }

    #[test]
    fn writing_a_missing_translation_brings_the_line_back() {
        let mut project = finished_project();
        project.change_lines(vec![LineChange { index: 2, vi: Some("ba".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        assert!(!project.lines[2].skip);
        // A line the user left out stays out while its words change.
        project.change_lines(vec![LineChange { index: 0, vi: None, skip: Some(true), en: None, voice: None, emotion: None }]).unwrap();
        project.change_lines(vec![LineChange { index: 0, vi: Some("khác".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        assert!(project.lines[0].skip);
    }

    #[test]
    fn changing_the_voice_keeps_the_translation() {
        let mut project = finished_project();
        project.change_settings(Settings { voice: "b".into(), ..settings(&project) }, false);
        assert_eq!((project.next_step(), project.lines[0].vi.as_str()), (Some(Step::Read), "một"));
        assert_eq!(project.lines[0].spoken, None);
        let mut project = finished_project();
        // How subtitles look only matters where they are drawn.
        let look = Look { size: 24, ..Look::default() };
        let mut drawn = finished_project();
        drawn.burn_subtitles = true;
        drawn.change_settings(Settings { look, ..settings(&drawn) }, false);
        assert_eq!((drawn.next_step(), drawn.look), (Some(Step::Write), look));
        let mut layer = finished_project();
        layer.change_settings(Settings { look, ..settings(&layer) }, false);
        assert_eq!((layer.next_step(), layer.look), (None, look));
        project.change_settings(Settings { original_voice: OriginalVoice::Removed, ..settings(&project) }, false);
        assert_eq!(project.next_step(), Some(Step::Mix));
        // Nothing changed, nothing to do.
        let mut project = finished_project();
        project.change_settings(settings(&project), false);
        assert_eq!(project.next_step(), None);
    }

    #[test]
    fn another_result_only_writes_the_video_again() {
        let mut project = finished_project();
        project.change_settings(Settings { adds: Adds::Subtitles, ..settings(&project) }, false);
        assert_eq!(project.next_step(), Some(Step::Write));
        project.finish(Step::Write);
        project.change_result(Adds::Both, false);
        assert_eq!((project.next_step(), project.lines[0].spoken.as_deref()), (Some(Step::Write), Some("ngắn")), "the voice is still there");
        project.finish(Step::Write);
        project.change_result(Adds::Both, true);
        assert_eq!(project.next_step(), Some(Step::Write));
        // Nothing can be drawn without subtitles.
        project.change_result(Adds::Voice, true);
        project.finish(Step::Write);
        project.change_result(Adds::Voice, false);
        assert_eq!(project.next_step(), None);
    }

    #[test]
    fn a_voice_that_is_wanted_later_is_read_then() {
        let mut project = waiting_project();
        project.approved = true;
        project.change_result(Adds::Subtitles, false);
        assert_eq!(project.steps_until(Step::Write), [Step::Write]);
        project.finish(Step::Write);
        assert_eq!(project.next_step(), None);
        project.change_result(Adds::Voice, false);
        assert_eq!(project.steps_until(Step::Write), [Step::Read, Step::RemoveVoice, Step::Mix, Step::Write]);
        // The words were corrected while there was no voice: they are read when it comes back.
        let mut project = finished_project();
        project.change_result(Adds::Subtitles, false);
        project.change_lines(vec![LineChange { index: 0, vi: Some("khác".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        assert_eq!(project.next_step(), Some(Step::Write));
        project.change_result(Adds::Both, false);
        assert_eq!(project.next_step(), Some(Step::Read));
    }

    fn waiting_project() -> Project {
        let mut project = finished_project();
        project.undo(&[Step::Read, Step::RemoveVoice, Step::Mix, Step::Write]);
        project.approved = false;
        project
    }

    fn english(index: usize, en: &str) -> LineChange {
        LineChange { index, vi: None, skip: None, en: Some(en.into()), voice: None, emotion: None }
    }

    #[test]
    fn a_corrected_english_line_waits_for_its_translation() {
        let mut project = waiting_project();
        project.lines[0].recognised = Some("Won.".into());
        (project.lines[0].heard, project.lines[0].on_screen) = (Some("Won.".into()), Some("One.".into()));
        project.lines[0].placed = Some(Placed { at: 0.0, until: 1.0, speed: 1.0 });
        let others = project.lines[1..].to_vec();
        project.change_lines(vec![english(0, " Won! ")]).unwrap();
        assert_eq!(project.lines[0], Line { en_edited: true, ..Line::new(0.0, 1.0, "Won!".into()) });
        assert!(project.lines[0].needs_translation() && project.lines[1..] == others);
        // The screen still shows a finished translation.
        assert!(project.waits_for_review());
        // The user translates it instead.
        project.change_lines(vec![LineChange { index: 0, vi: Some("Thắng!".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        assert!(!project.lines[0].needs_translation() && project.approve().is_ok());
    }

    #[test]
    fn a_line_break_does_not_reach_the_translator() {
        // It asks for one line each, and takes only the first line of an answer.
        let mut project = waiting_project();
        project.change_lines(vec![english(0, "Won!\r\n  Twice.")]).unwrap();
        assert_eq!(project.lines[0].en, "Won! Twice.");
    }

    #[test]
    fn one_change_may_have_both_languages() {
        let mut project = waiting_project();
        project.change_lines(vec![LineChange { vi: Some("Thắng!".into()), ..english(0, "Won!") }]).unwrap();
        assert_eq!((project.lines[0].en.as_str(), project.lines[0].vi.as_str(), project.lines[0].edited), ("Won!", "Thắng!", true));
    }

    #[test]
    fn correcting_english_keeps_what_the_user_decided() {
        let mut project = waiting_project();
        project.change_lines(vec![
            LineChange { index: 0, vi: Some("của tôi".into()), skip: None, en: None, voice: None, emotion: None },
            LineChange { index: 1, vi: None, skip: Some(true), en: None, voice: None, emotion: None },
        ]).unwrap();
        project.change_lines(vec![english(0, "Won."), english(1, "Too."), english(2, "Three.")]).unwrap();
        assert_eq!(project.lines.iter().map(|l| (l.en.as_str(), l.vi.as_str(), l.skip)).collect::<Vec<_>>(), [("Won.", "của tôi", false), ("Too.", "hai", true), ("Three.", "", false)]);
        // It could not be translated before, and is tried again.
        assert_eq!(project.lines.iter().map(Line::needs_translation).collect::<Vec<_>>(), [false, false, true]);
    }

    #[test]
    fn english_is_only_changed_before_the_approval() {
        let mut project = waiting_project();
        let before = project.clone();
        project.change_lines(vec![english(0, " One. ")]).unwrap();
        assert_eq!(project, before, "the same words again");
        assert!(project.change_lines(vec![english(0, "Won."), english(1, "  ")]).is_err());
        assert_eq!(project, before);
        project.approve().unwrap();
        let before = project.clone();
        assert!(project.change_lines(vec![english(0, "Won.")]).is_err());
        assert_eq!(project, before);
    }

    #[test]
    fn a_new_translation_has_to_be_approved_again() {
        let mut project = finished_project();
        project.lines[0].placed = Some(Placed { at: 0.0, until: 1.0, speed: 1.0 });
        project.change_settings(Settings { voice: "b".into(), ..settings(&project) }, false);
        assert!(project.approved);
        project.change_settings(settings(&project), true);
        // Subtitles would follow the old reading otherwise.
        assert!(!project.approved && project.lines[0].placed.is_none());
    }

    #[test]
    fn another_language_starts_from_the_beginning() {
        let mut project = finished_project();
        project.notes = "Anna là chị".into();
        project.output = Some("film (tiếng Việt).mp4".into());
        project.listen_again(Language::Chinese);
        assert_eq!((project.language, project.next_step(), project.lines.len(), project.approved), (Language::Chinese, Some(Step::Listen), 0, false));
        assert_eq!(project.steps_until(Step::Write), Step::ALL);
        assert!(project.notes == "Anna là chị" && project.voice == "a" && project.output.is_some());
    }

    #[test]
    fn translating_again_keeps_what_the_user_wrote() {
        let mut project = finished_project();
        project.change_lines(vec![LineChange { index: 1, vi: Some("của tôi".into()), skip: None, en: None, voice: None, emotion: None }]).unwrap();
        project.change_settings(Settings { notes: "Anna là chị".into(), ..settings(&project) }, true);
        assert_eq!(project.next_step(), Some(Step::Translate));
        assert_eq!(project.lines.iter().map(|l| (l.vi.as_str(), l.skip)).collect::<Vec<_>>(), [("", false), ("của tôi", false), ("", false)]);
        assert_eq!(project.notes, "Anna là chị");

        let mut project = finished_project();
        project.change_lines(vec![LineChange { index: 0, vi: None, skip: Some(true), en: None, voice: None, emotion: None }]).unwrap();
        project.change_settings(settings(&project), true);
        assert_eq!((project.lines[0].vi.as_str(), project.lines[0].skip), ("một", true));
    }

    #[test]
    fn deleted_lines_stay_deleted_when_the_rest_is_made_anew() {
        let mut project = finished_project();
        let removed = |line| Removed { line, before: 0 };
        project.removed = vec![removed(project.lines[0].clone()), removed(Line { voice: Some("own".into()), ..project.lines[1].clone() })];
        let removed = project.removed.clone();
        project.change_settings(settings(&project), true);
        assert_eq!((project.lines.len(), &project.removed), (3, &removed), "what was translated is still there when they come back");
        // Worded shorter for the voice of before.
        project.change_settings(Settings { voice: "b".into(), ..settings(&project) }, false);
        assert_eq!(project.removed.iter().map(|removed| removed.line.spoken.as_deref()).collect::<Vec<_>>(), [None, Some("ngắn")]);
        // They belong to words that are gone.
        project.listen_again(Language::English);
        assert!(project.removed.is_empty());
    }
}
