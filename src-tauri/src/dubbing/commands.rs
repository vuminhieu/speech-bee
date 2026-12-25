//! Commands of the dubbing screen.

use super::{
    edit::{LineChange, Settings},
    exports::{to_recycle_bin, Deleted, FinishedVideos},
    job::Job,
    library::{overall, Library, Summary},
    project::{Adds, Language, Line, Project, Step},
    read_lines::reads_other_words,
    remake::{is_same_kind, last_video, new_place, same_place},
    tools::check_models,
    studio::{finished_name, name_for, undo_missing, Studio, DUBBED, PICTURE},
    write_video::is_same_file,
};
use crate::{
    activity::Activity,
    paths::DataRoot,
    commands::{blocking, explore, keep_clip, new_cache_file, words_now, Clip},
    saved::{checked_name, Store},
    tts::TtsEngine,
};
use serde::Serialize;
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, SystemTime},
};
use tauri::{
    async_runtime::block_on,
    ipc::Channel,
    window::{ProgressBarState, ProgressBarStatus},
    AppHandle, Manager, State, UserAttentionType,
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

/// A line that was just translated.
#[derive(Clone, Serialize)]
struct Said {
    en: String,
    vi: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DubbingProgress {
    step: Step,
    /// Finished fraction of this step, 0.0..=1.0.
    step_share: f64,
    latest: Vec<Said>,
    /// Finished fraction of everything that is being done, 0.0..=1.0.
    share: f64,
}

fn shown(app: &AppHandle, project: Project) -> Dubbing {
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
        let _ = app.asset_protocol_scope().allow_file(&video);
        let bytes = fs::metadata(&video).map(|file| file.len()).unwrap_or(0);
        Ok(VideoLook { seconds: look.seconds, bytes, is_hdr: look.is_hdr, picture: Some(picture).filter(|path| path.is_file()) })
    })
    .await
}

/// Checks the video and makes a project for it. Nothing is done yet. With `stop_for_review` the work will stop after the
/// translation, until `approve_dubbing`.
#[tauri::command]
pub async fn create_dubbing(app: AppHandle, video: PathBuf, language: Language, settings: Settings, stop_for_review: bool) -> Result<Dubbing, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language)?;
        let projects = &app.state::<Library>().projects;
        let mut project = Project::new(video, settings.kind, settings.voice.clone());
        project.language = language;
        project.approved = !stop_for_review;
        let folder = Project::folder(projects, &project.id)?;
        fs::create_dir_all(&folder).map_err(|e| format!("Không tạo được thư mục {}: {e}", folder.display()))?;
        let made = app.state::<Studio>().look_at(&project.video, &folder.join(PICTURE)).and_then(|_| {
            project.change_settings(settings, false);
            app.state::<Studio>().check_drawing(&project, Step::Write, &Job::default())?;
            project.save(projects)
        });
        if made.is_err() {
            let _ = fs::remove_dir_all(&folder);
        }
        made?;
        Ok(shown(&app, project))
    })
    .await
}

#[tauri::command]
pub async fn open_dubbing(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || Project::open(&app.state::<Library>().projects, &id).map(|project| shown(&app, project))).await
}

#[tauri::command]
pub async fn change_dubbing_lines(app: AppHandle, id: String, changes: Vec<LineChange>) -> Result<Dubbing, String> {
    blocking(move || app.state::<Library>().change(&id, |p| p.change_lines(changes)).map(|project| shown(&app, project))).await
}

#[tauri::command]
pub async fn change_dubbing_settings(app: AppHandle, id: String, settings: Settings, translate_again: bool) -> Result<Dubbing, String> {
    let change = move |p: &mut Project| {
        p.change_settings(settings, translate_again);
        Ok(())
    };
    blocking(move || app.state::<Library>().change(&id, change).map(|project| shown(&app, project))).await
}

/// Forgets all lines, so that the next run listens for this language. The settings may hold names
/// for it. Nothing is lost when its models are missing.
#[tauri::command]
pub async fn change_dubbing_language(app: AppHandle, id: String, language: Language, settings: Settings) -> Result<Dubbing, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language)?;
        app.state::<Library>().change_language(&id, language, Some(settings)).map(|project| shown(&app, project))
    })
    .await
}

/// The translation may be read from now on. Refused while lines wait for a new translation.
#[tauri::command]
pub async fn approve_dubbing(app: AppHandle, id: String) -> Result<Dubbing, String> {
    blocking(move || app.state::<Library>().change(&id, Project::approve).map(|project| shown(&app, project))).await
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
    blocking(move || app.state::<Library>().delete(&id)).await
}

