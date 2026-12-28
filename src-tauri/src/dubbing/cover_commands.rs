//! Finds the subtitles in the picture of a video, so that the user does not have to draw where to cover them.

use super::{cover_times::Area, job::Job, project::Language, studio::Studio};
use crate::commands::blocking;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};
use tauri::{AppHandle, Manager, State};

/// The search that is running. Only the newest one is of interest.
#[derive(Default)]
pub struct Search(Mutex<Arc<Job>>);

impl Search {
    /// Ends the one before.
    fn start(&self) -> Arc<Job> {
        let job = Arc::new(Job::default());
        std::mem::replace(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner), job.clone()).cancel();
        job
    }
}

/// Where a video has subtitles in this language in its picture. `None` when it has none.
#[tauri::command]
pub async fn find_original_subtitles(app: AppHandle, video: PathBuf, language: Language) -> Result<Option<Area>, String> {
    let job = app.state::<Search>().start();
    blocking(move || app.state::<Studio>().find_subtitles(&video, language, &job)).await
}

#[tauri::command]
pub fn stop_finding_subtitles(search: State<Search>) {
    search.start();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_search_ends_the_one_before() {
        let search = Search::default();
        let first = search.start();
        assert!(!first.is_cancelled());
        assert!(!search.start().is_cancelled() && first.is_cancelled());
    }
}
