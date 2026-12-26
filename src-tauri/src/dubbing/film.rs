//! Dubbings that are episodes of a film. The database knows the film, and each episode has a copy of what it needs for
//! its name, so that its video can be written without looking there. Copies that are behind are renewed before a video
//! is written, after the work, and when the app starts.

use super::{
    edit::Settings,
    library::Library,
    project::{Adds, Project},
    remake::{check_length, finished_stem},
    video_names::{episode_title, safe_file_name, Episode},
    write_video::is_same_file,
};
use crate::saved::{checked_name, films::Film, Store};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InFilm {
    pub id: String,
    pub name: String,
    pub episode: Episode,
    pub digits: usize,
    pub folder: PathBuf,
}

impl InFilm {
    pub fn title(&self) -> String {
        episode_title(&self.name, &self.episode, self.digits)
    }
}

impl Film {
    pub fn with(&self, episode: Episode) -> InFilm {
        InFilm { id: self.id.clone(), name: self.name.clone(), episode, digits: self.digits, folder: self.folder.clone() }
    }
}

/// `Đường Về (tiếng Việt)` beside the episodes. `name` was checked.
pub fn folder_for(beside: &Path, name: &str) -> PathBuf {
    beside.join(finished_stem(&safe_file_name(name).unwrap_or_default(), Adds::Both))
}

/// A name for a film, or why it cannot have it.
pub fn film_name(typed: &str) -> Result<String, String> {
    let name = checked_name(typed)?.ok_or("Hãy đặt tên cho phim.")?;
    safe_file_name(&name).ok_or("Tên này không dùng làm tên tệp được. Hãy đặt tên có chữ hoặc số.")?;
    Ok(name)
}

pub fn episodes(library: &Library, film: &str) -> Vec<Project> {
    library.projects().into_iter().filter(|project| project.film.as_ref().is_some_and(|of| of.id == film)).collect()
}

/// Why a film cannot get this video as this episode.
pub fn check_episode(there: &[Project], film: &InFilm, video: &Path) -> Result<(), String> {
    let numbered = there.iter().filter_map(|project| Some((project, &project.film.as_ref()?.episode)));
    for (project, episode) in numbered {
        if is_same_file(&project.video, video) {
            return Err(format!("Video này đã là tập {episode} của phim."));
        }
        if episode.clashes(&film.episode) {
            return Err(format!("Phim đã có tập {episode}."));
        }
    }
    check_length(&film.folder, &safe_file_name(&film.title()).unwrap_or_default())
}

impl Project {
    /// Is called like this film says now. Returns whether anything changed. See `call_anew` for what happens to `output`.
    fn follow(&mut self, film: &Film) -> bool {
        let Some(now) = self.film.as_ref().map(|own| film.with(own.episode.clone())) else { return false };
        if self.film.as_ref() == Some(&now) {
            return false;
        }
        self.call_anew(|project| project.film = Some(now));
        true
    }
}

/// Renews the copy of a project that is being worked on. A film that is not known any more changes nothing.
pub fn renew(store: &Store, project: &mut Project) -> bool {
    let film = project.film.as_ref().and_then(|film| store.film(&film.id).ok());
    film.is_some_and(|film| project.follow(&film))
}

/// Renews the copies of all episodes. One that is being worked on gets it when that is over.
fn renew_all(library: &Library, film: &Film, episodes: &[Project]) {
    for episode in episodes {
        if episode.clone().follow(film) {
            let _ = library.change(&episode.id, |project| {
                project.follow(film);
                Ok(())
            });
        }
    }
}

