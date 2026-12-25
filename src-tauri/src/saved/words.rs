//! How the user wants words to be read. The words of the app itself are not in here, only the changes to them.

use super::{now, Store, Trouble};
use crate::pronunciation::{checked, original, table, SavedWord, Word, WordInput, Words};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::Serialize;

#[derive(Serialize)]
pub struct WordList {
    pub words: Vec<Word>,
    /// Why changes cannot be saved.
    pub notice: Option<String>,
}

impl Store {
    pub fn word_list(&self) -> WordList {
        match self.with(|db| Ok(saved(db)?)) {
            Ok(saved) => WordList { words: table(saved), notice: self.notice() },
            // The app still knows its own words.
            Err(notice) => WordList { words: table(Vec::new()), notice: Some(notice) },
        }
    }

    /// For one piece of work: whoever holds them is not disturbed by later changes.
    pub fn words(&self) -> Words {
        Words::new(&self.word_list().words)
    }

    /// Adds or changes a line. Of the app's words only the reading can be changed, not the spelling.
    pub fn save_word(&self, input: WordInput) -> Result<(), String> {
        self.with(|db| {
            // Nobody may add the same word between the check and the change.
            let change = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let table = table(saved(&change)?);
            let theirs = input.id.as_deref().and_then(original);
            let input = match &theirs {
                Some(word) => WordInput { written: word.written.clone(), ..input },
                None => input,
            };
            let word = match checked(input, &table) {
                Ok(word) => word,
                Err(problem) => return Ok(Err(problem)),
            };
            let done = match (&theirs, &word.id) {
                (Some(theirs), _) if (&theirs.spoken, theirs.english, true) == (&word.spoken, word.english, word.enabled) => {
                    change.execute("DELETE FROM words WHERE built_in = ?1", [&theirs.id])?;
                    1
                }
                (Some(_), _) => change.execute(
                    "INSERT INTO words (id, created_at, built_in, written, spoken, english, enabled) VALUES (lower(hex(randomblob(16))), ?2, ?1, ?3, ?4, ?5, ?6)
                     ON CONFLICT (built_in) DO UPDATE SET written = ?3, spoken = ?4, english = ?5, enabled = ?6",
                    params![word.id, now(), word.written, word.spoken, word.english, word.enabled],
                )?,
                (None, Some(id)) => change.execute(
                    "UPDATE words SET written = ?2, spoken = ?3, english = ?4, enabled = ?5 WHERE id = ?1",
                    params![id, word.written, word.spoken, word.english, word.enabled],
                )?,
                (None, None) => change.execute(
                    "INSERT INTO words (id, created_at, written, spoken, english, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![uuid::Uuid::new_v4().to_string(), now(), word.written, word.spoken, word.english, word.enabled],
                )?,
            };
            if done == 0 {
                return Ok(Err("Không tìm thấy từ cần sửa.".into()));
            }
            change.commit()?;
            Ok(Ok(()))
        })?
    }

    /// Words of the app are read as they came with it again.
    pub fn delete_word(&self, id: &str) -> Result<(), String> {
        self.with(|db| Ok(db.execute("DELETE FROM words WHERE id = ?1 OR built_in = ?1", [id])?)).map(drop)
    }
}

/// The newest first.
fn saved(db: &Connection) -> Result<Vec<SavedWord>, Trouble> {
    let mut query = db.prepare("SELECT id, built_in, written, spoken, english, enabled FROM words ORDER BY created_at DESC, rowid DESC")?;
    let rows = query.query_map([], |row| {
        let word = Word {
            id: row.get(0)?,
            written: row.get(2)?,
            spoken: row.get(3)?,
            english: row.get(4)?,
            enabled: row.get(5)?,
            built_in: false,
            changed: false,
        };
        Ok(SavedWord { word, built_in: row.get(1)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
