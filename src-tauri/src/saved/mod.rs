//! What the user made and wants to find again: a list in SQLite, with the sound in files next to it.
//!
//! Whatever is wrong with the database, the app must start and must not delete anything.

pub mod commands;
pub mod dubbing_queue;
pub mod films;
pub mod name_sets;
mod own_voices;
pub mod readings;
pub mod settings;
pub mod transcripts;
pub mod voices;
pub mod words;

use crate::storage::{StorageItem, StoredKind};
use rusqlite::{params, Connection, ErrorCode, TransactionBehavior};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const DATABASE: &str = "speech-bee.db";

/// Each step brings the database from one version to the next. Steps that were released never change.
const STEPS: &[&str] = &[
    "
    CREATE TABLE readings (
        id TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        text TEXT NOT NULL,
        text_hash TEXT NOT NULL,
        excerpt TEXT NOT NULL,
        voice_id TEXT NOT NULL,
        voice_name TEXT NOT NULL,
        speed REAL NOT NULL,
        seconds REAL NOT NULL,
        elapsed_seconds REAL NOT NULL,
        bytes INTEGER NOT NULL,
        peaks TEXT NOT NULL,
        deleted_at INTEGER
    );
    CREATE INDEX readings_by_time ON readings(created_at DESC);
",
    "
    CREATE TABLE transcripts (
        id TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        source TEXT NOT NULL,
        model TEXT NOT NULL,
        audio_seconds REAL NOT NULL,
        elapsed_seconds REAL NOT NULL,
        excerpt TEXT NOT NULL,
        bytes INTEGER NOT NULL,
        deleted_at INTEGER,
        segments TEXT NOT NULL
    );
    CREATE INDEX transcripts_by_time ON transcripts(created_at DESC);
",
    "
    ALTER TABLE readings ADD COLUMN name TEXT;
    ALTER TABLE transcripts ADD COLUMN name TEXT;
",
    "
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE words (
        id TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        built_in TEXT UNIQUE,
        written TEXT NOT NULL,
        spoken TEXT NOT NULL,
        english INTEGER NOT NULL,
        enabled INTEGER NOT NULL
    );
",
    "
    CREATE TABLE voices (id TEXT PRIMARY KEY, name TEXT, favorite INTEGER NOT NULL, hidden INTEGER NOT NULL);
",
    "
    CREATE TABLE own_voices (id TEXT PRIMARY KEY, contents TEXT NOT NULL);
    CREATE TABLE name_sets (
        id TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        language TEXT NOT NULL,
        name TEXT NOT NULL,
        name_key TEXT NOT NULL,
        names TEXT NOT NULL,
        notes TEXT NOT NULL,
        UNIQUE (language, name_key)
    );
",
    "
    CREATE TABLE dubbing_queue (id TEXT PRIMARY KEY, place INTEGER NOT NULL, problem TEXT, after TEXT);
",
    "
    CREATE TABLE films (
        id TEXT PRIMARY KEY,
        created_at INTEGER NOT NULL,
        name TEXT NOT NULL,
        language TEXT NOT NULL,
        settings TEXT NOT NULL,
        digits INTEGER NOT NULL,
        folder TEXT NOT NULL
    );
",
];

const DAMAGED_NOW: &str = "Danh sách đã lưu bị hỏng. Hãy đóng rồi mở lại Speech Bee để sửa.";

#[derive(Clone, Copy)]
pub enum Kind {
    Reading,
    Transcript,
}

impl Kind {
    fn table(self) -> &'static str {
        match self {
            Kind::Reading => "readings",
            Kind::Transcript => "transcripts",
        }
    }
}

enum Trouble {
    Damaged,
    Newer,
    Other(String),
}

impl From<rusqlite::Error> for Trouble {
    fn from(e: rusqlite::Error) -> Self {
        match e.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Trouble::Damaged,
            _ => Trouble::Other(e.to_string()),
        }
    }
}

impl From<io::Error> for Trouble {
    fn from(e: io::Error) -> Self {
        Trouble::Other(e.to_string())
    }
}

pub struct Store {
    folder: PathBuf,
    state: Mutex<State>,
}

struct State {
    /// `None` when nothing can be saved.
    db: Option<Connection>,
    /// What the user should know about it.
    notice: Option<String>,
}

impl Store {
    /// `folder` holds the database and the folder with the sounds.
    pub fn open(folder: &Path) -> Self {
        Self::open_waiting(folder, Duration::from_secs(5))
    }

    fn open_waiting(folder: &Path, patience: Duration) -> Self {
        let (db, notice) = match connect_or_repair(folder, patience) {
            Ok((db, notice)) => (Some(db), notice),
            Err(Trouble::Newer) => (None, Some("Danh sách đã lưu thuộc bản Speech Bee mới hơn. Hãy cập nhật ứng dụng. Trong lúc này bản mới tạo sẽ không được giữ lại.".into())),
            Err(Trouble::Damaged) => (None, Some(DAMAGED_NOW.into())),
            Err(Trouble::Other(e)) => (None, Some(format!("Không mở được danh sách đã lưu, nên bản mới tạo sẽ mất khi đóng ứng dụng: {e}"))),
        };
        let store = Self { folder: folder.to_path_buf(), state: Mutex::new(State { db, notice }) };
        store.finish_deleting(Kind::Reading);
        store.finish_deleting(Kind::Transcript);
        store
    }

