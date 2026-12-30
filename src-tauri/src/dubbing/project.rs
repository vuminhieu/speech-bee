//! One video being dubbed, kept on disk so that the work can go on after the app was closed.

use super::{export_place::FileMark, exports::Export, film::InFilm, fit::Placed, look::Look, sound_language::SoundLanguage, write_video::is_same_file};
use crate::ffmpeg::Video;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

const PROJECT_FILE: &str = "project.json";
/// Raise it when an older app could no longer understand the file.
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Film,
    Talk,
}

/// What is spoken in the video.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    /// What every dubbing was made from before there was a choice.
    #[default]
    English,
    Chinese,
    Japanese,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::English, Self::Chinese, Self::Japanese];

    /// As in the project file.
    pub fn id(self) -> &'static str {
        match self {
            Self::English => "english",
            Self::Chinese => "chinese",
            Self::Japanese => "japanese",
        }
    }

    /// In messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::English => "tiếng Anh",
            Self::Chinese => "tiếng Trung",
            Self::Japanese => "tiếng Nhật",
        }
    }

    /// Films may have a sound track for each language.
    pub fn choose_track(self, video: Video) -> Video {
        let wanted = SoundLanguage::of_language(self);
        let unwanted = match self {
            Self::English => None,
            Self::Chinese | Self::Japanese => Some(SoundLanguage::English),
        };
        video.with_speech_in(wanted, unwanted)
    }
}

/// Where the words of a dubbing come from. Files the user has are read when it is made, and count as `Listening`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WordsFrom {
    #[default]
    Listening,
    /// The subtitles the video has, as a track or in the picture.
    Video,
    /// The user wanted those of the video, but none were found, so they were listened for.
    NotInVideo,
}

/// Which source the user chose for the words of a dubbing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AskedWords {
    Listen,
    Video,
    SourceFile,
    VietnameseFile,
}

/// How a line is read. The engine moves the voice a little towards it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Emotion {
    #[default]
    Usual,
    Happy,
    Sad,
    Angry,
}

impl Emotion {
    /// What the engine calls it. `None` leaves the reading exactly as it is without emotions.
    pub fn for_engine(self) -> Option<&'static str> {
        match self {
            Self::Usual => None,
            Self::Happy => Some("vui"),
            Self::Sad => Some("buon"),
            Self::Angry => Some("gian"),
        }
    }
}

/// What happens to the original voices while a line is read in Vietnamese.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OriginalVoice {
    Clear,
    Quiet,
    Faint,
    Removed,
}

impl OriginalVoice {
    /// How much softer than the new voice it is, in LU. `None` when it is taken out.
    pub fn below(self) -> Option<f32> {
        match self {
            Self::Clear => Some(12.0),
            Self::Quiet => Some(15.0),
            Self::Faint => Some(18.0),
            Self::Removed => None,
        }
    }
}

/// What the video gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Adds {
    /// What every dubbing got before there was a choice.
    #[default]
    Both,
    /// Keeps the original sound, so nothing is read.
    Subtitles,
    Voice,
}

impl Adds {
    pub fn voice(self) -> bool {
        self != Self::Subtitles
    }

    pub fn subtitles(self) -> bool {
        self != Self::Voice
    }

    /// In the names of finished videos.
    pub fn label(self) -> &'static str {
        match self {
            Self::Both => "tiếng Việt",
            Self::Subtitles => "vietsub",
            Self::Voice => "lồng tiếng",
        }
    }
}

/// In the order they are done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Listen,
    Translate,
    Read,
    RemoveVoice,
    /// Makes the finished sound, which can be heard before the video is written.
    Mix,
    Write,
}

impl Step {
    pub const ALL: [Self; 6] = [Self::Listen, Self::Translate, Self::Read, Self::RemoveVoice, Self::Mix, Self::Write];
}

