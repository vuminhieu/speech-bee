//! Takes the voices out of a recording and leaves music and noises.
//!
//! This runs in a process of its own, started from the app's program file. Only one ONNX Runtime library fits into a
//! process, and the one that uses the graphics card would change the punctuation VietNote writes.

use super::{
    job::Job,
    mix::RATE,
    stft::{Stft, BINS, EDGE, FRAMES, PIECE},
};
use crate::paths::DataRoot;
use ort::{
    environment::Environment,
    ep::{directml::PerformancePreference, DirectML},
    session::Session,
    value::Tensor,
};
use realfft::num_complex::Complex32;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

/// First argument that makes the app's program do this instead of opening a window.
const HELPER: &str = "remove-voice";
const SHARE: &str = "share ";
/// The model leaves out the highest value of each frame, and was trained without the lowest ones.
const MODEL_BINS: usize = BINS - 1;
const EMPTY_BINS: usize = 3;
/// The model makes everything a little quieter.
const COMPENSATION: f32 = 1.022;
/// Samples a piece adds to the result.
const STEP: usize = PIECE - 2 * EDGE;

/// Runs the helper process. `program` is the app's own program file; both files are 16-bit stereo WAV at 44.1 kHz.
pub fn remove_voice(program: &Path, root: &DataRoot, input: &Path, output: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    let model = root.path().join("models").join("separate").join("UVR-MDX-NET-Inst_HQ_3.onnx");
    let runtime = runtime(root);
    if !model.is_file() {
        return Err(format!("Chưa có mô hình tách lời tại {}.", model.display()));
    }
    let part = output.with_extension("part");
    let mut command = Command::new(program);
    command.arg(HELPER).args([&runtime, &model, input, &part]);
    let removed = job
        .run(&mut command, |line| line.strip_prefix(SHARE)?.trim().parse().ok(), on_share)
        .map_err(|e| if job.is_cancelled() { e } else { format!("Không tách được lời gốc: {e}") })
        .and_then(|()| fs::rename(&part, output).map_err(|e| format!("Không ghi được {}: {e}", output.display())));
    if removed.is_err() {
        let _ = fs::remove_file(&part);
    }
    removed
}

/// The ONNX Runtime library for helper processes.
pub(super) fn runtime(root: &DataRoot) -> PathBuf {
    let directml = root.path().join("engines").join("onnxruntime-directml").join("onnxruntime.dll");
    // The one that ships with the speech engine works too, only much slower.
    if directml.is_file() { directml } else { root.onnx_runtime() }
}

pub(super) fn load_runtime(runtime: &Path) -> Result<Environment, String> {
    let failed = |e: &dyn std::fmt::Display| format!("không nạp được ONNX Runtime ({e})");
    ort::init_from(runtime).map_err(|e| failed(&e))?.with_telemetry(false).build().map_err(|e| failed(&e))
}

/// Does the work when this process was started for it, and returns `None` when it is the app.
pub fn run_as_helper() -> Option<ExitCode> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != HELPER {
        return None;
    }
    let files: Vec<_> = args.collect();
    let [runtime, model, input, output] = files.as_slice() else { return Some(ExitCode::FAILURE) };
    let worked = load(Path::new(runtime), Path::new(model)).and_then(|mut session| {
        let on_share = |share| println!("{SHARE}{share}");
        filter(Path::new(input), Path::new(output), |left, right| infer(&mut session, left, right).map_err(|e| e.to_string()), on_share)
    });
    Some(match worked {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    })
}

fn load(runtime: &Path, model: &Path) -> Result<Session, String> {
    let failed = |e: &dyn std::fmt::Display| format!("không nạp được mô hình ({e})");
    let environment = load_runtime(runtime)?;
    // Processors often have a small graphics unit too. Without any graphics card the processor does the work.
    let card = DirectML::default().with_performance_preference(PerformancePreference::HighPerformance).build();
    Session::builder(&environment)
        .and_then(|b| Ok(b.with_intra_threads(6)?))
        .and_then(|b| Ok(b.with_memory_pattern(false)?))
        .and_then(|b| Ok(b.with_execution_providers([card])?))
        .and_then(|mut b| b.commit_from_file(model))
        .map_err(|e| failed(&e))
}

