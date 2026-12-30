use super::{
    readings::NewReading,
    name_sets::NameSetInput,
    settings::{DubbingChoices, DubbingStart, Motion, Settings, TextSize, Theme},
    *,
};
use crate::{
    commands::clip_in,
    dubbing::project::{Adds, AskedWords, Kind as VideoKind, Language, Name, OriginalVoice},
    pronunciation::WordInput,
    stt::{Segment, SttModel, Transcript},
    tts::{to_voice_list, VoiceList},
};
use std::time::Instant;

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(folder.join("audio")).unwrap();
        Self(folder)
    }

    fn open(&self) -> Store {
        Store::open(&self.0)
    }

    /// A finished reading, still among the temporary files.
    fn wav(&self) -> PathBuf {
        let path = self.0.join("audio").join(format!("{}.wav", uuid::Uuid::new_v4()));
        fs::write(&path, "RIFF sound").unwrap();
        path
    }

    fn keep(&self, store: &Store, text: &str) -> readings::Reading {
        let (reading, problem) = store.keep_reading(&new(text), &self.wav());
        assert_eq!(problem, None);
        reading
    }

    fn database(&self) -> PathBuf {
        self.0.join(DATABASE)
    }

    fn set_aside(&self) -> usize {
        let is_set_aside = |name: &str| name.starts_with("speech-bee.damaged-") && name.ends_with(".db");
        fs::read_dir(&self.0).unwrap().filter(|entry| is_set_aside(&entry.as_ref().unwrap().file_name().to_string_lossy())).count()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn new(text: &str) -> NewReading {
    NewReading {
        text: text.into(),
        voice_id: "giong_1".into(),
        voice_name: "Minh Đức".into(),
        speed: 1.2,
        seconds: 3.5,
        elapsed_seconds: 1.25,
        peaks: vec![0.1, 0.9],
    }
}

fn ids(store: &Store) -> Vec<String> {
    store.readings(200).readings.into_iter().map(|reading| reading.id).collect()
}

/// Makes every commit of a new reading fail, after its row was written without trouble.
fn break_commits(store: &Store) {
    let sql = "PRAGMA foreign_keys = ON; CREATE TABLE a(id INTEGER PRIMARY KEY);
        CREATE TABLE b(a INTEGER REFERENCES a(id) DEFERRABLE INITIALLY DEFERRED);
        CREATE TRIGGER t AFTER INSERT ON readings BEGIN INSERT INTO b VALUES (1); END;";
    store.with(|db| Ok(db.execute_batch(sql)?)).unwrap();
}

#[test]
fn readings_survive_a_restart() {
    let temp = Temp::new();
    let text = "Xin chào,\n\n“các bạn” ở Huế.";
    let first = temp.keep(&temp.open(), text);
    let second = temp.keep(&temp.open(), "Câu khác");

    let store = temp.open();
    let list = store.readings(200);
    assert_eq!((list.total, list.notice), (2, None));
    assert_eq!(list.readings.iter().map(|r| &r.id).collect::<Vec<_>>(), [&second.id, &first.id]);
    let reading = &list.readings[1];
    assert_eq!((reading.excerpt.as_str(), reading.voice_id.as_str(), reading.voice_name.as_str()), ("Xin chào, “các bạn” ở Huế.", "giong_1", "Minh Đức"));
    assert_eq!((reading.speed, reading.seconds, reading.elapsed_seconds, reading.created_at), (1.2, 3.5, 1.25, first.created_at));
    assert!(reading.has_sound && reading.path == temp.0.join("readings").join(format!("{}.wav", first.id)));
    assert_ne!(reading.text_hash, list.readings[0].text_hash);
    let details = store.reading(&first.id).unwrap();
    assert_eq!((details.text.as_str(), details.peaks), (text, vec![0.1, 0.9]));
}

#[test]
fn deleting_can_be_undone_until_it_is_final() {
    let temp = Temp::new();
    let store = temp.open();
    let reading = temp.keep(&store, "một");
    let id = [reading.id.clone()];
    store.mark_deleted(Kind::Reading, &id).unwrap();
    assert!(ids(&store).is_empty() && reading.path.is_file());
    store.restore(Kind::Reading, &id).unwrap();
    assert_eq!(ids(&store), id);
    store.mark_deleted(Kind::Reading, &id).unwrap();
    store.purge(Kind::Reading, &id).unwrap();
    assert!(!reading.path.exists());
    assert!(store.restore(Kind::Reading, &id).is_err());
    assert!(ids(&store).is_empty());
}

#[test]
fn a_restart_finishes_deleting() {
    let temp = Temp::new();
    let store = temp.open();
    let (gone, stays) = (temp.keep(&store, "một"), temp.keep(&store, "hai"));
    store.mark_deleted(Kind::Reading, &[gone.id]).unwrap();
    drop(store);
    let store = temp.open();
    assert!(!gone.path.exists() && stays.path.is_file());
    assert_eq!(ids(&store), [stays.id]);
}

#[test]
fn a_late_or_wrong_final_delete_does_nothing() {
    let temp = Temp::new();
    let store = temp.open();
    let reading = temp.keep(&store, "một");
    let id = [reading.id.clone()];
    store.mark_deleted(Kind::Reading, &id).unwrap();
    store.restore(Kind::Reading, &id).unwrap();
    store.purge(Kind::Reading, &id).unwrap();
    assert!(ids(&store) == id && reading.path.is_file());

    // An id is part of a path, so one that is not an id must never get that far, not even from the database.
    let outside = temp.0.join("audio").join("mine.wav");
    fs::write(&outside, "mine").unwrap();
    let evil = "../audio/mine";
    store.with(|db| Ok(db.execute("UPDATE readings SET id = ?1, deleted_at = 1", [evil])?)).unwrap();
    store.purge(Kind::Reading, &[evil.into()]).unwrap();
    drop(store);
    temp.open();
    assert!(outside.is_file() && reading.path.is_file());
}

#[cfg(windows)]
#[test]
fn a_file_in_use_is_deleted_later() {
    use std::os::windows::fs::OpenOptionsExt;
    let temp = Temp::new();
    let store = temp.open();
    let reading = temp.keep(&store, "một");
    let id = [reading.id.clone()];
    let in_use = fs::OpenOptions::new().read(true).share_mode(0).open(&reading.path).unwrap();
    store.mark_deleted(Kind::Reading, &id).unwrap();
    assert_eq!(store.purge(Kind::Reading, &id), Ok(1));
    assert!(ids(&store).is_empty() && reading.path.is_file());
    drop(in_use);
    assert_eq!(store.purge(Kind::Reading, &id), Ok(0));
    assert!(!reading.path.exists());
}

#[test]
fn a_file_that_is_no_database_is_set_aside() {
    let temp = Temp::new();
    let reading = temp.keep(&temp.open(), "một");
    fs::write(temp.database(), "rác ".repeat(5000)).unwrap();
    let store = temp.open();
    let list = store.readings(200);
    assert!(list.readings.is_empty() && list.notice.unwrap().contains("bị hỏng"));
    assert!(temp.set_aside() == 1 && reading.path.is_file());
    temp.keep(&store, "hai");
    drop(store);
    let list = temp.open().readings(200);
    assert_eq!((list.total, list.notice), (1, None));
}

#[test]
fn damage_in_the_middle_is_noticed() {
    let temp = Temp::new();
    let store = temp.open();
    let kept: Vec<_> = (0..50).map(|n| temp.keep(&store, &format!("{n} {}", "chữ ".repeat(500)))).collect();
    drop(store);
    let mut bytes = fs::read(temp.database()).unwrap();
    let middle = bytes.len() / 4096 / 2 * 4096;
    assert!(middle > 4096);
    bytes[middle..middle + 4096].fill(0xA5);
    fs::write(temp.database(), bytes).unwrap();
    let list = temp.open().readings(200);
    assert!(list.readings.is_empty() && list.notice.is_some());
    assert_eq!(temp.set_aside(), 1);
    assert!(kept.iter().all(|reading| reading.path.is_file()));
}

#[test]
fn a_database_of_a_newer_app_is_not_touched() {
    let temp = Temp::new();
    let store = temp.open();
    temp.keep(&store, "một");
    store.with(|db| Ok(db.pragma_update(None, "user_version", 999)?)).unwrap();
    drop(store);
    let before = fs::read(temp.database()).unwrap();
    let store = temp.open();
    assert!(store.readings(200).notice.unwrap().contains("mới hơn"));
    let (reading, problem) = store.keep_reading(&new("hai"), &temp.wav());
    assert!(problem.is_some() && reading.path.is_file());
    drop(store);
    assert!(fs::read(temp.database()).unwrap() == before && temp.set_aside() == 0);
}

#[test]
fn a_locked_database_is_not_set_aside() {
    let temp = Temp::new();
    temp.keep(&temp.open(), "một");
    let other = Connection::open(temp.database()).unwrap();
    other.execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE;").unwrap();
    let store = Store::open_waiting(&temp.0, Duration::from_millis(50));
    assert!(store.readings(200).notice.is_some());
    drop(store);
    drop(other);
    assert!(temp.set_aside() == 0 && temp.open().readings(200).total == 1);
}

#[test]
fn a_reading_that_cannot_be_moved_is_still_there() {
    let temp = Temp::new();
    let store = temp.open();
    // A file where the folder should be.
    let _ = fs::remove_dir_all(temp.0.join("readings"));
    fs::write(temp.0.join("readings"), "").unwrap();
    let wav = temp.wav();
    let (reading, problem) = store.keep_reading(&new("một"), &wav);
    assert!(problem.is_some() && ids(&store).is_empty());
    assert!(reading.path == wav && reading.has_sound && wav.is_file());
}

#[test]
fn a_failed_commit_brings_the_sound_back() {
    let temp = Temp::new();
    let store = temp.open();
    break_commits(&store);
    let wav = temp.wav();
    let (reading, problem) = store.keep_reading(&new("một"), &wav);
    assert!(problem.is_some() && ids(&store).is_empty());
    assert!(reading.path == wav && wav.is_file());
    assert_eq!(clip_in(&[store.sounds(), temp.0.join("audio")], &reading.path).unwrap(), wav);
}

#[test]
fn without_a_database_readings_still_play_and_export() {
    let temp = Temp::new();
    fs::create_dir(temp.database()).unwrap();
    let store = temp.open();
    let wav = temp.wav();
    let (reading, problem) = store.keep_reading(&new("một"), &wav);
    assert!(problem.is_some() && reading.path == wav);
    assert_eq!(clip_in(&[store.sounds(), temp.0.join("audio")], &reading.path).unwrap(), wav);
    assert!(store.readings(200).notice.is_some() && store.mark_deleted(Kind::Reading, &[reading.id]).is_err());
}

#[test]
fn only_files_of_the_app_can_be_exported() {
    let temp = Temp::new();
    let folders = [temp.0.join("readings"), temp.0.join("audio")];
    fs::create_dir_all(&folders[0]).unwrap();
    let (kept, temporary, outside) = (folders[0].join("a.wav"), folders[1].join("b.wav"), temp.0.join("c.wav"));
    for file in [&kept, &temporary, &outside] {
        fs::write(file, "").unwrap();
    }
    assert_eq!(clip_in(&folders, &kept).unwrap(), kept);
    assert_eq!(clip_in(&folders, &temporary).unwrap(), temporary);
    for refused in [outside, folders[1].join("..").join("c.wav"), "..\\c.wav".into(), "..".into(), "".into()] {
        assert!(clip_in(&folders, &refused).is_err(), "{}", refused.display());
    }
}

#[test]
fn readings_without_their_sound_are_marked() {
    let temp = Temp::new();
    let store = temp.open();
    let (whole, gone, cut) = (temp.keep(&store, "một"), temp.keep(&store, "hai"), temp.keep(&store, "ba"));
    fs::remove_file(gone.path).unwrap();
    fs::write(cut.path, "RIFF").unwrap();
    let list = store.readings(200).readings;
    assert_eq!(list.iter().map(|r| r.has_sound).collect::<Vec<_>>(), [false, false, true]);
    assert_eq!(list[2].id, whole.id);
}

#[test]
fn the_list_stays_small_and_quick() {
    let temp = Temp::new();
    let store = temp.open();
    let long = "Một câu rất dài. ".repeat(200_000 / 17);
    for n in 0..210 {
        let mut reading = new(&format!("{n} {long}"));
        reading.peaks = vec![0.5; 1000];
        assert_eq!(store.keep_reading(&reading, &temp.wav()).1, None);
    }
    let started = Instant::now();
    let list = store.readings(200);
    let took = started.elapsed();
    let sent = serde_json::to_string(&list).unwrap();
    println!("200 readings: {took:?}, {} bytes", sent.len());
    assert_eq!((list.readings.len(), list.total), (200, 210));
    assert!(sent.len() < 200 * 1500 && !sent.contains("peaks"));
}

fn transcript(texts: &[&str]) -> Transcript {
    let segments = texts.iter().enumerate().map(|(n, text)| Segment { start: n as f64 * 2.5, end: n as f64 * 2.5 + 2.1, text: (*text).into() }).collect();
    Transcript { segments, audio_seconds: 60.5, elapsed_seconds: 1.5 }
}

fn transcript_ids(store: &Store) -> Vec<String> {
    store.transcripts(200).transcripts.into_iter().map(|transcript| transcript.id).collect()
}

#[test]
fn an_older_database_keeps_its_readings() {
    let temp = Temp::new();
    let old = connect(&temp.database(), Duration::from_secs(1), &STEPS[..1]).ok().unwrap();
    old.execute("INSERT INTO readings VALUES ('1', 5, 'chữ', 'h', 'chữ', 'v', 'V', 1.0, 2.0, 3.0, 4, '[]', NULL)", []).unwrap();
    assert!(old.prepare("SELECT * FROM transcripts").is_err());
    drop(old);
    let store = temp.open();
    assert_eq!((store.readings(200).total, store.readings(200).notice), (1, None));
    store.keep_transcript(Path::new("a.mp3"), SttModel::VietAsr, &transcript(&["một"])).unwrap();
    drop(store);
    let store = temp.open();
    assert_eq!((store.readings(200).total, store.transcripts(200).total), (1, 1));
}

#[test]
fn the_database_is_kept_as_it_was_before_a_change() {
    let temp = Temp::new();
    let version = STEPS.len() - 1;
    let backup = temp.0.join(format!("speech-bee.version-{version}.db"));
    let older = temp.0.join("speech-bee.version-1.db");
    let cut_off = temp.0.join(format!("speech-bee.version-{version}.db.part"));
    fs::write(&older, "older").unwrap();
    fs::write(&cut_off, "cut off").unwrap();
    let old = connect(&temp.database(), Duration::from_secs(1), &STEPS[..version]).ok().unwrap();
    assert!(!backup.exists(), "a new database needs no backup");
    old.execute("INSERT INTO settings VALUES ('theme', 'dark')", []).unwrap();
    // Still open, so the row is only in the side file.
    let store = temp.open();
    assert_eq!(store.readings(200).notice, None);
    assert!(!older.exists() && !cut_off.exists());
    drop((store, old));

    // The older app can open it.
    let kept = connect(&backup, Duration::from_secs(1), &STEPS[..version]).ok().unwrap();
    assert_eq!(kept.query_row("SELECT value FROM settings", [], |row| row.get::<_, String>(0)).unwrap(), "dark");
}

#[test]
fn without_a_backup_the_database_is_not_changed() {
    let temp = Temp::new();
    let version = STEPS.len() - 1;
    drop(connect(&temp.database(), Duration::from_secs(1), &STEPS[..version]).ok().unwrap());
    // A folder where the backup should be.
    let blocked = temp.0.join(format!("speech-bee.version-{version}.db"));
    fs::create_dir(&blocked).unwrap();
    assert!(temp.open().readings(200).notice.is_some());
    assert!(connect(&temp.database(), Duration::from_secs(1), &STEPS[..version]).is_ok());
    fs::remove_dir(&blocked).unwrap();
    assert_eq!(temp.open().readings(200).notice, None);
}

#[test]
fn transcripts_survive_a_restart() {
    let temp = Temp::new();
    let source = temp.0.join("Họp nhóm.mp3");
    fs::write(&source, "sound").unwrap();
    let store = temp.open();
    let first = store.keep_transcript(&source, SttModel::VietNote, &transcript(&["Xin chào.", "Mình bắt đầu nhé."])).unwrap();
    // The same file again is another transcript.
    let second = store.keep_transcript(&source, SttModel::VietAsr, &transcript(&["xin chào"])).unwrap();
    let silent = store.keep_transcript(Path::new("D:\\gone.wav"), SttModel::VietAsr, &transcript(&[])).unwrap();
    drop(store);

    let store = temp.open();
    let list = store.transcripts(200);
    assert_eq!((transcript_ids(&store), list.total), (vec![silent.0.clone(), second.0, first.0.clone()], 3));
    assert_eq!((list.transcripts[2].excerpt.as_str(), list.transcripts[2].audio_seconds), ("Xin chào. Mình bắt đầu nhé.", 60.5));
    let opened = store.transcript(&first.0).unwrap();
    assert!(opened.model == SttModel::VietNote && opened.path == source && opened.source_exists && opened.created_at == first.1);
    let lines: Vec<_> = opened.transcript.segments.iter().map(|s| (s.start, s.end, s.text.as_str())).collect();
    assert_eq!(lines, [(0.0, 2.1, "Xin chào."), (2.5, 4.6, "Mình bắt đầu nhé.")]);
    let opened = store.transcript(&silent.0).unwrap();
    assert!(opened.transcript.segments.is_empty() && !opened.source_exists);
}

#[test]
fn deleting_a_transcript_never_touches_the_file_it_came_from() {
    let temp = Temp::new();
    let source = temp.0.join("Họp nhóm.mp3");
    fs::write(&source, "sound").unwrap();
    let store = temp.open();
    let id = [store.keep_transcript(&source, SttModel::VietNote, &transcript(&["một"])).unwrap().0];
    store.mark_deleted(Kind::Transcript, &id).unwrap();
    assert!(transcript_ids(&store).is_empty());
    store.restore(Kind::Transcript, &id).unwrap();
    store.purge(Kind::Transcript, &id).unwrap();
    assert_eq!(transcript_ids(&store), id);
    store.mark_deleted(Kind::Transcript, &id).unwrap();
    drop(store);
    let store = temp.open();
    assert!(store.restore(Kind::Transcript, &id).is_err());
    assert!(transcript_ids(&store).is_empty() && source.is_file());
}

#[test]
fn long_transcripts_do_not_slow_the_list_down() {
    let temp = Temp::new();
    let store = temp.open();
    let long = transcript(&["Một câu nói bình thường trong cuộc họp."; 5000]);
    for _ in 0..200 {
        store.keep_transcript(Path::new("a.mp3"), SttModel::VietNote, &long).unwrap();
    }
    assert!(!transcripts::LIST.contains("segments"));
    let started = Instant::now();
    let list = store.transcripts(200);
    println!("200 transcripts: {:?}, {} bytes", started.elapsed(), serde_json::to_string(&list).unwrap().len());
    assert_eq!(list.transcripts.len(), 200);
}

#[test]
fn closing_leaves_one_complete_file() {
    let temp = Temp::new();
    let store = temp.open();
    temp.keep(&store, "một");
    assert!(temp.0.join("speech-bee.db-wal").exists());
    store.close();
    assert!(!temp.0.join("speech-bee.db-wal").exists());
    let copy = Temp::new();
    fs::copy(temp.database(), copy.database()).unwrap();
    assert_eq!(copy.open().readings(200).total, 1);
}

#[test]
fn names_can_be_given_and_taken_back() {
    let temp = Temp::new();
    let store = temp.open();
    let reading = temp.keep(&store, "một");
    let id = store.keep_transcript(Path::new("a.mp3"), SttModel::VietNote, &transcript(&["một"])).unwrap().0;
    assert_eq!(reading.name, None);
    store.rename(Kind::Reading, &reading.id, "  Lời chào  ").unwrap();
    store.rename(Kind::Transcript, &id, "Họp tháng 12").unwrap();
    drop(store);
    let store = temp.open();
    assert_eq!(store.readings(9).readings[0].name.as_deref(), Some("Lời chào"));
    assert_eq!(store.transcripts(9).transcripts[0].name.as_deref(), Some("Họp tháng 12"));
    assert_eq!(store.transcript(&id).unwrap().name.as_deref(), Some("Họp tháng 12"));
    let stored = store.stored().unwrap();
    assert_eq!(stored.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["Lời chào", "Họp tháng 12"]);
    store.rename(Kind::Reading, &reading.id, " ").unwrap();
    assert_eq!(store.readings(9).readings[0].name, None);
    assert!(store.rename(Kind::Reading, "x", "a").is_err() && store.rename(Kind::Reading, &reading.id, &"a".repeat(300)).is_err());
}

#[test]
fn corrected_lines_are_kept_with_their_times() {
    let temp = Temp::new();
    let store = temp.open();
    let id = store.keep_transcript(Path::new("a.mp3"), SttModel::VietNote, &transcript(&["xin trào", "các bạn"])).unwrap().0;
    let other = store.keep_transcript(Path::new("b.mp3"), SttModel::VietNote, &transcript(&["khác"])).unwrap().0;
    store.change_transcript(&id, 0, " Xin chào ").unwrap();
    store.change_transcript(&id, 1, "").unwrap();
    for (id, index) in [(id.as_str(), 2), ("x", 0)] {
        assert!(store.change_transcript(id, index, "a").is_err());
    }
    drop(store);
    let store = temp.open();
    let lines: Vec<_> = store.transcript(&id).unwrap().transcript.segments.into_iter().map(|s| (s.start, s.end, s.text)).collect();
    assert_eq!(lines, [(0.0, 2.1, "Xin chào".to_owned()), (2.5, 4.6, String::new())]);
    assert_eq!(store.transcripts(9).transcripts.iter().find(|t| t.id == id).unwrap().excerpt, "Xin chào");
    assert_eq!(store.transcript(&other).unwrap().transcript.segments[0].text, "khác");
}

fn typed(id: Option<&str>, written: &str, spoken: &str) -> WordInput {
    WordInput { id: id.map(Into::into), written: written.into(), spoken: spoken.into(), english: false, enabled: true }
}

#[test]
fn every_older_database_gets_words_and_settings() {
    for steps in 1..STEPS.len() {
        let temp = Temp::new();
        let old = connect(&temp.database(), Duration::from_secs(1), &STEPS[..steps]).ok().unwrap();
        let columns = "id, created_at, text, text_hash, excerpt, voice_id, voice_name, speed, seconds, elapsed_seconds, bytes, peaks";
        old.execute(&format!("INSERT INTO readings ({columns}) VALUES ('1', 5, 'chữ', 'h', 'chữ', 'v', 'V', 1.0, 2.0, 3.0, 4, '[]')"), []).unwrap();
        drop(old);
        let store = temp.open();
        store.save_word(typed(None, "Zalo", "da lô")).unwrap();
        assert_eq!((store.readings(200).total, store.word_list().notice, store.words().spoken_form("Zalo")), (1, None, "da lô".into()));
        store.mark_voice("mai_anh", Some(true), None).unwrap();
        assert!(store.with_voice_choices(voices()).voices[1].favorite);
    }
}

#[test]
fn words_survive_a_restart_and_can_be_changed() {
    let temp = Temp::new();
    temp.open().save_word(typed(None, "Zalo", "da lô")).unwrap();
    let store = temp.open();
    let id = store.word_list().words[0].id.clone();
    store.save_word(typed(Some(&id), "Zalo, zalo", "za lô")).unwrap();
    assert_eq!(store.words().spoken_form("Zalo zalo"), "za lô za lô");
    store.save_word(WordInput { enabled: false, ..typed(Some(&id), "Zalo", "za lô") }).unwrap();
    assert_eq!(store.words().spoken_form("Zalo"), "Zalo");
    assert!(store.save_word(typed(None, "Zalo", "x")).unwrap_err().contains("đã có"));
    store.delete_word(&id).unwrap();
    assert!(store.word_list().words.iter().all(|word| word.built_in));
    assert!(store.save_word(typed(Some(&id), "Zalo", "x")).unwrap_err().contains("Không tìm thấy"));
}

#[test]
fn words_of_the_app_can_be_changed_and_brought_back() {
    let temp = Temp::new();
    let store = temp.open();
    let usual = store.words().spoken_form("OpenAI");
    store.save_word(typed(Some("OpenAI"), "another spelling", "Open Ây Ai")).unwrap();
    store.save_word(typed(Some("OpenAI"), "", "Open Ây Ai nhé")).unwrap();
    let store = temp.open();
    assert_eq!(store.words().spoken_form("OpenAI another spelling"), "Open Ây Ai nhé another spelling");
    store.delete_word("OpenAI").unwrap();
    assert_eq!(store.words().spoken_form("OpenAI"), usual);
    // Typing the usual reading again is no change.
    store.save_word(typed(Some("OpenAI"), "", "x")).unwrap();
    store.save_word(typed(Some("OpenAI"), "", &usual)).unwrap();
    assert!(store.word_list().words.iter().all(|word| !word.changed));
}

#[test]
fn without_a_database_the_words_of_the_app_still_work() {
    let temp = Temp::new();
    fs::create_dir(temp.database()).unwrap();
    let store = temp.open();
    assert_eq!(store.words().spoken_form("USD"), "đô la Mỹ");
    assert!(store.word_list().notice.is_some() && store.save_word(typed(None, "Zalo", "da lô")).is_err());
    assert!(store.settings() == Settings::default() && store.save_settings(Settings { theme: Some(Theme::Dark), ..Settings::default() }).is_err());
}

#[test]
fn settings_are_kept_one_by_one() {
    let temp = Temp::new();
    assert_eq!(temp.open().settings(), Settings::default());
    temp.open().save_settings(Settings { theme: Some(Theme::System), ..Settings::default() }).unwrap();
    temp.open().save_settings(Settings { auto_update_check: Some(false), ..Settings::default() }).unwrap();
    temp.open().save_settings(Settings { dubbing_voice: Some("mai_anh".into()), ..Settings::default() }).unwrap();
    temp.open().save_settings(Settings { text_size: Some(TextSize::Large), ..Settings::default() }).unwrap();
    let store = temp.open();
    temp.open().save_settings(Settings { motion: Some(Motion::Full), ..Settings::default() }).unwrap();
    let choices = DubbingChoices { kind: VideoKind::Talk, original_voice: OriginalVoice::Removed, adds: Adds::Voice, burn_subtitles: false, look: Default::default() };
    temp.open().save_settings(Settings { dubbing_choices: Some(choices), ..Settings::default() }).unwrap();
    let start = DubbingStart { language: Language::Japanese, words: AskedWords::Video };
    temp.open().save_settings(Settings { dubbing_start: Some(start), ..Settings::default() }).unwrap();
    let kept = Settings { theme: Some(Theme::System), auto_update_check: Some(false), dubbing_voice: Some("mai_anh".into()), text_size: Some(TextSize::Large), motion: Some(Motion::Full), dubbing_choices: Some(choices), dubbing_start: Some(start) };
    assert_eq!(store.settings(), kept);
    assert_eq!(serde_json::to_string(&store.settings()).unwrap(), r#"{"theme":"system","autoUpdateCheck":false,"dubbingVoice":"mai_anh","textSize":"large","motion":"full","dubbingChoices":{"kind":"talk","originalVoice":"removed","adds":"voice","burnSubtitles":false,"look":{"size":16,"bottom":10,"colour":"white","behind":"edges","cover":null}},"dubbingStart":{"language":"japanese","words":"video"}}"#);
    store.with(|db| Ok(db.execute("UPDATE settings SET value = '\"purple\"' WHERE key IN ('theme', 'textSize', 'motion')", [])?)).unwrap();
    store.with(|db| Ok(db.execute("UPDATE settings SET value = '{\"language\":\"korean\",\"words\":\"video\"}' WHERE key = 'dubbingStart'", [])?)).unwrap();
    assert_eq!(store.settings(), Settings { theme: None, text_size: None, motion: None, dubbing_start: None, ..kept });
}

/// One voice of the user, then two of the engine.
fn voices() -> VoiceList {
    let preset = |id: &str, name: &str| serde_json::json!({ "id": id, "name": name, "gender": "female", "region": "Bắc", "style": "tin_tuc" });
    let list = serde_json::json!({ "presets": [preset("mai_anh", "Mai Anh"), preset("ha_my", "Hà My")], "custom": [{ "id": "giong_1", "name": "Kênh cũ" }] });
    to_voice_list(serde_json::from_value(list).unwrap())
}

#[test]
fn choices_about_voices_are_kept_one_by_one() {
    let temp = Temp::new();
    temp.open().mark_voice("mai_anh", Some(true), None).unwrap();
    temp.open().name_voice("mai_anh", Some("MC tin tức")).unwrap();
    temp.open().mark_voice("mai_anh", None, Some(true)).unwrap();
    let store = temp.open();
    let shown = |store: &Store, index: usize| {
        let voice = store.with_voice_choices(voices()).voices.remove(index);
        (voice.name, voice.original_name, voice.favorite, voice.hidden)
    };
    assert_eq!(shown(&store, 1), ("MC tin tức".into(), Some("Mai Anh".into()), true, true));
    assert_eq!(shown(&store, 2), ("Hà My".into(), None, false, false));
    store.mark_voice("mai_anh", Some(false), Some(false)).unwrap();
    store.name_voice("mai_anh", None).unwrap();
    assert_eq!(shown(&store, 1), ("Mai Anh".into(), None, false, false));
    // Typing the usual name is no change.
    store.name_voice("mai_anh", Some("Mai Anh")).unwrap();
    assert_eq!(shown(&store, 1), ("Mai Anh".into(), None, false, false));
}

#[test]
fn own_voices_can_be_favorites_and_are_forgotten_when_deleted() {
    let temp = Temp::new();
    let store = temp.open();
    store.mark_voice("giong_1", Some(true), Some(true)).unwrap();
    store.name_voice("giong_1", Some("khác")).unwrap();
    store.mark_voice("gone", Some(true), None).unwrap();
    let list = store.with_voice_choices(voices());
    assert_eq!(list.voices.len(), 3);
    let own = &list.voices[0];
    assert!(own.name == "Kênh cũ" && own.original_name.is_none() && own.favorite && !own.hidden);
    store.forget_voice("giong_1").unwrap();
    assert!(!store.with_voice_choices(voices()).voices[0].favorite);
}

#[test]
fn without_a_database_all_voices_are_still_listed() {
    let temp = Temp::new();
    fs::create_dir(temp.database()).unwrap();
    let store = temp.open();
    let list = store.with_voice_choices(voices());
    assert!(list.voices.len() == 3 && list.voices.iter().all(|voice| !voice.hidden));
    assert!(store.mark_voice("mai_anh", Some(true), None).is_err() && store.name_voice("mai_anh", None).is_err());
}

const OWN_VOICE: &str = r#"{"format": 1, "name": "Kênh cũ", "speaker_emb": [0.10000000149011612, -3.4e-7, 1e0]}"#;

#[test]
fn own_voices_come_back_letter_by_letter_in_another_folder() {
    let temp = Temp::new();
    let store = temp.open();
    let (before, after) = (temp.0.join("before"), temp.0.join("after/voices"));
    fs::create_dir(&before).unwrap();
    fs::write(before.join("giong_1.json"), OWN_VOICE).unwrap();
    fs::write(before.join("giong_2.json"), "{").unwrap();
    fs::write(before.join("not a voice.json"), OWN_VOICE).unwrap();
    store.match_own_voices(&before).unwrap();
    store.match_own_voices(&after).unwrap();
    assert_eq!(fs::read_to_string(after.join("giong_1.json")).unwrap(), OWN_VOICE);
    assert_eq!(fs::read_dir(&after).unwrap().count(), 1);
}

#[test]
fn a_changed_voice_is_kept_and_a_damaged_one_is_repaired() {
    let temp = Temp::new();
    let store = temp.open();
    let file = temp.0.join("giong_1.json");
    fs::write(&file, OWN_VOICE).unwrap();
    store.keep_own_voice(&temp.0, "giong_1").unwrap();
    let renamed = OWN_VOICE.replace("Kênh cũ", "Kênh mới");
    fs::write(&file, &renamed).unwrap();
    store.match_own_voices(&temp.0).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), renamed);
    fs::write(&file, &renamed[..30]).unwrap();
    assert!(store.keep_own_voice(&temp.0, "giong_1").is_err());
    store.match_own_voices(&temp.0).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), renamed);
    assert!(store.keep_own_voice(&temp.0, "../giong_1").is_err());
}

