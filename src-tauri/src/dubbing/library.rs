//! All dubbing projects on this computer, and the one that is being worked on.

use super::{
    film::InFilm,
    exports::{finished_videos, places_to_watch, trash_videos, Deleted, FinishedVideos, Kept},
    job::Job,
    project::{AskedWords, Language, Project, Step, WordsFrom},
    read_lines::VOICE_TRACK,
    studio::{BACKGROUND, DUBBED, ORIGINAL, PICTURE},
};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::{Duration, SystemTime},
};

/// Large, and made again from the original video without reading anything anew. `VOICE_TRACK` is not among them: its
/// parts can only be put together again as long as the same voice reads the same way.
const TRIMMED_FILES: [&str; 3] = [ORIGINAL, BACKGROUND, DUBBED];

/// How often the user's work looks whether the queue made room.
const LOOK_EVERY: Duration = Duration::from_millis(100);

pub struct Library {
    pub projects: PathBuf,
    /// The graphics card has room for one dubbing at a time.
    running: Mutex<Option<Work>>,
    /// Told whenever that place becomes free.
    freed: Condvar,
    /// What the user asked for while the queue was busy. It gets the place next.
    waiting: Mutex<Option<Arc<Job>>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: String,
    pub video: PathBuf,
    pub title: String,
    pub film: Option<InFilm>,
    /// When it was started, in milliseconds.
    pub created: u64,
    /// How the user asked to source the words, if recorded or inferred.
    pub asked_words: Option<AskedWords>,
    /// Everything in its folder.
    pub bytes: u64,
    /// What `trim` would give back; 0 when it would refuse.
    pub freeable: u64,
    /// Its video was written, and nothing was changed since.
    pub exported: bool,
    /// Places of its video where something may be wrong.
    places_to_watch: usize,
    pub trimmed: bool,
    next_step: Option<Step>,
    waits_for_review: bool,
    lines: usize,
    translated: usize,
    seconds: Option<f64>,
    /// A frame of the video, when there is one.
    pub picture: Option<PathBuf>,
    /// Why it cannot be opened.
    pub problem: Option<String>,
}

/// What is being done now, and to which dubbing.
struct Work {
    id: String,
    job: Arc<Job>,
    by: By,
}

#[derive(Clone, Copy, PartialEq)]
enum By {
    User,
    Queue,
    /// Reads lines before the user approved them. It gives way to everything else and never changes the project.
    Ahead,
}

/// Tells the queue that the user wants the place, until it is dropped.
struct Waits<'a>(&'a Library);

impl Drop for Waits<'_> {
    fn drop(&mut self) {
        *self.0.waiting() = None;
    }
}

const BUSY: &str = "Đang lồng tiếng một video. Hãy đợi xong hoặc hủy trước.";

/// Keeps the place of the running job until it is dropped.
pub struct Running<'a> {
    library: &'a Library,
    pub job: Arc<Job>,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        *self.library.slot() = None;
        self.library.freed.notify_all();
    }
}

impl Library {
    pub fn new(projects: PathBuf) -> Self {
        Self { projects, running: Mutex::new(None), freed: Condvar::new(), waiting: Mutex::new(None) }
    }

