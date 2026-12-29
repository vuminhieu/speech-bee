//! Finds out what is said in English or Japanese, and when. Both recognisers are of the same kind and give the times
//! themselves.

use super::{
    job::Job,
    sentences::{self, Word},
    transcribe_japanese,
};
use crate::{audio, paths::DataRoot};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig};
use std::path::Path;

/// Seconds the recogniser gets at once, and how many of the last ones are searched for a quiet place to cut.
const PIECE: usize = 30;
const SEARCH: usize = 12;

pub struct Model {
    folder: &'static str,
    /// In messages.
    language: &'static str,
    /// Makes words out of tokens, when each starts, how long it is, and where the piece starts.
    words: fn(&[String], &[f32], &[f32], f64) -> Vec<Word>,
}

pub const ENGLISH: Model = Model { folder: "parakeet-en", language: "tiếng Anh", words: sentences::from_tokens };
pub const JAPANESE: Model = Model { folder: "haas-ja", language: "tiếng Nhật", words: transcribe_japanese::from_tokens };

/// Reads a mono WAV file piece by piece, so that a long film does not have to fit into memory. The pieces are not cut at
/// pauses as for Chinese: under loud music that loses whole lines.
pub fn transcribe(root: &DataRoot, wav: &Path, model: &Model, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Word>, String> {
    let recognizer = load(root, model)?;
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
            words.extend((model.words)(&found.tokens, &starts, &lengths, done as f64 / f64::from(rate)));
        }
        piece.drain(..cut);
        done += cut;
        on_share(done as f64 / f64::from(total));
    }
}

fn load(root: &DataRoot, model: &Model) -> Result<OfflineRecognizer, String> {
    let dir = root.stt_model(model.folder);
    let files = ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"].map(|name| dir.join(name));
    if !files.iter().all(|file| file.is_file()) {
        return Err(format!("Chưa có mô hình chép lời {} trong {}.", model.language, dir.display()));
    }
    let [encoder, decoder, joiner, tokens] = files.map(|file| Some(file.to_string_lossy().into_owned()));
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer = OfflineTransducerModelConfig { encoder, decoder, joiner };
    config.model_config.tokens = tokens;
    config.model_config.model_type = Some("nemo_transducer".into());
    config.model_config.num_threads = 4;
    OfflineRecognizer::create(&config).ok_or_else(|| format!("Không nạp được mô hình chép lời {}. Tệp mô hình có thể bị hỏng.", model.language))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recogniser ends the whole program when a piece is too short for it, and any film can end with one.
    #[test]
    #[ignore = "needs the downloaded dubbing models"]
    fn recordings_of_any_length_are_read() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for (model, samples) in [ENGLISH, JAPANESE].iter().flat_map(|model| [0, 1, 160, 800, 16_000, 480_010].map(|samples| (model, samples))) {
            let wav = std::env::temp_dir().join(format!("speech-bee-{}.wav", uuid::Uuid::new_v4()));
            audio::write_wav(&wav, &vec![0.0; samples], 16_000).unwrap();
            let words = transcribe(&DataRoot::at(home), &wav, model, &Job::default(), |_| {});
            std::fs::remove_file(&wav).unwrap();
            assert!(words.unwrap().is_empty(), "{} {samples}", model.language);
        }
    }

    #[test]
    fn a_missing_model_is_named() {
        let error = transcribe(&DataRoot::at(Path::new("nowhere")), Path::new("x.wav"), &JAPANESE, &Job::default(), |_| {}).unwrap_err();
        assert!(error.starts_with("Chưa có mô hình chép lời tiếng Nhật"), "{error}");
    }

    /// `SPEECH_BEE_WAV` is a mono recording with 16 kHz, `SPEECH_BEE_LANGUAGE` is `japanese` or nothing for English.
    #[test]
    #[ignore = "needs the downloaded dubbing models and a recording"]
    fn real_recording_with_times() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let model = if std::env::var("SPEECH_BEE_LANGUAGE").is_ok_and(|language| language == "japanese") { JAPANESE } else { ENGLISH };
        let started = std::time::Instant::now();
        let words = transcribe(&DataRoot::at(home), Path::new(&std::env::var("SPEECH_BEE_WAV").unwrap()), &model, &Job::default(), |_| {}).unwrap();
        println!("{:.1} s", started.elapsed().as_secs_f64());
        for line in sentences::sentences(&words) {
            println!("LINE\t{:.2}\t{:.2}\t{}", line.start, line.end, line.en);
        }
    }
}
