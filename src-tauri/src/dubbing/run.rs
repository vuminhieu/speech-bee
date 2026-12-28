//! Works on a saved project and tells how far it is, for the screen and for the queue.

use super::{
    film::renew,
    job::Job,
    library::{listening_weight, overall, Library},
    project::{Line, Project, Step},
    studio::{undo_missing, Studio},
};
use crate::{saved::Store, stay_awake::StayAwake, tts::TtsEngine};
use serde::Serialize;
use std::{
    cell::{Cell, RefCell},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tauri::{
    window::{ProgressBarState, ProgressBarStatus},
    AppHandle, Manager, UserAttentionType,
};

/// A line that was just translated.
#[derive(Clone, Serialize)]
pub struct Said {
    en: String,
    vi: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DubbingProgress {
    pub step: Step,
    /// Finished fraction of this step, 0.0..=1.0.
    pub step_share: f64,
    latest: Vec<Said>,
    /// Finished fraction of everything that is being done, 0.0..=1.0.
    pub share: f64,
}

pub struct Run<'a> {
    pub id: &'a str,
    pub last: Step,
    /// `share` counts what was done before too, because this is only one step of many.
    pub counts_all: bool,
    pub job: &'a Job,
    /// Looks again right before the video is written.
    pub before_writing: Option<&'a dyn Fn(&mut Project) -> Result<(), String>>,
}

/// Does what is left up to `last`, but no more than is approved. `prepare` changes the project first. Returns `None`
/// when the job was cancelled; what was done until then is saved.
pub fn work(app: &AppHandle, run: &Run, on_progress: impl Fn(DubbingProgress), prepare: impl FnOnce(&mut Project)) -> Result<Option<Project>, String> {
    let _awake = StayAwake::new();
    let projects = &app.state::<Library>().projects;
    let (studio, tts) = (app.state::<Studio>(), app.state::<TtsEngine>());
    let mut project = Project::open(projects, run.id)?;
    // The film can get another name at any time, also from here on.
    renew(&app.state::<Store>(), &mut project);
    prepare(&mut project);
    project.translate_missing();
    // Also when the work will stop for the review: nobody should correct a thousand lines in vain.
    match studio.check_drawing(&project, run.last, run.job) {
        Err(_) if run.job.is_cancelled() => return Ok(None),
        checked => checked?,
    }
    let last = project.last_allowed(run.last);
    if undo_missing(&projects.join(run.id), &mut project) {
        // Nothing may be left to do, and then nothing else saves it.
        project.save(projects)?;
    }
    let steps = if run.counts_all { project.steps_of_all(project.last_allowed(Step::Write)) } else { project.steps_until(last) };
    let listening = listening_weight(&project);
    let draws_subtitles = project.draws_subtitles();
    // More often than the screen can show would only slow it down.
    let sent = Cell::new(None);
    let latest = RefCell::new(Vec::new());
    let old: Vec<_> = project.lines.iter().map(|line| !line.needs_translation()).collect();
    let taskbar = Taskbar(app);
    let report = |step, step_share: f64| {
        let share = overall(&steps, listening, draws_subtitles, step, step_share);
        let now = (step, (share * 200.0) as u32, (step_share * 100.0) as u32);
        if sent.replace(Some(now)) != Some(now) {
            let latest = if step == Step::Translate { latest.borrow().clone() } else { Vec::new() };
            taskbar.show(ProgressBarStatus::Normal, Some((share * 100.0) as u64));
            on_progress(DubbingProgress { step, step_share, share, latest });
        }
    };
    let remember = |project: &Project| {
        let is_new = |(i, line): &(usize, &Line)| !line.vi.is_empty() && !old.get(*i).is_some_and(|&old| old);
        let said = project.lines.iter().enumerate().rev().filter(is_new).take(4);
        *latest.borrow_mut() = said.map(|(_, line)| Said { en: line.en.clone(), vi: line.vi.clone() }).collect();
    };
    // Taken once: all lines of one run are read by the same words.
    let words = app.state::<Store>().words();
    let go_on = |project: &mut Project, last| studio.work(project, last, &tts, &words, run.job, &report, &remember);
    let looks_again = last == Step::Write && project.film.is_some() || run.before_writing.is_some();
    let checked = if looks_again {
        go_on(&mut project, last.min(Step::Mix)).and_then(|()| {
            renew(&app.state::<Store>(), &mut project);
            run.before_writing.map_or(Ok(()), |check| check(&mut project))
        })
    } else {
        Ok(())
    };
    let worked = match checked.and_then(|()| go_on(&mut project, last)) {
        Err(_) if run.job.is_cancelled() => Ok(None),
        Err(e) => Err(e),
        Ok(()) => Ok(Some(project)),
    };
    // Whoever gave the film its name could not change this project meanwhile.
    if let Ok(mut saved) = Project::open(projects, run.id) {
        // When this fails, the next start of the app does it.
        if renew(&app.state::<Store>(), &mut saved) && saved.save(projects).is_ok() {
            return worked.map(|project| project.map(|_| saved));
        }
    }
    worked
}

/// Stops the translator when reading ahead was cancelled: whatever that was for may not use it, and it fills most of the
/// graphics card. Tries again as long as something else runs.
pub fn rest_later(app: &AppHandle) {
    /// After this time nobody is likely to need it again.
    const AFTER: Duration = Duration::from_secs(10);
    static WAITS: AtomicBool = AtomicBool::new(false);
    if WAITS.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(AFTER);
            // Before it is done: what is cancelled from now on needs a new one.
            WAITS.store(false, Ordering::SeqCst);
            if app.state::<Library>().while_idle(|| app.state::<Studio>().rest()) || WAITS.swap(true, Ordering::SeqCst) {
                return;
            }
        }
    });
}

/// Lets the icon of the app blink when its window is behind others.
pub fn call_the_user(app: &AppHandle) {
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