    fn slot(&self) -> MutexGuard<'_, Option<Work>> {
        self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn waiting(&self) -> MutexGuard<'_, Option<Arc<Job>>> {
        self.waiting.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes the place for what the user asked for. Only one can have it, whichever dubbing it is for. Reading ahead
    /// stops for it, and the queue finishes the step it is at first, which can take many minutes: some steps would have
    /// to start over. Returns `None` when it was cancelled meanwhile.
    pub async fn begin(&self, id: &str) -> Result<Option<Running<'_>>, String> {
        self.begin_after(id, |_| async { Ok(()) }).await
    }

    /// Like `begin`, but registers a cancellable waiting job first, runs `check` immediately (without waiting for the
    /// queue), and only then waits for the queue slot if `check` succeeded and was not cancelled.
    pub async fn begin_after<Fut>(&self, id: &str, check: impl FnOnce(Arc<Job>) -> Fut) -> Result<Option<Running<'_>>, String>
    where
        Fut: std::future::Future<Output = Result<(), String>>,
    {
        let job = Arc::new(Job::default());
        {
            if self.slot().as_ref().is_some_and(|work| work.by == By::User) {
                return Err(BUSY.into());
            }
            let mut waiting = self.waiting();
            if waiting.is_some() {
                return Err(BUSY.into());
            }
            *waiting = Some(Arc::clone(&job));
        }
        let _waits = Waits(self);
        check(Arc::clone(&job)).await?;
        if job.is_cancelled() {
            return Ok(None);
        }
        loop {
            if job.is_cancelled() {
                return Ok(None);
            }
            match self.take_place(id, By::User, &job) {
                Ok(running) => return Ok(Some(running)),
                Err(By::User) => return Err(BUSY.into()),
                Err(_) => tokio::time::sleep(LOOK_EVERY).await,
            }
        }
    }

    /// For one step of the queue. `None` while the user has the place, or wants it.
    pub fn begin_for_queue(&self, id: &str) -> Option<Running<'_>> {
        if self.waiting().is_some() {
            return None;
        }
        self.take_place(id, By::Queue, &Arc::default()).ok()
    }

    /// For reading ahead what the user has open. It takes the place of an earlier one, which may read what was changed since.
    pub fn begin_ahead(&self, id: &str) -> Result<Running<'_>, String> {
        self.take_place(id, By::Ahead, &Arc::default()).map_err(|_| BUSY.into())
    }

    /// Like `begin_ahead`, but gives way to everything else, also to reading ahead what the user has open.
    pub fn begin_ahead_when_free(&self, id: &str) -> Option<Running<'_>> {
        if self.waiting().is_some() {
            return None;
        }
        self.put(self.slot(), id, By::Ahead, &Arc::default()).ok()
    }

    /// The error is who has it.
    fn take_place(&self, id: &str, by: By, job: &Arc<Job>) -> Result<Running<'_>, By> {
        self.put(self.without_ahead(None), id, by, job)
    }

    fn put(&self, mut slot: MutexGuard<'_, Option<Work>>, id: &str, by: By, job: &Arc<Job>) -> Result<Running<'_>, By> {
        if let Some(work) = slot.as_ref() {
            return Err(work.by);
        }
        *slot = Some(Work { id: id.to_owned(), job: Arc::clone(job), by });
        Ok(Running { library: self, job: Arc::clone(job) })
    }

    /// Reading ahead does not count, because it can be stopped at any time.
    pub fn is_running(&self) -> bool {
        self.slot().as_ref().is_some_and(|work| work.by != By::Ahead)
    }

    /// Returns when it has let go of all files and models.
    pub fn stop_ahead(&self) {
        drop(self.without_ahead(None));
    }

    /// Does this while nothing runs and nothing can start, or not at all. Returns whether it did.
    pub fn while_idle(&self, act: impl FnOnce()) -> bool {
        let place = self.put(self.slot(), "", By::Ahead, &Arc::default());
        if place.is_ok() {
            act();
        }
        place.is_ok()
    }

    /// The place, after reading ahead was stopped: that of the dubbing `of`, or any. Usually takes less than a second.
    fn without_ahead(&self, of: Option<&str>) -> MutexGuard<'_, Option<Work>> {
        let mut slot = self.slot();
        while let Some(work) = slot.as_ref().filter(|work| work.by == By::Ahead && of.is_none_or(|id| id == work.id)) {
            work.job.cancel();
            slot = self.freed.wait(slot).unwrap_or_else(|e| e.into_inner());
        }
        slot
    }

    /// Cancels what the user asked for. The queue has a button of its own.
    pub fn cancel(&self) {
        // While that one waits, the running work is that of the queue.
        if let Some(job) = self.waiting().as_ref() {
            job.cancel();
        }
        if let Some(work) = self.slot().as_ref().filter(|work| work.by != By::Queue) {
            work.job.cancel();
        }
    }

    /// Like `change`, for a dubbing that is made from the beginning again. The sounds go, because they may come from
    /// another sound track.
    pub fn start_over(&self, id: &str, change: impl FnOnce(&mut Project) -> Result<(), String>) -> Result<Project, String> {
        self.change_files(id, |project| {
            change(project)?;
            // Before it is saved, because a sound that stays would be mixed into the video later.
            for name in TRIMMED_FILES {
                let path = self.projects.join(id).join(name);
                match fs::remove_file(&path) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("Không xóa được {}: {e}", path.display())),
                    _ => {}
                }
            }
            Ok(())
        })
    }

    /// Changes a saved project. Not while work on it is running, because then it is saved again and again. The place stays
    /// taken meanwhile, so that no work can start on what is about to change.
    /// Reading ahead may go on, because it never saves the project. `change` must not touch its files then.
    pub fn change(&self, id: &str, change: impl FnOnce(&mut Project) -> Result<(), String>) -> Result<Project, String> {
        self.change_in(self.slot(), id, change)
    }

    /// Like `change`, for changes that also remove working files.
    pub fn change_files(&self, id: &str, change: impl FnOnce(&mut Project) -> Result<(), String>) -> Result<Project, String> {
        self.change_in(self.without_ahead(Some(id)), id, change)
    }

    fn change_in(&self, slot: MutexGuard<Option<Work>>, id: &str, change: impl FnOnce(&mut Project) -> Result<(), String>) -> Result<Project, String> {
        refuse_while_running(&slot, id)?;
        let mut project = Project::open(&self.projects, id)?;
        change(&mut project)?;
        project.save(&self.projects)?;
        Ok(project)
    }

    /// Removes the working files only, never the original or a finished video.
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let slot = self.without_ahead(Some(id));
        refuse_while_running(&slot, id)?;
        remove_project(&Project::folder(&self.projects, id)?).map_err(|e| format!("Không xóa được bản lồng tiếng: {e}"))
    }

    /// The finished videos of a dubbing, and which of them can be deleted with it.
    pub fn videos(&self, id: &str) -> Result<FinishedVideos, String> {
        Ok(finished_videos(&self.projects, &Project::open(&self.projects, id)?))
    }

    /// Moves the finished videos away with `trash` first. The dubbing stays when one of them is refused.
    pub fn delete_with_videos(&self, id: &str, trash: impl Fn(&Path) -> Result<(), String>) -> Result<Deleted, String> {
        let slot = self.without_ahead(Some(id));
        refuse_while_running(&slot, id)?;
        let mut project = Project::open(&self.projects, id)?;
        let mut result = trash_videos(&self.projects, &mut project, trash);
        if result.kept.is_empty() {
            let folder = Project::folder(&self.projects, id)?;
            match remove_project(&folder) {
                Ok(()) => result.deleted = true,
                Err(e) => result.kept.push(Kept { path: folder, reason: format!("không xóa được: {e}") }),
            }
        }
        if !result.deleted {
            // Saving is not worth hiding what went to the recycle bin: videos that are gone are not offered anyway.
            let _ = project.save(&self.projects);
        }
        Ok(result)
    }

    /// Removes the large files of an exported dubbing. It can still be changed and exported again. Returns the bytes.
    pub fn trim(&self, id: &str) -> Result<u64, String> {
        let slot = self.without_ahead(Some(id));
        refuse_while_running(&slot, id)?;
        let folder = Project::folder(&self.projects, id)?;
        let mut project = Project::open(&self.projects, id)?;
        trimmable(&folder, &project)?;
        // Saved first: should this be cut off, the missing files are understood.
        project.trimmed = true;
        project.save(&self.projects)?;
        let mut freed = 0;
        let mut failed = None;
        for file in TRIMMED_FILES.map(|name| folder.join(name)) {
            let bytes = file_size(&file);
            match fs::remove_file(&file) {
                Ok(()) => freed += bytes,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => failed = Some(format!("Không xóa được {}: {e}", file.display())),
            }
        }
        failed.map_or(Ok(freed), Err)
    }

    /// The one used last comes first.
    pub fn list(&self) -> Vec<Summary> {
        let folders = fs::read_dir(&self.projects).into_iter().flatten().flatten();
        let ids = folders.filter_map(|entry| entry.file_name().into_string().ok());
        let mut found: Vec<_> = ids.filter_map(|id| self.summary(id)).collect();
        found.sort_by_key(|(changed, _)| std::cmp::Reverse(*changed));
        found.into_iter().map(|(_, summary)| summary).collect()
    }

    /// All that can be opened, the one used last first.
    pub fn projects(&self) -> Vec<Project> {
        let folders = fs::read_dir(&self.projects).into_iter().flatten().flatten();
        let mut found: Vec<_> = folders
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, Project::open(&self.projects, entry.file_name().to_str()?).ok()?)))
            .collect();
        found.sort_by_key(|(changed, _)| std::cmp::Reverse(*changed));
        found.into_iter().map(|(_, project)| project).collect()
    }

    /// Something other than reading ahead is done with it.
    pub fn is_working_on(&self, id: &str) -> bool {
        self.slot().as_ref().is_some_and(|work| work.by != By::Ahead && work.id == id)
    }

    /// One of them, and when it was used last. `None` when it is gone.
    pub fn summary(&self, id: String) -> Option<(SystemTime, Summary)> {
        let folder = self.projects.join(&id);
        let entry = fs::metadata(&folder).ok().filter(|entry| entry.is_dir())?;
        let changed = entry.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let picture = Some(folder.join(PICTURE)).filter(|path| path.is_file());
        let bytes = size_of_folder(&folder);
        let created_at = entry.created().unwrap_or(changed);
        let created = created_at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |time| time.as_millis() as u64);
        let summary = match Project::open(&self.projects, &id) {
            Ok(p) => Summary {
                title: p.title(),
                created,
                asked_words: p.effective_asked_words(),
                bytes,
                freeable: trimmable(&folder, &p).unwrap_or(0),
                exported: p.is_finished(Step::Write),
                places_to_watch: places_to_watch(&p),
                trimmed: p.trimmed,
                next_step: p.next_step(),
                waits_for_review: p.waits_for_review(),
                lines: p.lines.len(),
                translated: p.lines.iter().filter(|line| !line.vi.is_empty()).count(),
                seconds: p.source.map(|source| source.seconds),
                video: p.video,
                film: p.film,
                id,
                picture,
                problem: None,
            },
            Err(e) => Summary {
                title: id.clone(),
                id,
                video: PathBuf::new(),
                film: None,
                created,
                asked_words: None,
                bytes,
                freeable: 0,
                exported: false,
                places_to_watch: 0,
                trimmed: false,
                next_step: None,
                waits_for_review: false,
                lines: 0,
                translated: 0,
                seconds: None,
                picture,
                problem: Some(e),
            },
        };
        Some((changed, summary))
    }
}

