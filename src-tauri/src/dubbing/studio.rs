//! Takes a project through its steps, going on where it stopped.

use super::{
    check_video::{check, Finished, Sound},
    cover_times::{Area, ScreenText},
    export_place::{check_replace, put_in_place, refuse_no_space, FileMark, Refusal},
    exports::{mark, Export, WRITTEN_SUBTITLES},
    japanese,
    job::Job,
    llama_server::LlamaServer,
    look::Look,
    project::{Adds, Emotion, Language, Project, Source, Step, WordsFrom},
    remembered_answers::Remembered,
    read_lines::{ReadLines, Reader, READINGS, VOICE_TRACK},
    remove_voice::remove_voice,
    screen_correct::{correct, Sounds},
    screen_text::ScreenReader,
    sentences::{sentences, Word},
    sound::{self, Sources},
    subtitles,
    transcribe::{transcribe, ENGLISH, JAPANESE},
    transcribe_chinese::transcribe_chinese,
    tools::{check_ffmpeg, check_models, check_reader},
    translate::translate,
    video_subtitles::words_in_video,
    write_video::{check_copy, check_drawing, draw_sample, long_path, write_video_to, Parts},
};
use crate::{
    app_log,
    ffmpeg::{unique_part_path, Ffmpeg, Video},
    paths::DataRoot,
    pronunciation::Words,
    tts::TtsEngine,
};
use std::{
    fs,
    path::{Component, Path, PathBuf, Prefix},
};
use tauri::async_runtime::block_on;

/// Made once for each project and kept, because every export needs them.
pub const ORIGINAL: &str = "original.wav";
pub const BACKGROUND: &str = "background.wav";
/// The finished sound: what the exported video has as its first sound track.
pub const DUBBED: &str = "dubbed.wav";
/// The subtitles that are part of the picture, where they are and when.
const SCREEN_TEXT: &str = "screen-text.json";
/// A frame of the video.
pub const PICTURE: &str = "picture.jpg";
/// Bytes for each second of video: the two files above, the finished sound, the voice as one track and as single
/// readings, and the voice once more while it is mixed.
const WORKING_BYTES: f64 = 900_000.0;
/// The part of these for the last two.
const MIXING_BYTES: f64 = 360_000.0;
/// The sound for the recogniser. Nothing else is needed when nothing is read.
const LISTENING_BYTES: f64 = 32_000.0;
/// Bytes the Vietnamese sound adds to each second of the finished video.
const ADDED_BYTES: f64 = 30_000.0;

pub struct Studio {
    root: DataRoot,
    /// Holds a folder for each project.
    projects: PathBuf,
    ffmpeg: Ffmpeg,
    translator: LlamaServer,
    /// The app's program file, which also removes voices and reads the picture.
    program: PathBuf,
}

/// The lines have the times of a video of another length.
fn refuse_other_video(project: &Project, seconds: f64) -> Result<(), String> {
    if project.source.as_ref().is_some_and(|known| !project.lines.is_empty() && (known.seconds - seconds).abs() > 1.0) {
        return Err("Video này không dài bằng video đã chép lời. Hãy chọn đúng video gốc, hoặc lồng tiếng nó như một video mới.".into());
    }
    Ok(())
}

impl Studio {
    pub fn new(root: DataRoot, projects: PathBuf, logs: &Path, program: PathBuf) -> Self {
        Self { projects, program, ffmpeg: Ffmpeg::in_root(&root), translator: LlamaServer::new(&root, logs.join("translator.log")), root }
    }

    pub fn probe(&self, video: &Path) -> Result<Video, String> {
        if !long_path(video).is_file() {
            return Err(format!("Không tìm thấy video {}.", video.display()));
        }
        // All work with a video starts here.
        check_ffmpeg(&self.root)?;
        self.ffmpeg.probe(video)
    }

    /// The video of a project, with the sound track in its language.
    fn video(&self, project: &Project) -> Result<Video, String> {
        self.probe(&project.video).map(|video| project.language.choose_track(video))
    }

    /// Looks into a video the user chose and refuses what could not be exported in the end. Leaves a frame of it at `picture`.
    pub fn look_at(&self, video: &Path, picture: &Path) -> Result<Video, String> {
        let video = self.probe(video)?;
        check_copy(&self.ffmpeg, &video, &std::env::temp_dir())?;
        // Nice to have, no more.
        let _ = self.ffmpeg.picture(&video, picture);
        Ok(video)
    }