#[tauri::command]
pub async fn rename_dubbing(app: AppHandle, id: String, name: String) -> Result<Dubbing, String> {
    let name = checked_name(&name)?;
    let change = move |p: &mut Project| {
        p.name = name;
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
    blocking(move || app.state::<Library>().delete_with_videos(&id, to_recycle_bin)).await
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
    let running = library.begin(&id)?;
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else { return Ok(None) };
    blocking(move || {
        let last = if write { Step::Write } else { Step::Mix };
        work(&app, &id, last, &job, &on_progress, None, |project| {
            if write && project.approved && !project.is_finished(Step::Write) {
                project.leave_written_output();
            }
        })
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
    /// After this many seconds nobody is likely to need the translator again.
    const REST_AFTER: Duration = Duration::from_secs(10);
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
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(REST_AFTER);
                app.state::<Library>().while_idle(|| app.state::<Studio>().rest());
            });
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
    let running = library.begin(&id)?;
    let job = Arc::clone(&running.job);
    let Ok(_busy) = job.unless_cancelled(async { Ok(activity.begin().await) }).await else { return Ok(None) };
    blocking(move || {
        let project = Project::open(&app.state::<Library>().projects, &id)?;
        project.check_approved()?;
        let video = app.state::<Studio>().probe(&project.video)?;
        let earlier = project.output.as_deref().map_or_else(|| finished_name(&video, adds), |earlier| name_for(earlier, adds));
        let extension = video.container.extension();
        let mut dialog = app.dialog().file().add_filter("Video", &[extension]);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        if let (Some(folder), Some(name)) = (earlier.parent(), earlier.file_name()) {
            dialog = dialog.set_directory(folder).set_file_name(name.to_string_lossy());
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
        work(&app, &id, Step::Write, &job, &on_progress, None, |project| {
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
    let running = library.begin(&id)?;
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
            if project.output.as_ref().is_some_and(|output| output.exists()) {
                project.output = Some(if replace { same_place(projects, project, &video)? } else { new_place(project, &video) });
            }
            Ok(())
        };
        let made = work(&app, &id, Step::Write, &job, &on_progress, Some(&look_again), |project| {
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

fn work(
    app: &AppHandle,
    id: &str,
    last: Step,
    job: &Job,
    on_progress: &Channel<DubbingProgress>,
    before_writing: Option<&dyn Fn(&mut Project) -> Result<(), String>>,
    prepare: impl FnOnce(&mut Project),
) -> Result<Option<Dubbing>, String> {
    let mut project = Project::open(&app.state::<Library>().projects, id)?;
    prepare(&mut project);
    project.translate_missing();
    // Also when the work will stop for the review: nobody should correct a thousand lines in vain.
    match app.state::<Studio>().check_drawing(&project, last, job) {
        Err(_) if job.is_cancelled() => return Ok(None),
        checked => checked?,
    }
    let last = project.last_allowed(last);
    if undo_missing(&app.state::<Library>().projects.join(id), &mut project) {
        // Nothing may be left to do, and then nothing else saves it.
        project.save(&app.state::<Library>().projects)?;
    }
    let steps = project.steps_until(last);
    let language = project.language;
    let draws_subtitles = project.draws_subtitles();
    // More often than the screen can show would only slow it down.
    let sent = Cell::new(None);
    let latest = RefCell::new(Vec::new());
    let old: Vec<_> = project.lines.iter().map(|line| !line.needs_translation()).collect();
    let taskbar = Taskbar(app);
    let report = |step, step_share: f64| {
        let share = overall(&steps, language, draws_subtitles, step, step_share);
        let now = (step, (share * 200.0) as u32, (step_share * 100.0) as u32);
        if sent.replace(Some(now)) != Some(now) {
            let latest = if step == Step::Translate { latest.borrow().clone() } else { Vec::new() };
            taskbar.show(ProgressBarStatus::Normal, Some((share * 100.0) as u64));
            let _ = on_progress.send(DubbingProgress { step, step_share, share, latest });
        }
    };
    let remember = |project: &Project| {
        let is_new = |(i, line): &(usize, &Line)| !line.vi.is_empty() && !old.get(*i).is_some_and(|&old| old);
        let said = project.lines.iter().enumerate().rev().filter(is_new).take(4);
        *latest.borrow_mut() = said.map(|(_, line)| Said { en: line.en.clone(), vi: line.vi.clone() }).collect();
    };
    // Taken once: all lines of one run are read by the same words.
    let words = app.state::<Store>().words();
    let (studio, tts) = (app.state::<Studio>(), app.state::<TtsEngine>());
    let go_on = |project: &mut Project, last| studio.work(project, last, &tts, &words, job, &report, &remember);
    let checked = match before_writing {
        Some(check) => go_on(&mut project, last.min(Step::Mix)).and_then(|()| check(&mut project)),
        None => Ok(()),
    };
    let worked = checked.and_then(|()| go_on(&mut project, last));
    match worked {
        Err(_) if job.is_cancelled() => Ok(None),
        Err(e) => Err(e),
        Ok(()) => {
            if project.waits_for_review() {
                call_the_user(app);
            }
            Ok(Some(shown(app, project)))
        }
    }
}

/// Lets the icon of the app blink when its window is behind others.
fn call_the_user(app: &AppHandle) {
    // Asked first: called from this thread, Windows would let it blink in front of the user too.
    if let Some(window) = app.get_webview_window("main").filter(|window| !window.is_focused().unwrap_or(false)) {
        let _ = window.request_user_attention(Some(UserAttentionType::Informational));
    }
}

/// The bar on the icon of the app, for when its window is behind others. It goes away with the work, however that ends.
struct Taskbar<'a>(&'a AppHandle);

impl Taskbar<'_> {
    fn show(&self, status: ProgressBarStatus, progress: Option<u64>) {
        if let Some(window) = self.0.get_webview_window("main") {
            let _ = window.set_progress_bar(ProgressBarState { status: Some(status), progress });
        }
    }
}

impl Drop for Taskbar<'_> {
    fn drop(&mut self) {
        // Any number, even zero, would bring the bar back.
        self.show(ProgressBarStatus::None, None);
    }
}

/// Takes effect within a second.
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
) -> Result<Clip, String> {
    let _busy = activity.begin().await;
    let words = words_now(&app).await?;
    let wav = tts.read_steadily(&words.spoken_form(&text), &voice).await?;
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
