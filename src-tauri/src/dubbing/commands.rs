//! Commands of the dubbing screen.

use super::{
    edit::{LineChange, Settings},
    film::InFilm,
    exports::{accept_video, to_recycle_bin, Deleted, FinishedVideos},
    job::Job,
    library::{Library, Summary},
    line_edit::LineEdit,
    look::Look,
    queue_commands::leave_queue,
    queue_worker::{tell, Queue},
    run::{call_the_user, rest_later, work, DubbingProgress, Run},
    project::{Adds, Emotion, Language, Project, Step},
    read_lines::reads_other_words,
    redo::{self, Given, Redo},
    remake::{is_same_kind, last_video, new_place, same_place, suggested_place},
    subtitle_file::{is_vietnamese_file, SubtitleFile},
    tools::check_models,
    studio::{Studio, DUBBED, PICTURE},
    write_video::is_same_file,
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
use tauri_plugin_dialog::DialogExt;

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
    /// It is of the kind that would be made now, so that the new one may take its place.
    last_video_fits: bool,
    /// Some lines were read before the user changed how their words are read.
    outdated_words: bool,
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
    let video_found = project.video.is_file();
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
    let output = project.output.as_ref().and_then(|path| fs::metadata(path).ok());
    let output_bytes = output.filter(|file| file.is_file()).map(|file| file.len());
    let outdated_words = reads_other_words(&folder, &project, &app.state::<Store>().words());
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
        last_video_fits: is_same_kind(&project),
        outdated_words,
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

/// Leaves nothing behind when the video cannot be dubbed.
pub fn make_project(app: &AppHandle, video: PathBuf, called: Called, language: Language, settings: Settings, stop_for_review: bool, subtitles: Option<SubtitleFile>) -> Result<Project, String> {
    let (studio, projects) = (app.state::<Studio>(), &app.state::<Library>().projects);
    let mut project = Project::new(video, settings.kind, settings.voice.clone());
    match called {
        Called::Name(name) => project.name = project.name_from(name.unwrap_or_default())?,
        Called::Episode(film) => project.film = Some(film),
    }
    project.language = language;
    project.words_from = redo::words_from(subtitles.as_ref());
    project.approved = !stop_for_review;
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

/// Takes over other options and forgets what they make necessary again; the next run or `remake_dubbing` does the rest.
/// Whatever would keep the video from being made is found out before anything is lost. `replace` tells that the video is
/// going to take the place of the last one.
#[tauri::command]
pub async fn redo_dubbing(app: AppHandle, id: String, settings: Settings, redo: Redo, stop_for_review: bool, replace: bool) -> Result<Dubbing, String> {
    blocking(move || {
        let (library, studio) = (app.state::<Library>(), app.state::<Studio>());
        let given = |project: &Project| match &redo {
            Redo::Words { language, subtitles } => Given::find(subtitles.as_ref(), project, *language),
            _ => Ok(None),
        };
        let apply = |project: &mut Project| {
            let given = given(project)?;
            redo.apply(project, settings.clone(), stop_for_review, given)
        };
        let mut trial = Project::open(&library.projects, &id)?;
        if let Redo::Words { language, subtitles } = &redo {
            check_models(&app.state::<DataRoot>(), *language, subtitles.as_ref().is_some_and(|file| file.in_video))?;
        }
        apply(&mut trial)?;
        redo::check(&studio, &trial, &Job::default())?;
        if replace {
            same_place(&library.projects, &trial, &studio.probe(&trial.video)?)?;
        }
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

/// Asks where to save, then writes the video. Returns `None` when either is cancelled.
#[tauri::command]
pub async fn export_dubbing(
    app: AppHandle,
    activity: State<'_, Activity>,
    library: State<'_, Library>,
    id: String,
    adds: Adds,
    burn_subtitles: bool,
    on_progress: Channel<DubbingProgress>,
) -> Result<Option<Dubbing>, String> {
    let Some(running) = library.begin(&id).await? else { return Ok(None) };
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else { return Ok(None) };
    blocking(move || {
        let project = Project::open(&app.state::<Library>().projects, &id)?;
        project.check_approved()?;
        let video = app.state::<Studio>().probe(&project.video)?;
        let earlier = suggested_place(&project, &video, adds);
        let extension = video.container.extension();
        let mut dialog = app.dialog().file().add_filter("Video", &[extension]);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        if let (Some(folder), Some(name)) = (earlier.parent(), earlier.file_name()) {
            // The one of a film is only made when its first video is written.
            let there = folder.ancestors().find(|folder| folder.is_dir()).unwrap_or(folder);
            dialog = dialog.set_directory(there).set_file_name(name.to_string_lossy());
        }
        let Some(chosen) = dialog.blocking_save_file() else { return Ok(None) };
        let chosen = chosen.into_path().map_err(|e| format!("Đường dẫn không hợp lệ: {e}"))?;
        let output = chosen.with_extension(extension);
        if output != chosen && output.exists() {
            // The dialog only asked about the other name.
            return Err(format!("Đã có tệp {}. Hãy chọn tên khác.", output.display()));
        }
        if is_same_file(&output, &project.video) {
            return Err("Không ghi đè lên video gốc. Hãy chọn tên khác.".into());
        }
        let run = Run { id: &id, last: Step::Write, counts_all: false, job: &job, before_writing: None };
        work_and_show(&app, run, &on_progress, |project| {
            project.output = Some(output);
            project.change_result(adds, burn_subtitles);
            project.undo(&[Step::Write]);
        })
    })
    .await
}

/// Makes the video again with what the user changed, without asking where. With `replace` it takes the place of the last
/// one, otherwise it gets a name of its own beside it. Returns `None` when cancelled; the last video then stays as it was.
#[tauri::command]
pub async fn remake_dubbing(
    app: AppHandle,
    activity: State<'_, Activity>,
    library: State<'_, Library>,
    id: String,
    replace: bool,
    on_progress: Channel<DubbingProgress>,
) -> Result<Option<Dubbing>, String> {
    let Some(running) = library.begin(&id).await? else { return Ok(None) };
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else { return Ok(None) };
    blocking(move || {
        let projects = &app.state::<Library>().projects;
        let mut project = Project::open(projects, &id)?;
        project.check_approved()?;
        let video = app.state::<Studio>().probe(&project.video)?;
        let output = if replace { same_place(projects, &project, &video)? } else { new_place(&project, &video) };
        let earlier = last_video(&project).map(PathBuf::from);
        project.output = Some(output.clone());
        app.state::<Studio>().check_space(&project, Step::Write)?;
        // Reading may have taken long, and the user may have saved something under that name meanwhile.
        let look_again = |project: &mut Project| {
            // Or the film got another name, and with it the video.
            if project.output.as_ref().is_none_or(|output| output.exists()) {
                project.output = Some(if replace { same_place(projects, project, &video)? } else { new_place(project, &video) });
            }
            Ok(())
        };
        let run = Run { id: &id, last: Step::Write, counts_all: false, job: &job, before_writing: Some(&look_again) };
        let made = work_and_show(&app, run, &on_progress, |project| {
            project.output = Some(output);
            project.undo(&[Step::Write]);
        });
        if !matches!(made, Ok(Some(_))) {
            // The new name leads nowhere, and the screen should still find the video that is there.
            if let Ok(mut project) = Project::open(projects, &id) {
                if !project.is_finished(Step::Write) && project.output.as_ref().is_none_or(|output| !output.is_file()) {
                    project.output = earlier;
                    // Why the work ended is more important than this.
                    let _ = project.save(projects);
                }
            }
        }
        made
    })
    .await
}

/// `work` for what the user asked for on the screen.
fn work_and_show(app: &AppHandle, run: Run, on_progress: &Channel<DubbingProgress>, prepare: impl FnOnce(&mut Project)) -> Result<Option<Dubbing>, String> {
    let report = |progress| {
        let _ = on_progress.send(progress);
    };
    let worked = work(app, &run, report, prepare);
    // It may be one of the queue, which can go on with it now.
    app.state::<Queue>().look();
    let Some(project) = worked? else { return Ok(None) };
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

/// The subtitles beside a video that `create_dubbing` would find.
#[tauri::command]
pub async fn subtitles_beside(video: PathBuf, language: Language, vietnamese: bool) -> Result<Option<PathBuf>, String> {
    blocking(move || Ok(SubtitleFile { vietnamese, ..Default::default() }.find(&video, language))).await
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
    let project = Project::open(&app.state::<Library>().projects, id)?;
    project.output.filter(|path| path.is_file()).ok_or_else(|| "Không còn tệp video này nữa.".into())
}
