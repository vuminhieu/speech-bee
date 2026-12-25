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
