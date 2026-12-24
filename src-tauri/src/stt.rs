//! Speech-to-text with sherpa-onnx, running inside the app process.

use crate::{
    audio,
    paths::DataRoot,
    vietnote_text::{self, Punctuator},
};
use serde::{Deserialize, Serialize};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig};
use std::{path::Path, sync::Mutex, time::Instant};

const PUNCTUATION_FOLDER: &str = "vietnote-78m/punct";
/// Share of the progress bar for recognition; the rest is for punctuation.
const RECOGNITION_SHARE: f64 = 0.95;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SttModel {
    VietNote,
    VietAsr,
}

impl SttModel {
    pub const ALL: [Self; 2] = [Self::VietNote, Self::VietAsr];

    /// The name in saved transcripts, the same as in the UI.
    pub fn id(self) -> &'static str {
        match self {
            Self::VietNote => "vietNote",
            Self::VietAsr => "vietAsr",
        }
    }

    pub fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|model| model.id() == id).unwrap_or(Self::VietNote)
    }

    fn folder(self) -> &'static str {
        match self {
            Self::VietNote => "vietnote-78m/offline",
            Self::VietAsr => "viet-asr-86m",
        }
    }

    pub fn is_installed(self, root: &DataRoot) -> bool {
        let dir = root.stt_model(self.folder());
        let recognizer = ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"].iter().all(|f| dir.join(f).is_file());
        let punctuation = || root.stt_model(PUNCTUATION_FOLDER).join("model.int8.onnx").is_file() && root.onnx_runtime().is_file();
        recognizer && (self != Self::VietNote || punctuation())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    pub segments: Vec<Segment>,
    pub audio_seconds: f64,
    pub elapsed_seconds: f64,
}

/// Keeps the last used model loaded, since loading takes one to two seconds.
#[derive(Default)]
pub struct SttEngine(Mutex<Option<Loaded>>);

struct Loaded {
    model: SttModel,
    recognizer: OfflineRecognizer,
    /// VietNote writes bare lowercase words; viet-asr punctuates by itself.
    punctuator: Option<Punctuator>,
}

impl SttEngine {
    /// Lets go of the model files, so that they can be replaced.
    pub fn unload(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Blocking; `on_progress` receives the finished fraction, 0.0..=1.0.
    pub fn transcribe(&self, root: &DataRoot, model: SttModel, path: &Path, on_progress: impl Fn(f64)) -> Result<Transcript, String> {
        let audio = audio::decode(path)?;
        let started = Instant::now();
        // A panic in an earlier run leaves no half-written state here.
        let mut loaded = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.as_ref().is_none_or(|current| current.model != model) {
            *loaded = None; // free the old model before loading the new one
            *loaded = Some(load(root, model)?);
        }
        let Loaded { recognizer, punctuator, .. } = loaded.as_mut().expect("model was just loaded");

        let mut segments = Vec::new();
        let seconds = |sample: usize| sample as f64 / f64::from(audio.sample_rate);
        for piece in audio::split_at_pauses(&audio.samples, audio.sample_rate) {
            let stream = recognizer.create_stream();
            stream.accept_waveform(audio.sample_rate as i32, &audio.samples[piece.clone()]);
            recognizer.decode(&stream);
            let text = stream.get_result().map(|r| r.text.trim().to_owned()).unwrap_or_default();
            if !text.is_empty() {
                segments.push(Segment { start: seconds(piece.start), end: seconds(piece.end), text });
            }
            on_progress(RECOGNITION_SHARE * piece.end as f64 / audio.samples.len() as f64);
        }
        if let Some(punctuator) = punctuator {
            let raw: Vec<String> = segments.iter().map(|s| s.text.clone()).collect();
            for (segment, text) in segments.iter_mut().zip(vietnote_text::finish(&raw, punctuator)?) {
                segment.text = text;
            }
        }
        Ok(Transcript { segments, audio_seconds: audio.seconds(), elapsed_seconds: started.elapsed().as_secs_f64() })
    }
}

fn load(root: &DataRoot, model: SttModel) -> Result<Loaded, String> {
    let dir = root.stt_model(model.folder());
    // Check first so the message can name the folder that is incomplete.
    if !model.is_installed(root) {
        return Err(format!("Chưa có mô hình nhận dạng trong {}.", dir.display()));
    }
    let file = |name: &str| Some(dir.join(name).to_string_lossy().into_owned());
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer =
        OfflineTransducerModelConfig { encoder: file("encoder.int8.onnx"), decoder: file("decoder.int8.onnx"), joiner: file("joiner.int8.onnx") };
    config.model_config.tokens = file("tokens.txt");
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(4));
    config.model_config.num_threads = threads as i32;
    config.decoding_method = Some("modified_beam_search".into());
    config.max_active_paths = 4;
    let recognizer =
        OfflineRecognizer::create(&config).ok_or("Không nạp được mô hình nhận dạng. Tệp mô hình có thể bị hỏng, hãy tải lại.")?;
    let punctuator = match model {
        SttModel::VietNote => Some(Punctuator::load(&root.stt_model(PUNCTUATION_FOLDER), &root.onnx_runtime(), threads)?),
        SttModel::VietAsr => None,
    };
    Ok(Loaded { model, recognizer, punctuator })
}
