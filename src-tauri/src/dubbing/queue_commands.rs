//! Commands for the queue of videos.

use super::{
    commands::make_project,
    edit::Settings,
    library::Library,
    project::{Language, Project},
    queue_worker::{tell, view, Queue, QueueView},
    studio::Studio,
    tools::check_models,
    write_video::is_same_file,
};
use crate::{commands::blocking, paths::DataRoot, saved::Store};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

/// The queue, with pictures the window may show.
#[tauri::command]
pub async fn dubbing_queue(app: AppHandle) -> Result<QueueView, String> {
    blocking(move || {
        let view = view(&app);
        for picture in view.items.iter().filter_map(|item| item.dubbing.picture.as_ref()) {
            let _ = app.asset_protocol_scope().allow_file(picture);
        }
        Ok(view)
    })
    .await
}

#[derive(Serialize)]
pub struct Refused {
    video: PathBuf,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    ids: Vec<String>,
    /// Videos that cannot be dubbed. The others were added all the same.
    refused: Vec<Refused>,
    /// Why the whole queue may not get done. It works as far as it can.
    lacks_space: Option<String>,
}

/// Makes a project for each video, all with the same settings, puts them at the end of the queue and lets it go on.
#[tauri::command]
pub async fn add_to_dubbing_queue(app: AppHandle, videos: Vec<PathBuf>, language: Language, settings: Settings, stop_for_review: bool) -> Result<Added, String> {
    blocking(move || {
        check_models(&app.state::<DataRoot>(), language)?;
        let (store, library, queue) = (app.state::<Store>(), app.state::<Library>(), app.state::<Queue>());
        let projects = &library.projects;
        let known = store.dubbing_queue()?;
        let mut known: Vec<PathBuf> = known.iter().filter_map(|place| Project::open(projects, &place.id).ok()).map(|project| project.video).collect();
        let mut added = Added { ids: Vec::new(), refused: Vec::new(), lacks_space: None };
        for video in videos {
            let is_known = known.iter().any(|other| is_same_file(other, &video));
            let made = if is_known {
                Err("Video này đã có trong hàng đợi.".to_owned())
            } else {
                make_project(&app, video.clone(), language, settings.clone(), stop_for_review)
            };
            match made.and_then(|project| store.add_to_queue(&project.id).map(|()| project.id)) {
                Ok(id) => {
                    added.ids.push(id);
                    known.push(video);
                    // Work can begin while the others are still looked at.
                    queue.go();
                    tell(&app);
                }
                Err(reason) => added.refused.push(Refused { video, reason }),
            }
        }
        added.lacks_space = lacks_space(&app, projects)?;
        Ok(added)
    })
    .await
}

/// Each video alone may still fit where all of them do not.
fn lacks_space(app: &AppHandle, projects: &Path) -> Result<Option<String>, String> {
    let queue = app.state::<Store>().dubbing_queue()?;
    let left: Vec<_> = queue.iter().filter(|place| place.problem.is_none()).filter_map(|place| Project::open(projects, &place.id).ok()).collect();
    Ok(app.state::<Studio>().check_space_for_all(&left).err())
}

#[tauri::command]
pub fn start_dubbing_queue(app: AppHandle, queue: State<Queue>) {
    queue.go();
    tell(&app);
}

/// Stops within a few seconds. What the step it is at has not saved is done again later.
#[tauri::command]
pub fn pause_dubbing_queue(app: AppHandle, queue: State<Queue>) {
    queue.pause();
    tell(&app);
}

/// These come first, in this order.
#[tauri::command]
pub async fn order_dubbing_queue(app: AppHandle, ids: Vec<String>) -> Result<(), String> {
    blocking(move || {
        app.state::<Store>().order_queue(&ids)?;
        tell(&app);
        Ok(())
    })
    .await
}

/// The dubbing itself stays, with all that was done.
#[tauri::command]
pub async fn remove_from_dubbing_queue(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || leave_queue(&app, &id)).await
}

/// Before a dubbing is deleted too: its place would lead nowhere.
pub fn leave_queue(app: &AppHandle, id: &str) -> Result<(), String> {
    app.state::<Store>().remove_from_queue(id)?;
    app.state::<Queue>().leave(id);
    tell(app);
    Ok(())
}

/// Takes one that failed in again.
#[tauri::command]
pub async fn retry_in_dubbing_queue(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        app.state::<Store>().set_queue_problem(&id, None)?;
        app.state::<Queue>().go();
        tell(&app);
        Ok(())
    })
    .await
}