/// A name in the video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Name {
    /// How it is really written. For a Chinese or Japanese video: how it is written in Vietnamese.
    pub name: String,
    /// What the recogniser makes of it, separated by commas. For a Chinese or Japanese video: how it is written there.
    #[serde(default)]
    pub heard: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    /// Seconds from the start of the video.
    pub start: f64,
    pub end: f64,
    /// What is said, in the language of the video. Saved projects know it by this name.
    pub en: String,
    /// What the recogniser made of it, when names in `en` were corrected.
    #[serde(default)]
    pub recognised: Option<String>,
    /// What the recogniser made of it, when a subtitle in the picture corrected `en`.
    #[serde(default)]
    pub heard: Option<String>,
    /// What a subtitle in the picture says here, when it is something else than `en`. Until the translation is approved.
    #[serde(default)]
    pub on_screen: Option<String>,
    /// The user wrote `en`, so names in it are not corrected.
    #[serde(default)]
    pub en_edited: bool,
    /// The full translation; empty until there is one.
    pub vi: String,
    /// A word in `vi` that is no Vietnamese, though the translator was asked twice. It means nothing once the word is gone.
    #[serde(default)]
    pub odd_word: Option<String>,
    /// What is really read: `vi`, or a shorter wording that fits the time better.
    pub spoken: Option<String>,
    /// The user wrote the translation, so it is never reworded.
    #[serde(default)]
    pub edited: bool,
    /// Leaves the original sound as it is here.
    pub skip: bool,
    /// Nobody speaks here: the recogniser wrote down a cough or a cry. Left out on purpose, not because it failed.
    #[serde(default)]
    pub only_sounds: bool,
    /// Id of the voice that reads it, when it is not the one of the video.
    #[serde(default)]
    pub voice: Option<String>,
    #[serde(default)]
    pub emotion: Emotion,
    /// Where the reading ended up; `None` until the line is read.
    #[serde(default)]
    pub placed: Option<Placed>,
}

impl Line {
    pub fn new(start: f64, end: f64, en: String) -> Self {
        Self { start, end, en, recognised: None, heard: None, on_screen: None, en_edited: false, vi: String::new(), odd_word: None, spoken: None, edited: false, skip: false, only_sounds: false, voice: None, emotion: Emotion::Usual, placed: None }
    }

    /// Still has to be translated. Lines the user emptied and those that could not be translated do not.
    pub fn needs_translation(&self) -> bool {
        self.vi.is_empty() && !self.skip && !self.edited && !self.en.is_empty()
    }

    /// Lets it be translated again, unless the user wrote the translation or left the line out.
    pub fn forget_translation(&mut self) {
        // Without the original words there is nothing to translate: the user brought the translation.
        if !self.en.is_empty() && !self.edited && (!self.skip || self.vi.is_empty()) {
            // Skipped because it could not be translated: worth another try. A cough stays one.
            self.skip &= self.only_sounds;
            self.vi.clear();
            self.odd_word = None;
            self.spoken = None;
            self.placed = None;
        }
    }
}

/// A line the user deleted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Removed {
    #[serde(flatten)]
    pub line: Line,
    /// How many lines that begin at exactly the same time went before it. Subtitles in two languages have such pairs.
    #[serde(default)]
    pub before: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    version: u32,
    pub id: String,
    pub video: PathBuf,
    /// Given by the user. Videos that are written from then on have it too.
    #[serde(default)]
    pub name: Option<String>,
    /// The last video still has the name from before, and the next new one gets the present one.
    #[serde(default)]
    pub renamed: bool,
    /// It is an episode, and called like one. Then there is no `name`.
    #[serde(default)]
    pub film: Option<InFilm>,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub words_from: WordsFrom,
    /// What the user chose for where to take words from. `None` on projects saved before this field existed.
    #[serde(default)]
    pub asked_words: Option<AskedWords>,
    pub kind: Kind,
    /// What the user tells the translator: who is who, how names are written.
    pub notes: String,
    #[serde(default)]
    pub names: Vec<Name>,
    pub voice: String,
    pub original_voice: OriginalVoice,
    /// Where the dubbed video goes; `None` puts it next to the original.
    #[serde(default)]
    pub output: Option<PathBuf>,
    #[serde(default)]
    pub adds: Adds,
    /// Draws the subtitles into the picture, which then has to be encoded again. Without subtitles it means nothing.
    #[serde(default)]
    pub burn_subtitles: bool,
    /// How they look there.
    #[serde(default)]
    pub look: Look,
    /// The videos that were really written, unlike `output`.
    #[serde(default)]
    pub exports: Vec<Export>,
    /// The large working files were removed to free space.
    #[serde(default)]
    pub trimmed: bool,
    pub lines: Vec<Line>,
    /// Lines the user deleted, in the order of their times. Nothing reads them; they are kept to be brought back.
    #[serde(default)]
    pub removed: Vec<Removed>,
    /// The translation may be read. Projects from before there was a review never wait for one.
    #[serde(default = "yes")]
    pub approved: bool,
    /// The kind of video, names or notes were changed since, and the translator was not told.
    #[serde(default)]
    pub translation_is_old: bool,
    /// The video everything was made from.
    #[serde(default)]
    pub source: Option<Source>,
    /// Runtime-only permission to overwrite the file at `output` if its fingerprint still matches. Never saved to disk.
    #[serde(skip)]
    pub replaces: Option<FileMark>,
    /// Present while an export is running, or after startup recovered an interrupted export.
    #[serde(default)]
    pub pending_export: Option<PendingExport>,
    /// Temporary `speech-bee-<8hex>.part` video files recorded across all write paths to clean up on next start.
    #[serde(default)]
    pub stale_parts: Vec<PathBuf>,
    finished: Vec<Step>,
}