/// The project file goes last. Should another file be in use, the dubbing is still listed and can be deleted later.
fn remove_project(folder: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else if !Project::is_file_of_project(&path) {
            fs::remove_file(path)?;
        }
    }
    fs::remove_dir_all(folder)
}

fn file_size(file: &Path) -> u64 {
    fs::metadata(file).map_or(0, |file| file.len())
}

/// Links are not followed, so it always comes to an end and counts nothing outside.
pub fn size_of_folder(folder: &Path) -> u64 {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|entry| Some((entry.path(), entry.metadata().ok()?))).map(|(path, file)| if file.is_dir() { size_of_folder(&path) } else { file.len() }).sum()
}

/// How much trimming gives back. Fails when what it removes could not be made again.
fn trimmable(folder: &Path, project: &Project) -> Result<u64, String> {
    if project.next_step().is_some() {
        return Err("Chỉ dọn được khi video đã xuất và không có thay đổi mới.".into());
    }
    if !project.has_same_video() {
        return Err("Không dọn được vì video gốc không còn ở chỗ cũ hoặc đã thay đổi. Không có nó thì không dựng lại được.".into());
    }
    if !folder.join(VOICE_TRACK).is_file() {
        return Err("Không dọn được vì thiếu tệp giọng đã đọc.".into());
    }
    match TRIMMED_FILES.iter().map(|name| file_size(&folder.join(name))).sum() {
        0 => Err("Bản này đã dọn rồi.".into()),
        bytes => Ok(bytes),
    }
}