    /// Shows how subtitles will look, on a frame of the video.
    pub fn draw_sample(&self, video: &Path, look: &Look, seconds: f64, text: &str, out: &Path) -> Result<(), String> {
        draw_sample(&self.ffmpeg, &self.probe(video)?, look, seconds, text, out)
    }

    /// Where a video has subtitles of its own in its picture, if it has any.
    pub fn find_subtitles(&self, video: &Path, language: Language, job: &Job) -> Result<Option<Area>, String> {
        check_reader(&self.root)?;
        let seconds = self.probe(video)?.seconds;
        let out = std::env::temp_dir().join(format!("speech-bee-{}.json", uuid::Uuid::new_v4().simple()));
        let found = self.screen(&out).find(video, seconds, language, job);
        let _ = fs::remove_file(&out);
        found
    }

    /// Fails when the finished video needs subtitles drawn into it, and this computer cannot do that.
    pub fn check_drawing(&self, project: &Project, last: Step, job: &Job) -> Result<(), String> {
        if last < Step::Write || project.is_finished(Step::Write) || !project.draws_subtitles() {
            return Ok(());
        }
        check_drawing(&self.ffmpeg, &self.video(project)?, &std::env::temp_dir(), job).map(|_| ())
    }

    /// Fails when the drives have too little space for what is left to do.
    pub fn check_space(&self, project: &Project, last: Step) -> Result<(), String> {
        check_needs(&self.needed_space(project, last))
    }

    /// Fails when these cannot all be finished one after the other. Nothing is removed in between.
    pub fn check_space_for_all(&self, projects: &[Project]) -> Result<(), String> {
        check_needs(&projects.iter().flat_map(|project| self.needed_space(project, Step::Write)).collect::<Vec<_>>())
    }

    /// Returns `(needed_bytes, free_bytes, refusal)` for exporting `project` into `out_folder`.
    pub fn space_for_export(&self, project: &Project, out_folder: &Path) -> (u64, Option<u64>, Option<Refusal>) {
        const SPARE: u64 = 500_000_000;
        let mut sized = project.clone();
        sized.output = Some(out_folder.join("placeholder.mp4"));
        let needs = self.needed_space(&sized, Step::Write);
        let target_drive = drive(out_folder);
        let needed_on_target = needs
            .iter()
            .filter(|(folder, _)| drive(folder) == target_drive)
            .fold(SPARE, |sum, (_, bytes)| sum.saturating_add(*bytes));
        let free_on_target = out_folder.ancestors().find(|f| f.is_dir()).and_then(|f| fs4::available_space(f).ok());
        // Check every drive needed (working folder and output folder).
        for (folder, _) in &needs {
            let needed = needs
                .iter()
                .filter(|(other, _)| drive(other) == drive(folder))
                .fold(SPARE, |sum, (_, bytes)| sum.saturating_add(*bytes));
            let Some(free) = folder.ancestors().find(|f| f.is_dir()).and_then(|f| fs4::available_space(f).ok()) else {
                continue;
            };
            if free < needed {
                return (needed_on_target, free_on_target, Some(refuse_no_space(needed, free)));
            }
        }
        (needed_on_target, free_on_target, None)
    }

    /// Bytes that are needed in which folder.
    fn needed_space(&self, project: &Project, last: Step) -> Vec<(PathBuf, u64)> {
        let Some(source) = &project.source else { return Vec::new() };
        let folder = self.projects.join(&project.id);
        let mut needs = Vec::new();
        if project.next_step().is_some_and(|next| next < Step::Write) {
            let working = if project.adds.voice() { WORKING_BYTES } else { LISTENING_BYTES };
            let there: u64 = [folder.clone(), folder.join(READINGS)].iter().map(|folder| size_of_files(folder)).sum();
            // The mix is always made anew next to the old one.
            let least = if project.adds.voice() { source.seconds * MIXING_BYTES } else { 0.0 };
            needs.push((folder, ((source.seconds * working) as u64).saturating_sub(there).max(least as u64)));
        }
        let out = project.output.as_deref().and_then(Path::parent).unwrap_or(project.first_folder());
        if last == Step::Write {
            needs.push((out.to_path_buf(), source.bytes + (source.seconds * ADDED_BYTES) as u64));
        }
        needs
    }

