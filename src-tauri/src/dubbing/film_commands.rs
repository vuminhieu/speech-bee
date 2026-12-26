//! Commands for films with several episodes. New episodes come in through `add_to_dubbing_queue`.

use super::{
    commands::{shown, Dubbing},
    edit::Settings,
    exports::{to_recycle_bin, Deleted},
    film::{delete_film, episodes, move_film, rename_film, set_episode, ungroup},
    library::Library,
    queue_commands::{leave_queue, Sharing},
    queue_worker::tell,
};
use crate::{commands::{blocking, explore}, saved::{films::Film, Store}};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// The newest comes first. Also those without any episode left: their settings are for the next ones.
#[tauri::command]
pub async fn list_films(app: AppHandle) -> Result<Vec<Film>, String> {
    blocking(move || app.state::<Store>().films()).await
}

/// Videos that are written from then on have the name too. An episode that is being worked on gets it when that is over,
/// but before its video is written.
#[tauri::command]
pub async fn rename_dubbing_film(app: AppHandle, id: String, name: String) -> Result<Film, String> {
    blocking(move || {
        let film = rename_film(&app.state::<Store>(), &app.state::<Library>(), &id, &name)?;
        tell(&app);
        Ok(film)
    })
    .await
}

/// For videos that are written from then on.
#[tauri::command]
pub async fn change_film_folder(app: AppHandle, id: String, folder: PathBuf) -> Result<Film, String> {
    blocking(move || move_film(&app.state::<Store>(), &app.state::<Library>(), &id, folder)).await
}

/// Only for episodes that are added later. `share_film_names` tells the names to those that are there.
#[tauri::command]
pub async fn change_film_settings(app: AppHandle, id: String, settings: Settings) -> Result<(), String> {
    blocking(move || app.state::<Store>().set_film_settings(&id, &settings)).await
}

fn with_film_names<T>(app: &AppHandle, id: &str, act: impl FnOnce(Sharing) -> T) -> Result<T, String> {
    let film = app.state::<Store>().film(id)?;
    let settings = film.settings.ok_or("Không đọc được tùy chọn của phim này. Hãy chọn lại rồi lưu.")?;
    Ok(act(Sharing { film: Some(id), language: film.language, names: &settings.names, notes: &settings.notes }))
}

/// How many episodes that are not approved would change if they got the names and notes of the film.
#[tauri::command]
pub async fn count_without_film_names(app: AppHandle, id: String) -> Result<usize, String> {
    blocking(move || with_film_names(&app, &id, |sharing| sharing.count(&app))).await
}

/// Only adds names: one that was taken out of the film stays where it is.
#[tauri::command]
pub async fn share_film_names(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || with_film_names(&app, &id, |sharing| sharing.give(&app))).await
}

#[tauri::command]
pub async fn set_dubbing_episode(app: AppHandle, id: String, episode: String) -> Result<Dubbing, String> {
    blocking(move || {
        let project = set_episode(&app.state::<Library>(), &id, episode.parse()?)?;
        tell(&app);
        Ok(shown(&app, project))
    })
    .await
}

/// The episodes stay, each on its own and called as before.
#[tauri::command]
pub async fn ungroup_film(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        let done = ungroup(&app.state::<Store>(), &app.state::<Library>(), &id);
        tell(&app);
        done
    })
    .await
}

/// Never the originals. `with_videos` moves finished ones to the recycle bin; an episode stays when one of them is refused.
#[tauri::command]
pub async fn delete_dubbing_film(app: AppHandle, id: String, with_videos: bool) -> Result<Deleted, String> {
    blocking(move || {
        let library = app.state::<Library>();
        let mut result = Deleted { deleted: false, trashed: Vec::new(), kept: Vec::new() };
        let delete = |episode: &str| {
            let is_gone = if with_videos {
                let mut one = library.delete_with_videos(episode, to_recycle_bin)?;
                result.trashed.append(&mut one.trashed);
                result.kept.append(&mut one.kept);
                one.deleted
            } else {
                library.delete(episode).map(|()| true)?
            };
            if is_gone {
                let _ = leave_queue(&app, episode);
            }
            Ok(is_gone)
        };
        let all = delete_film(&app.state::<Store>(), &library, &id, delete)?;
        result.deleted = all;
        Ok(result)
    })
    .await
}

/// Fails before the first video was written there.
#[tauri::command]
pub async fn show_film_folder(app: AppHandle, id: String) -> Result<(), String> {
    blocking(move || {
        let film = app.state::<Store>().film(&id)?;
        let last = episodes(&app.state::<Library>(), &id).into_iter().find_map(|episode| super::remake::last_video(&episode).map(ToOwned::to_owned));
        match last {
            _ if film.folder.is_dir() => explore(&film.folder, ""),
            // The user may have saved them somewhere else.
            Some(video) => explore(&video, "/select,"),
            None => Err("Phim này chưa có video nào được ghi ra.".into()),
        }
    })
    .await
}
