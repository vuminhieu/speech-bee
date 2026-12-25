//! Copies of the voices the user made. The engine only knows files next to itself, and those are gone when the app is
//! installed somewhere else or its folder is deleted.

use super::Store;
use crate::tts::{check_voice_id, write_voice_file};
use rusqlite::{params, Connection};
use serde::de::IgnoredAny;
use std::{collections::BTreeMap, fs, io, path::Path};

/// Letter by letter as in the file: other numbers would be another voice. `None` when the file is damaged.
fn contents(file: &Path) -> io::Result<Option<String>> {
    let text = String::from_utf8(fs::read(file)?).ok();
    Ok(text.filter(|text| serde_json::from_str::<BTreeMap<String, IgnoredAny>>(text).is_ok_and(|voice| voice.contains_key("name"))))
}

fn keep(db: &Connection, id: &str, contents: &str) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO own_voices (id, contents) VALUES (?1, ?2) ON CONFLICT (id) DO UPDATE SET contents = ?2 WHERE contents <> ?2",
        params![id, contents],
    )
    .map(drop)
}

impl Store {
    /// After a voice was made or changed.
    pub fn keep_own_voice(&self, folder: &Path, id: &str) -> Result<(), String> {
        check_voice_id(id)?;
        let contents = contents(&folder.join(format!("{id}.json"))).map_err(|e| e.to_string())?.ok_or("Tệp giọng bị hỏng.")?;
        self.with(|db| Ok(keep(db, id, &contents)?))
    }

    /// Copies all voices in the folder, and brings back those whose file is missing or damaged.
    /// Must not run while a voice is being deleted.
    pub fn match_own_voices(&self, folder: &Path) -> Result<(), String> {
        let files = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
        let found: Vec<(String, String)> = files
            .filter(|file| file.extension().is_some_and(|extension| extension == "json"))
            .filter_map(|file| Some((file.file_stem()?.to_str()?.to_owned(), contents(&file).ok()??)))
            .filter(|(id, _)| check_voice_id(id).is_ok())
            .collect();
        let kept = self.with(|db| {
            let change = db.transaction()?;
            for (id, contents) in &found {
                keep(&change, id, contents)?;
            }
            change.commit()?;
            let mut query = db.prepare("SELECT id, contents FROM own_voices")?;
            let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<Result<Vec<(String, String)>, _>>()?)
        })?;
        let mut result = Ok(());
        for (id, kept) in kept.iter().filter(|(id, _)| check_voice_id(id).is_ok()) {
            let file = folder.join(format!("{id}.json"));
            let is_lost = match contents(&file) {
                Ok(contents) => contents.is_none(),
                // One that cannot be read right now may be fine.
                Err(e) => e.kind() == io::ErrorKind::NotFound,
            };
            if is_lost {
                if let Err(e) = fs::create_dir_all(folder).and_then(|()| write_voice_file(&file, kept.as_bytes())) {
                    result = Err(format!("Không ghi lại được giọng {id}: {e}"));
                }
            }
        }
        result
    }
}