    /// Fails when the video is gone, or another one that the lines do not belong to. Changes nothing, unlike `check_source`.
    pub fn check_video(&self, project: &Project) -> Result<(), String> {
        refuse_other_video(project, self.video(project)?.seconds)
    }

    /// Looks whether the video is still the one the project was made from. Its sound is taken out again when the file
    /// changed, and another film is refused.
    pub fn check_source(&self, project: &mut Project) -> Result<(), String> {
        let seconds = self.video(project)?.seconds;
        let file = fs::metadata(long_path(&project.video)).and_then(|file| Ok((file.len(), file.modified()?)));
        let (bytes, modified) = file.map_err(|e| format!("Không đọc được {}: {e}", project.video.display()))?;
        let found = Source { seconds, bytes, modified };
        if project.source.as_ref() == Some(&found) {
            return Ok(());
        }
        refuse_other_video(project, seconds)?;
        if project.source.is_some() {
            for name in [ORIGINAL, BACKGROUND, SCREEN_TEXT] {
                let _ = fs::remove_file(self.projects.join(&project.id).join(name));
            }
            project.undo(&[Step::RemoveVoice, Step::Mix, Step::Write]);
        }
        project.source = Some(found);
        Ok(())
    }

    /// Does what is left up to and including `last`, but reads nothing before the translation is approved. Blocks for a long time, so call it on a thread of its own.
    /// `words` are how the voice is told to read them. `on_saved` gets the project whenever some lines more are done.
    pub fn work(
        &self,
        project: &mut Project,
        last: Step,
        tts: &TtsEngine,
        words: &Words,
        job: &Job,
        on_progress: impl Fn(Step, f64),
        on_saved: impl Fn(&Project),
    ) -> Result<(), String> {
        let worked = self.steps(project, project.last_allowed(last), tts, words, job, on_progress, on_saved);
        // It fills most of the graphics card.
        block_on(self.translator.stop());
        worked
    }

    fn steps(
        &self,
        project: &mut Project,
        last: Step,
        tts: &TtsEngine,
        words: &Words,
        job: &Job,
        on_progress: impl Fn(Step, f64),
        on_saved: impl Fn(&Project),
    ) -> Result<(), String> {
        self.check_source(project)?;
        // Where the video goes is not known yet, and a full drive there must not keep the sound from being made.
        self.check_space(project, if project.output.is_none() { last.min(Step::Mix) } else { last })?;
        while let Some(step) = project.next_step().filter(|&step| step <= last) {
            job.check()?;
            let on_share = |share| on_progress(step, share);
            on_share(0.0);
            let save = |project: &Project| {
                project.save(&self.projects)?;
                on_saved(project);
                Ok(())
            };
            if step == Step::Write && project.adds == Adds::Subtitles && subtitles::cues_for_original(&project.lines, f64::MAX).is_empty() {
                return Err("Không có câu nào có phụ đề, nên video sẽ giống hệt bản gốc. Hãy hiện lại hoặc viết ít nhất một câu.".into());
            }
            match step {
                Step::Listen => self.listen(project, job, on_share)?,
                Step::Translate => block_on(translate(project, &self.translator, job, save, on_share))?,
                Step::Read => {
                    let video = self.video(project)?;
                    let reader = StudioReader { tts, ffmpeg: &self.ffmpeg, job };
                    let folder = self.projects.join(&project.id);
                    let translator = Remembered::new(&self.translator, &folder);
                    let reading = ReadLines { reader: &reader, translator: &translator, words, folder: &folder, job };
                    block_on(reading.run(project, video.seconds, save, on_share))?;
                }
                Step::RemoveVoice => {
                    // Both do not fit onto the graphics card together.
                    block_on(self.translator.stop());
                    let video = self.video(project)?;
                    self.background(project, &video, job, on_share)?;
                }
                Step::Mix => self.mix(project, job, on_share).map(drop)?,
                Step::Write if project.output.is_none() => self
                    .check_space(project, last)
                    .and_then(|()| self.write(project, job, on_share))
                    .map_err(|e| format!("{} đã xong nhưng chưa lưu được video cạnh video gốc. Hãy bấm “Xuất video” để chọn nơi khác. ({e})", if project.adds.voice() { "Giọng Việt" } else { "Phụ đề" }))?,
                Step::Write => self.write(project, job, on_share)?,
            }
            after_step(project, step);
            save(project)?;
        }
        Ok(())
    }

