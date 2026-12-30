//! Makes a dubbing again with other options, from the step they matter for.

use super::{
    edit::Settings,
    project::{AskedWords, Language, Line, Project, Step, WordsFrom},
    studio::Studio,
    subtitle_file::SubtitleFile,
};
use serde::Deserialize;

/// What is made anew, besides the video itself.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "from")]
pub enum Redo {
    /// Only what the settings make necessary.
    Video,
    /// The user's own wording stays.
    Translation,
    /// Everything. The words come from `subtitles`, or are listened for.
    Words { language: Language, subtitles: Option<SubtitleFile> },
}

/// What a video starts with when the user has subtitles for it.
pub struct Given {
    lines: Vec<Line>,
    translated: bool,
}

impl Given {
    /// `None` when there are no subtitles. The length of the video has to be known.
    pub fn find(subtitles: Option<&SubtitleFile>, project: &Project, language: Language) -> Result<Option<Self>, String> {
        let Some((file, path)) = subtitles.filter(|file| !file.in_video).and_then(|file| file.find(&project.video, language).map(|path| (file, path))) else { return Ok(None) };
        let seconds = project.source.as_ref().map_or(f64::MAX, |source| source.seconds);
        Ok(Some(Self { lines: file.read(&path, language, seconds)?, translated: file.vietnamese }))
    }

    pub fn put_into(self, project: &mut Project) {
        project.lines = self.lines;
        project.finish(Step::Listen);
        if self.translated {
            project.finish(Step::Translate);
        }
    }
}

/// What a dubbing begins with that is made like this.
pub fn words_from(subtitles: Option<&SubtitleFile>) -> WordsFrom {
    if subtitles.is_some_and(|file| file.in_video) { WordsFrom::Video } else { WordsFrom::Listening }
}

/// Which words source the user asked for.
pub fn asked_words(subtitles: Option<&SubtitleFile>) -> AskedWords {
    match subtitles {
        None => AskedWords::Listen,
        Some(file) if file.in_video => AskedWords::Video,
        Some(file) if file.vietnamese => AskedWords::VietnameseFile,
        Some(_) => AskedWords::SourceFile,
    }
}

impl Redo {
    pub fn needs_new_sounds(&self) -> bool {
        matches!(self, Self::Words { .. })
    }

    /// `given` is what was found for `Words`.
    pub fn apply(&self, project: &mut Project, settings: Settings, stop_for_review: bool, given: Option<Given>) -> Result<(), String> {
        match self {
            Self::Video => {
                // Nothing the user has not seen may get into a video this way.
                project.check_approved()?;
                project.change_settings(settings, false);
                // The user saw that it could be made anew, and wants to keep it.
                project.translation_is_old = false;
                project.pending_export = None;
                project.undo(&[Step::Write]);
                return Ok(());
            }
            Self::Translation => project.change_settings(settings, true),
            Self::Words { language, subtitles } => {
                project.change_settings(settings, false);
                project.listen_again(*language);
                project.words_from = words_from(subtitles.as_ref());
                project.asked_words = Some(asked_words(subtitles.as_ref()));
                if let Some(given) = given {
                    given.put_into(project);
                }
            }
        }
        project.pending_export = None;
        project.approved = !stop_for_review;
        Ok(())
    }
}

/// Fails when the video could not be made in the end. Asked first, because the words are gone afterwards.
pub fn check(studio: &Studio, project: &Project, job: &super::job::Job) -> Result<(), String> {
    studio.check_video(project)?;
    studio.check_drawing(project, Step::Write, job)?;
    studio.check_space(project, Step::Write)
}

#[cfg(test)]
#[path = "redo_tests.rs"]
mod tests;
