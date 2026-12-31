//! Works through the queue of videos on a thread of its own, one step at a time.

use super::{
    exports::places_to_watch,
    film::InFilm,
    job::Job,
    library::Library,
    project::{Language, Name, Project, Step, WordsFrom},
    queue::{next_task, state_of, State, Task},
    run::{call_the_user, rest_later, work, Run},
    studio::{Studio, PICTURE},
    tools::{check_ffmpeg, check_models},
};
use crate::{activity::Activity, paths::DataRoot, saved::{dubbing_queue::Place, Store}, stay_awake::StayAwake, tts::TtsEngine};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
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
    /// Names and notes for a video that was being worked on when the user shared them.
    names: HashMap<String, (Vec<Name>, String)>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    id: String,
    title: String,
    film: Option<InFilm>,
    language: Language,
    next_step: Option<Step>,
    waits_for_review: bool,
    /// Waits until the user approved another one.
    held: bool,
    /// Its video was written. It may have been changed since.
    exported: bool,
    /// Places of that video where something may be wrong.
    places_to_watch: usize,
    seconds: Option<f64>,
    /// A frame of the video, when there is one.
    picture: Option<PathBuf>,
    /// Why it was left out, or cannot be opened.
    left_out: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct QueueView {
    items: Vec<QueueItem>,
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

    /// For a video that is worked on, and so cannot be changed: it gets them as soon as its step is over. A translation
    /// is stopped for it, because it would have to be made again.
    pub fn give_names(&self, app: &AppHandle, id: &str, names: &[Name], notes: &str, stops: bool) {
        self.now().names.insert(id.to_owned(), (names.to_vec(), notes.to_owned()));
        if stops {
            self.leave(id);
        }
        // The step may have ended just before.
        if self.now().current.as_ref().is_none_or(|(current, _)| current != id) {
            self.pass_names(app, id);
        }
    }

    fn pass_names(&self, app: &AppHandle, id: &str) {
        let Some((names, notes)) = self.now().names.remove(id) else { return };
        let library = app.state::<Library>();
        let given = library.change(id, |project| {
            project.take_names(&names, &notes);
            Ok(())
        });
        // Busy again: the next try is before the next step. When it was deleted nothing is lost.
        if given.is_err() && Project::open(&library.projects, id).is_ok() {
            self.now().names.entry(id.to_owned()).or_insert((names, notes));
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
    let items = entries(app).into_iter().map(|Entry { id, project, state, problem }| {
        let picture = Some(library.projects.join(&id).join(PICTURE)).filter(|path| path.is_file());
        if let Some(picture) = &picture {
            let _ = app.asset_protocol_scope().allow_file(picture);
        }
        let project = project.as_ref();
        QueueItem {
            title: project.map_or_else(|| id.clone(), Project::title),
            film: project.and_then(|p| p.film.clone()),
            language: project.map_or_else(Language::default, |p| p.language),
            next_step: project.and_then(Project::next_step),
            waits_for_review: project.is_some_and(Project::waits_for_review),
            held: state == State::Held,
            exported: project.is_some_and(Project::has_video),
            places_to_watch: project.map_or(0, places_to_watch),
            seconds: project.and_then(|p| p.source.as_ref()).map(|source| source.seconds),
            left_out: problem,
            picture,
            id,
        }
    });
    let items = items.collect();
    let queue = app.state::<Queue>();
    let now = queue.now();
    QueueView { items, active: now.active, stopped: now.stopped.clone(), current: now.current.as_ref().map(|(id, _)| id.clone()) }
}

fn saved_at(library: &Library, id: &str) -> Option<SystemTime> {
    fs::metadata(library.projects.join(id).join("project.json")).and_then(|file| file.modified()).ok()
}

pub struct Entry {
    pub id: String,
    /// `None` when it cannot be opened.
    pub project: Option<Project>,
    pub state: State,
    problem: Option<String>,
}

/// Everything in the queue and what can be done with it, in order. Those that were deleted are not among them.
pub fn entries(app: &AppHandle) -> Vec<Entry> {
    let (library, queue) = (app.state::<Library>(), app.state::<Queue>());
    let places = app.state::<Store>().dubbing_queue().unwrap_or_default();
    let known = |id: &str| Project::folder(&library.projects, id).is_ok_and(|folder| folder.is_dir());
    let opened: Vec<_> = places.into_iter().filter(|place| known(&place.id)).map(|place| (Project::open(&library.projects, &place.id), place)).collect();
    // One that failed or left the queue holds nobody back.
    let unapproved: Vec<_> = opened.iter().filter(|(project, place)| place.problem.is_none() && project.as_ref().is_ok_and(|p| !p.approved)).map(|(_, place)| place.id.clone()).collect();
    let entry = |(project, place): (Result<Project, String>, Place)| {
        let held = place.after.as_ref().is_some_and(|first| unapproved.contains(first));
        let state = match &project {
            Ok(project) if place.problem.is_none() => state_of(project, queue.was_read(&place.id, saved_at(&library, &place.id)), held),
            _ => State::LeftOut,
        };
        let problem = place.problem.or_else(|| project.as_ref().err().cloned());
        Entry { id: place.id, project: project.ok(), state, problem }
    };
    opened.into_iter().map(entry).collect()
}

fn states(app: &AppHandle) -> Vec<(String, State)> {
    entries(app).into_iter().map(|entry| (entry.id, entry.state)).collect()
}

fn take_step(app: &AppHandle) {
    let (queue, library) = (app.state::<Queue>(), app.state::<Library>());
    // Before looking, so that a change in between is not missed.
    queue.now().look = false;
    let unnamed: Vec<_> = queue.now().names.keys().cloned().collect();
    unnamed.iter().for_each(|id| queue.pass_names(app, id));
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
    // The user may have taken it out since it was chosen. From here on that cancels the job.
    if !app.state::<Store>().dubbing_queue().is_ok_and(|places| places.iter().any(|place| place.id == id)) {
        queue.now().current = None;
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
    queue.pass_names(app, &id);
    match done.unwrap_or_else(|_| Err(Trouble::Video("Việc này dừng vì một lỗi bất ngờ.".into()))) {
        _ if is_cancelled => {
            // Reading ahead gave way to something.
            if !is_work {
                thread::sleep(LOOK_AGAIN);
                rest_later(app);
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
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// Only this video. The others go on.
    Video(String),
    /// All of them would fail in the same way.
    Everything(String),
}

/// Evaluates the outcome of one queue step, turning any recorded warning (such as unwritable `.srt`)
/// into a per-video `Trouble::Video` so this video is marked while the queue continues with the next one.
pub(crate) fn finish_queue_step(worked: Result<Option<Project>, String>, step: Step, job: &Job) -> Result<Option<Project>, Trouble> {
    let Some(done) = worked.map_err(Trouble::Video)? else { return Ok(None) };
    if let Some(warning) = job.warning() {
        return Err(Trouble::Video(warning));
    }
    if done.next_step() == Some(step) && !done.waits_for_review() {
        // Never seen, but it would be done again and again.
        return Err(Trouble::Video("Bước này chạy xong mà không có kết quả.".into()));
    }
    Ok(Some(done))
}

/// What is missing for this video is missing for the next one too, so no video is blamed for it.
fn check_tools(root: &DataRoot, project: &Project) -> Result<(), Trouble> {
    check_ffmpeg(root).and_then(|()| check_models(root, project.language, project.words_from == WordsFrom::Video)).map_err(Trouble::Everything)
}

fn do_step(app: &AppHandle, id: &str, job: &Job) -> Result<(), Trouble> {
    let (library, queue, studio) = (app.state::<Library>(), app.state::<Queue>(), app.state::<Studio>());
    let project = Project::open(&library.projects, id).map_err(Trouble::Video)?;
    // It may have been changed since it was chosen.
    let Some(step) = project.next_step().filter(|&step| step <= project.last_allowed(Step::Write)) else { return Ok(()) };
    check_tools(&app.state::<DataRoot>(), &project)?;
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
    let Some(done) = finish_queue_step(work(app, &run, report, prepare), step, job)? else { return Ok(()) };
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

/// The others go on without it. When the one before failed in the same way, the cause may not be in the videos, so the
/// user has to look. Both stay marked: going on then means going on without them.
fn leave_out(app: &AppHandle, id: &str, error: String) {
    let (queue, store) = (app.state::<Queue>(), app.state::<Store>());
    let before = queue.now().failed.replace((id.to_owned(), error.clone()));
    let is_marked = store.set_queue_problem(id, Some(&error)).is_ok();
    // Without the mark it would be tried again without end.
    if !is_marked || before.is_some_and(|(_, earlier)| earlier == error) {
        queue.stop(Some(error));
        call_the_user(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{project::Kind, tools::tests::RootWithFfmpeg};

    #[test]
    fn an_older_ffmpeg_stops_the_queue_and_blames_no_video() {
        let project = Project::new(PathBuf::from("video.mp4"), Kind::Film, "voice".into());
        let root = RootWithFfmpeg::older();
        assert!(matches!(check_tools(&root.data(), &project), Err(Trouble::Everything(e)) if e.contains("bộ xử lý video bản mới")));
        let root = RootWithFfmpeg::pinned();
        assert_eq!(check_tools(&root.data(), &project), Ok(()));
    }

    #[test]
    fn queue_step_marks_only_that_video_when_sidecar_subtitle_warning_occurs() {
        let mut project = Project::new(PathBuf::from("video.mp4"), Kind::Film, "voice".into());
        for step in Step::ALL {
            project.finish(step);
        }
        let job = Job::default();
        assert!(finish_queue_step(Ok(Some(project.clone())), Step::Write, &job).unwrap().is_some());
        assert!(finish_queue_step(Ok(None), Step::Write, &job).unwrap().is_none());

        let warning = "Video đã được lưu nhưng không ghi được tệp phụ đề .srt đi kèm.";
        job.note_warning(warning);
        assert_eq!(
            finish_queue_step(Ok(Some(project)), Step::Write, &job).unwrap_err(),
            Trouble::Video(warning.to_owned())
        );
    }
}