    /// Reads the translation while it waits for the approval, and takes the original voice out of the sound. All of it
    /// is found again by its contents afterwards, so only lines the user changes are read again. `project` is a copy:
    /// the saved one is not touched, and may be changed meanwhile. `on_lines` gets how many lines are done.
    pub fn read_ahead(&self, mut project: Project, tts: &TtsEngine, words: &Words, job: &Job, on_lines: impl Fn(usize)) -> Result<(), String> {
        // Files made from another video would be taken for those of this one.
        if !project.waits_for_review() || !project.adds.voice() || !project.has_same_video() {
            return Ok(());
        }
        self.check_space(&project, Step::Mix)?;
        let video = self.video(&project)?;
        let folder = self.projects.join(&project.id);
        let reader = StudioReader { tts, ffmpeg: &self.ffmpeg, job };
        let translator = Remembered::new(&self.translator, &folder);
        let reading = ReadLines { reader: &reader, translator: &translator, words, folder: &folder, job };
        let lines = project.lines.len();
        let read = block_on(reading.run_ahead(&mut project, video.seconds, |share| on_lines((share * lines as f64).round() as usize)));
        if !job.is_cancelled() {
            // It fills most of the graphics card. Whatever this is cancelled for may need it at once.
            self.rest();
        }
        read?;
        on_lines(lines);
        self.background(&project, &video, job, |_| {}).map(drop)
    }

    /// Gives back the memory of the graphics card.
    pub fn rest(&self) {
        block_on(self.translator.stop());
    }

    /// The original sound for mixing.
    fn original_sound(&self, project: &Project, video: &Video, job: &Job) -> Result<PathBuf, String> {
        let path = self.projects.join(&project.id).join(ORIGINAL);
        if !path.is_file() {
            self.ffmpeg.extract_audio(video, 44_100, 2, &path, job, |_| {})?;
        }
        Ok(path)
    }

    fn background(&self, project: &Project, video: &Video, job: &Job, on_share: impl Fn(f64)) -> Result<PathBuf, String> {
        let path = self.projects.join(&project.id).join(BACKGROUND);
        if !path.is_file() {
            let original = self.original_sound(project, video, job)?;
            remove_voice(&self.program, &self.root, &original, &path, job, on_share)?;
        }
        Ok(path)
    }

    fn mix(&self, project: &Project, job: &Job, on_share: impl Fn(f64)) -> Result<PathBuf, String> {
        let video = self.video(project)?;
        let folder = self.projects.join(&project.id);
        let original = self.original_sound(project, &video, job)?;
        let background = self.background(project, &video, job, |_| {})?;
        // Under another name until it is finished, like everything that takes time.
        let (mixed, dubbed) = (folder.join("mix.wav"), folder.join(DUBBED));
        let sources = Sources { original: &original, voiceless: &background, voice: &folder.join(VOICE_TRACK) };
        sound::mix(&self.ffmpeg, project, &sources, &mixed, job, on_share)?;
        fs::rename(&mixed, &dubbed).map_err(|e| format!("Không ghi được {}: {e}", dubbed.display()))?;
        Ok(dubbed)
    }