    /// Brings everything into the one database file, so that a copy of it is complete. Without this nothing is lost either.
    pub fn close(&self) {
        self.state().db = None;
    }

    /// Where the sounds of saved readings are.
    pub fn sounds(&self) -> PathBuf {
        self.folder.join("readings")
    }

    fn sound(&self, id: &str) -> PathBuf {
        self.sounds().join(format!("{id}.wav"))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn notice(&self) -> Option<String> {
        self.state().notice.clone()
    }

    fn with<T>(&self, work: impl FnOnce(&mut Connection) -> Result<T, Trouble>) -> Result<T, String> {
        let mut state = self.state();
        let Some(db) = &mut state.db else {
            return Err(state.notice.clone().unwrap_or_default());
        };
        work(db).map_err(|trouble| match trouble {
            Trouble::Other(e) => format!("Không dùng được danh sách đã lưu: {e}"),
            // Writing on could make it worse. The next start sets it aside.
            Trouble::Damaged | Trouble::Newer => {
                state.db = None;
                state.notice = Some(DAMAGED_NOW.into());
                DAMAGED_NOW.into()
            }
        })
    }

    /// Everything that is listed, for the storage screen.
    pub fn stored(&self) -> Result<Vec<StorageItem>, String> {
        self.with(|db| {
            let mut items = Vec::new();
            let mut query = db.prepare("SELECT id, created_at, voice_name, excerpt, name FROM readings WHERE deleted_at IS NULL")?;
            let mut rows = query.query([])?;
            while let Some(row) = rows.next()? {
                let id: String = row.get(0)?;
                let bytes = fs::metadata(self.sound(&id)).map_or(0, |file| file.len());
                let usual = format!("{}: {}", row.get::<_, String>(2)?, row.get::<_, String>(3)?);
                let name = row.get::<_, Option<String>>(4)?.unwrap_or(usual);
                items.push(StorageItem { kind: StoredKind::Reading, id, name, created_at: row.get(1)?, bytes, freeable_bytes: 0, problem: None });
            }
            let mut query = db.prepare("SELECT id, created_at, source, bytes, name FROM transcripts WHERE deleted_at IS NULL")?;
            let mut rows = query.query([])?;
            while let Some(row) = rows.next()? {
                let source = PathBuf::from(row.get::<_, String>(2)?);
                items.push(StorageItem {
                    kind: StoredKind::Transcript,
                    id: row.get(0)?,
                    name: row.get::<_, Option<String>>(4)?.unwrap_or_else(|| source.file_stem().unwrap_or_default().to_string_lossy().into_owned()),
                    created_at: row.get(1)?,
                    bytes: row.get::<_, i64>(3)? as u64,
                    freeable_bytes: 0,
                    problem: None,
                });
            }
            Ok(items)
        })
    }

    /// The name is only shown in the app. An empty one brings back what is shown without a name.
    pub fn rename(&self, kind: Kind, id: &str, name: &str) -> Result<(), String> {
        let name = checked_name(name)?;
        let found = self.with(|db| Ok(db.execute(&format!("UPDATE {} SET name = ?2 WHERE id = ?1", kind.table()), params![id, name])?))?;
        if found == 0 { Err("Không tìm thấy mục cần đổi tên.".into()) } else { Ok(()) }
    }

    /// Hides them from the lists. They can still be restored.
    pub fn mark_deleted(&self, kind: Kind, ids: &[String]) -> Result<(), String> {
        self.set_deleted(kind, ids, Some(now())).map(drop)
    }

    pub fn restore(&self, kind: Kind, ids: &[String]) -> Result<(), String> {
        if self.set_deleted(kind, ids, None)? < ids.len() {
            return Err("Đã xóa hẳn, không lấy lại được nữa.".into());
        }
        Ok(())
    }

    /// Returns how many there were.
    fn set_deleted(&self, kind: Kind, ids: &[String], at: Option<i64>) -> Result<usize, String> {
        self.with(|db| {
            let change = db.transaction()?;
            let mut found = 0;
            for id in ids {
                found += change.execute(&format!("UPDATE {} SET deleted_at = ?2 WHERE id = ?1", kind.table()), params![id, at])?;
            }
            change.commit()?;
            Ok(found)
        })
    }

    /// Deletes for good, but only what is marked as deleted: this may arrive after the user restored it.
    /// What cannot be deleted now stays marked, for the next start. Returns how many those are.
    pub fn purge(&self, kind: Kind, ids: &[String]) -> Result<usize, String> {
        self.with(|db| {
            let mut left = 0;
            for id in ids.iter().filter(|id| is_id(id)) {
                let marked: bool = db.query_row(
                    &format!("SELECT EXISTS(SELECT 1 FROM {} WHERE id = ?1 AND deleted_at IS NOT NULL)", kind.table()),
                    [id],
                    |row| row.get(0),
                )?;
                if !marked {
                    continue;
                }
                let gone = match kind {
                    Kind::Reading => removed(&self.sound(id)),
                    Kind::Transcript => true,
                };
                if gone {
                    db.execute(&format!("DELETE FROM {} WHERE id = ?1", kind.table()), [id])?;
                } else {
                    left += 1;
                }
            }
            Ok(left)
        })
    }

    /// Files without a row are left alone: after a damaged database was replaced, that is every file.
    fn finish_deleting(&self, kind: Kind) {
        let marked = self.with(|db| {
            let mut query = db.prepare(&format!("SELECT id FROM {} WHERE deleted_at IS NOT NULL", kind.table()))?;
            let ids = query.query_map([], |row| row.get(0))?.collect::<Result<Vec<String>, _>>()?;
            Ok(ids)
        });
        let _ = marked.and_then(|ids| self.purge(kind, &ids));
    }
}

/// A name the user typed, for the app only. `None` when nothing is left of it.
pub fn checked_name(name: &str) -> Result<Option<String>, String> {
    const LONGEST: usize = 200;
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() > LONGEST {
        return Err(format!("Tên quá dài, tối đa {LONGEST} ký tự."));
    }
    Ok(Some(name).filter(|name| !name.is_empty()))
}

fn connect_or_repair(folder: &Path, patience: Duration) -> Result<(Connection, Option<String>), Trouble> {
    fs::create_dir_all(folder)?;
    let path = folder.join(DATABASE);
    match connect(&path, patience, STEPS) {
        Err(Trouble::Damaged) => {
            set_aside(folder)?;
            let notice = "Danh sách đã lưu bị hỏng nên Speech Bee tạo danh sách mới. Danh sách cũ và các tệp âm thanh vẫn còn trong thư mục dữ liệu.";
            Ok((connect(&path, patience, STEPS)?, Some(notice.into())))
        }
        result => Ok((result?, None)),
    }
}

/// Changes nothing in the file before it is known to be whole and not from a newer app.
fn connect(path: &Path, patience: Duration, steps: &[&str]) -> Result<Connection, Trouble> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(patience)?;
    let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let missing = usize::try_from(version).ok().and_then(|version| steps.get(version..)).ok_or(Trouble::Newer)?;
    let health: String = db.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if health != "ok" {
        return Err(Trouble::Damaged);
    }
    db.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    if !missing.is_empty() {
        if version > 0 {
            back_up(&db, path, version)?;
        }
        let change = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for step in missing {
            change.execute_batch(step)?;
        }
        change.pragma_update(None, "user_version", steps.len() as i64)?;
        change.commit()?;
        remove_older_backups(path, version);
    }
    Ok(db)
}

