//! Films with several episodes: what they are called, and what new episodes start with. Which dubbings belong to one
//! stands in those, together with a copy of the name, so that a film can be put together again without this.

use super::{now, Store};
use crate::dubbing::{edit::Settings, project::Language};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize)]
pub struct Film {
    pub id: String,
    pub name: String,
    pub language: Language,
    /// What new episodes start with. `None` when it cannot be understood.
    pub settings: Option<Settings>,
    /// How many digits the numbers of its episodes have. Never changes, so that all files are sorted alike.
    pub digits: usize,
    /// Where its videos go. It is only made when the first one is written.
    pub folder: PathBuf,
}

fn films(db: &Connection, id: Option<&str>) -> rusqlite::Result<Vec<Film>> {
    let mut query = db.prepare("SELECT id, name, language, settings, digits, folder FROM films WHERE ?1 IS NULL OR id = ?1 ORDER BY created_at DESC, rowid DESC")?;
    let rows = query.query_map([id], |row| {
        Ok(Film {
            id: row.get(0)?,
            name: row.get(1)?,
            language: serde_json::from_str(&row.get::<_, String>(2)?).unwrap_or_default(),
            settings: serde_json::from_str(&row.get::<_, String>(3)?).ok(),
            digits: row.get::<_, u32>(4)? as usize,
            folder: PathBuf::from(row.get::<_, String>(5)?),
        })
    })?;
    rows.collect()
}

impl Store {
    /// The newest comes first.
    pub fn films(&self) -> Result<Vec<Film>, String> {
        self.with(|db| Ok(films(db, None)?))
    }

    pub fn film(&self, id: &str) -> Result<Film, String> {
        self.with(|db| Ok(films(db, Some(id))?))?.pop().ok_or_else(|| "Không tìm thấy phim này.".into())
    }

    pub fn add_film(&self, film: &Film) -> Result<(), String> {
        let (language, settings) = (to_text(&film.language)?, to_text(&film.settings)?);
        let add = "INSERT INTO films (id, created_at, name, language, settings, digits, folder) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
        self.with(|db| Ok(db.execute(add, params![film.id, now(), film.name, language, settings, film.digits as u32, film.folder.to_string_lossy()]).map(drop)?))
    }

    pub fn rename_film(&self, id: &str, name: &str, folder: &Path) -> Result<(), String> {
        self.with(|db| Ok(db.execute("UPDATE films SET name = ?2, folder = ?3 WHERE id = ?1", params![id, name, folder.to_string_lossy()]).map(drop)?))
    }

    pub fn set_film_settings(&self, id: &str, settings: &Settings) -> Result<(), String> {
        let settings = to_text(settings)?;
        self.with(|db| Ok(db.execute("UPDATE films SET settings = ?2 WHERE id = ?1", params![id, settings]).map(drop)?))
    }

    /// Its dubbings are not touched.
    pub fn remove_film(&self, id: &str) -> Result<(), String> {
        self.with(|db| Ok(db.execute("DELETE FROM films WHERE id = ?1", [id]).map(drop)?))
    }
}

fn to_text(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dubbing::project::{Kind, Project}, saved::{connect, DATABASE, STEPS}};
    use std::{fs, time::Duration};

    struct Temp(PathBuf);

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn temp() -> Temp {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        Temp(folder)
    }

    fn film(id: &str) -> Film {
        let mut project = Project::new("a.mp4".into(), Kind::Film, "giọng".into());
        project.notes = "Lan là chị".into();
        Film { id: id.into(), name: "Đường Về".into(), language: Language::Chinese, settings: Some(project.settings()), digits: 3, folder: "D:/Phim/Đường Về (tiếng Việt)".into() }
    }

    #[test]
    fn films_survive_a_restart_and_can_be_changed() {
        let temp = temp();
        let store = Store::open(&temp.0);
        store.add_film(&film("a")).unwrap();
        store.add_film(&film("b")).unwrap();
        store.rename_film("a", "Đường Về Nhà", Path::new("D:/x")).unwrap();
        let mut settings = film("a").settings.unwrap();
        settings.voice = "khác".into();
        store.set_film_settings("a", &settings).unwrap();
        store.close();
        let store = Store::open(&temp.0);
        assert_eq!(store.films().unwrap().iter().map(|film| &*film.id).collect::<String>(), "ba");
        let (a, b) = (store.film("a").unwrap(), store.film("b").unwrap());
        let settings = a.settings.unwrap();
        assert_eq!((&*a.name, a.digits, a.language, &*settings.voice, &*settings.notes), ("Đường Về Nhà", 3, Language::Chinese, "khác", "Lan là chị"));
        assert!(a.folder == Path::new("D:/x") && b.name == "Đường Về" && b.folder == film("b").folder);
        store.remove_film("a").unwrap();
        assert!(store.film("a").is_err() && store.films().unwrap().len() == 1);
    }

    #[test]
    fn a_film_whose_settings_cannot_be_understood_is_still_there() {
        let temp = temp();
        let store = Store::open(&temp.0);
        store.add_film(&film("a")).unwrap();
        store.with(|db| Ok(db.execute("UPDATE films SET settings = '{', language = 'x'", [])?)).unwrap();
        let film = store.film("a").unwrap();
        assert!(film.settings.is_none() && film.name == "Đường Về");
    }

    #[test]
    fn a_database_from_before_there_were_films_keeps_what_it_has() {
        let temp = temp();
        let before = STEPS.iter().position(|step| step.contains("CREATE TABLE films")).unwrap();
        let old = connect(&temp.0.join(DATABASE), Duration::from_secs(1), &STEPS[..before]).ok().unwrap();
        old.execute("INSERT INTO dubbing_queue (id, place) VALUES ('a', 1)", []).unwrap();
        drop(old);
        let store = Store::open(&temp.0);
        assert!(store.dubbing_queue().unwrap()[0].id == "a" && store.films().unwrap().is_empty());
        store.add_film(&film("a")).unwrap();
    }
}
