//! What the user decided about voices: favorites, hidden ones, and other names for those that come with the engine.
//! Voices nobody changed have no row.

use super::Store;
use crate::tts::VoiceList;
use rusqlite::params;
use std::collections::HashMap;

struct Choice {
    name: Option<String>,
    favorite: bool,
    hidden: bool,
}

impl Store {
    /// Adds what the user decided. Without the database the voices stay as the engine knows them.
    pub fn with_voice_choices(&self, mut list: VoiceList) -> VoiceList {
        let mut choices = self.voice_choices().unwrap_or_default();
        for voice in &mut list.voices {
            let Some(choice) = choices.remove(&voice.id) else { continue };
            voice.favorite = choice.favorite;
            // Voices of the user can be deleted instead, and have their name in their own file.
            if !voice.custom {
                voice.hidden = choice.hidden;
                if let Some(name) = choice.name.filter(|name| *name != voice.name) {
                    voice.original_name = Some(std::mem::replace(&mut voice.name, name));
                }
            }
        }
        list
    }

    fn voice_choices(&self) -> Result<HashMap<String, Choice>, String> {
        self.with(|db| {
            let mut query = db.prepare("SELECT id, name, favorite, hidden FROM voices")?;
            let rows = query.query_map([], |row| Ok((row.get(0)?, Choice { name: row.get(1)?, favorite: row.get(2)?, hidden: row.get(3)? })))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Leaves alone what is `None`.
    pub fn mark_voice(&self, id: &str, favorite: Option<bool>, hidden: Option<bool>) -> Result<(), String> {
        self.with(|db| {
            db.execute(
                "INSERT INTO voices (id, favorite, hidden) VALUES (?1, coalesce(?2, 0), coalesce(?3, 0))
                 ON CONFLICT (id) DO UPDATE SET favorite = coalesce(?2, favorite), hidden = coalesce(?3, hidden)",
                params![id, favorite, hidden],
            )?;
            Ok(())
        })
    }

    /// Another name for a voice of the engine. `None` brings back its own.
    pub fn name_voice(&self, id: &str, name: Option<&str>) -> Result<(), String> {
        self.with(|db| {
            db.execute(
                "INSERT INTO voices (id, name, favorite, hidden) VALUES (?1, ?2, 0, 0) ON CONFLICT (id) DO UPDATE SET name = ?2",
                params![id, name],
            )?;
            Ok(())
        })
    }

    /// After the voice itself was deleted.
    pub fn forget_voice(&self, id: &str) -> Result<(), String> {
        self.with(|db| {
            let change = db.transaction()?;
            change.execute("DELETE FROM voices WHERE id = ?1", [id])?;
            // Otherwise it would come back at the next start.
            change.execute("DELETE FROM own_voices WHERE id = ?1", [id])?;
            Ok(change.commit()?)
        })
    }
}
