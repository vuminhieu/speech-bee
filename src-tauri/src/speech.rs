//! Reads a text part by part and joins the results into one WAV file on disk.

use crate::text_chunks::{Chunk, Gap};
use serde::Serialize;
use std::{
    fs::{self, File},
    future::Future,
    io::{BufWriter, Cursor},
    path::{Path, PathBuf},
};

/// Enough detail for the widest waveform the UI draws.
const MAX_PEAKS: usize = 1000;
const PEAKS_PER_SECOND: u32 = 100;

#[derive(Clone, Serialize)]
pub struct SpeechProgress {
    /// Finished parts.
    done: usize,
    total: usize,
    /// Finished fraction of the text, 0.0..=1.0.
    share: f64,
}

/// What the UI needs to show a clip without loading all of it.
pub struct Summary {
    pub seconds: f64,
    pub peaks: Vec<f32>,
}

/// Returns `None` when cancelled, which is checked between parts because the
/// engine finishes a part even after its request is dropped.
pub async fn read_aloud<F: Future<Output = Result<Vec<u8>, String>>>(
    chunks: &[Chunk],
    output: &Path,
    speak: impl Fn(String) -> F,
    cancelled: impl Fn() -> bool,
    on_progress: impl Fn(SpeechProgress),
) -> Result<Option<Summary>, String> {
    let length = |chunk: &Chunk| chunk.text.chars().count();
    let total_chars: usize = chunks.iter().map(length).sum();
    let mut done_chars = 0;
    let mut file = SpeechFile::new(output);
    for (i, chunk) in chunks.iter().enumerate() {
        on_progress(SpeechProgress { done: i, total: chunks.len(), share: done_chars as f64 / total_chars as f64 });
        let wav = match speak(chunk.text.clone()).await {
            // One failure should not throw away minutes of finished parts.
            Err(_) if i > 0 && !cancelled() => speak(chunk.text.clone()).await?,
            result => result?,
        };
        if cancelled() {
            return Ok(None);
        }
        file.append(&wav, chunk.gap_before)?;
        done_chars += length(chunk);
    }
    file.finish().map(Some)
}

/// A WAV file that is removed again unless it is finished.
struct SpeechFile {
    path: PathBuf,
    writer: Option<hound::WavWriter<BufWriter<File>>>,
    peaks: Vec<f32>,
}

impl SpeechFile {
    fn new(path: &Path) -> Self {
        Self { path: path.to_path_buf(), writer: None, peaks: Vec::new() }
    }

    fn append(&mut self, wav: &[u8], gap: Gap) -> Result<(), String> {
        let mut reader = hound::WavReader::new(Cursor::new(wav)).map_err(unreadable)?;
        let spec = reader.spec();
        if (spec.channels, spec.bits_per_sample, spec.sample_format) != (1, 16, hound::SampleFormat::Int) {
            return Err("Bộ đọc giọng nói trả về âm thanh có định dạng lạ.".into());
        }
        let voice = reader.samples::<i16>().collect::<Result<Vec<_>, _>>().map_err(unreadable)?;
        if self.writer.is_none() {
            self.writer = Some(hound::WavWriter::create(&self.path, spec).map_err(unwritable)?);
        }
        let writer = self.writer.as_mut().expect("writer was just created");
        if writer.spec() != spec {
            return Err("Bộ đọc giọng nói trả về các phần có định dạng khác nhau.".into());
        }
        let mut samples = vec![0; (pause_seconds(gap) * f64::from(spec.sample_rate)) as usize];
        samples.extend(voice);
        for &sample in &samples {
            writer.write_sample(sample).map_err(unwritable)?;
        }
        let frame = (spec.sample_rate / PEAKS_PER_SECOND).max(1) as usize;
        self.peaks.extend(samples.chunks(frame).map(|f| loudest(f.iter().map(|&s| f32::from(s) / f32::from(i16::MAX)))));
        Ok(())
    }

    fn finish(mut self) -> Result<Summary, String> {
        let writer = self.writer.take().ok_or("Không có gì để đọc.")?;
        let seconds = f64::from(writer.duration()) / f64::from(writer.spec().sample_rate);
        if let Err(e) = writer.finalize() {
            let _ = fs::remove_file(&self.path);
            return Err(unwritable(e));
        }
        Ok(Summary { seconds, peaks: shrink(&self.peaks) })
    }
}

impl Drop for SpeechFile {
    fn drop(&mut self) {
        // Windows cannot remove a file that is still open.
        if self.writer.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// The silence at the edges of each part already gives about 0.3 seconds. This
/// adds up to the pauses the engine makes itself: 0.5 between sentences, 0.8 between paragraphs.
fn pause_seconds(gap: Gap) -> f64 {
    match gap {
        Gap::None => 0.0,
        Gap::Sentence => 0.2,
        Gap::Paragraph => 0.45,
    }
}

/// Outline of the audio for drawing: at most `MAX_PEAKS` values, 0.0..=1.0.
pub fn shrink(levels: &[f32]) -> Vec<f32> {
    levels.chunks(levels.len().div_ceil(MAX_PEAKS).max(1)).map(|group| loudest(group.iter().copied())).collect()
}

fn loudest(levels: impl Iterator<Item = f32>) -> f32 {
    levels.fold(0.0_f32, |max, level| max.max(level.abs())).min(1.0)
}

fn unreadable(e: hound::Error) -> String {
    format!("Bộ đọc giọng nói trả về dữ liệu không hợp lệ: {e}")
}

fn unwritable(e: hound::Error) -> String {
    format!("Không lưu được âm thanh: {e}")
}

#[cfg(test)]
#[path = "speech_tests.rs"]
mod tests;
