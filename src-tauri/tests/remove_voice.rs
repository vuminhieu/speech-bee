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

    let run = |model: &str, input: &Path, output: &Path, extra: &[&str]| {
        let runtime = home.join("engines/onnxruntime-directml/onnxruntime.dll");
        Command::new(env!("CARGO_BIN_EXE_speech-bee"))
            .arg("remove-voice")
            .args([&runtime, &home.join(model), input, output])
            .args(extra)
            .output()
            .unwrap()
    };
    for (name, extra) in [("ra-card.wav", &[][..]), ("ra-cpu.wav", &["processor"][..])] {
        let out = folder.join(name);
        let done = run("models/separate/UVR-MDX-NET-Inst_HQ_3.onnx", &input, &out, extra);
        assert!(done.status.success(), "{name}: {}", String::from_utf8_lossy(&done.stderr));
        assert_eq!(String::from_utf8(done.stdout).unwrap().trim(), "share 1", "{name}");
        let result: Vec<i16> = hound::WavReader::open(&out).unwrap().into_samples().map(Result::unwrap).collect();
        assert_eq!(result.len(), 4 * RATE as usize, "{name}");
        // A steady tone is not a voice, so it stays, on both DirectML and CPU.
        let loudest = result.iter().skip(RATE as usize).map(|s| s.unsigned_abs()).max().unwrap();
        assert!((6_000..10_000).contains(&loudest), "{name}: {loudest}");
    }

    let failed = run("models/separate/missing.onnx", &input, &output, &[]);
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(!failed.status.success() && !stderr.is_empty());
    assert!(!stderr.contains("failed "), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&failed.stdout).trim(), "failed model");

    // A damaged input file is marked as an I/O failure so the app does not retry on CPU, and the tag stays out of stderr.
    let damaged = folder.join("hỏng.wav");
    std::fs::write(&damaged, b"not a wav file").unwrap();
    let bad_out = folder.join("ra-hỏng.wav");
    let failed_io = run("models/separate/UVR-MDX-NET-Inst_HQ_3.onnx", &damaged, &bad_out, &[]);
    let stderr = String::from_utf8_lossy(&failed_io.stderr);
    assert!(!failed_io.status.success() && !stderr.is_empty());
    assert!(!stderr.contains("failed "), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&failed_io.stdout).trim(), "failed io");
    assert!(!bad_out.exists());

    std::fs::remove_dir_all(folder).unwrap();
}
