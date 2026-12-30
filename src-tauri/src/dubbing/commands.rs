//! Commands of the dubbing screen.

use super::{
    edit::{LineChange, Settings, TextSwap},
    export_place::{build_plan, check_free_to_replace_with_cancel, check_replace, latest_export_intact, resolve_new, ExportChoice, ExportPlan, FileMark, Place},
    film::InFilm,
    exports::{accept_video, to_recycle_bin, Deleted, FinishedVideos},
    job::Job,
    library::{Library, Summary},
    line_edit::LineEdit,
    look::Look,
    queue_commands::leave_queue,
    queue_worker::{tell, Queue},
    run::{call_the_user, rest_later, work, DubbingProgress, Run},
    project::{Adds, BeforeExport, Emotion, Language, PendingExport, Project, Step},
    read_lines::reads_other_words,
    redo::{self, Given, Redo},
    remake::last_video,
    subtitle_file::{is_vietnamese_file, SubtitleFile},
    subtitles::{cues_for_preview, Cue},
    tools::check_models,
    studio::{Studio, DUBBED, PICTURE},
    write_video::long_path,
};
use crate::{
    activity::Activity,
    paths::DataRoot,
    commands::{blocking, explore, keep_clip, new_cache_file, words_now, Clip},
    saved::Store,
    tts::TtsEngine,
};
use serde::Serialize;
use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::SystemTime,
};
use tauri::{
    async_runtime::block_on,
    ipc::Channel,
    AppHandle, Manager, State,
};

/// A project as the screen shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dubbing {
    #[serde(flatten)]
    project: Project,
    next_step: Option<Step>,
    /// The translation is finished and has to be approved before it is read.
    waits_for_review: bool,
    title: String,
    /// The video was written, and nothing was changed since.
    exported: bool,
    video_found: bool,
    /// The finished sound, also while lines were changed after it was made.
    sound: Option<Sound>,
    /// A frame of the video.
    picture: Option<PathBuf>,
    /// Size of the exported video. `None` before the export and when the file is gone.
    output_bytes: Option<u64>,
    /// The newest finished video that is still there. `output` may already name the next one.
    last_video: Option<PathBuf>,
    /// Some lines were read before the user changed how their words are read.
    outdated_words: bool,
    /// Subtitle cues shown in the preview player, derived from the current project.
    cues: Vec<Cue>,
}

#[derive(Serialize)]
struct Sound {
    path: PathBuf,
    /// Another number whenever the file is another one, because the window remembers files by their name.
    version: u128,
}

/// What the screen shows of a video before it is dubbed.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoLook {
    seconds: f64,
    bytes: u64,
    picture: Option<PathBuf>,
    is_hdr: bool,
}

pub fn shown(app: &AppHandle, project: Project) -> Dubbing {
    let video_found = long_path(&project.video).is_file();
    if video_found {
        // Lets the window play this one file.
        let _ = app.asset_protocol_scope().allow_file(&project.video);
    }
    let folder = app.state::<Library>().projects.join(&project.id);
    let picture = Some(folder.join(PICTURE)).filter(|path| path.is_file());
    if let Some(picture) = &picture {
        let _ = app.asset_protocol_scope().allow_file(picture);
    }
    let path = folder.join(DUBBED);
    let modified = fs::metadata(&path).and_then(|file| file.modified()).ok();
    let sound = modified.map(|time| {
        let _ = app.asset_protocol_scope().allow_file(&path);
        Sound { path, version: time.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis() }
    });
    let output = project.output.as_ref().and_then(|path| fs::metadata(long_path(path)).ok());
    let output_bytes = output.filter(|file| file.is_file()).map(|file| file.len());
    let outdated_words = reads_other_words(&folder, &project, &app.state::<Store>().words());
    let cues = cues_for_preview(&project);
    Dubbing {
        title: project.title(),
        next_step: project.next_step(),
        waits_for_review: project.waits_for_review(),
        exported: project.is_finished(Step::Write),
        video_found,
        sound,
        picture,
        output_bytes,
        last_video: last_video(&project).map(Into::into),
        outdated_words,
        cues,
        project,
    }
}

#[tauri::command]
pub async fn list_dubbings(app: AppHandle) -> Result<Vec<Summary>, String> {
    blocking(move || {
        let list = app.state::<Library>().list();
        for picture in list.iter().filter_map(|summary| summary.picture.as_ref()) {
            let _ = app.asset_protocol_scope().allow_file(picture);
        }
        Ok(list)
    })
    .await
}