/// Snapshot of export-related fields before an export starts, so cancelling or failing before the rename restores them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BeforeExport {
    pub adds: Adds,
    pub burn_subtitles: bool,
    pub output: Option<PathBuf>,
    pub exported: bool,
}

/// Records an in-flight export so an abrupt app exit can restore settings and offer to resume.
/// Overwrite permission is intentionally excluded: resuming always starts on "Lưu thành tệp mới".
/// Recorded `.part` paths live exclusively in `Project::stale_parts` so dismissing or re-exporting never forgets them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingExport {
    /// Intended final destination path, paired with `part_mark` right before rename to detect crashes between rename and save.
    #[serde(default)]
    pub target: Option<PathBuf>,
    #[serde(default)]
    pub part_mark: Option<FileMark>,
    pub adds: Adds,
    pub burn_subtitles: bool,
    pub before: BeforeExport,
    #[serde(default)]
    pub recovered: bool,
}

/// Tells whether a video file is still the same one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub seconds: f64,
    pub bytes: u64,
    pub modified: std::time::SystemTime,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct Version {
    version: u32,
}

impl Project {
    pub fn new(video: PathBuf, kind: Kind, voice: String) -> Self {
        Self {
            version: VERSION,
            id: uuid::Uuid::new_v4().simple().to_string(),
            video,
            name: None,
            renamed: false,
            film: None,
            language: Language::English,
            words_from: WordsFrom::Listening,
            asked_words: None,
            kind,
            notes: String::new(),
            names: Vec::new(),
            voice,
            original_voice: OriginalVoice::Clear,
            output: None,
            adds: Adds::Both,
            burn_subtitles: false,
            look: Look::default(),
            exports: Vec::new(),
            trimmed: false,
            lines: Vec::new(),
            removed: Vec::new(),
            approved: true,
            translation_is_old: false,
            source: None,
            replaces: None,
            pending_export: None,
            stale_parts: Vec::new(),
            finished: Vec::new(),
        }
    }

    /// Opens a project from the folder that holds all of them.
    pub fn open(projects: &Path, id: &str) -> Result<Self, String> {
        let path = Self::folder(projects, id)?.join(PROJECT_FILE);
        let failed = |e: &dyn std::fmt::Display| format!("Không mở được bản lồng tiếng {}: {e}", path.display());
        let saved = fs::read(&path).map_err(|e| failed(&e))?;
        // The version first: nothing else in a file from another version has to make sense here.
        let Version { version } = serde_json::from_slice(&saved).map_err(|e| failed(&e))?;
        if version != VERSION {
            return Err(failed(&"tệp do phiên bản Speech Bee khác tạo ra."));
        }
        let project: Self = serde_json::from_slice(&saved).map_err(|e| failed(&e))?;
        // The folder may be a copy of another project; saving must not go to that one.
        Ok(Self { id: id.to_owned(), ..project })
    }

    pub fn is_file_of_project(path: &Path) -> bool {
        path.file_name().is_some_and(|name| name == PROJECT_FILE)
    }

    pub fn exists_in(folder: &Path) -> bool {
        folder.join(PROJECT_FILE).exists()
    }