const BACKUP: &str = "speech-bee.version-";

/// Keeps the database as it was, because an older app cannot open it after the change.
/// When this fails the database stays unchanged, and the next start tries again.
fn back_up(db: &Connection, path: &Path, version: i64) -> Result<(), Trouble> {
    let backup = path.with_file_name(format!("{BACKUP}{version}.db"));
    // Only a complete copy gets the final name.
    let part = backup.with_extension("db.part");
    if part.exists() {
        fs::remove_file(&part)?;
    }
    // Unlike a copy of the file, this includes what is still in the side files.
    db.execute("VACUUM INTO ?1", [part.to_string_lossy()])?;
    fs::rename(&part, &backup)?;
    Ok(())
}

/// One backup is enough, and what the user deleted should not stay in old ones for ever.
fn remove_older_backups(path: &Path, newest: i64) {
    for version in 1..newest {
        let _ = fs::remove_file(path.with_file_name(format!("{BACKUP}{version}.db")));
    }
}

/// The side files go first: a new database would take over old ones left next to it.
fn set_aside(folder: &Path) -> io::Result<()> {
    let new_name = format!("speech-bee.damaged-{}.db", now());
    let mut moved = Vec::new();
    for suffix in ["-wal", "-shm", ""] {
        let file = folder.join(format!("{DATABASE}{suffix}"));
        if file.exists() {
            let new = folder.join(format!("{new_name}{suffix}"));
            if let Err(e) = fs::rename(&file, &new) {
                // All or nothing: without its side files the old database would lose its last changes.
                for (from, to) in moved {
                    let _ = fs::rename(from, to);
                }
                return Err(e);
            }
            moved.push((new, file));
        }
    }
    Ok(())
}

/// Ids become file names, so only what the app itself makes counts as one.
fn is_id(id: &str) -> bool {
    uuid::Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id)
}

fn removed(file: &Path) -> bool {
    fs::remove_file(file).map_or_else(|e| e.kind() == io::ErrorKind::NotFound, |()| true)
}

/// Milliseconds, as JavaScript counts them.
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

/// The beginning of a text on one line. Keep in step with `excerpt` in `src/lib/format.ts`.
fn excerpt(text: &str) -> String {
    let start: String = text.chars().take(200).collect();
    let line = start.split_whitespace().collect::<Vec<_>>().join(" ");
    if start.len() < text.len() { line + "…" } else { line }
}

#[cfg(test)]
mod tests;
