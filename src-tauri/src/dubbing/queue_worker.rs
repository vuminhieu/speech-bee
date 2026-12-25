//! Works through the queue of videos on a thread of its own, one step at a time.

use super::{
    job::Job,
    library::{Library, Summary},
    project::{Project, Step},
    queue::{next_task, state_of, State, Task},
    run::{call_the_user, work, Run},
    studio::Studio,
    tools::check_models,
};
use crate::{activity::Activity, paths::DataRoot, saved::Store, stay_awake::StayAwake, tts::TtsEngine};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::{Duration, SystemTime},
};
use tauri::{async_runtime::block_on, AppHandle, Emitter, Manager};

/// Tells the screen that the queue looks different now.
const CHANGED: &str = "dubbing-queue";
const PROGRESS: &str = "dubbing-queue-progress";
/// How long to wait when the user has the place.
const LOOK_AGAIN: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Queue {
    now: Mutex<Now>,
    changed: Condvar,
}

#[derive(Default)]
struct Now {
    /// The user wants it to go on. Never after a start of the app: it would take the graphics card without being asked.
    active: bool,
    /// Why it stopped by itself.
    stopped: Option<String>,
    /// Something may be left to do.
    look: bool,
    /// What is worked on.
    current: Option<(String, Arc<Job>)>,
    /// When the project was saved whose translation was read ahead.
    read: HashMap<String, SystemTime>,
    /// The last video that failed, and why.
    failed: Option<(String, String)>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    #[serde(flatten)]
    pub dubbing: Summary,
    /// Why it was left out.
    left_out: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct QueueView {
    pub items: Vec<QueueItem>,
    active: bool,
    /// Why it stopped by itself.
    stopped: Option<String>,
    /// Id of the one that is worked on.
    current: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct QueueProgress<'a> {
    id: &'a str,
    /// Null while it is only read ahead.
    step: Option<Step>,
    /// Of the whole video, or of its lines when it is read ahead.
    share: f64,
}

impl Queue {
    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Goes on, or looks again whether there is something to do.
    pub fn go(&self) {
        let mut now = self.now();
        (now.active, now.look, now.stopped, now.failed) = (true, true, None, None);
        self.changed.notify_all();
    }

    /// For when something changed that may be work. A queue that stands still goes on doing so.
    pub fn look(&self) {
        self.now().look = true;
        self.changed.notify_all();
    }

    /// Cancels the step it is at.
    pub fn pause(&self) {
        self.stop(None);
    }

    fn stop(&self, reason: Option<String>) {
        let mut now = self.now();
        (now.active, now.stopped) = (false, reason);
        if let Some((_, job)) = &now.current {
            job.cancel();
        }
    }

    /// Cancels the work on this video, for when it leaves the queue.
    pub fn leave(&self, id: &str) {
        if let Some((_, job)) = self.now().current.as_ref().filter(|(current, _)| current == id) {
            job.cancel();
        }
    }

    /// Fails when it was paused meanwhile.
    fn enter(&self, id: &str, job: &Arc<Job>) -> bool {
        let mut now = self.now();
        if now.active {
            now.current = Some((id.to_owned(), Arc::clone(job)));
        }
        now.active
    }

    fn wait(&self) {
        let now = self.now();
        drop(self.changed.wait_while(now, |now| !(now.active && now.look)));
    }

    /// A video that was read ahead does not have to be read again before it changes.
    fn was_read(&self, id: &str, saved: Option<SystemTime>) -> bool {
        saved.is_some() && self.now().read.get(id).copied() == saved
    }
}

/// Call it once, when everything it needs is managed.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || loop {
        app.state::<Queue>().wait();
        // Whatever goes wrong must not end the thread: the queue would stand still without a word.
        if catch_unwind(AssertUnwindSafe(|| take_step(&app))).is_err() {
            app.state::<Queue>().stop(Some("Hàng đợi dừng vì một lỗi bất ngờ. Hãy bấm chạy tiếp.".into()));
            tell(&app);
        }
    });
}

/// Tells the screen how the queue looks.
pub fn tell(app: &AppHandle) {
    let _ = app.emit(CHANGED, view(app));
}

pub fn view(app: &AppHandle) -> QueueView {
    let library = app.state::<Library>();
    let places = app.state::<Store>().dubbing_queue().unwrap_or_default();
    // Those that were deleted are left out.
    let items = places.into_iter().filter_map(|place| Some(QueueItem { dubbing: library.summary(place.id)?.1, left_out: place.problem })).collect();
    let queue = app.state::<Queue>();
    let now = queue.now();
    QueueView { items, active: now.active, stopped: now.stopped.clone(), current: now.current.as_ref().map(|(id, _)| id.clone()) }
}

fn saved_at(library: &Library, id: &str) -> Option<SystemTime> {
    fs::metadata(library.projects.join(id).join("project.json")).and_then(|file| file.modified()).ok()
}

/// Everything in the queue and what can be done with it, in order.
fn states(app: &AppHandle) -> Vec<(String, State)> {
    let (library, queue) = (app.state::<Library>(), app.state::<Queue>());
    let places = app.state::<Store>().dubbing_queue().unwrap_or_default();
    let state = |id: &str, problem: Option<String>| match Project::open(&library.projects, id) {
        Ok(project) if problem.is_none() => state_of(&project, queue.was_read(id, saved_at(&library, id))),
        _ => State::LeftOut,
    };
    places.into_iter().map(|place| { let state = state(&place.id, place.problem); (place.id, state) }).collect()
}

