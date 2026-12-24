//! What was heard in audio files. The files themselves belong to the user: nothing here changes or deletes them.

use super::{excerpt, now, Store, Trouble};
use crate::stt::{SttModel, Transcript};
use rusqlite::params;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Leaves out the segments, because reading thousands of them for each entry is slow.
pub(super) const LIST: &str = "SELECT id, created_at, source, audio_seconds, excerpt
    FROM transcripts WHERE deleted_at IS NULL ORDER BY created_at DESC, rowid DESC LIMIT ?1";

/// One line of the list.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptEntry {
    pub id: String,
    pub created_at: i64,
    /// The file it came from.
    pub path: PathBuf,
    pub audio_seconds: f64,
    pub excerpt: String,
}

#[derive(Serialize)]
pub struct TranscriptList {
    /// The newest first.
    pub transcripts: Vec<TranscriptEntry>,
    /// How many there are, listed or not.
    pub total: i64,
    pub notice: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedTranscript {
    pub id: String,
    pub created_at: i64,
    pub path: PathBuf,
    pub model: SttModel,
    /// Without the file it can be read, but not transcribed again.
    pub source_exists: bool,
    #[serde(flatten)]
    pub transcript: Transcript,
}

impl Store {
    /// Returns the id and the time.
    pub fn keep_transcript(&self, source: &Path, model: SttModel, transcript: &Transcript) -> Result<(String, i64), String> {
        let (id, created_at) = (uuid::Uuid::new_v4().to_string(), now());
        let segments = serde_json::to_string(&transcript.segments).map_err(|e| e.to_string())?;
        let mut start = String::new();
        for segment in &transcript.segments {
            if start.chars().count() > 200 {
                break;
            }
            start = [start.as_str(), &segment.text].join(" ");
        }
        self.with(|db| {
            db.execute(
                "INSERT INTO transcripts (id, created_at, source, model, audio_seconds, elapsed_seconds, excerpt, bytes, segments)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    created_at,
                    source.to_string_lossy(),
                    model.id(),
                    transcript.audio_seconds,
                    transcript.elapsed_seconds,
                    excerpt(start.trim()),
                    segments.len() as i64,
                    segments
                ],
            )?;
            Ok(())
        })?;
        Ok((id, created_at))
    }

    pub fn transcripts(&self, limit: u32) -> TranscriptList {
        let found = self.with(|db| {
            let total = db.query_row("SELECT count(*) FROM transcripts WHERE deleted_at IS NULL", [], |row| row.get(0))?;
            let mut query = db.prepare(LIST)?;
            let rows = query.query_map([limit], |row| {
                Ok(TranscriptEntry {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    path: row.get::<_, String>(2)?.into(),
                    audio_seconds: row.get(3)?,
                    excerpt: row.get(4)?,
                })
            })?;
            Ok((rows.collect::<Result<Vec<_>, _>>()?, total))
        });
        match found {
            Ok((transcripts, total)) => TranscriptList { transcripts, total, notice: self.notice() },
            Err(problem) => TranscriptList { transcripts: Vec::new(), total: 0, notice: Some(problem) },
        }
    }

    pub fn transcript(&self, id: &str) -> Result<SavedTranscript, String> {
        let mut saved = self.with(|db| {
            let (saved, segments) = db.query_row(
                "SELECT created_at, source, model, audio_seconds, elapsed_seconds, segments FROM transcripts WHERE id = ?1",
                [id],
                |row| {
                    let transcript = Transcript { segments: Vec::new(), audio_seconds: row.get(3)?, elapsed_seconds: row.get(4)? };
                    let saved = SavedTranscript {
                        id: id.to_owned(),
                        created_at: row.get(0)?,
                        path: row.get::<_, String>(1)?.into(),
                        model: SttModel::from_id(&row.get::<_, String>(2)?),
                        source_exists: false,
                        transcript,
                    };
                    Ok((saved, row.get::<_, String>(5)?))
                },
            )?;
            let segments = serde_json::from_str(&segments).map_err(|e| Trouble::Other(e.to_string()))?;
            Ok(SavedTranscript { transcript: Transcript { segments, ..saved.transcript }, ..saved })
        })?;
        // Outside the lock: a network drive that is gone takes long to answer.
        saved.source_exists = saved.path.is_file();
        Ok(saved)
    }
}