    fn write(&self, project: &mut Project, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        let video = self.video(project)?;
        let folder = self.projects.join(&project.id);
        let adds = project.adds;
        let mut dubbed = folder.join(DUBBED);
        if adds.voice() && !dubbed.is_file() {
            dubbed = self.mix(project, job, |_| {})?;
        }
        let cues = match adds {
            Adds::Both => subtitles::cues(&project.lines),
            Adds::Subtitles => subtitles::cues_for_original(&project.lines, video.seconds),
            Adds::Voice => Vec::new(),
        };

        // Keep the original `output` so non-export runs (first creation, queue, films) never persist an unwritten
        // destination path if stopped, failed, or interrupted mid-write.
        let asked_output = project.output.clone();
        // The kind of file always fits the picture, whatever name was asked for.
        let out = asked_output.clone().unwrap_or_else(|| free_name(&project.first_place(adds, video.container.extension()))).with_extension(video.container.extension());
        project.output = Some(out.clone());
        if let Some(film) = project.film.as_ref().filter(|film| out.starts_with(&film.folder)) {
            fs::create_dir_all(&film.folder).map_err(|e| format!("Không tạo được thư mục {}: {e}", film.folder.display()))?;
        }
        let text = subtitles::to_srt(&cues);
        let new_subtitles = folder.join("subtitles.new.srt");
        fs::write(&new_subtitles, &text).map_err(|e| format!("Không ghi được {}: {e}", new_subtitles.display()))?;
        // ffmpeg does not open an empty one.
        let subtitles = Some(&*new_subtitles).filter(|_| !cues.is_empty());
        let cover = project.look.cover.filter(|_| project.burn_subtitles && !cues.is_empty());
        /// Part of the time, when the subtitles of the original still have to be read. They say when to cover them.
        const READING: f64 = 0.4;
        let mut read = 0.0;
        let covered = match cover.filter(|cover| cover.timed) {
            Some(cover) => {
                let text = match ScreenText::open(&folder.join(SCREEN_TEXT), project.language) {
                    Some(text) if !text.is_doubtful() => Some(text),
                    earlier => {
                        read = READING;
                        self.screen_text(&video, project.language, &folder, job, |share| on_share(READING * share))?.or(earlier)
                    }
                };
                Some(text.and_then(|text| text.times_for(&cover, video.seconds)))
            }
            None => None,
        };
        let on_share = |share: f64| on_share(read + (1.0 - read) * share);
        let always_covered = covered == Some(None);
        let covered = covered.flatten();
        let parts = Parts { covered: covered.as_deref(), video: &video, sound: adds.voice().then_some(&*dubbed), subtitles, burn: project.burn_subtitles, look: project.look, folder: &folder };
        // Encoding the picture takes much longer than looking at it.
        let writing = if project.draws_subtitles() { 0.95 } else { 0.3 };
        // Pick a fresh short `speech-bee-<8hex>.part` path and record it in `stale_parts` BEFORE ffmpeg runs so
        // no user `.part` file is touched, long video filenames stay under 255 chars, and abrupt exits clean it up.
        let part = unique_part_path(&out);
        if !project.stale_parts.contains(&part) {
            project.stale_parts.push(part.clone());
        }
        if let Some(pending) = &mut project.pending_export {
            pending.target = Some(out.clone());
            pending.part_mark = None;
            pending.recovered = false;
            project.save(&self.projects)?;
        } else {
            let mut record = project.clone();
            record.output = asked_output.clone();
            record.save(&self.projects)?;
        }
        let replaces = project.replaces.clone();
        let check_project = project.clone();
        let projects_dir = self.projects.clone();
        let mut mark_project = project.clone();
        let written = write_video_to(&self.ffmpeg, &parts, None, &out, &part, job, |share| on_share(writing * share), |part_file| {
            // Save the fingerprint of the finished `.part` right before rename so even a crash between rename and the
            // immediate post-rename save can still recognize the placed video on restart.
            if let Some(pending) = &mut mark_project.pending_export {
                pending.target = Some(out.clone());
                pending.part_mark = FileMark::of(part_file).ok();
                let _ = mark_project.save(&projects_dir);
            }
            put_in_place(part_file, &out, adds, replaces.as_ref(), Some(job), || match &replaces {
                Some(seen) => check_replace(&self.projects, &check_project, &video, Some((&out, seen))).map(|_| ()),
                None => Ok(()),
            })
        });
        let _ = fs::remove_file(&new_subtitles);
        let out = match written {
            Ok(out) => out,
            Err(e) => {
                project.output = asked_output.clone();
                forget_removed_part(&mut project.stale_parts, &part);
                if project.pending_export.is_none() {
                    let mut record = project.clone();
                    record.output = asked_output;
                    let _ = record.save(&self.projects);
                }
                return Err(e);
            }
        };
        // Milestone reached: record in Job, persist Export + finished Write + clear pending_export IMMEDIATELY
        // before sidecar `.srt` and post-write video self-check so an abrupt exit during check never loses this export.
        job.mark_placed(out.clone());
        project.output = Some(out.clone());
        project.replaces = None;
        project.pending_export = None;
        project.stale_parts.retain(|p| p != &part);
        if let Ok(mut export) = Export::of(&out, None).map(|e| e.with_adds(adds)) {
            export.always_covered = always_covered;
            project.remember_export(export);
        }
        project.finish(Step::Write);
        project.save(&self.projects)?;

        let known = folder.join(WRITTEN_SUBTITLES);
        // Some players would show a file beside the video on top of what is drawn into it.
        let subtitles = if cues.is_empty() || project.burn_subtitles {
            remove_subtitles_beside(&known, &out);
            None
        } else {
            match put_subtitles_beside(&known, &text, &out) {
                Ok(path) => Some(path),
                Err(e) => {
                    app_log::note("subtitles", &e);
                    job.note_warning("Video đã được lưu nhưng không ghi được tệp phụ đề .srt đi kèm.");
                    None
                }
            }
        };
        if let Some(export) = project.exports.last_mut().filter(|e| e.path == out) {
            export.subtitles = subtitles;
        }
        // Persist the sidecar subtitle path before the slower post-write check so an abrupt exit during check still tracks `.srt`.
        if let Err(e) = project.save(&self.projects) {
            app_log::note("save", &e);
        }
        if let Some(export) = project.exports.last_mut().filter(|e| e.path == out) {
            let voice = folder.join(VOICE_TRACK);
            let sound = adds.voice().then_some(Sound { whole: &dubbed, voice: &voice, lines: &project.lines });
            let drawn = if project.burn_subtitles { &*cues } else { &[] };
            let finished = Finished { original: &video, path: &out, sound, drawn, cover, folder: &folder };
            // The video is there, whatever becomes of looking at it.
            let problems = check(&self.ffmpeg, &finished, job, |share| on_share(writing + (1.0 - writing) * share));
            if let Some(e) = problems.as_ref().err().filter(|_| !job.is_cancelled()) {
                app_log::note("check", e);
            }
            export.problems = problems.ok();
        }
        Ok(())
    }

