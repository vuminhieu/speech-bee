//! Chooses a video encoder when subtitles are drawn into the picture.

use super::job::Job;

/// Encoders tried in order: hardware first, then the processor.
pub const ALL: [Encoder; 2] = [Encoder::Nvenc, Encoder::X264];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoder {
    /// NVIDIA hardware encoder.
    Nvenc,
    /// Software H.264 encoder, always built into ffmpeg.
    X264,
}

impl Encoder {
    /// Name ffmpeg uses for this encoder.
    pub fn name(self) -> &'static str {
        match self {
            Self::Nvenc => "h264_nvenc",
            Self::X264 => "libx264",
        }
    }

    /// Encoder-specific ffmpeg arguments. Pixel format, timestamps and HDR colour tags stay with the caller.
    pub fn args(self) -> &'static [&'static str] {
        match self {
            Self::Nvenc => &["-c:v", "h264_nvenc", "-preset", "p7", "-cq", "18", "-b:v", "0"],
            Self::X264 => &["-c:v", "libx264", "-preset", "medium", "-crf", "18"],
        }
    }
}

/// The selected encoder and any earlier ones that failed before it succeeded.
#[derive(Debug, PartialEq, Eq)]
pub struct Choice {
    pub encoder: Encoder,
    pub skipped: Vec<(Encoder, String)>,
}

/// Tries each encoder in order until one works, stopping right away if `job` is cancelled.
pub fn choose(job: &Job, mut try_one: impl FnMut(Encoder) -> Result<(), String>) -> Result<Choice, String> {
    let mut skipped = Vec::new();
    for encoder in ALL {
        job.check()?;
        match try_one(encoder) {
            Ok(()) => {
                job.check()?;
                return Ok(Choice { encoder, skipped });
            }
            Err(error) => {
                job.check()?;
                skipped.push((encoder, error));
            }
        }
    }
    let details = skipped.iter().map(|(encoder, error)| format!("{}: {error}", encoder.name())).collect::<Vec<_>>().join("; ");
    Err(format!(
        "Máy này không in được phụ đề vào hình của video. Hãy cập nhật trình điều khiển card đồ họa, hoặc chọn phụ đề là “Lớp rời”. ({details})"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvenc_arguments_match_the_existing_ones() {
        assert_eq!(Encoder::Nvenc.args().join(" "), "-c:v h264_nvenc -preset p7 -cq 18 -b:v 0");
        assert_eq!(Encoder::X264.args().join(" "), "-c:v libx264 -preset medium -crf 18");
    }

    #[test]
    fn picks_nvenc_when_it_works() {
        let mut tried = Vec::new();
        let choice = choose(&Job::default(), |encoder| {
            tried.push(encoder);
            Ok(())
        })
        .unwrap();
        assert_eq!(choice, Choice { encoder: Encoder::Nvenc, skipped: Vec::new() });
        assert_eq!(tried, [Encoder::Nvenc]);
    }

    #[test]
    fn falls_back_to_x264_when_nvenc_fails() {
        let mut tried = Vec::new();
        let choice = choose(&Job::default(), |encoder| {
            tried.push(encoder);
            match encoder {
                Encoder::Nvenc => Err("no nvenc".into()),
                Encoder::X264 => Ok(()),
            }
        })
        .unwrap();
        assert_eq!(choice, Choice { encoder: Encoder::X264, skipped: vec![(Encoder::Nvenc, "no nvenc".into())] });
        assert_eq!(tried, [Encoder::Nvenc, Encoder::X264]);
    }

    #[test]
    fn reports_both_errors_without_requiring_nvidia_when_all_encoders_fail() {
        let error = choose(&Job::default(), |encoder| match encoder {
            Encoder::Nvenc => Err("nvenc unavailable".into()),
            Encoder::X264 => Err("vulkan unavailable".into()),
        })
        .unwrap_err();
        assert!(error.contains("h264_nvenc: nvenc unavailable"), "{error}");
        assert!(error.contains("libx264: vulkan unavailable"), "{error}");
        assert!(error.contains("trình điều khiển card đồ họa"), "{error}");
        assert!(error.contains("Lớp rời"), "{error}");
        assert!(!error.contains("NVIDIA"), "{error}");
    }

    #[test]
    fn stops_immediately_when_cancelled() {
        let cancelled = Job::default();
        cancelled.cancel();
        let mut tried = Vec::new();
        let error = choose(&cancelled, |encoder| {
            tried.push(encoder);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error, "Đã hủy.");
        assert!(tried.is_empty());

        // Cancelled while the first encoder fails: does not move on to the second.
        let job = Job::default();
        let mut tried = Vec::new();
        let error = choose(&job, |encoder| {
            tried.push(encoder);
            job.cancel();
            Err("stopped".into())
        })
        .unwrap_err();
        assert_eq!(error, "Đã hủy.");
        assert_eq!(tried, [Encoder::Nvenc]);

        // Cancelled just as the first encoder finishes.
        let job = Job::default();
        let mut tried = Vec::new();
        let error = choose(&job, |encoder| {
            tried.push(encoder);
            job.cancel();
            Ok(())
        })
        .unwrap_err();
        assert_eq!(error, "Đã hủy.");
        assert_eq!(tried, [Encoder::Nvenc]);
    }
}
