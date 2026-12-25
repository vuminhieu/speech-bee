//! Restores punctuation and casing with VietNote's XLM-RoBERTa model.
//!
//! Follows `punct/punctuate.py` of VietNote ASR (https://github.com/kaisye/vietnote-asr, Apache-2.0).

use ort::{environment::Environment, session::Session, value::Tensor};
use std::{collections::HashMap, fs, path::Path, sync::Mutex};
use tokenizers::Tokenizer;

/// Words per model run; keeps most inputs within the 192 tokens it was trained on.
const CHUNK_WORDS: usize = 120;
/// Label order from the model's `config.json`.
const MARKS: [&str; 4] = ["", ",", ".", "?"];
const CASES: usize = 4;

pub struct Punctuator {
    tokenizer: Tokenizer,
    session: Session,
    /// Words with fixed inner capitals: "youtube" -> "YouTube".
    mixed_case: HashMap<String, String>,
}

impl Punctuator {
    pub fn load(model_dir: &Path, onnx_runtime: &Path, threads: usize) -> Result<Self, String> {
        let failed = |e: &dyn std::fmt::Display| format!("Không nạp được mô hình dấu câu: {e}");
        let environment = environment(onnx_runtime).map_err(|e| failed(&e))?;
        let tokenizer = Tokenizer::from_file(model_dir.join("tokenizer").join("tokenizer.json")).map_err(|e| failed(&e))?;
        let mixed_case = fs::read_to_string(model_dir.join("mixed_case.json")).map_err(|e| failed(&e))?;
        let mixed_case = serde_json::from_str(&mixed_case).map_err(|e| failed(&e))?;
        let session = Session::builder(&environment)
            .and_then(|b| Ok(b.with_intra_threads(threads)?))
            .and_then(|mut b| b.commit_from_file(model_dir.join("model.int8.onnx")))
            .map_err(|e| failed(&e))?;
        Ok(Self { tokenizer, session, mixed_case })
    }

    /// Adds marks and capitals; the result has one entry for each input word.
    pub fn restore(&mut self, words: &[&str]) -> Result<Vec<String>, String> {
        let mut out: Vec<String> = Vec::with_capacity(words.len());
        let mut sentence_start = true;
        while out.len() < words.len() {
            let rest = &words[out.len()..];
            let labels = self.predict(&rest[..rest.len().min(CHUNK_WORDS)]).map_err(|e| format!("Không thêm được dấu câu: {e}"))?;
            for (word, (mark, case)) in rest.iter().zip(labels) {
                let mut word = match case {
                    1 => capitalize(word),
                    2 => word.to_uppercase(),
                    3 => self.mixed_case.get(*word).cloned().unwrap_or_else(|| capitalize(word)),
                    _ => (*word).to_owned(),
                };
                if sentence_start {
                    word = capitalize(&word);
                }
                sentence_start = mark >= 2;
                out.push(word + MARKS[mark]);
            }
        }
        Ok(out)
    }

    /// (mark, case) labels for the leading words that fit in one run, at least one.
    fn predict(&mut self, words: &[&str]) -> Result<Vec<(usize, usize)>, Box<dyn std::error::Error + Send + Sync>> {
        let encoding = self.tokenizer.encode(words, true)?;
        let to_tensor = |values: &[u32]| Tensor::from_array(([1, values.len()], values.iter().map(|&v| i64::from(v)).collect::<Vec<_>>()));
        let (ids, mask) = (to_tensor(encoding.get_ids())?, to_tensor(encoding.get_attention_mask())?);
        let outputs = self.session.run(ort::inputs!["input_ids" => ids, "attention_mask" => mask])?;
        let (_, marks) = outputs["punct"].try_extract_tensor::<f32>()?;
        let (_, cases) = outputs["case"].try_extract_tensor::<f32>()?;

        // Each word is labelled by its first token. Words cut off by the token limit go to the next run.
        let mut labels = Vec::with_capacity(words.len());
        for (token, word) in encoding.get_word_ids().iter().enumerate() {
            if *word == Some(labels.len() as u32) {
                labels.push((largest(marks, token, MARKS.len()), largest(cases, token, CASES)));
            }
        }
        if labels.is_empty() {
            labels.push((0, 0));
        }
        Ok(labels)
    }
}

/// A process may only ever make one, so it is kept for the next time the model is loaded.
fn environment(onnx_runtime: &Path) -> Result<Environment, String> {
    static KEPT: Mutex<Option<Environment>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(environment) = &*kept {
        return Ok(environment.clone());
    }
    // Loaded from its own library: sherpa-onnx links a separate copy that it does not expose.
    let environment = ort::init_from(onnx_runtime).map_err(|e| e.to_string())?.with_telemetry(false).build().map_err(|e| e.to_string())?;
    Ok(kept.insert(environment).clone())
}

fn largest(scores: &[f32], token: usize, labels: usize) -> usize {
    let row = &scores[token * labels..(token + 1) * labels];
    (0..labels).max_by(|&a, &b| row[a].total_cmp(&row[b]).then(b.cmp(&a))).unwrap_or(0)
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}