/// Replaces the spectrum of both channels by the one without voices.
fn infer(session: &mut Session, left: &mut [Complex32], right: &mut [Complex32]) -> ort::Result<()> {
    const PLANE: usize = MODEL_BINS * FRAMES;
    // Four planes: real and imaginary parts of the left, then of the right channel.
    let mut input = vec![0.0_f32; 4 * PLANE];
    for (channel, spectrum) in [&*left, &*right].into_iter().enumerate() {
        for frame in 0..FRAMES {
            for bin in EMPTY_BINS..MODEL_BINS {
                let value = spectrum[frame * BINS + bin];
                let place = 2 * channel * PLANE + bin * FRAMES + frame;
                (input[place], input[place + PLANE]) = (value.re, value.im);
            }
        }
    }
    let input = Tensor::from_array(([1, 4, MODEL_BINS, FRAMES], input))?;
    let outputs = session.run(ort::inputs![input])?;
    let (_, output) = outputs[0].try_extract_tensor::<f32>()?;
    for (channel, spectrum) in [left, right].into_iter().enumerate() {
        for frame in 0..FRAMES {
            for bin in 0..MODEL_BINS {
                let place = 2 * channel * PLANE + bin * FRAMES + frame;
                spectrum[frame * BINS + bin] = Complex32::new(output[place], output[place + PLANE]) * COMPENSATION;
            }
            spectrum[frame * BINS + MODEL_BINS] = Complex32::default();
        }
    }
    Ok(())
}

/// Sends a stereo WAV file through `change` in overlapping pieces, so that a long film does not have to fit into memory.
/// The result has exactly as many samples as the input.
fn filter(
    input: &Path,
    output: &Path,
    mut change: impl FnMut(&mut [Complex32], &mut [Complex32]) -> Result<(), String>,
    on_share: impl Fn(f64),
) -> Result<(), String> {
    let failed = |e: hound::Error| e.to_string();
    let mut reader = hound::WavReader::open(input).map_err(failed)?;
    let spec = reader.spec();
    if (spec.channels, spec.sample_rate as usize, spec.bits_per_sample) != (2, RATE, 16) {
        return Err("âm thanh đầu vào có định dạng lạ".into());
    }
    let mut writer = hound::WavWriter::create(output, spec).map_err(failed)?;
    let total = reader.duration() as usize;
    let mut samples = reader.samples::<i16>();
    let stft = Stft::new();
    let mut channels = [vec![0.0_f32; EDGE], vec![0.0_f32; EDGE]];
    let mut written = 0;
    while written < total {
        while channels[1].len() < PIECE {
            for channel in &mut channels {
                // Silence after the end.
                channel.push(f32::from(samples.next().transpose().map_err(failed)?.unwrap_or(0)) / 32_768.0);
            }
        }
        let [mut left, mut right] = channels.each_ref().map(|channel| stft.analyse(channel));
        change(&mut left, &mut right)?;
        let (left, right) = (stft.synthesize(&mut left), stft.synthesize(&mut right));
        let count = STEP.min(total - written);
        for (left, right) in left.iter().zip(&right).skip(EDGE).take(count) {
            for sample in [left, right] {
                writer.write_sample((sample * 32_768.0).round() as i16).map_err(failed)?;
            }
        }
        for channel in &mut channels {
            channel.drain(..STEP);
        }
        written += count;
        on_share(written as f64 / total as f64);
    }
    writer.finalize().map_err(failed)
}

#[cfg(test)]
#[path = "remove_voice_tests.rs"]
mod tests;