/// Checks a video the user chose and shows what is in it.
#[tauri::command]
pub async fn look_at_video(app: AppHandle, video: PathBuf) -> Result<VideoLook, String> {
    blocking(move || {
        let picture = new_cache_file(&app)?.with_extension("jpg");
        let look = app.state::<Studio>().look_at(&video, &picture)?;
        for file in [&video, &picture] {
            let _ = app.asset_protocol_scope().allow_file(file);
        }
        let bytes = fs::metadata(&video).map(|file| file.len()).unwrap_or(0);
        Ok(VideoLook { seconds: look.seconds, bytes, is_hdr: look.is_hdr, picture: Some(picture).filter(|path| path.is_file()) })
    })
    .await
}

/// Checks the video and makes a project for it. Nothing is done yet. With `stop_for_review` the work will stop after the
/// translation, until `approve_dubbing`.
#[tauri::command]
pub async fn create_dubbing(app: AppHandle, video: PathBuf, name: Option<String>, language: Language, settings: Settings, stop_for_review: bool, subtitles: Option<SubtitleFile>) -> Result<Dubbing, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language, subtitles.as_ref().is_some_and(|file| file.in_video))?;
        make_project(&app, video, Called::Name(name.as_deref()), language, settings, stop_for_review, subtitles).map(|project| shown(&app, project))
    })
    .await
}

/// How a new dubbing is called.
pub enum Called<'a> {
    /// Without one it is called like the video.
    Name(Option<&'a str>),
    /// Checked before.
    Episode(InFilm),
}

/// Builds a new project with its initial identity, language, words source, and review state.
fn new_project(
    video: PathBuf,
    called: Called,
    language: Language,
    settings: &Settings,
    stop_for_review: bool,
    subtitles: Option<&SubtitleFile>,
) -> Result<Project, String> {
    let mut project = Project::new(video, settings.kind, settings.voice.clone());
    match called {
        Called::Name(name) => project.name = project.name_from(name.unwrap_or_default())?,
        Called::Episode(film) => project.film = Some(film),
    }
    project.language = language;
    project.words_from = redo::words_from(subtitles);
    project.asked_words = Some(redo::asked_words(subtitles));
    project.approved = !stop_for_review;
    Ok(project)
}

/// Leaves nothing behind when the video cannot be dubbed.
pub fn make_project(app: &AppHandle, video: PathBuf, called: Called, language: Language, settings: Settings, stop_for_review: bool, subtitles: Option<SubtitleFile>) -> Result<Project, String> {
    let (studio, projects) = (app.state::<Studio>(), &app.state::<Library>().projects);
    let mut project = new_project(video, called, language, &settings, stop_for_review, subtitles.as_ref())?;
    let folder = Project::folder(projects, &project.id)?;
    fs::create_dir_all(&folder).map_err(|e| format!("Không tạo được thư mục {}: {e}", folder.display()))?;
    let made = studio.look_at(&project.video, &folder.join(PICTURE)).and_then(|_| {
        project.change_settings(settings, false);
        studio.check_drawing(&project, Step::Write, &Job::default())?;
        // Tells how long it is, before any work.
        studio.check_source(&mut project)?;
        if let Some(given) = Given::find(subtitles.as_ref(), &project, language)? {
            given.put_into(&mut project);
        }
        project.save(projects)
    });
    if made.is_err() {
        let _ = fs::remove_dir_all(&folder);
    }
    made.map(|()| project)
}

#[tauri::command]
pub async fn open_dubbing(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || Project::open(&app.state::<Library>().projects, &id).map(|project| shown(&app, project))).await
}