#[test]
fn a_deleted_voice_does_not_come_back() {
    let temp = Temp::new();
    let store = temp.open();
    let file = temp.0.join("giong_1.json");
    fs::write(&file, OWN_VOICE).unwrap();
    store.match_own_voices(&temp.0).unwrap();
    fs::remove_file(&file).unwrap();
    store.forget_voice("giong_1").unwrap();
    store.match_own_voices(&temp.0).unwrap();
    assert!(!file.exists());
}

fn name_set(name: &str, language: Language, notes: &str) -> NameSetInput {
    let row = |name: &str, heard: &str| Name { name: name.into(), heard: heard.into() };
    NameSetInput { name: name.into(), language, names: vec![row("Dyle", "Dial, Dahl"), row(" ", "")], notes: notes.into() }
}

#[test]
fn name_sets_are_kept_and_replaced_by_name() {
    let temp = Temp::new();
    temp.open().save_name_set(name_set("Đội  đặc nhiệm", Language::English, "một")).unwrap();
    let store = temp.open();
    store.save_name_set(name_set("Đội đặc nhiệm", Language::Chinese, "hai")).unwrap();
    store.save_name_set(name_set("ĐỘI ĐẶC NHIỆM", Language::English, " ba ")).unwrap();
    let sets = store.name_sets().unwrap();
    assert_eq!(sets.len(), 2);
    let english = sets.iter().find(|set| set.language == Language::English).unwrap();
    assert!(english.name == "ĐỘI ĐẶC NHIỆM" && english.notes == "ba" && english.names.len() == 1 && english.names[0].heard == "Dial, Dahl");
    store.delete_name_set(&english.id).unwrap();
    assert_eq!(store.name_sets().unwrap()[0].notes, "hai");
}

#[test]
fn a_name_set_needs_a_name_and_something_in_it() {
    let temp = Temp::new();
    let store = temp.open();
    assert!(store.save_name_set(name_set(" ", Language::English, "một")).is_err());
    assert!(store.save_name_set(NameSetInput { names: Vec::new(), ..name_set("Phim", Language::English, " ") }).is_err());
    store.save_name_set(NameSetInput { names: Vec::new(), ..name_set("Phim", Language::English, "chỉ ghi chú") }).unwrap();
}
