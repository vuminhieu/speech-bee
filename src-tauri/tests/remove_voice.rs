//! The app's own program file also takes voices out of recordings, in a process without a window.

use std::{path::Path, process::Command};

const RATE: u32 = 44_100;

/// Two seconds of a tone, shorter than the piece the model works on.
#[test]
#[ignore = "needs the downloaded dubbing tools"]
fn the_program_filters_a_recording_and_reports_its_progress() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&folder).unwrap();
    let (input, output) = (folder.join("vào.wav"), folder.join("ra.wav"));
    let spec = hound::WavSpec { channels: 2, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(&input, spec).unwrap();
    for i in 0..2 * RATE {
        let sample = ((i as f32 * 220.0 * std::f32::consts::TAU / RATE as f32).sin() * 8_000.0) as i16;
        writer.write_sample(sample).unwrap();
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();

    let run = |model: &str| {
        let runtime = home.join("engines/onnxruntime-directml/onnxruntime.dll");
        Command::new(env!("CARGO_BIN_EXE_speech-bee")).arg("remove-voice").args([&runtime, &home.join(model), &input, &output]).output().unwrap()
    };
    let done = run("models/separate/UVR-MDX-NET-Inst_HQ_3.onnx");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    assert_eq!(String::from_utf8(done.stdout).unwrap().trim(), "share 1");
    let result: Vec<i16> = hound::WavReader::open(&output).unwrap().into_samples().map(Result::unwrap).collect();
    assert_eq!(result.len(), 4 * RATE as usize);
    // A steady tone is not a voice, so it stays.
    let loudest = result.iter().skip(RATE as usize).map(|s| s.unsigned_abs()).max().unwrap();
    assert!((6_000..10_000).contains(&loudest), "{loudest}");

    let failed = run("models/separate/missing.onnx");
    assert!(!failed.status.success() && !failed.stderr.is_empty());
    std::fs::remove_dir_all(folder).unwrap();
}