#[tauri::command]
pub async fn change_dubbing_lines(app: AppHandle, id: String, changes: Vec<LineChange>) -> Result<Dubbing, String> {
    blocking(move || app.state::<Library>().change(&id, |p| p.change_lines(changes)).map(|project| shown(&app, project))).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swapped {
    dubbing: Dubbing,
    skipped: Vec<usize>,
}

#[tauri::command]
pub async fn swap_dubbing_texts(app: AppHandle, id: String, swaps: Vec<TextSwap>) -> Result<Swapped, String> {
    blocking(move || {
        let mut skipped = Vec::new();
        let project = app.state::<Library>().change(&id, |p| {
            skipped = p.swap_texts(swaps);
            Ok(())
        })?;
        Ok(Swapped { dubbing: shown(&app, project), skipped })
    })
    .await
}

/// Cuts, joins or moves lines. All lines after it get other numbers.
#[tauri::command]
pub async fn edit_dubbing_line(app: AppHandle, id: String, edit: LineEdit) -> Result<Dubbing, String> {
    blocking(move || app.state::<Library>().change(&id, |p| p.edit_line(edit)).map(|project| shown(&app, project))).await
}

#[tauri::command]
pub async fn change_dubbing_settings(app: AppHandle, id: String, settings: Settings) -> Result<Dubbing, String> {
    let change = move |p: &mut Project| {
        p.change_settings(settings, false);
        Ok(())
    };
    blocking(move || app.state::<Library>().change(&id, change).map(|project| shown(&app, project))).await
}

/// Takes over other options and forgets what they make necessary again; the next run or `export_dubbing` does the rest.
/// Whatever would keep the video from being made is found out before anything is lost.
#[tauri::command]
pub async fn redo_dubbing(app: AppHandle, id: String, settings: Settings, redo: Redo, stop_for_review: bool) -> Result<Dubbing, String> {
    blocking(move || {
        let (library, studio) = (app.state::<Library>(), app.state::<Studio>());
        let given = |project: &Project| match &redo {
            Redo::Words { language, subtitles } => Given::find(subtitles.as_ref(), project, *language),
            _ => Ok(None),
        };
        let apply = |project: &mut Project| {
            let given = given(project)?;
            project.pending_export = None;
            redo.apply(project, settings.clone(), stop_for_review, given)
        };
        let mut trial = Project::open(&library.projects, &id)?;
        if let Redo::Words { language, subtitles } = &redo {
            check_models(&app.state::<DataRoot>(), *language, subtitles.as_ref().is_some_and(|file| file.in_video))?;
        }
        apply(&mut trial)?;
        redo::check(&studio, &trial, &Job::default())?;
        let project = if redo.needs_new_sounds() { library.start_over(&id, apply)? } else { library.change(&id, apply)? };
        Ok(shown(&app, project))
    })
    .await
}

/// The translation may be read from now on. Refused while lines wait for a new translation.
#[tauri::command]
pub async fn approve_dubbing(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || {
        let project = app.state::<Library>().change(&id, Project::approve)?;
        // It goes on with this one, if it is there.
        app.state::<Queue>().look();
        Ok(shown(&app, project))
    })
    .await
}

/// Makes the next run read the lines again whose words are read differently now. The others and the exported video stay.
#[tauri::command]
pub async fn read_dubbing_again(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || app.state::<Library>().change(&id, Project::read_again).map(|project| shown(&app, project))).await
}

/// For a video that was moved or renamed.
#[tauri::command]
pub async fn move_dubbing_video(app: AppHandle, id: String, video: PathBuf) -> Result<Dubbing, String> {
    blocking(move || {
        let project = app.state::<Library>().change_files(&id, |p| {
            p.video = video;
            app.state::<Studio>().check_source(p)
        })?;
        Ok(shown(&app, project))
    })
    .await
}

#[tauri::command]
pub async fn delete_dubbing(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        app.state::<Library>().delete(&id)?;
        // The dubbing is gone either way. A place that leads nowhere is not shown.
        let _ = leave_queue(&app, &id);
        Ok(())
    })
    .await
}

/// Forgets what the app found when it looked into the newest finished video.
#[tauri::command]
pub async fn accept_dubbed_video(app: AppHandle, id: String) -> Result<Dubbing, String> {
    let accept = |p: &mut Project| {
        accept_video(p);
        Ok(())
    };
    blocking(move || {
        let project = app.state::<Library>().change(&id, accept)?;
        // It stands out in the queue too.
        tell(&app);
        Ok(shown(&app, project))
    })
    .await
}

#[tauri::command]
pub async fn rename_dubbing(app: AppHandle, id: String, name: String) -> Result<Dubbing, String> {
    let change = move |p: &mut Project| {
        if p.film.is_some() {
            return Err("Đây là một tập phim. Hãy đổi tên phim hoặc đổi số tập.".into());
        }
        let name = p.name_from(&name)?;
        p.rename(name);
        Ok(())
    };
    blocking(move || app.state::<Library>().change(&id, change).map(|project| shown(&app, project))).await
}

#[tauri::command]
pub async fn finished_videos(app: AppHandle, id: String) -> Result<FinishedVideos, String> {
    blocking(move || app.state::<Library>().videos(&id)).await
}

/// Moves the finished videos to the recycle bin as well.
#[tauri::command]
pub async fn delete_dubbing_and_videos(app: AppHandle, id: String) -> Result<Deleted, String> {
    blocking(move || {
        let result = app.state::<Library>().delete_with_videos(&id, to_recycle_bin)?;
        if result.deleted {
            let _ = leave_queue(&app, &id);
        }
        Ok(result)
    })
    .await
}

