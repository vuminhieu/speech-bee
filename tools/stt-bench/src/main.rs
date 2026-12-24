//! Transcribe WAV files with each candidate Vietnamese STT model and report speed.
//!
//! Usage: stt-bench <stt models dir> <wav file>...
//! If `<name>.txt` sits next to `<name>.wav`, it is used as the reference for WER.

use sherpa_onnx::{
    OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig, OnlineRecognizer,
    OnlineRecognizerConfig, Wave,
};
use std::path::Path;
use std::time::Instant;

const THREADS: i32 = 4;

/// Lowercase, turn punctuation into spaces and split, so models that do not
/// write punctuation or casing are not penalised for it.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// Word-level Levenshtein distance.
fn edit_distance(a: &[String], b: &[String]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let substitution = diagonal + usize::from(x != y);
            diagonal = row[j + 1];
            row[j + 1] = substitution.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}

fn file(dir: &Path, name: &str) -> Option<String> {
    Some(dir.join(name).to_string_lossy().into_owned())
}

fn offline(dir: &Path) -> impl Fn(&Wave) -> String {
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer = OfflineTransducerModelConfig {
        encoder: file(dir, "encoder.int8.onnx"),
        decoder: file(dir, "decoder.int8.onnx"),
        joiner: file(dir, "joiner.int8.onnx"),
    };
    config.model_config.tokens = file(dir, "tokens.txt");
    config.model_config.num_threads = THREADS;
    config.decoding_method = Some("modified_beam_search".into());
    config.max_active_paths = 4;
    let recognizer = OfflineRecognizer::create(&config).expect("cannot load offline model");
    move |wave| {
        let stream = recognizer.create_stream();
        stream.accept_waveform(wave.sample_rate(), wave.samples());
        recognizer.decode(&stream);
        stream.get_result().map(|r| r.text).unwrap_or_default()
    }
}

fn streaming(dir: &Path) -> impl Fn(&Wave) -> String {
    let mut config = OnlineRecognizerConfig::default();
    config.model_config.transducer.encoder = file(dir, "encoder.int8.onnx");
    config.model_config.transducer.decoder = file(dir, "decoder.int8.onnx");
    config.model_config.transducer.joiner = file(dir, "joiner.int8.onnx");
    config.model_config.tokens = file(dir, "tokens.txt");
    config.model_config.num_threads = THREADS;
    config.decoding_method = Some("modified_beam_search".into());
    config.max_active_paths = 4;
    let recognizer = OnlineRecognizer::create(&config).expect("cannot load streaming model");
    move |wave| {
        let stream = recognizer.create_stream();
        stream.accept_waveform(wave.sample_rate(), wave.samples());
        // Trailing silence flushes the last streaming chunk.
        let silence = vec![0.0f32; (wave.sample_rate() as f32 * 0.66) as usize];
        stream.accept_waveform(wave.sample_rate(), &silence);
        stream.input_finished();
        while recognizer.is_ready(&stream) {
            recognizer.decode(&stream);
        }
        recognizer.get_result(&stream).map(|r| r.text).unwrap_or_default()
    }
}

fn run(name: &str, wavs: &[String], load: impl FnOnce() -> Box<dyn Fn(&Wave) -> String>) {
    let started = Instant::now();
    let transcribe = load();
    println!("\n## {name} (load {:.2}s)", started.elapsed().as_secs_f64());
    let (mut audio, mut elapsed, mut errors, mut total) = (0.0, 0.0, 0, 0);
    for path in wavs {
        let wave = Wave::read(path).unwrap_or_else(|| panic!("cannot read {path}"));
        let started = Instant::now();
        let text = transcribe(&wave);
        elapsed += started.elapsed().as_secs_f64();
        audio += wave.samples().len() as f64 / wave.sample_rate() as f64;
        let stem = Path::new(path).file_stem().unwrap().to_string_lossy();
        println!("[{stem}] {}", text.trim());
        if let Ok(reference) = std::fs::read_to_string(Path::new(path).with_extension("txt")) {
            let reference = words(&reference);
            errors += edit_distance(&reference, &words(&text));
            total += reference.len();
        }
    }
    print!("=> audio {audio:.1}s, decode {elapsed:.2}s, RTF {:.3}", elapsed / audio);
    if total > 0 {
        print!(", WER {:.1}% ({errors}/{total})", 100.0 * errors as f64 / total as f64);
    }
    println!();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let models = args.next().expect("usage: stt-bench <stt models dir> <wav>...");
    let models = Path::new(&models);
    let wavs: Vec<String> = args.collect();
    assert!(!wavs.is_empty(), "no WAV files given");
    run("viet-asr 86M", &wavs, || Box::new(offline(&models.join("viet-asr-86m"))));
    run("VietNote 78M offline", &wavs, || Box::new(offline(&models.join("vietnote-78m/offline"))));
    run("VietNote 78M streaming", &wavs, || Box::new(streaming(&models.join("vietnote-78m/streaming"))));
}
