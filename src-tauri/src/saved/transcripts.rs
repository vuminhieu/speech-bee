//! What was heard in audio files. The files themselves belong to the user: nothing here changes or deletes them.

use super::{excerpt, now, Store, Trouble};
use crate::stt::{Segment, SttModel, Transcript};
use rusqlite::params;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Leaves out the segments, because reading thousands of them for each entry is slow.
pub(super) const LIST: &str = "SELECT id, created_at, source, audio_seconds, excerpt, name
    FROM transcripts WHERE deleted_at IS NULL ORDER BY created_at DESC, rowid DESC LIMIT ?1";

/// One line of the list.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptEntry {
    pub id: String,
    pub created_at: i64,
    /// Given by the user.
    pub name: Option<String>,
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
    pub name: Option<String>,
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
                    beginning(&transcript.segments),
                    segments.len() as i64,
                    segments
                ],
            )?;
            Ok(())
        })?;
        Ok((id, created_at))
    }

    /// Corrects what was heard. The line keeps its time, also when nothing is left of it.
    pub fn change_transcript(&self, id: &str, index: usize, text: &str) -> Result<(), String> {
        self.with(|db| {
            let change = db.transaction()?;
            let saved: String = change.query_row("SELECT segments FROM transcripts WHERE id = ?1", [id], |row| row.get(0))?;
            let mut segments: Vec<Segment> = serde_json::from_str(&saved).map_err(|e| Trouble::Other(e.to_string()))?;
            let segment = segments.get_mut(index).ok_or_else(|| Trouble::Other("không có câu này".into()))?;
            segment.text = text.trim().to_owned();
            let new = serde_json::to_string(&segments).map_err(|e| Trouble::Other(e.to_string()))?;
            change.execute(
                "UPDATE transcripts SET segments = ?2, bytes = ?3, excerpt = ?4 WHERE id = ?1",
                params![id, new, new.len() as i64, beginning(&segments)],
            )?;
            Ok(change.commit()?)
        })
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
                    name: row.get(5)?,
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
                "SELECT created_at, source, model, audio_seconds, elapsed_seconds, segments, name FROM transcripts WHERE id = ?1",
                [id],
                |row| {
                    let transcript = Transcript { segments: Vec::new(), audio_seconds: row.get(3)?, elapsed_seconds: row.get(4)? };
                    let saved = SavedTranscript {
                        id: id.to_owned(),
                        created_at: row.get(0)?,
                        name: row.get(6)?,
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

fn beginning(segments: &[Segment]) -> String {
    let mut start = String::new();
    for segment in segments {
        if start.chars().count() > 200 {
            break;
        }
        start = [start.as_str(), &segment.text].join(" ");
    }
    excerpt(start.trim())
}
