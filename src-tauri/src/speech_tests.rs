use super::*;
use crate::text_chunks::split;
use std::cell::{Cell, RefCell};
use tauri::async_runtime::block_on;

const RATE: u32 = 1000;

fn wav(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 1, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    samples.iter().for_each(|&s| writer.write_sample(s).unwrap());
    writer.finalize().unwrap();
    bytes.into_inner()
}

fn parts(gaps: &[Gap]) -> Vec<Chunk> {
    gaps.iter().map(|&gap_before| Chunk { text: "một câu".into(), gap_before }).collect()
}

fn temp_file() -> PathBuf {
    std::env::temp_dir().join(format!("speech-bee-{}.wav", uuid::Uuid::new_v4()))
}

#[test]
fn parts_are_joined_with_pauses_and_progress() {
    let path = temp_file();
    let seen = RefCell::new(Vec::new());
    let chunks = parts(&[Gap::None, Gap::Sentence, Gap::Paragraph, Gap::None]);
    let speak = |_| async { Ok(wav(RATE, &[i16::MAX / 2; 1000])) };
    let summary = block_on(read_aloud(&chunks, &path, speak, || false, |p| seen.borrow_mut().push((p.done, p.total, p.share))));
    let summary = summary.unwrap().unwrap();
    let written = hound::WavReader::open(&path).unwrap().duration();
    fs::remove_file(&path).unwrap();
    assert_eq!(written, 4 * 1000 + 200 + 450);
    assert!((summary.seconds - 4.65).abs() < 1e-9);
    assert!((summary.peaks[0] - 0.5).abs() < 0.01 && summary.peaks[105] == 0.0);
    assert_eq!(*seen.borrow(), [(0, 4, 0.0), (1, 4, 0.25), (2, 4, 0.5), (3, 4, 0.75)]);
}

#[test]
fn cancelling_stops_after_the_current_part_and_leaves_no_file() {
    let path = temp_file();
    let calls = Cell::new(0);
    let speak = |_| {
        calls.set(calls.get() + 1);
        async { Ok(wav(RATE, &[1; 10])) }
    };
    let result = block_on(read_aloud(&parts(&[Gap::None; 5]), &path, speak, || calls.get() == 2, |_| {}));
    assert!(result.unwrap().is_none());
    assert_eq!(calls.get(), 2);
    assert!(!path.exists());
}

#[test]
fn a_failed_part_is_tried_once_more() {
    let run = |failures: std::ops::Range<usize>| {
        let path = temp_file();
        let calls = Cell::new(0);
        let speak = |_| {
            let call = calls.replace(calls.get() + 1);
            let result = if failures.contains(&call) { Err("hỏng".to_owned()) } else { Ok(wav(RATE, &[1; 10])) };
            async { result }
        };
        let result = block_on(read_aloud(&parts(&[Gap::None; 3]), &path, speak, || false, |_| {})).map(|s| s.is_some());
        let left = fs::remove_file(&path).is_ok();
        (result, left)
    };
    assert_eq!(run(1..2), (Ok(true), true));
    assert_eq!(run(1..3), (Err("hỏng".into()), false));
    // Nothing is lost when the very first part fails, so the user hears about it at once.
    assert_eq!(run(0..1), (Err("hỏng".into()), false));
}

#[test]
fn a_part_in_another_format_is_refused() {
    let path = temp_file();
    let mut file = SpeechFile::new(&path);
    file.append(&wav(RATE, &[1; 10]), Gap::None).unwrap();
    assert!(file.append(&wav(RATE * 2, &[1; 10]), Gap::None).is_err());
    assert!(file.append(b"not a wav", Gap::None).is_err());
    drop(file);
    assert!(!path.exists());
}

#[test]
fn outline_is_short_and_keeps_the_loudest_moment() {
    let mut levels = vec![0.1; 144_000];
    levels[70_000] = -0.9;
    let peaks = shrink(&levels);
    assert!(peaks.len() <= MAX_PEAKS && peaks.contains(&0.9));
    assert!(shrink(&[]).is_empty());
}

/// Writes the same text read in one go and in parts to `outputs/joins/`, to compare by ear.
#[test]
#[ignore = "needs the downloaded engine"]
fn long_text_with_the_real_engine() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let out = home.join("outputs/joins");
    fs::create_dir_all(&out).unwrap();
    let text = include_str!("../tests/fixtures/long-text.txt");
    let engine = crate::tts::TtsEngine::new(crate::paths::DataRoot::at(home), out.join("engine.log"));
    block_on(async {
        let voice = "Minh Đức";
        let voices = serde_json::to_value(engine.voices().await.unwrap()).unwrap();
        let voices = voices["voices"].as_array().unwrap();
        let id = voices.iter().find(|v| v["name"] == voice).unwrap_or(&voices[0])["id"].as_str().unwrap().to_owned();
        fs::write(out.join("mot-lan.wav"), engine.speak(text, &id, 1.0).await.unwrap()).unwrap();
        let chunks = split(text);
        assert!(chunks.len() > 1);
        let mut joins = Vec::new();
        let path = out.join("theo-phan.wav");
        let started = std::time::Instant::now();
        let speak = |part: String| { let (engine, id) = (&engine, &id); async move { engine.speak(&part, id, 1.0).await } };
        let summary = read_aloud(&chunks, &path, speak, || false, |p| println!("{}/{} {:.0?}", p.done, p.total, started.elapsed())).await;
        let summary = summary.unwrap().unwrap();
        // Where to listen: the joins, estimated from the share of text before them.
        let total: usize = chunks.iter().map(|c| c.text.chars().count()).sum();
        let mut before = 0;
        for chunk in &chunks {
            if before > 0 { joins.push(format!("{:.0}s {:?}", summary.seconds * before as f64 / total as f64, chunk.gap_before)); }
            before += chunk.text.chars().count();
        }
        println!("{} chars, {:.1}s of audio in {:.1?}; joins near {joins:?}", text.chars().count(), summary.seconds, started.elapsed());
    });
    engine.shutdown();
}
