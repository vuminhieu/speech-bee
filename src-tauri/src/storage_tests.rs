use super::*;
use crate::{
    saved::{readings::NewReading, Kind},
    stt::{SttModel, Transcript},
};
use std::fs;

#[test]
fn sizes_are_those_of_the_files() {
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    let (store, library) = (Store::open(&folder), Library::new(folder.join("dubbing")));
    assert!(usage(&folder, &store, &library).items.is_empty());

    let keep = |bytes: usize| {
        let wav = folder.join("new.wav");
        fs::write(&wav, vec![1; bytes]).unwrap();
        let new = NewReading { text: "một".into(), voice_id: "a".into(), voice_name: "A".into(), speed: 1.0, seconds: 1.0, elapsed_seconds: 1.0, peaks: vec![] };
        store.keep_reading(&new, &wav).0
    };
    let (first, deleted) = (keep(1000), keep(500));
    store.mark_deleted(Kind::Reading, &[deleted.id]).unwrap();
    store.keep_transcript(Path::new("D:\\Họp nhóm.mp3"), SttModel::VietNote, &Transcript { segments: vec![], audio_seconds: 1.0, elapsed_seconds: 1.0 }).unwrap();
    // A dubbing that cannot be opened, with a folder in it.
    fs::create_dir_all(library.projects.join("abc/readings")).unwrap();
    fs::write(library.projects.join("abc/project.json"), "{").unwrap();
    fs::write(library.projects.join("abc/readings/a.wav"), [1; 70]).unwrap();

    let found = usage(&folder, &store, &library);
    let find = |kind: StoredKind| found.items.iter().find(|item| item.kind == kind).unwrap();
    assert_eq!(found.items.len(), 3);
    assert_eq!((find(StoredKind::Reading).id.as_str(), find(StoredKind::Reading).bytes), (first.id.as_str(), 1000));
    assert_eq!((find(StoredKind::Transcript).name.as_str(), find(StoredKind::Transcript).bytes), ("Họp nhóm", 2));
    let dubbing = find(StoredKind::Dubbing);
    assert!((dubbing.name.as_str(), dubbing.bytes, dubbing.freeable_bytes) == ("abc", 71, 0) && dubbing.problem.is_some());
    // Whatever is on the disk is counted, also what can still be restored.
    assert_eq!(found.unlisted_bytes, 500);
    fs::write(store.sounds().join("stray.wav"), [1; 33]).unwrap();
    assert_eq!(usage(&folder, &store, &library).unlisted_bytes, 533);

    library.delete("abc").unwrap();
    assert_eq!(usage(&folder, &store, &library).items.len(), 2);
    drop(store);
    fs::remove_dir_all(folder).unwrap();
}