/// Returns the freed bytes.
#[tauri::command]
pub async fn trim_dubbing(app: AppHandle, id: String) -> Result<u64, String> {
    blocking(move || app.state::<Library>().trim(&id)).await
}

/// Makes the Vietnamese sound if there is to be one, and with `write` also the video, next to the original under a name that is still free.
/// Before the translation is approved it only goes up to that. Returns `None` when cancelled.
#[tauri::command]
pub async fn run_dubbing(
    app: AppHandle,
    activity: State<'_, Activity>,
    library: State<'_, Library>,
    id: String,
    write: bool,
    on_progress: Channel<DubbingProgress>,
) -> Result<Option<Dubbing>, String> {
    // Before any waiting, so that it can be cancelled from the start.
    let Some(running) = library.begin(&id).await? else { return Ok(None) };
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else { return Ok(None) };
    blocking(move || {
        let last = if write { Step::Write } else { Step::Mix };
        let prepare = |project: &mut Project| {
            if write && project.approved && !project.is_finished(Step::Write) {
                project.leave_written_output();
            }
        };
        work_and_show(&app, Run { id: &id, last, counts_all: false, job: &job, before_writing: None }, &on_progress, prepare)
    })
    .await
}

/// How many lines were read before the approval.
#[derive(Clone, Serialize)]
pub struct ReadAhead {
    done: usize,
    total: usize,
}

/// Reads a translation that waits for the approval, until something else has to be done. Asked again after a change, it
/// starts over and finds what it read before. Returns whether it came to the end.
#[tauri::command]
pub async fn read_dubbing_ahead(app: AppHandle, id: String, on_progress: Channel<ReadAhead>) -> Result<bool, String> {
    blocking(move || {
        let library = app.state::<Library>();
        // Let go of in the opposite order: who waits for the place may replace the engine right after.
        let running = library.begin_ahead(&id)?;
        let activity = app.state::<Activity>();
        let Ok(_busy) = block_on(running.job.unless_cancelled(async { Ok(activity.begin().await) })) else { return Ok(false) };
        let project = Project::open(&library.projects, &id)?;
        let total = project.lines.len();
        let words = app.state::<Store>().words();
        let read = app.state::<Studio>().read_ahead(project, &app.state::<TtsEngine>(), &words, &running.job, |done| {
            let _ = on_progress.send(ReadAhead { done, total });
        });
        if running.job.is_cancelled() {
            rest_later(&app);
            return Ok(false);
        }
        read.map(|()| true)
    })
    .await
}

