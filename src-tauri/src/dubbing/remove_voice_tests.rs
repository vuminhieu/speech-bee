use super::*;
use std::path::PathBuf;

struct Files {
    folder: PathBuf,
    input: PathBuf,
    output: PathBuf,
}

impl Files {
    /// A stereo recording of noise.
    fn new(samples: usize) -> (Self, Vec<i16>) {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&folder).unwrap();
        let mut seed = 3_u32;
        let noise: Vec<i16> = std::iter::repeat_with(|| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 16) as i32 / 4 - 8_192) as i16
        })
        .take(2 * samples)
        .collect();
        let files = Self { input: folder.join("in.wav"), output: folder.join("out.wav"), folder };
        let spec = hound::WavSpec { channels: 2, sample_rate: RATE as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut writer = hound::WavWriter::create(&files.input, spec).unwrap();
        noise.iter().for_each(|&s| writer.write_sample(s).unwrap());
        writer.finalize().unwrap();
        (files, noise)
    }

    fn result(&self) -> Vec<i16> {
        hound::WavReader::open(&self.output).unwrap().into_samples().map(Result::unwrap).collect()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Also checks that pieces join without a seam and that the result is as long as the input.
#[test]
fn stft_and_back_is_the_same_sound() {
    for samples in [0, 1, 5_000, STEP + 1] {
        let (files, noise) = Files::new(samples);
        filter(&files.input, &files.output, |_, _| Ok(()), |_| {}).unwrap();
        let result = files.result();
        assert_eq!(result.len(), noise.len());
        let worst = noise.iter().zip(&result).map(|(a, b)| (i32::from(*a) - i32::from(*b)).abs()).max().unwrap_or(0);
        assert!(worst <= 2, "off by {worst} of 32768 with {samples} samples");
    }
}

#[test]
fn channels_stay_apart() {
    let (files, noise) = Files::new(30_000);
    filter(&files.input, &files.output, |left, _| { left.fill(Complex32::default()); Ok(()) }, |_| {}).unwrap();
    let result = files.result();
    assert!(result.iter().step_by(2).all(|&s| s == 0));
    assert!(noise.iter().zip(&result).skip(1).step_by(2).all(|(a, b)| a.abs_diff(*b) <= 2));
}

#[test]
fn helper_arguments_keep_four_args_for_card_and_add_processor_on_cpu() {
    let (rt, model, input, part) = (Path::new("ort.dll"), Path::new("m.onnx"), Path::new("in.wav"), Path::new("out.part"));
    assert_eq!(helper_args(rt, model, input, part, true), ["remove-voice", "ort.dll", "m.onnx", "in.wav", "out.part"]);
    assert_eq!(
        helper_args(rt, model, input, part, false),
        ["remove-voice", "ort.dll", "m.onnx", "in.wav", "out.part", "processor"]
    );
}

#[test]
fn retry_rule_only_retries_once_for_model_or_crash_failures() {
    assert!(should_retry(true, Failure::Model));
    assert!(should_retry(true, Failure::Crashed));
    assert!(!should_retry(true, Failure::Io));
    assert!(!should_retry(true, Failure::Cancelled));

    for failure in [Failure::Model, Failure::Crashed, Failure::Io, Failure::Cancelled] {
        assert!(!should_retry(false, failure), "{failure:?}");
    }
}

#[test]
fn fallback_retries_once_and_reports_the_second_error_when_both_fail() {
    // Succeeds on the first run: no retry and no fallback note.
    let mut modes = Vec::new();
    let mut notes = Vec::new();
    run_with_fallback(
        |use_card| {
            modes.push(use_card);
            Ok(())
        },
        |note| notes.push(note.to_owned()),
    )
    .unwrap();
    assert_eq!(modes, [true]);
    assert!(notes.is_empty());

    // Model failure on card falls back to CPU and succeeds.
    let (mut modes, mut notes) = (Vec::new(), Vec::new());
    run_with_fallback(
        |use_card| {
            modes.push(use_card);
            if use_card { Err((Failure::Model, "directml error".into())) } else { Ok(()) }
        },
        |note| notes.push(note.to_owned()),
    )
    .unwrap();
    assert_eq!(modes, [true, false]);
    assert_eq!(notes, ["directml error"]);

    // Crash on card falls back to CPU; if CPU also fails, the second run's error is returned.
    let (mut modes, mut notes) = (Vec::new(), Vec::new());
    let err = run_with_fallback(
        |use_card| {
            modes.push(use_card);
            if use_card { Err((Failure::Crashed, String::new())) } else { Err((Failure::Model, "cpu error".into())) }
        },
        |note| notes.push(note.to_owned()),
    )
    .unwrap_err();
    assert_eq!(modes, [true, false]);
    assert_eq!(notes, [""]);
    assert_eq!(err, (Failure::Model, "cpu error".into()));

    // I/O and cancellation failures never retry.
    for failure in [Failure::Io, Failure::Cancelled] {
        let (mut modes, mut notes) = (Vec::new(), Vec::new());
        let err = run_with_fallback(
            |use_card| {
                modes.push(use_card);
                Err((failure, "stop".into()))
            },
            |note| notes.push(note.to_owned()),
        )
        .unwrap_err();
        assert_eq!(modes, [true], "{failure:?}");
        assert!(notes.is_empty(), "{failure:?}");
        assert_eq!(err, (failure, "stop".into()));
    }
}

#[test]
fn message_parser_reads_progress_and_failure_tags() {
    assert_eq!(parse_message("share 0.5"), Some(Message::Share(0.5)));
    assert_eq!(parse_message("failed model"), Some(Message::Failed(Failure::Model)));
    assert_eq!(parse_message("failed io"), Some(Message::Failed(Failure::Io)));
    assert_eq!(parse_message("other output"), None);
}

#[test]
fn filter_distinguishes_io_and_model_errors() {
    let (files, _) = Files::new(1_000);

    // Corrupt WAV input -> Failure::Io.
    let bad = files.folder.join("bad.wav");
    fs::write(&bad, b"not a wav").unwrap();
    let err = filter(&bad, &files.output, |_, _| Ok(()), |_| {}).unwrap_err();
    assert_eq!(err.kind, Failure::Io);

    // Wrong audio format (mono) -> Failure::Io.
    let mono = files.folder.join("mono.wav");
    let spec = hound::WavSpec { channels: 1, sample_rate: RATE as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(&mono, spec).unwrap();
    writer.write_sample(0_i16).unwrap();
    writer.finalize().unwrap();
    let err = filter(&mono, &files.output, |_, _| Ok(()), |_| {}).unwrap_err();
    assert_eq!(err.kind, Failure::Io);
    assert!(err.message.contains("định dạng lạ"), "{}", err.message);

    // Unwritable output path -> Failure::Io.
    let missing_dir_out = files.folder.join("no-such-dir").join("out.wav");
    let err = filter(&files.input, &missing_dir_out, |_, _| Ok(()), |_| {}).unwrap_err();
    assert_eq!(err.kind, Failure::Io);

    // Error during model inference -> Failure::Model.
    let err = filter(&files.input, &files.output, |_, _| Err("inference failed".into()), |_| {}).unwrap_err();
    assert_eq!(err, HelperError { kind: Failure::Model, message: "inference failed".into() });
}

#[test]
fn missing_model_fails_without_leaving_a_part_file() {
    let (files, _) = Files::new(100);
    let root = DataRoot::at(&files.folder);
    let err = remove_voice(&std::env::current_exe().unwrap(), &root, &files.input, &files.output, &Job::default(), |_| {}).unwrap_err();
    assert!(err.contains("Chưa có mô hình tách lời"), "{err}");
    assert!(!files.output.with_extension("part").exists());
}
