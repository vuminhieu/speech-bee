//! Finds out what is said in English, and when.

use super::{job::Job, sentences::{self, Word}};
use crate::{audio, paths::DataRoot};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig};
use std::path::Path;

/// Seconds the recogniser gets at once, and how many of the last ones are searched for a quiet place to cut.
const PIECE: usize = 30;
const SEARCH: usize = 12;

/// Reads a mono WAV file piece by piece, so that a long film does not have to fit into memory.
pub fn transcribe(root: &DataRoot, wav: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Word>, String> {
    let recognizer = load(root)?;
    let unreadable = |e: hound::Error| format!("Không đọc được tiếng của video: {e}");
    let mut reader = hound::WavReader::open(wav).map_err(unreadable)?;
    let (rate, total) = (reader.spec().sample_rate, reader.duration());
    let mut samples = reader.samples::<i16>();
    let mut words = Vec::new();
    let mut piece: Vec<f32> = Vec::new();
    let mut done = 0;
    loop {
        job.check()?;
        for sample in samples.by_ref().take(PIECE * rate as usize - piece.len()) {
            piece.push(f32::from(sample.map_err(unreadable)?) / -f32::from(i16::MIN));
        }
        if piece.is_empty() {
            return Ok(words);
        }
        let is_last = done + piece.len() == total as usize;
        let cut = if is_last { piece.len() } else { audio::quietest_moment(&piece, rate, SEARCH) };
        let mut heard = piece[..cut].to_vec();
        // The recogniser ends the whole program when it gets less than a few hundredths of a second.
        heard.resize(cut.max(rate as usize), 0.0);
        let stream = recognizer.create_stream();
        stream.accept_waveform(rate as i32, &heard);
        recognizer.decode(&stream);
        if let Some(found) = stream.get_result() {
            let (starts, lengths) = (found.timestamps.unwrap_or_default(), found.durations.unwrap_or_default());
            words.extend(sentences::from_tokens(&found.tokens, &starts, &lengths, done as f64 / f64::from(rate)));
        }
        piece.drain(..cut);
        done += cut;
        on_share(done as f64 / f64::from(total));
    }
}

fn load(root: &DataRoot) -> Result<OfflineRecognizer, String> {
    let dir = root.stt_model("parakeet-en");
    let files = ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"].map(|name| dir.join(name));
    if !files.iter().all(|file| file.is_file()) {
        return Err(format!("Chưa có mô hình chép lời tiếng Anh trong {}.", dir.display()));
    }
    let [encoder, decoder, joiner, tokens] = files.map(|file| Some(file.to_string_lossy().into_owned()));
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer = OfflineTransducerModelConfig { encoder, decoder, joiner };
    config.model_config.tokens = tokens;
    config.model_config.model_type = Some("nemo_transducer".into());
    config.model_config.num_threads = 4;
    OfflineRecognizer::create(&config).ok_or_else(|| "Không nạp được mô hình chép lời tiếng Anh. Tệp mô hình có thể bị hỏng.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recogniser ends the whole program when a piece is too short for it, and any film can end with one.
    #[test]
    #[ignore = "needs the downloaded dubbing models"]
    fn recordings_of_any_length_are_read() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for samples in [0, 1, 160, 800, 16_000, 480_010] {
            let wav = std::env::temp_dir().join(format!("speech-bee-{}.wav", uuid::Uuid::new_v4()));
            audio::write_wav(&wav, &vec![0.0; samples], 16_000).unwrap();
            let words = transcribe(&DataRoot::at(home), &wav, &Job::default(), |_| {});
            std::fs::remove_file(&wav).unwrap();
            assert!(words.unwrap().is_empty(), "{samples}");
        }
    }
}
