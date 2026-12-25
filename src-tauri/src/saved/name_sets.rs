//! Names and notes the user keeps for several videos, for example all parts of a series. A dubbing gets a copy, so
//! changing or deleting a set changes no video.

use super::{checked_name, now, Store};
use crate::dubbing::project::{Language, Name};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct NameSet {
    pub id: String,
    pub name: String,
    /// Names are written down in another way for each language.
    pub language: Language,
    pub names: Vec<Name>,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct NameSetInput {
    pub name: String,
    pub language: Language,
    pub names: Vec<Name>,
    pub notes: String,
}

impl Store {
    /// The one saved last comes first.
    pub fn name_sets(&self) -> Result<Vec<NameSet>, String> {
        self.with(|db| {
            let mut query = db.prepare("SELECT id, name, language, names, notes FROM name_sets ORDER BY created_at DESC, rowid DESC")?;
            let mut rows = query.query([])?;
            let mut sets = Vec::new();
            while let Some(row) = rows.next()? {
                let (language, names): (String, String) = (row.get(2)?, row.get(3)?);
                // What cannot be understood is left out, but stays.
                if let (Ok(language), Ok(names)) = (serde_json::from_str(&language), serde_json::from_str(&names)) {
                    sets.push(NameSet { id: row.get(0)?, name: row.get(1)?, language, names, notes: row.get(4)? });
                }
            }
            Ok(sets)
        })
    }

    /// Takes the place of the one with the same name and language.
    pub fn save_name_set(&self, set: NameSetInput) -> Result<(), String> {
        let name = checked_name(&set.name)?.ok_or("Hãy đặt tên cho bộ tên.")?;
        let names: Vec<Name> = set.names.into_iter().filter(|name| !name.name.trim().is_empty() || !name.heard.trim().is_empty()).collect();
        let notes = set.notes.trim();
        if names.is_empty() && notes.is_empty() {
            return Err("Chưa có tên hay ghi chú nào để lưu.".into());
        }
        let language = serde_json::to_string(&set.language).map_err(|e| e.to_string())?;
        let names = serde_json::to_string(&names).map_err(|e| e.to_string())?;
        self.with(|db| {
            // SQLite itself only knows capital letters of English.
            db.execute(
                "INSERT INTO name_sets (id, created_at, language, name, name_key, names, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (language, name_key) DO UPDATE SET created_at = ?2, name = ?4, names = ?6, notes = ?7",
                params![uuid::Uuid::new_v4().to_string(), now(), language, name, name.to_lowercase(), names, notes],
            )?;
            Ok(())
        })
    }

    pub fn delete_name_set(&self, id: &str) -> Result<(), String> {
        self.with(|db| Ok(db.execute("DELETE FROM name_sets WHERE id = ?1", [id])?)).map(drop)
    }
}