/// Other dubbings than the one that is worked on can be changed and deleted.
fn refuse_while_running(slot: &Option<Work>, id: &str) -> Result<(), String> {
    if slot.as_ref().is_some_and(|work| work.id == id && work.by != By::Ahead) {
        return Err("Đang lồng tiếng video này. Hãy đợi xong hoặc hủy trước.".into());
    }
    Ok(())
}

/// How long finding out the words takes, compared with the other steps. Keep in step with `src/lib/dub-result.ts`.
pub fn listening_weight(project: &Project) -> f64 {
    match (project.words_from, project.language) {
        // Only the picture is read, as the longest way.
        (WordsFrom::Video, _) => 0.2,
        // Its recogniser is larger, and the picture is read too.
        (_, Language::Chinese) => 0.55,
        (_, Language::Japanese) => 0.06,
        (_, Language::English) => 0.05,
    }
}

/// How far the whole of these steps is. Weights are the measured shares of the time on a 12 GB card;
/// kept unchanged on smaller cards so overall progress percentages stay simple and predictable.
pub fn overall(steps: &[Step], listening: f64, draws_subtitles: bool, now: Step, share: f64) -> f64 {
    let weight = |step: Step| match step {
        Step::Listen => listening,
        Step::Translate => 0.27,
        Step::Read => 0.61,
        Step::RemoveVoice => 0.03,
        Step::Mix => 0.02,
        // The picture is encoded again.
        Step::Write if draws_subtitles => 0.18,
        Step::Write => 0.02,
    };
    let sum = |until: &dyn Fn(Step) -> bool| steps.iter().copied().filter(|&s| until(s)).map(weight).sum::<f64>();
    ((sum(&|s| s < now) + weight(now) * share) / sum(&|_| true)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dubbing::{edit::{LineChange, LineText, TextSwap}, project::{Kind, Line}};

    use tauri::async_runtime::block_on;

    struct TempLibrary(Library);

    impl TempLibrary {
        fn new() -> Self {
            Self(Library::new(std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()))))
        }

        /// What the user asks for when the queue is not busy.
        fn begin(&self, id: &str) -> Result<Running<'_>, String> {
            block_on(self.0.begin(id)).map(|running| running.expect("nobody cancelled it"))
        }

        fn add(&self, video: PathBuf) -> String {
            let mut project = Project::new(video, Kind::Film, "voice".into());
            project.lines = vec![Line { vi: "một".into(), ..Line::new(0.0, 1.0, "One.".into()) }];
            project.save(&self.0.projects).unwrap();
            project.id
        }
    }

    impl Drop for TempLibrary {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0.projects);
        }
    }

    #[test]
    fn a_second_dubbing_is_refused_while_one_runs() {
        let temp = TempLibrary::new();
        let id = temp.add("film.mp4".into());
        let running = temp.begin(&id).unwrap();
        assert!(temp.begin(&id).is_err() && temp.begin(&temp.add("other.mp4".into())).is_err());
        assert!(temp.0.change(&id, |_| Ok(())).is_err() && temp.0.delete(&id).is_err());
        temp.0.cancel();
        assert!(running.job.is_cancelled());
        drop(running);
        // The next one does not inherit the cancelling.
        assert!(!temp.begin(&id).unwrap().job.is_cancelled());
    }

    #[test]
    fn other_dubbings_can_be_changed_while_one_runs() {
        let temp = TempLibrary::new();
        let [busy, edited, deleted] = ["a.mp4", "b.mp4", "c.mp4"].map(|video| temp.add(video.into()));
        let running = temp.begin(&busy).unwrap();
        let change = || LineChange { index: 0, vi: Some("sửa".into()), skip: None, en: None, voice: None, emotion: None };
        temp.0.change(&edited, |p| p.change_lines(vec![change()])).unwrap();
        assert_eq!(Project::open(&temp.0.projects, &edited).unwrap().lines[0].vi, "sửa");
        temp.0.delete(&deleted).unwrap();
        assert!(Project::open(&temp.0.projects, &deleted).is_err());

        let refused = temp.0.change(&busy, |p| p.change_lines(vec![change()])).unwrap_err();
        assert!(refused.contains("video này"), "{refused}");
        let swap = TextSwap {
            index: 0,
            start: 0.0,
            end: 1.0,
            expected: LineText { vi: "một".into(), spoken: None, edited: false },
            next: LineText { vi: "sửa".into(), spoken: None, edited: true },
        };
        assert_eq!(temp.0.change(&busy, |p| { p.swap_texts(vec![swap]); Ok(()) }).unwrap_err(), refused);
        assert!(temp.0.delete(&busy).is_err() && temp.0.trim(&busy).unwrap_err() == refused && temp.0.delete_with_videos(&busy, |_| Ok(())).unwrap_err() == refused);
        assert_eq!(Project::open(&temp.0.projects, &busy).unwrap().lines[0].vi, "một");
        // None of it touched the running work.
        assert!(!running.job.is_cancelled() && temp.0.is_running());
        drop(running);
        temp.0.delete(&busy).unwrap();
    }

    /// Starts something that runs until it is cancelled, like reading ahead. Returns when it has its place.
    fn read_ahead<'s>(scope: &'s std::thread::Scope<'s, '_>, library: &'s Library, id: &'s str, stopped: &'s std::sync::atomic::AtomicUsize) {
        let (sender, started) = std::sync::mpsc::channel();
        scope.spawn(move || {
            let running = library.begin_ahead(id).unwrap();
            sender.send(()).unwrap();
            while !running.job.is_cancelled() {
                std::thread::yield_now();
            }
            // Whoever waits may only go on after this.
            std::thread::sleep(std::time::Duration::from_millis(50));
            stopped.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        });
        started.recv().unwrap();
    }

    #[test]
    fn reading_ahead_gives_way_to_everything_that_needs_its_files_or_its_place() {
        let temp = TempLibrary::new();
        let [id, other] = ["a.mp4", "b.mp4"].map(|video| temp.add(video.into()));
        let stopped = std::sync::atomic::AtomicUsize::new(0);
        let count = || stopped.load(std::sync::atomic::Ordering::SeqCst);
        std::thread::scope(|scope| {
            read_ahead(scope, &temp.0, &id, &stopped);
            assert!(!temp.0.is_running());
            // The user types, and works with another dubbing.
            temp.0.change(&id, |p| p.change_lines(vec![LineChange { index: 0, vi: Some("sửa".into()), skip: None, en: None, voice: None, emotion: None }])).unwrap();
            temp.0.change_files(&other, |_| Ok(())).unwrap();
            temp.0.while_idle(|| panic!("it is not idle"));
            assert_eq!(count(), 0);
            read_ahead(scope, &temp.0, &id, &stopped);
            assert_eq!(count(), 1);
            drop(temp.begin(&other).unwrap());
            assert_eq!(count(), 2);
            read_ahead(scope, &temp.0, &id, &stopped);
            temp.0.stop_ahead();
            assert_eq!(count(), 3);
            read_ahead(scope, &temp.0, &id, &stopped);
            temp.0.start_over(&id, |p| { p.listen_again(Language::Chinese); Ok(()) }).unwrap();
            assert_eq!(count(), 4);
            read_ahead(scope, &temp.0, &id, &stopped);
            temp.0.delete(&id).unwrap();
            assert_eq!(count(), 5);
        });
        // It never takes the place of real work.
        let running = temp.begin(&other).unwrap();
        assert!(temp.0.begin_ahead(&other).is_err() && !running.job.is_cancelled());
        drop(running);
        let mut done = false;
        temp.0.while_idle(|| done = true);
        assert!(done && temp.begin(&other).is_ok());
    }

    #[test]
    fn the_user_comes_after_the_step_the_queue_is_at() {
        let temp = TempLibrary::new();
        let [first, second] = ["a.mp4", "b.mp4"].map(|video| temp.add(video.into()));
        let step = temp.0.begin_for_queue(&first).unwrap();
        // It counts as work, and only its own dubbing is locked.
        assert!(temp.0.is_running() && temp.0.begin_ahead(&second).is_err() && temp.0.begin_ahead_when_free(&second).is_none());
        assert!(temp.0.change(&first, |_| Ok(())).is_err() && temp.0.change(&second, |_| Ok(())).is_ok());
        std::thread::scope(|scope| {
            let asked = scope.spawn(|| temp.begin(&second).map(drop));
            while temp.0.waiting().is_none() {
                std::thread::yield_now();
            }
            // A second wish is refused, and the queue does not take the place again.
            assert!(temp.begin(&first).is_err() && !asked.is_finished());
            drop(step);
            asked.join().unwrap().unwrap();
        });
        let step = temp.0.begin_for_queue(&first).unwrap();
        std::thread::scope(|scope| {
            let asked = scope.spawn(|| block_on(temp.0.begin(&second)).map(|running| running.is_some()));
            while temp.0.waiting().is_none() {
                std::thread::yield_now();
            }
            temp.0.cancel();
            assert_eq!(asked.join().unwrap(), Ok(false));
        });
        // Only the wish was cancelled.
        assert!(!step.job.is_cancelled());
        temp.0.cancel();
        assert!(!step.job.is_cancelled());
        drop(step);
        assert!(temp.0.begin_for_queue(&first).is_some());
    }

    #[test]
    fn another_language_forgets_the_lines_and_the_sounds() {
        let temp = TempLibrary::new();
        let id = temp.add("film.mp4".into());
        temp.0.change(&id, |p| { Step::ALL.into_iter().for_each(|step| p.finish(step)); p.trimmed = true; Ok(()) }).unwrap();
        let folder = temp.0.projects.join(&id);
        [ORIGINAL, BACKGROUND, DUBBED, PICTURE].iter().for_each(|name| fs::write(folder.join(name), "x").unwrap());
        let running = temp.begin(&id).unwrap();
        assert!(temp.0.start_over(&id, |p| { p.listen_again(Language::Chinese); Ok(()) }).is_err() && folder.join(ORIGINAL).is_file());
        drop(running);
        temp.0.start_over(&id, |p| { p.listen_again(Language::Chinese); Ok(()) }).unwrap();
        let project = Project::open(&temp.0.projects, &id).unwrap();
        assert_eq!((project.language, project.next_step(), project.lines.len(), project.trimmed), (Language::Chinese, Some(Step::Listen), 0, false));
        assert_eq!([ORIGINAL, BACKGROUND, DUBBED, PICTURE].map(|name| folder.join(name).is_file()), [false, false, false, true]);
    }

    #[test]
    fn edits_survive_a_restart() {
        let temp = TempLibrary::new();
        let id = temp.add("film.mp4".into());
        temp.0.change(&id, |p| p.change_lines(vec![LineChange { index: 0, vi: Some("sửa".into()), skip: None, en: None, voice: None, emotion: None }])).unwrap();
        let reopened = Project::open(&Library::new(temp.0.projects.clone()).projects, &id).unwrap();
        assert_eq!((reopened.lines[0].vi.as_str(), reopened.lines[0].edited), ("sửa", true));
    }

    #[test]
    fn swap_texts_failure_on_disk_leaves_saved_project_untouched() {
        let temp = TempLibrary::new();
        let id = temp.add("film.mp4".into());
        temp.0.change(&id, |p| {
            p.lines[0].spoken = Some("ngắn".into());
            Step::ALL.into_iter().for_each(|step| p.finish(step));
            Ok(())
        }).unwrap();
        let before = Project::open(&temp.0.projects, &id).unwrap();

        // A directory at `project.json.new` deterministically forces `Project::save` to fail on disk.
        let blocker = temp.0.projects.join(&id).join("project.json.new");
        fs::create_dir(&blocker).unwrap();

        let make_swap = || TextSwap {
            index: 0,
            start: 0.0,
            end: 1.0,
            expected: LineText { vi: "một".into(), spoken: Some("ngắn".into()), edited: false },
            next: LineText { vi: "sửa".into(), spoken: Some("sửa ngắn".into()), edited: true },
        };
        let err = temp.0.change(&id, |p| {
            p.swap_texts(vec![make_swap()]);
            Ok(())
        }).unwrap_err();
        assert!(err.contains("Không lưu được"), "{err}");
        assert_eq!(Project::open(&temp.0.projects, &id).unwrap(), before);

        // Once the disk obstacle is gone, retrying the same swap succeeds cleanly.
        fs::remove_dir(&blocker).unwrap();
        temp.0.change(&id, |p| {
            assert!(p.swap_texts(vec![make_swap()]).is_empty());
            Ok(())
        }).unwrap();
        let after = Project::open(&temp.0.projects, &id).unwrap();
        assert_eq!((after.lines[0].vi.as_str(), after.lines[0].spoken.as_deref(), after.lines[0].edited), ("sửa", Some("sửa ngắn"), true));
    }

    #[test]
    fn a_translation_that_waits_is_listed_and_stays_until_it_is_complete() {
        let temp = TempLibrary::new();
        let id = temp.add("film.mp4".into());
        assert!(!temp.0.list()[0].waits_for_review);
        let prepare = |p: &mut Project| {
            p.approved = false;
            [Step::Listen, Step::Translate].into_iter().for_each(|step| p.finish(step));
            p.lines.push(Line::new(1.0, 2.0, "Two.".into()));
            Ok(())
        };
        let waiting = temp.0.change(&id, prepare).unwrap();
        assert!(temp.0.list()[0].waits_for_review);
        // Refused, and nothing on the drive changed.
        assert!(temp.0.change(&id, Project::approve).is_err());
        assert_eq!(Project::open(&temp.0.projects, &id).unwrap(), waiting);
        temp.0.change(&id, |p| p.change_lines(vec![LineChange { index: 1, vi: Some("hai".into()), skip: None, en: None, voice: None, emotion: None }])).unwrap();
        temp.0.change(&id, Project::approve).unwrap();
        assert!(!temp.0.list()[0].waits_for_review && Project::open(&temp.0.projects, &id).unwrap().approved);
    }

    #[test]
    fn a_dubbing_can_have_another_name() {
        let temp = TempLibrary::new();
        let id = temp.add("D:/Phim/film.mp4".into());
        assert_eq!(temp.0.list()[0].title, "film");
        let before = Project::open(&temp.0.projects, &id).unwrap();
        temp.0.change(&id, |p| { p.name = Some("Tập 1".into()); Ok(()) }).unwrap();
        assert_eq!(temp.0.list()[0].title, "Tập 1");
        // Nothing has to be done again.
        let after = Project::open(&temp.0.projects, &id).unwrap();
        assert!(after.next_step() == before.next_step() && after.video == before.video);
    }

    #[test]
    fn deleting_a_dubbing_never_deletes_the_video() {
        let temp = TempLibrary::new();
        fs::create_dir_all(&temp.0.projects).unwrap();
        let video = temp.0.projects.join("film.mp4");
        fs::write(&video, "film").unwrap();
        let (id, other) = (temp.add(video.clone()), temp.add(video.clone()));
        temp.0.delete(&id).unwrap();
        assert!(video.is_file() && Project::open(&temp.0.projects, &other).is_ok() && Project::open(&temp.0.projects, &id).is_err());
        for bad in ["", "..", "a/b", r"..\x"] {
            assert!(temp.0.delete(bad).is_err());
        }
        assert!(video.is_file());
    }

    #[test]
    fn a_damaged_project_is_listed_with_its_problem() {
        let temp = TempLibrary::new();
        assert!(temp.0.list().is_empty());
        let good = temp.add("film.mp4".into());
        let bad = temp.add("film.mp4".into());
        fs::write(temp.0.projects.join(&bad).join("project.json"), "{").unwrap();
        let list = temp.0.list();
        let find = |id: &str| list.iter().find(|s| s.id == id).unwrap();
        assert!(find(&good).problem.is_none() && find(&bad).problem.is_some());
    }

    #[test]
    fn progress_runs_from_start_to_end_whatever_is_left() {
        let from = |first: Step, last: Step| Step::ALL.into_iter().filter(|&s| s >= first && s <= last).collect::<Vec<_>>();
        let all = [
            from(Step::Listen, Step::Write),
            from(Step::Listen, Step::Mix),
            from(Step::Listen, Step::Translate),
            from(Step::Translate, Step::Translate),
            from(Step::Read, Step::Write),
            from(Step::Write, Step::Write),
            // Subtitles only.
            vec![Step::Listen, Step::Translate, Step::Write],
        ];
        for (steps, draws) in all.iter().flat_map(|steps| [(steps, false), (steps, true)]) {
            let seen: Vec<f64> = steps.iter().flat_map(|&s| [0.0, 0.5, 1.0].map(|share| overall(steps, if draws { 0.55 } else { 0.05 }, draws, s, share))).collect();
            assert!(seen[0] == 0.0 && (seen.last().unwrap() - 1.0).abs() < 1e-9 && seen.windows(2).all(|p| p[0] <= p[1] + 1e-9), "{seen:?}");
        }
    }

    #[test]
    fn cancelling_during_precheck_aborts_before_acquiring_run_slot_and_errors_do_not_wait_for_queue() {
        let temp = TempLibrary::new();
        let [first, second] = ["a.mp4", "b.mp4"].map(|video| temp.add(video.into()));

        // A failing precheck returns its error immediately even while the queue holds the slot.
        let queue_step = temp.0.begin_for_queue(&first).unwrap();
        let err = block_on(temp.0.begin_after(&second, |_| async { Err("precheck failed".into()) })).err().unwrap();
        assert_eq!(err, "precheck failed");
        drop(queue_step);

        // Cancelling while the precheck is running returns Ok(None) and never enters the run slot.
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let result = std::thread::scope(|scope| {
            let lib = &temp.0;
            let id = &second;
            let handle = scope.spawn(move || {
                block_on(lib.begin_after(id, |job| async move {
                    entered_tx.send(()).unwrap();
                    let started = std::time::Instant::now();
                    while !job.is_cancelled() && started.elapsed() < Duration::from_secs(2) {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                    Ok(())
                }))
                .map(|opt| opt.is_some())
            });
            entered_rx.recv().unwrap();
            lib.cancel();
            handle.join().unwrap()
        });
        assert_eq!(result, Ok(false), "cancelled precheck must return None instead of starting work");
    }

    #[test]
    fn list_returns_recorded_and_inferred_asked_words() {
        let temp = TempLibrary::new();
        let recorded = temp.add("ep1.mp4".into());
        let legacy_video = temp.add("ep2.mp4".into());
        let legacy_vi = temp.add("ep3.mp4".into());

        temp.0.change(&recorded, |p| {
            p.asked_words = Some(AskedWords::SourceFile);
            Ok(())
        }).unwrap();
        temp.0.change(&legacy_video, |p| {
            p.asked_words = None;
            p.words_from = WordsFrom::Video;
            Ok(())
        }).unwrap();
        temp.0.change(&legacy_vi, |p| {
            p.asked_words = None;
            p.words_from = WordsFrom::Listening;
            p.lines = vec![super::super::project::Line { vi: "Xin chào.".into(), ..super::super::project::Line::new(0.0, 1.0, String::new()) }];
            Ok(())
        }).unwrap();

        let list = temp.0.list();
        let asked = |id: &str| list.iter().find(|s| s.id == id).unwrap().asked_words;
        assert_eq!(asked(&recorded), Some(AskedWords::SourceFile));
        assert_eq!(asked(&legacy_video), Some(AskedWords::Video));
        assert_eq!(asked(&legacy_vi), Some(AskedWords::VietnameseFile));
    }
}