/// Read-only inspection of where a video will be exported, whether overwriting the last video is safe,
/// how many lines must be read, and how much disk space is needed.
#[tauri::command]
pub async fn export_plan(
    app: AppHandle,
    id: String,
    adds: Adds,
    burn_subtitles: bool,
    place: Option<Place>,
) -> Result<ExportPlan, String> {
    blocking(move || {
        let projects = &app.state::<Library>().projects;
        let project = Project::open(projects, &id)?;
        project.check_approved()?;
        let studio = app.state::<Studio>();
        let video = studio.probe(&project.video)?;
        let words = app.state::<Store>().words();
        Ok(build_plan(&studio, projects, &project, &video, &words, adds, burn_subtitles, place.as_ref()))
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub dubbing: Dubbing,
    pub replaced: bool,
    pub after_stop: bool,
    /// True when stopped before the file was placed; `old_intact` then reflects a live FileMark check on disk.
    pub stopped: bool,
    pub old_intact: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Pure pre-queue check shared by `export_dubbing` and integration tests.
/// Stops promptly if `job` is cancelled while checking whether an existing file is in use.
pub(crate) fn precheck_export(
    projects: &std::path::Path,
    studio: &Studio,
    id: &str,
    choice: &ExportChoice,
    job: &Job,
) -> Result<(PathBuf, Option<FileMark>, bool), String> {
    let project = Project::open(projects, id)?;
    project.check_approved()?;
    let video = studio.probe(&project.video)?;
    let mut trial = project.clone();
    trial.change_result(choice.adds, choice.burn_subtitles);
    let (out, replaces, replaced) = match &choice.place {
        Place::New { at } => (resolve_new(&trial, &video, at.as_ref()).map_err(|r| r.message)?.0, None, false),
        Place::Replace { path, seen } => {
            let verified = check_replace(projects, &trial, &video, Some((path, seen))).map_err(|r| r.message)?;
            check_free_to_replace_with_cancel(&verified, std::time::Duration::from_secs(1), Some(job))
                .map_err(|r| r.message)?;
            if job.is_cancelled() {
                return Ok((verified, Some(seen.clone()), true));
            }
            (verified, Some(seen.clone()), true)
        }
    };
    let folder = out.parent().unwrap_or(trial.first_folder());
    if let (_, _, Some(refusal)) = studio.space_for_export(&trial, folder) {
        return Err(refusal.message);
    }
    Ok((out, replaces, replaced))
}

/// Re-checks destination right before the write step (reading lines or waiting on the queue may have taken minutes).
pub(crate) fn look_again_export(
    projects: &std::path::Path,
    video: &crate::ffmpeg::Video,
    choice: &ExportChoice,
    project: &mut Project,
) -> Result<(), String> {
    match &choice.place {
        Place::New { at } => {
            if project.output.as_ref().is_none_or(|p| long_path(p).exists()) {
                let (next, _) = resolve_new(project, video, at.as_ref()).map_err(|r| r.message)?;
                project.output = Some(next);
            }
            project.replaces = None;
        }
        Place::Replace { path, seen } => {
            let verified = check_replace(projects, project, video, Some((path, seen))).map_err(|r| r.message)?;
            project.output = Some(verified);
            project.replaces = Some(seen.clone());
        }
    }
    Ok(())
}

/// Outcome of `finalize_export_result`, decoupled from `AppHandle` so unit and integration tests can exercise it directly.
#[derive(Debug)]
pub(crate) struct ExportOutcome {
    pub project: Project,
    pub replaced: bool,
    pub after_stop: bool,
    pub warning: Option<String>,
}

/// Interprets the result of an export run using the explicit `job.placed()` milestone flag rather than guessing from file marks.
pub(crate) fn finalize_export_result(
    projects: &std::path::Path,
    id: &str,
    before: &BeforeExport,
    replaced: bool,
    job: &Job,
    worked: Result<Option<Project>, String>,
) -> Result<Option<ExportOutcome>, String> {
    match worked {
        Ok(Some(project)) => Ok(Some(ExportOutcome {
            project,
            replaced,
            after_stop: job.is_cancelled(),
            warning: job.warning(),
        })),
        Ok(None) => {
            if let Some(placed_path) = job.placed() {
                // Rare case: cancelled right after rename AND saving project.json failed so `work` returned Ok(None).
                let msg = if replaced {
                    format!("Video mới đã thay bản cũ tại {}, nhưng không lưu được trạng thái dự án.", placed_path.display())
                } else {
                    format!("Video mới đã được lưu tại {}, nhưng không lưu được trạng thái dự án.", placed_path.display())
                };
                return Err(msg);
            }
            restore_before_export(projects, id, before);
            Ok(None)
        }
        Err(e) => {
            if let Some(placed_path) = job.placed() {
                let msg = if replaced {
                    format!("Video mới đã thay bản cũ tại {}, nhưng không lưu được trạng thái dự án: {e}", placed_path.display())
                } else {
                    format!("Video mới đã được lưu tại {}, nhưng không lưu được trạng thái dự án: {e}", placed_path.display())
                };
                return Err(msg);
            }
            restore_before_export(projects, id, before);
            Err(e)
        }
    }
}

/// Registers the export job with `Library::begin_after` before running `precheck`, so cancelling during precheck
/// aborts immediately while precheck failures surface without waiting for the queue.
pub(crate) async fn begin_export_job<'a, Fut>(
    library: &'a Library,
    id: &str,
    precheck: impl FnOnce(Arc<Job>) -> Fut,
) -> Result<Option<super::library::Running<'a>>, String>
where
    Fut: std::future::Future<Output = Result<(), String>>,
{
    library.begin_after(id, precheck).await
}

/// Validates destination (while already cancellable via `cancel_dubbing`), waits for the queue if needed without prompting
/// again, and exports the video safely. When stopped before the final rename, returns `stopped: true` together with
/// `old_intact` verified directly against the latest export's `FileMark` on disk.
#[tauri::command]
pub async fn export_dubbing(
    app: AppHandle,
    activity: State<'_, Activity>,
    library: State<'_, Library>,
    id: String,
    choice: ExportChoice,
    on_progress: Channel<DubbingProgress>,
) -> Result<Exported, String> {
    let pre_app = app.clone();
    let pre_id = id.clone();
    let pre_choice = choice.clone();
    let Some(running) = begin_export_job(&library, &id, move |job| async move {
        blocking(move || {
            let projects = &pre_app.state::<Library>().projects;
            let studio = pre_app.state::<Studio>();
            precheck_export(projects, &studio, &pre_id, &pre_choice, &job).map(drop)
        })
        .await
    })
    .await?
    else {
        return blocking(move || stopped_exported(&app, &id)).await;
    };
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else {
        return blocking(move || stopped_exported(&app, &id)).await;
    };

    blocking(move || {
        let projects = &app.state::<Library>().projects;
        let studio = app.state::<Studio>();
        let project = Project::open(projects, &id)?;
        let before = project.snapshot_before_export();
        let (output, replaces, replaced) = precheck_export(projects, &studio, &id, &choice, &job)?;
        if job.is_cancelled() {
            return stopped_exported(&app, &id);
        }
        let video = studio.probe(&project.video)?;

        let look_again = |project: &mut Project| look_again_export(projects, &video, &choice, project);

        let report = |progress| {
            let _ = on_progress.send(progress);
        };
        let run = Run { id: &id, last: Step::Write, counts_all: false, job: &job, before_writing: Some(&look_again) };
        let initial_out = output.clone();
        let initial_replaces = replaces.clone();
        let pending_before = before.clone();
        let pending_projects = projects.clone();
        let worked = work(&app, &run, report, move |project| {
            project.change_result(choice.adds, choice.burn_subtitles);
            project.undo(&[Step::Write]);
            project.output = Some(initial_out.clone());
            project.replaces = initial_replaces;
            project.pending_export = Some(PendingExport {
                target: Some(initial_out),
                part_mark: None,
                adds: choice.adds,
                burn_subtitles: choice.burn_subtitles,
                before: pending_before,
                recovered: false,
            });
            let _ = project.save(&pending_projects);
        });
        app.state::<Queue>().look();

        match finalize_export_result(projects, &id, &before, replaced, &job, worked)? {
            Some(outcome) => Ok(Exported {
                dubbing: shown(&app, outcome.project),
                replaced: outcome.replaced,
                after_stop: outcome.after_stop,
                stopped: false,
                old_intact: false,
                warning: outcome.warning,
            }),
            None => stopped_exported(&app, &id),
        }
    })
    .await
}

fn stopped_exported(app: &AppHandle, id: &str) -> Result<Exported, String> {
    let projects = &app.state::<Library>().projects;
    let project = Project::open(projects, id)?;
    let old_intact = latest_export_intact(projects, id);
    Ok(Exported {
        dubbing: shown(app, project),
        replaced: false,
        after_stop: false,
        stopped: true,
        old_intact,
        warning: None,
    })
}

/// Dismisses the recovered interrupted-export notice on a project.
#[tauri::command]
pub async fn dismiss_pending_export(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || {
        let project = app.state::<Library>().change(&id, |p| {
            p.pending_export = None;
            Ok(())
        })?;
        Ok(shown(&app, project))
    })
    .await
}

fn restore_before_export(projects: &std::path::Path, id: &str, before: &super::project::BeforeExport) {
    if let Ok(mut project) = Project::open(projects, id) {
        project.restore_before_export(before);
        project.pending_export = None;
        let _ = project.save(projects);
    }
}

/// Turns a completed screen run into an error when a post-placement warning (e.g. unwritable `.srt`) was recorded.
pub(crate) fn finish_work_and_show(worked: Result<Option<Project>, String>, job: &Job) -> Result<Option<Project>, String> {
    let Some(project) = worked? else { return Ok(None) };
    if let Some(warning) = job.warning() {
        return Err(warning);
    }
    Ok(Some(project))
}

/// `work` for what the user asked for on the screen.
fn work_and_show(app: &AppHandle, run: Run, on_progress: &Channel<DubbingProgress>, prepare: impl FnOnce(&mut Project)) -> Result<Option<Dubbing>, String> {
    let report = |progress| {
        let _ = on_progress.send(progress);
    };
    let worked = work(app, &run, report, prepare);
    // It may be one of the queue, which can go on with it now.
    app.state::<Queue>().look();
    let Some(project) = finish_work_and_show(worked, run.job)? else { return Ok(None) };
    if project.waits_for_review() {
        call_the_user(app);
    }
    Ok(Some(shown(app, project)))
}

/// A frame of a video with a subtitle, as the finished video would have it.
#[tauri::command]
pub async fn draw_subtitle_sample(app: AppHandle, video: PathBuf, look: Look, seconds: f64, text: String) -> Result<PathBuf, String> {
    blocking(move || {
        let out = new_cache_file(&app)?.with_extension("jpg");
        app.state::<Studio>().draw_sample(&video, &look, seconds, &text, &out)?;
        // The folder may not have been there when the app started, and then the window may not show what is in it.
        let _ = app.asset_protocol_scope().allow_file(&out);
        Ok(out)
    })
    .await
}

fn find_subtitles_beside(videos: &[PathBuf], language: Language, vietnamese: bool) -> Vec<Option<PathBuf>> {
    let finder = SubtitleFile { vietnamese, ..Default::default() };
    videos.iter().map(|video| finder.find(video, language)).collect()
}

/// The subtitles beside each video that `create_dubbing` would find, in the same order.
#[tauri::command]
pub async fn subtitles_beside(videos: Vec<PathBuf>, language: Language, vietnamese: bool) -> Result<Vec<Option<PathBuf>>, String> {
    blocking(move || Ok(find_subtitles_beside(&videos, language, vietnamese))).await
}

/// Whether a file of subtitles is in Vietnamese. Fails when it cannot be read.
#[tauri::command]
pub async fn subtitles_are_vietnamese(path: PathBuf) -> Result<bool, String> {
    blocking(move || is_vietnamese_file(&path)).await
}

/// Takes effect within a second. The queue goes on.
#[tauri::command]
pub fn cancel_dubbing(library: State<Library>) {
    library.cancel();
}

/// Reads one line the way the video will have it, apart from the speed.
#[tauri::command]
pub async fn preview_dubbing_line(
    app: AppHandle,
    activity: State<'_, Activity>,
    tts: State<'_, TtsEngine>,
    text: String,
    voice: String,
    emotion: Emotion,
) -> Result<Clip, String> {
    let _busy = activity.begin().await;
    let words = words_now(&app).await?;
    let wav = tts.read_steadily(&words.spoken_form(&text), &voice, emotion.for_engine()).await?;
    let path = new_cache_file(&app)?;
    blocking(move || keep_clip(path, &wav)).await
}

/// Opens the folder of the finished video with the file selected.
#[tauri::command]
pub async fn show_dubbed_video(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || explore(&exported(&app, &id)?, "/select,")).await
}

