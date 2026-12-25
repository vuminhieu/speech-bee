//! Texts read aloud, with their sound in one WAV file each.

use super::{excerpt, now, Store, Trouble};
use rusqlite::params;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub struct NewReading {
    pub text: String,
    pub voice_id: String,
    pub voice_name: String,
    pub speed: f64,
    pub seconds: f64,
    pub elapsed_seconds: f64,
    pub peaks: Vec<f32>,
}

/// One line of the list. Text and outline can be long, so `Store::reading` has those.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub id: String,
    pub created_at: i64,
    /// Given by the user.
    pub name: Option<String>,
    pub excerpt: String,
    /// The same for readings of the same text.
    pub text_hash: String,
    pub voice_id: String,
    pub voice_name: String,
    pub speed: f64,
    pub seconds: f64,
    pub elapsed_seconds: f64,
    pub path: PathBuf,
    /// False when the file is gone or was cut off.
    pub has_sound: bool,
}

#[derive(Serialize)]
pub struct ReadingList {
    /// The newest first.
    pub readings: Vec<Reading>,
    /// How many there are, listed or not.
    pub total: i64,
    pub notice: Option<String>,
}

#[derive(Serialize)]
pub struct ReadingDetails {
    pub text: String,
    pub peaks: Vec<f32>,
}

impl Store {
    /// Moves the sound to the saved ones and lists it. When that fails the reading is still good
    /// until the app closes, and the reason is returned with it.
    pub fn keep_reading(&self, new: &NewReading, wav: &Path) -> (Reading, Option<String>) {
        let hash = Sha256::digest(new.text.trim()).iter().map(|b| format!("{b:02x}")).collect();
        let mut reading = Reading {
            id: uuid::Uuid::new_v4().to_string(),
            created_at: now(),
            name: None,
            excerpt: excerpt(&new.text),
            text_hash: hash,
            voice_id: new.voice_id.clone(),
            voice_name: new.voice_name.clone(),
            speed: new.speed,
            seconds: new.seconds,
            elapsed_seconds: new.elapsed_seconds,
            path: wav.to_path_buf(),
            has_sound: true,
        };
        let problem = self.save(&mut reading, new, wav).err();
        (reading, problem)
    }

    fn save(&self, reading: &mut Reading, new: &NewReading, wav: &Path) -> Result<(), String> {
        let unsaved = |e: io::Error| format!("Không lưu được âm thanh: {e}");
        // On the disk before the list says so, or a power failure leaves an entry with a broken file.
        let file = fs::OpenOptions::new().write(true).open(wav).map_err(unsaved)?;
        file.sync_all().map_err(unsaved)?;
        let bytes = file.metadata().map_err(unsaved)?.len();
        drop(file);
        let peaks = serde_json::to_string(&new.peaks).map_err(|e| e.to_string())?;
        let kept = self.sound(&reading.id);
        self.with(|db| {
            let change = db.transaction()?;
            change.execute(
                "INSERT INTO readings (id, created_at, text, text_hash, excerpt, voice_id, voice_name, speed, seconds, elapsed_seconds, bytes, peaks)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    reading.id,
                    reading.created_at,
                    new.text,
                    reading.text_hash,
                    reading.excerpt,
                    new.voice_id,
                    new.voice_name,
                    new.speed,
                    new.seconds,
                    new.elapsed_seconds,
                    bytes as i64,
                    peaks
                ],
            )?;
            fs::create_dir_all(self.sounds())?;
            fs::rename(wav, &kept)?;
            reading.path = kept.clone();
            change.commit().map_err(|e| {
                if fs::rename(&kept, wav).is_ok() {
                    reading.path = wav.to_path_buf();
                }
                Trouble::from(e)
            })
        })
    }

    pub fn readings(&self, limit: u32) -> ReadingList {
        let found = self.with(|db| {
            let total = db.query_row("SELECT count(*) FROM readings WHERE deleted_at IS NULL", [], |row| row.get(0))?;
            let mut query = db.prepare(
                "SELECT id, created_at, excerpt, text_hash, voice_id, voice_name, speed, seconds, elapsed_seconds, bytes, name
                 FROM readings WHERE deleted_at IS NULL ORDER BY created_at DESC, rowid DESC LIMIT ?1",
            )?;
            let rows = query.query_map([limit], |row| {
                let id: String = row.get(0)?;
                let path = self.sound(&id);
                let bytes: i64 = row.get(9)?;
                Ok(Reading {
                    has_sound: fs::metadata(&path).is_ok_and(|file| file.len() == bytes as u64),
                    path,
                    id,
                    created_at: row.get(1)?,
                    excerpt: row.get(2)?,
                    text_hash: row.get(3)?,
                    voice_id: row.get(4)?,
                    voice_name: row.get(5)?,
                    speed: row.get(6)?,
                    seconds: row.get(7)?,
                    elapsed_seconds: row.get(8)?,
                    name: row.get(10)?,
                })
            })?;
            Ok((rows.collect::<Result<Vec<_>, _>>()?, total))
        });
        match found {
            Ok((readings, total)) => ReadingList { readings, total, notice: self.notice() },
            Err(problem) => ReadingList { readings: Vec::new(), total: 0, notice: Some(problem) },
        }
    }

    pub fn reading(&self, id: &str) -> Result<ReadingDetails, String> {
        let (text, peaks) = self.with(|db| {
            Ok(db.query_row("SELECT text, peaks FROM readings WHERE id = ?1", [id], |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))?)
        })?;
        // Without its outline a reading can still be played.
        Ok(ReadingDetails { text, peaks: serde_json::from_str(&peaks).unwrap_or_default() })
    }
}