    fn screen<'a>(&'a self, out: &'a Path) -> ScreenReader<'a> {
        ScreenReader { program: &self.program, root: &self.root, ffmpeg: &self.ffmpeg, out }
    }

    /// Reads the subtitles in the picture. `None` when that is not possible. Fails only when the job is cancelled.
    fn screen_text(&self, video: &Video, language: Language, folder: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Option<ScreenText>, String> {
        let found = check_reader(&self.root).and_then(|()| self.screen(&folder.join(SCREEN_TEXT)).read(&video.path, video.seconds, language, job, on_share));
        job.check()?;
        Ok(found.map_err(|e| app_log::note("screen", &e)).ok())
    }

    /// Subtitles in the picture are a help and no more: without them there is still what was heard. Fails only when the job
    /// is cancelled.
    fn corrected_by_picture(&self, words: Vec<Word>, video: &Video, folder: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Word>, String> {
        let Some(text) = self.screen_text(video, Language::Chinese, folder, job, on_share)? else { return Ok(words) };
        let sounds = Sounds::load(&self.root.path().join("models").join("align").join("zh").join("lexicon.txt"));
        Ok(match sounds {
            Ok(sounds) => correct(words, &text.shown, &sounds),
            Err(e) => {
                app_log::note("screen", &e);
                words
            }
        })
    }

    fn listen(&self, project: &mut Project, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
        check_models(&self.root, project.language, project.words_from == WordsFrom::Video)?;
        /// Taking the sound out of the video is quick compared with listening to it.
        const EXTRACTING: f64 = 0.1;
        let video = self.video(project)?;
        let folder = self.projects.join(&project.id);
        fs::create_dir_all(&folder).map_err(|e| format!("Không tạo được thư mục {}: {e}", folder.display()))?;
        if project.words_from == WordsFrom::Video {
            let out = folder.join(SCREEN_TEXT);
            if let Some(lines) = words_in_video(&self.screen(&out), &video.path, video.seconds, project.language, &folder, job, &on_share)? {
                project.lines = lines;
                return Ok(());
            }
            // Overnight nobody is there to choose again, and the words are what matters.
            project.words_from = WordsFrom::NotInVideo;
        }
        let wav = folder.join("speech.wav");
        self.ffmpeg.extract_audio(&video, 16_000, 1, &wav, job, |share| on_share(EXTRACTING * share))?;
        /// The rest is for reading the picture.
        const HEARING_CHINESE: f64 = 0.6;
        let words = match project.language {
            Language::English => transcribe(&self.root, &wav, &ENGLISH, job, |share| on_share(EXTRACTING + (1.0 - EXTRACTING) * share)),
            Language::Japanese => transcribe(&self.root, &wav, &JAPANESE, job, |share| on_share(EXTRACTING + (1.0 - EXTRACTING) * share)),
            Language::Chinese => transcribe_chinese(&self.root, &wav, &project.names, job, |share| on_share(EXTRACTING + HEARING_CHINESE * share)),
        };
        let _ = fs::remove_file(&wav);
        let mut words = words?;
        if project.language == Language::Chinese && !words.is_empty() {
            const HEARD: f64 = EXTRACTING + HEARING_CHINESE;
            words = self.corrected_by_picture(words, &video, &folder, job, |share| on_share(HEARD + (1.0 - HEARD) * share))?;
        }
        project.lines = sentences(&words);
        if project.language == Language::Japanese {
            // Its recogniser writes down coughs and cries too.
            for line in project.lines.iter_mut().filter(|line| japanese::is_only_sounds(&line.en)) {
                (line.skip, line.only_sounds) = (true, true);
            }
        }
        if project.approved {
            // Nobody will be asked.
            project.lines.iter_mut().for_each(|line| line.on_screen = None);
        }
        if project.lines.is_empty() {
            return Err(format!("Không nghe thấy lời nói {} trong video này. Hãy xem lại tiếng gốc đã chọn.", project.language.label()));
        }
        Ok(())
    }
}

/// Drops `part` from `stale_parts` only when it is confirmed absent inside an existing parent folder.
/// Keeps locked files and paths whose parent folder disappeared (e.g. unplugged USB or offline network share).
fn forget_removed_part(stale_parts: &mut Vec<PathBuf>, part: &Path) {
    let absent_in_existing_dir = match fs::symlink_metadata(long_path(part)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => part.parent().is_some_and(|dir| long_path(dir).is_dir()),
        _ => false,
    };
    if absent_in_existing_dir {
        stale_parts.retain(|p| p != part);
    }
}

/// Remembers that a step ran to its end, and what follows from that.
pub fn after_step(project: &mut Project, step: Step) {
    project.finish(step);
    if step == Step::Mix {
        if project.trimmed {
            // The sound that was removed is back, and it is the one in the exported video. Changes undo the export themselves.
            project.trimmed = false;
        } else {
            // Whatever was exported before has another sound.
            project.undo(&[Step::Write]);
        }
    }
}

/// After trimming, the steps that made the missing files have to run again under their own names: only `RemoveVoice`
/// makes room on the graphics card first. The export still counts, because nothing about the video changed.
/// Returns whether it turned out that nothing is missing.
pub fn undo_missing(folder: &Path, project: &mut Project) -> bool {
    if !project.trimmed {
        return false;
    }
    let is_missing = |name: &str| !folder.join(name).is_file();
    let mut anything = false;
    for (name, steps) in [(VOICE_TRACK, &[Step::Read, Step::Mix][..]), (BACKGROUND, &[Step::RemoveVoice, Step::Mix]), (DUBBED, &[Step::Mix])] {
        if is_missing(name) {
            project.undo(steps);
            anything = true;
        }
    }
    project.trimmed = anything;
    !anything
}

/// Next to the original.
/// What to call the next video when the last one was called `earlier`: `film (vietsub).mp4` after `film (tiếng Việt).mp4`,
/// so that one kind does not replace another. Names the user made up stay.
pub fn name_for(earlier: &Path, adds: Adds) -> PathBuf {
    let stem = earlier.file_stem().unwrap_or_default().to_string_lossy();
    let base = [Adds::Both, Adds::Subtitles, Adds::Voice].into_iter().filter(|&other| other != adds).find_map(|other| {
        let (base, number) = stem.strip_suffix(')')?.rsplit_once(&format!(" ({}", other.label()))?;
        (number.is_empty() || number.strip_prefix(' ')?.parse::<u32>().is_ok()).then_some(base)
    });
    match base {
        Some(base) => earlier.with_file_name(format!("{base} ({}).{}", adds.label(), earlier.extension().unwrap_or_default().to_string_lossy())),
        None => earlier.to_owned(),
    }
}

/// The same name, or with a number when something is there already: `film (tiếng Việt 2).mp4`.
pub fn free_name(wanted: &Path) -> PathBuf {
    let stem = wanted.file_stem().unwrap_or_default().to_string_lossy();
    let extension = wanted.extension().unwrap_or_default().to_string_lossy();
    // Names the user made up may not end in brackets.
    let (stem, end) = stem.strip_suffix(')').map_or((&*stem, ""), |stem| (stem, ")"));
    let numbered = (2..).map(|i| wanted.with_file_name(format!("{stem} {i}{end}.{extension}")));
    std::iter::once(wanted.to_owned()).chain(numbered).find(|path| fs::symlink_metadata(long_path(path)).is_err()).unwrap_or_default()
}

/// Names under which players look for the subtitles of a video.
fn subtitle_names(video: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    let names = ["srt".to_owned(), "vi.srt".into()].into_iter().chain((2..100).map(|i| format!("vi.{i}.srt")));
    names.map(|name| video.with_extension(name))
}

/// Whether this project wrote the file, and nobody changed it since. `known` are the marks of all it ever wrote.
fn is_ours(path: &Path, known: &str) -> bool {
    fs::read(long_path(path)).is_ok_and(|there| known.contains(&mark(&there)))
}

/// Writes the subtitles next to the video too, for players that do not show the ones inside it. `written` remembers what
/// this project ever put anywhere. A file with other contents belongs to the user, or was corrected by them, and stays.
fn put_subtitles_beside(written: &Path, text: &str, video: &Path) -> Result<PathBuf, String> {
    let known = fs::read_to_string(written).unwrap_or_default();
    let beside = subtitle_names(video).find(|path| fs::symlink_metadata(long_path(path)).is_err() || is_ours(path, &known)).ok_or("Có quá nhiều tệp phụ đề cạnh video này.")?;
    let unwritable = |path: &Path, e: std::io::Error| format!("Không ghi được {}: {e}", path.display());
    let new = mark(text.as_bytes());
    if !known.contains(&new) {
        fs::write(written, format!("{known}{new}\n")).map_err(|e| unwritable(written, e))?;
    }
    fs::write(long_path(&beside), text).map_err(|e| unwritable(&beside, e))?;
    Ok(beside)
}

/// The video that was there under this name had subtitles of its own, and players would show them with the new one.
fn remove_subtitles_beside(written: &Path, video: &Path) {
    let known = fs::read_to_string(written).unwrap_or_default();
    for path in subtitle_names(video).filter(|path| is_ours(path, &known)) {
        let _ = fs::remove_file(long_path(&path));
    }
}

fn check_needs(needs: &[(PathBuf, u64)]) -> Result<(), String> {
    check_space(&needs.iter().map(|(folder, bytes)| (folder.as_path(), *bytes)).collect::<Vec<_>>())
}

/// Fails when a drive has less space than all folders on it need together.
fn check_space(needs: &[(&Path, u64)]) -> Result<(), String> {
    const GB: f64 = 1e9;
    /// What Windows and other programs should keep.
    const SPARE: u64 = 500_000_000;
    for (folder, _) in needs {
        let needed = needs.iter().filter(|(other, _)| drive(other) == drive(folder)).fold(SPARE, |sum, (_, bytes)| sum.saturating_add(*bytes));
        // The folder itself may not have been made yet. A drive that does not tell is not a reason to stop.
        let Some(free) = folder.ancestors().find(|f| f.is_dir()).and_then(|f| fs4::available_space(f).ok()) else { continue };
        if free < needed {
            let (needed, free) = (needed as f64 / GB, free as f64 / GB);
            return Err(format!("Ổ đĩa chứa {} không đủ chỗ: cần khoảng {needed:.1} GB, chỉ còn {free:.1} GB.", folder.display()));
        }
    }
    Ok(())
}

/// The letter of the drive, however the path is written. Other systems have one tree for all drives.
fn drive(path: &Path) -> Option<u8> {
    match path.components().next()? {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => Some(letter.to_ascii_uppercase()),
            _ => None,
        },
        _ => None,
    }
}

fn size_of_files(folder: &Path) -> u64 {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    files.filter_map(|entry| entry.metadata().ok()).filter(|file| file.is_file()).map(|file| file.len()).sum()
}

/// The app's own speech engine.
struct StudioReader<'a> {
    tts: &'a TtsEngine,
    ffmpeg: &'a Ffmpeg,
    job: &'a Job,
}

impl Reader for StudioReader<'_> {
    async fn read(&self, text: &str, voice: &str, emotion: Emotion) -> Result<Vec<u8>, String> {
        self.tts.read_steadily(text, voice, emotion.for_engine()).await
    }

    fn speed_up(&self, from: &Path, to: &Path, speed: f64) -> Result<(), String> {
        self.ffmpeg.speed_up(from, to, speed, self.job)
    }
}

#[cfg(test)]
#[path = "studio_tests.rs"]
mod tests;