/// Videos that are there keep their names. So does the folder, once it is there.
pub fn rename_film(store: &Store, library: &Library, id: &str, typed: &str) -> Result<Film, String> {
    let name = film_name(typed)?;
    let mut film = store.film(id)?;
    let beside = film.folder.parent().unwrap_or(Path::new(""));
    if film.folder == folder_for(beside, &film.name) && !film.folder.exists() {
        film.folder = folder_for(beside, &name);
    }
    film.name = name;
    let episodes = episodes(library, id);
    for episode in episodes.iter().filter_map(|project| project.film.as_ref()) {
        check_length(&film.folder, &safe_file_name(&film.with(episode.episode.clone()).title()).unwrap_or_default())?;
    }
    store.rename_film(id, &film.name, &film.folder)?;
    renew_all(library, &film, &episodes);
    Ok(film)
}

/// For videos that are written from now on. Those that are there stay where they are.
pub fn move_film(store: &Store, library: &Library, id: &str, folder: PathBuf) -> Result<Film, String> {
    if !folder.is_dir() {
        return Err(format!("Không tìm thấy thư mục {}.", folder.display()));
    }
    let film = Film { folder, ..store.film(id)? };
    store.rename_film(id, &film.name, &film.folder)?;
    renew_all(library, &film, &episodes(library, id));
    Ok(film)
}

pub fn set_episode(library: &Library, id: &str, episode: Episode) -> Result<Project, String> {
    let project = Project::open(&library.projects, id)?;
    let film = InFilm { episode, ..project.film.clone().ok_or("Video này không thuộc phim nào.")? };
    let others: Vec<_> = episodes(library, &film.id).into_iter().filter(|other| other.id != id).collect();
    check_episode(&others, &film, &project.video)?;
    library.change(id, |project| {
        project.call_anew(|project| project.film = Some(film));
        Ok(())
    })
}

fn refuse_running(library: &Library, episodes: &[Project]) -> Result<(), String> {
    match episodes.iter().find(|episode| library.is_working_on(&episode.id)) {
        Some(episode) => Err(format!("Máy đang làm “{}”. Hãy đợi xong hoặc tạm dừng trước.", episode.title())),
        None => Ok(()),
    }
}

/// The episodes become videos of their own, called as they are now.
pub fn ungroup(store: &Store, library: &Library, id: &str) -> Result<(), String> {
    let episodes = episodes(library, id);
    refuse_running(library, &episodes)?;
    for episode in episodes {
        library.change(&episode.id, |project| {
            let title = project.title();
            project.call_anew(|project| (project.name, project.film) = (Some(title), None));
            Ok(())
        })?;
    }
    store.remove_film(id)
}

/// Calls `delete` for each episode, which tells whether it is gone. The film goes with the last of them.
pub fn delete_film(store: &Store, library: &Library, id: &str, mut delete: impl FnMut(&str) -> Result<bool, String>) -> Result<bool, String> {
    let episodes = episodes(library, id);
    refuse_running(library, &episodes)?;
    let mut all = true;
    for episode in episodes {
        all &= delete(&episode.id)?;
    }
    if all {
        store.remove_film(id)?;
    }
    Ok(all)
}

/// Call it when the app starts. Films the database lost are put together again from their episodes, and names that could
/// not be told to all episodes are told now.
pub fn match_films(store: &Store, library: &Library) -> Result<(), String> {
    let mut films = store.films()?;
    let projects = library.projects();
    for project in &projects {
        let Some(own) = project.film.as_ref().filter(|own| films.iter().all(|film| film.id != own.id)) else { continue };
        // The one used last comes first, and knows best what the user wants.
        let settings: Settings = project.settings();
        let film = Film { id: own.id.clone(), name: own.name.clone(), language: project.language, settings: Some(settings), digits: own.digits, folder: own.folder.clone() };
        store.add_film(&film)?;
        films.push(film);
    }
    for film in &films {
        let own: Vec<_> = projects.iter().filter(|project| project.film.as_ref().is_some_and(|of| of.id == film.id)).cloned().collect();
        renew_all(library, film, &own);
    }
    Ok(())
}

#[cfg(test)]
#[path = "film_tests.rs"]
mod tests;