fn take_step(app: &AppHandle) {
    let (queue, library) = (app.state::<Queue>(), app.state::<Library>());
    // Before looking, so that a change in between is not missed.
    queue.now().look = false;
    let running = match next_task(&states(app)) {
        None => return,
        Some(Task::Work(id)) => library.begin_for_queue(&id).map(|running| (id, running, true)),
        Some(Task::ReadAhead(id)) => library.begin_ahead_when_free(&id).map(|running| (id, running, false)),
    };
    queue.now().look = true;
    let Some((id, running, is_work)) = running else {
        // The user has the place, or it is read ahead what they have open.
        thread::sleep(LOOK_AGAIN);
        return;
    };
    if !queue.enter(&id, &running.job) {
        return;
    }
    tell(app);
    let activity = app.state::<Activity>();
    let done = catch_unwind(AssertUnwindSafe(|| {
        let Ok(_busy) = block_on(running.job.unless_cancelled(async { Ok(activity.begin().await) })) else { return Ok(()) };
        if is_work { do_step(app, &id, &running.job) } else { read_ahead(app, &id, &running.job) }
    }));
    let is_cancelled = running.job.is_cancelled();
    queue.now().current = None;
    drop(running);
    match done.unwrap_or_else(|_| Err(Trouble::Video("Việc này dừng vì một lỗi bất ngờ.".into()))) {
        _ if is_cancelled => {
            // Reading ahead gave way to something.
            if !is_work {
                thread::sleep(LOOK_AGAIN);
                library.while_idle(|| app.state::<Studio>().rest());
            }
        }
        Ok(()) => {}
        Err(Trouble::Video(e)) => leave_out(app, &id, e),
        Err(Trouble::Everything(e)) => {
            queue.stop(Some(e));
            call_the_user(app);
        }
    }
    tell(app);
}

/// Whom an error concerns.
enum Trouble {
    /// Only this video. The others go on.
    Video(String),
    /// All of them would fail in the same way.
    Everything(String),
}

fn do_step(app: &AppHandle, id: &str, job: &Job) -> Result<(), Trouble> {
    let (library, queue, studio) = (app.state::<Library>(), app.state::<Queue>(), app.state::<Studio>());
    let project = Project::open(&library.projects, id).map_err(Trouble::Video)?;
    // It may have been changed since it was chosen.
    let Some(step) = project.next_step().filter(|&step| step <= project.last_allowed(Step::Write)) else { return Ok(()) };
    check_models(&app.state::<DataRoot>(), project.language).map_err(Trouble::Everything)?;
    studio.check_space(&project, step).map_err(Trouble::Everything)?;
    let run = Run { id, last: step, counts_all: true, job, before_writing: None };
    let report = |progress: super::run::DubbingProgress| {
        let _ = app.emit(PROGRESS, QueueProgress { id, step: Some(progress.step), share: progress.share });
    };
    let prepare = |project: &mut Project| {
        if step == Step::Write {
            project.leave_written_output();
        }
    };
    let Some(done) = work(app, &run, report, prepare).map_err(Trouble::Video)? else { return Ok(()) };
    if done.next_step() == Some(step) && !done.waits_for_review() {
        // Never seen, but it would be done again and again.
        return Err(Trouble::Video("Bước này chạy xong mà không có kết quả.".into()));
    }
    queue.now().failed = None;
    // Once when there is something to look at, and once when all of it is done. Not after every video.
    let states = states(app);
    let count = |wanted: &dyn Fn(&State) -> bool| states.iter().filter(|(_, state)| wanted(state)).count();
    let left = count(&|state| matches!(state, State::New | State::Approved));
    let is_first = done.waits_for_review() && count(&|state| matches!(state, State::Waiting { .. })) == 1;
    if is_first || left == 0 {
        call_the_user(app);
    }
    Ok(())
}

fn read_ahead(app: &AppHandle, id: &str, job: &Job) -> Result<(), Trouble> {
    let _awake = StayAwake::new();
    let (library, queue) = (app.state::<Library>(), app.state::<Queue>());
    // Before it is opened: a change after that has to be read too.
    let saved = saved_at(&library, id);
    let project = Project::open(&library.projects, id).map_err(Trouble::Video)?;
    let total = project.lines.len().max(1) as f64;
    let words = app.state::<Store>().words();
    let report = |lines: usize| {
        let _ = app.emit(PROGRESS, QueueProgress { id, step: None, share: lines as f64 / total });
    };
    // Only saves time later: a failure is told when the lines are really read. Trying again now would fail again.
    let _ = app.state::<Studio>().read_ahead(project, &app.state::<TtsEngine>(), &words, job, report);
    if let Some(saved) = saved.filter(|_| !job.is_cancelled()) {
        queue.now().read.insert(id.to_owned(), saved);
    }
    Ok(())
}

/// The others go on without it. When the one before failed in the same way, the cause is not in the videos.
fn leave_out(app: &AppHandle, id: &str, error: String) {
    let (queue, store) = (app.state::<Queue>(), app.state::<Store>());
    let before = queue.now().failed.replace((id.to_owned(), error.clone()));
    match before.filter(|(_, earlier)| *earlier == error) {
        Some((earlier, _)) => {
            let _ = store.set_queue_problem(&earlier, None);
            queue.stop(Some(error));
            call_the_user(app);
        }
        None => {
            if store.set_queue_problem(id, Some(&error)).is_err() {
                // It would be tried again without end.
                queue.stop(Some(error));
            }
        }
    }
}