    /// Everything that belongs to a project. The original video and finished ones are elsewhere.
    pub fn folder(projects: &Path, id: &str) -> Result<PathBuf, String> {
        // The id becomes a folder name.
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err("Mã bản lồng tiếng không hợp lệ.".into());
        }
        Ok(projects.join(id))
    }

    /// Either the whole project is saved or the one saved before stays as it was.
    pub fn save(&self, projects: &Path) -> Result<(), String> {
        let folder = projects.join(&self.id);
        let (path, new) = (folder.join(PROJECT_FILE), folder.join(format!("{PROJECT_FILE}.new")));
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(&folder)?;
            let mut file = File::create(&new)?;
            file.write_all(&serde_json::to_vec_pretty(self)?)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&new, &path)
        };
        write().map_err(|e| format!("Không lưu được bản lồng tiếng: {e}"))
    }

    /// Only a step that ran to its end counts; one that was cut off is done again.
    pub fn finish(&mut self, step: Step) {
        if !self.finished.contains(&step) {
            self.finished.push(step);
        }
    }

    /// These steps have to be done again.
    pub fn undo(&mut self, steps: &[Step]) {
        self.finished.retain(|step| !steps.contains(step));
    }

    /// What the app calls it.
    pub fn title(&self) -> String {
        if let Some(film) = &self.film {
            return film.title();
        }
        self.name.clone().unwrap_or_else(|| self.video.file_stem().unwrap_or_default().to_string_lossy().into_owned())
    }

    /// Whether subtitles become part of the picture, which is then encoded again.
    pub fn draws_subtitles(&self) -> bool {
        self.adds.subtitles() && self.burn_subtitles
    }

    /// What the translator is told. Names without letters are left out.
    pub fn told<'a>(kind: Kind, names: &'a [Name], notes: &'a str) -> (Kind, Vec<(&'a str, &'a str)>, &'a str) {
        let names = names.iter().map(|name| (name.name.trim(), name.heard.trim())).filter(|(name, _)| !name.is_empty());
        (kind, names.collect(), notes.trim())
    }

    pub fn voice_of<'a>(&'a self, line: &'a Line) -> &'a str {
        line.voice.as_deref().unwrap_or(&self.voice)
    }

    /// The words source the user chose, inferred for older projects that did not record it.
    pub fn effective_asked_words(&self) -> Option<AskedWords> {
        if let Some(asked) = self.asked_words {
            return Some(asked);
        }
        match self.words_from {
            WordsFrom::Video | WordsFrom::NotInVideo => Some(AskedWords::Video),
            WordsFrom::Listening => {
                if !self.lines.is_empty() && self.lines.iter().all(|line| line.en.is_empty()) {
                    Some(AskedWords::VietnameseFile)
                } else {
                    None
                }
            }
        }
    }

    /// A video was made of it, maybe before some changes. From then on only the user decides what is made anew.
    pub fn has_video(&self) -> bool {
        !self.exports.is_empty()
    }

    pub fn is_finished(&self, step: Step) -> bool {
        self.finished.contains(&step)
    }

    /// The next video gets a name of its own, and an earlier one stays. A place the user chose is kept when the work was
    /// stopped before anything was written there.
    pub fn leave_written_output(&mut self) {
        self.output = self.output.take().filter(|path| !path.exists() && self.exports.iter().all(|export| export.path != *path));
    }

    /// Captures the export state before a run so stopping or failing before the rename restores it cleanly.
    pub fn snapshot_before_export(&self) -> BeforeExport {
        BeforeExport {
            adds: self.adds,
            burn_subtitles: self.burn_subtitles,
            output: self.output.clone(),
            exported: self.is_finished(Step::Write),
        }
    }

    /// Restores the export state captured before a cancelled or failed export, keeping any lines and voices read since.
    pub fn restore_before_export(&mut self, before: &BeforeExport) {
        self.adds = before.adds;
        self.burn_subtitles = before.burn_subtitles;
        self.output = before.output.clone();
        if before.exported {
            self.finish(Step::Write);
        } else {
            self.undo(&[Step::Write]);
        }
        self.replaces = None;
    }

    /// The video is still the file everything was made from.
    pub fn has_same_video(&self) -> bool {
        let video = fs::metadata(&self.video).ok();
        video.zip(self.source.as_ref()).is_some_and(|(file, source)| file.len() == source.bytes && file.modified().is_ok_and(|time| time == source.modified))
    }

    /// Call it only when the video was written to its end.
    pub fn remember_export(&mut self, export: Export) {
        // One that was replaced kept its old name.
        self.renamed &= self.exports.iter().any(|known| known.path == export.path);
        self.exports.retain(|known| known.path != export.path && !is_same_file(&known.path, &export.path));
        self.exports.push(export);
    }

    /// Steps that are not needed keep whether they were finished, for when the user wants the voice after all.
    pub fn needs(&self, step: Step) -> bool {
        self.adds.voice() || !matches!(step, Step::Read | Step::RemoveVoice | Step::Mix)
    }

    pub fn next_step(&self) -> Option<Step> {
        Step::ALL.into_iter().find(|&step| self.needs(step) && !self.finished.contains(&step))
    }

    /// Every step it needs up to `last`, done or not.
    pub fn steps_of_all(&self, last: Step) -> Vec<Step> {
        Step::ALL.into_iter().filter(|&step| self.needs(step) && step <= last).collect()
    }

    /// Everything from the next step up to `last`.
    pub fn steps_until(&self, last: Step) -> Vec<Step> {
        let first = self.next_step().unwrap_or(last);
        Step::ALL.into_iter().filter(|&step| self.needs(step) && first <= step && step <= last).collect()
    }

    /// The translation is finished, and the user has to look at it before it is read.
    pub fn waits_for_review(&self) -> bool {
        !self.approved && self.is_finished(Step::Translate)
    }

    /// Takes over what another episode is called by: its names, and those of its own that it does not have. Lines are
    /// translated again unless the user wrote them. Returns whether anything changed.
    pub fn take_names(&mut self, names: &[Name], notes: &str) -> bool {
        let (names, notes) = with_names((&self.names, &self.notes), (names, notes));
        if names == self.names && notes == self.notes {
            return false;
        }
        (self.names, self.notes) = (names, notes);
        if self.is_finished(Step::Translate) || self.lines.iter().any(|line| !line.vi.is_empty()) {
            self.lines.iter_mut().for_each(Line::forget_translation);
            self.translation_is_old = false;
            self.undo(&[Step::Translate, Step::Read, Step::Mix, Step::Write]);
        }
        true
    }

    /// How far the work may go when it is asked to go up to `last`.
    pub fn last_allowed(&self, last: Step) -> Step {
        if self.approved { last } else { last.min(Step::Translate) }
    }

    pub fn check_approved(&self) -> Result<(), String> {
        if self.approved { Ok(()) } else { Err("Hãy duyệt bản dịch trước khi xuất video.".into()) }
    }

    pub fn approve(&mut self) -> Result<(), String> {
        if !self.waits_for_review() {
            return Err("Video này không có bản dịch nào đang chờ duyệt.".into());
        }
        match self.lines.iter().filter(|line| line.needs_translation()).count() {
            0 => {
                self.approved = true;
                // The user has seen them.
                self.lines.iter_mut().for_each(|line| line.on_screen = None);
            }
            missing => return Err(format!("Còn {missing} câu chờ dịch lại. Hãy dịch lại hoặc tự viết câu tiếng Việt trước khi duyệt.")),
        }
        Ok(())
    }

    /// Before the approval, lines whose original words were corrected are translated when the work goes on.
    pub fn translate_missing(&mut self) {
        if self.waits_for_review() && self.lines.iter().any(Line::needs_translation) {
            self.undo(&[Step::Translate]);
        }
    }
}

/// `own` names and notes with those of another episode, which count more.
pub fn with_names((own, own_notes): (&[Name], &str), (names, notes): (&[Name], &str)) -> (Vec<Name>, String) {
    let others = own.iter().filter(|own| !names.iter().any(|name| name.name.trim() == own.name.trim())).cloned();
    // The same ones in another order would look like a change.
    let all = if names.iter().all(|name| own.contains(name)) { own.to_vec() } else { names.iter().cloned().chain(others).collect() };
    // Both may matter: what is said about this episode alone was written by the user too.
    let notes = match (own_notes.trim(), notes.trim()) {
        (own, new) if own.contains(new) => own_notes.to_owned(),
        ("", new) => new.to_owned(),
        (own, new) => format!("{new}\n{own}"),
    };
    (all, notes)
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