/// Opens the finished video in the player of this computer.
#[tauri::command]
pub async fn play_dubbed_video(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || explore(&exported(&app, &id)?, "")).await
}

fn exported(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    exported_from(&app.state::<Library>().projects, id)
}

fn exported_from(projects: &std::path::Path, id: &str) -> Result<PathBuf, String> {
    let project = Project::open(projects, id)?;
    let path = project.output.ok_or_else(|| "Không còn tệp video này nữa.".to_owned())?;
    let allowed = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mp4") || ext.eq_ignore_ascii_case("mov") || ext.eq_ignore_ascii_case("mkv"));
    if !allowed {
        return Err("Chỉ mở được tệp video MP4, MOV hoặc MKV.".into());
    }
    if !long_path(&path).is_file() {
        return Err("Không còn tệp video này nữa.".into());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::project::Kind;

    #[test]
    fn exported_video_allows_only_supported_video_extensions() {
        let dir = std::env::temp_dir().join(format!("speech-bee-exported-ext-{}", uuid::Uuid::new_v4()));
        let projects = dir.join("dubbing");
        fs::create_dir_all(&projects).unwrap();
        let original = dir.join("source.mp4");
        fs::write(&original, "video").unwrap();

        let save_with_output = |output: Option<PathBuf>| {
            let mut project = Project::new(original.clone(), Kind::Film, "voice".into());
            project.output = output;
            project.save(&projects).unwrap();
            project.id
        };

        // Allowed extensions (case-insensitive) succeed when file exists.
        for name in ["out.mp4", "out.mov", "out.mkv", "OUT.MP4", "Clip.Mov", "Film.MKV"] {
            let path = dir.join(name);
            fs::write(&path, "video bytes").unwrap();
            let id = save_with_output(Some(path.clone()));
            assert_eq!(exported_from(&projects, &id), Ok(path), "{name}");
        }

        // Unsupported extensions (even when file exists) are rejected with a clear Vietnamese error.
        for name in ["calc.exe", "run.bat", "script.cmd", "link.lnk", "video.mp4.exe", "sub.srt", "noext"] {
            let path = dir.join(name);
            fs::write(&path, "not a video").unwrap();
            let id = save_with_output(Some(path));
            let err = exported_from(&projects, &id).unwrap_err();
            assert!(
                err.contains("MP4") && err.contains("MOV") && err.contains("MKV"),
                "expected clear Vietnamese video-extension error for {name}, got: {err}"
            );
        }

        // Missing file or unset output still reports missing video.
        let missing_id = save_with_output(Some(dir.join("missing.mp4")));
        assert_eq!(exported_from(&projects, &missing_id).unwrap_err(), "Không còn tệp video này nữa.");
        let none_id = save_with_output(None);
        assert_eq!(exported_from(&projects, &none_id).unwrap_err(), "Không còn tệp video này nữa.");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn first_run_surfaces_sidecar_subtitle_warning_after_video_is_saved() {
        let project = Project::new(PathBuf::from("video.mp4"), Kind::Film, "voice".into());
        let job = Job::default();
        assert!(finish_work_and_show(Ok(Some(project.clone())), &job).unwrap().is_some());
        assert!(finish_work_and_show(Ok(None), &job).unwrap().is_none());

        let warning = "Video đã được lưu nhưng không ghi được tệp phụ đề .srt đi kèm.";
        job.note_warning(warning);
        assert_eq!(finish_work_and_show(Ok(Some(project)), &job).unwrap_err(), warning);
    }

    #[test]
    fn begin_export_job_cancels_during_precheck_and_fails_without_waiting_for_queue() {
        let library = Arc::new(Library::new(std::env::temp_dir()));
        // Hold the queue slot so any call that waits before precheck would block.
        let _queue_job = library.begin_for_queue("other").expect("queue takes slot");

        // 1. Precheck failure returns immediately without waiting for the busy queue.
        let err = tauri::async_runtime::block_on(begin_export_job(&library, "p1", |_| async {
            Err("Tệp cũ đang mở".into())
        }))
        .map(|r| r.is_some())
        .unwrap_err();
        assert_eq!(err, "Tệp cũ đang mở");

        // 2. Cancelling via `library.cancel()` while inside precheck returns Ok(None) immediately.
        let lib_cancel = Arc::clone(&library);
        let outcome = tauri::async_runtime::block_on(begin_export_job(&library, "p1", move |job| async move {
            lib_cancel.cancel();
            assert!(job.is_cancelled());
            Ok(())
        }))
        .unwrap();
        assert!(outcome.is_none());
    }

    #[test]
    fn new_project_records_asked_words_for_every_source() {
        use super::super::project::{AskedWords, Kind, OriginalVoice, WordsFrom};
        let settings = Settings {
            kind: Kind::Film,
            notes: String::new(),
            names: Vec::new(),
            voice: "mai_anh".into(),
            original_voice: OriginalVoice::Quiet,
            adds: Adds::Both,
            burn_subtitles: true,
            look: Look::default(),
        };
        let cases = [
            (None, WordsFrom::Listening, AskedWords::Listen),
            (Some(SubtitleFile { path: None, vietnamese: false, in_video: true }), WordsFrom::Video, AskedWords::Video),
            (Some(SubtitleFile { path: Some(PathBuf::from("a.srt")), vietnamese: false, in_video: false }), WordsFrom::Listening, AskedWords::SourceFile),
            (Some(SubtitleFile { path: Some(PathBuf::from("a.vi.srt")), vietnamese: true, in_video: false }), WordsFrom::Listening, AskedWords::VietnameseFile),
        ];
        for (subtitles, want_from, want_asked) in cases {
            let project = new_project(PathBuf::from("ep1.mp4"), Called::Name(None), Language::Chinese, &settings, true, subtitles.as_ref()).unwrap();
            assert_eq!(project.words_from, want_from);
            assert_eq!(project.asked_words, Some(want_asked));
        }
    }

    #[test]
    fn find_subtitles_beside_returns_matches_in_video_order() {
        let folder = std::env::temp_dir().join(format!("speech-bee-beside-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&folder).unwrap();
        let v1 = folder.join("ep1.mp4");
        let v2 = folder.join("ep2.mp4");
        let v3 = folder.join("ep3.mp4");
        fs::write(folder.join("ep1.srt"), "1\n00:00:01,000 --> 00:00:02,000\nHello world.\n").unwrap();
        // ep2 has no subtitle file.
        fs::write(folder.join("ep3.en.vtt"), "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHi again.\n").unwrap();

        let found = find_subtitles_beside(&[v1.clone(), v2.clone(), v3.clone()], Language::English, false);
        assert_eq!(found, vec![Some(folder.join("ep1.srt")), None, Some(folder.join("ep3.en.vtt"))]);

        // Requesting Chinese source ignores unmarked English ep1.srt and .en.vtt.
        assert_eq!(find_subtitles_beside(&[v1, v2, v3], Language::Chinese, false), vec![None, None, None]);
        fs::remove_dir_all(folder).unwrap();
    }
}
