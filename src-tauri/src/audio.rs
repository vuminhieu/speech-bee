//! Audio decoding, WAV writing and splitting of long recordings.

use std::{fs::File, io::ErrorKind, ops::Range, path::Path};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::{DecoderOptions, CODEC_TYPE_NULL},
    errors::Error as MediaError,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::MetadataOptions,
    probe::Hint,
};

/// Mono samples in the range -1.0..=1.0.
pub struct Audio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl Audio {
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.sample_rate)
    }

    /// Samples between two times, clamped to the recording.
    pub fn slice(&self, start: f64, end: f64) -> &[f32] {
        let index = |t: f64| ((t.max(0.0) * f64::from(self.sample_rate)) as usize).min(self.samples.len());
        let (from, to) = (index(start), index(end));
        &self.samples[from..to.max(from)]
    }
}

/// Decodes WAV, MP3, M4A/MP4, FLAC or OGG and mixes it down to mono.
pub fn decode(path: &Path) -> Result<Audio, String> {
    let unreadable = |_: MediaError| "Không đọc được âm thanh trong tệp này. Hãy thử tệp WAV, MP3 hoặc M4A.".to_owned();
    let file = File::open(path).map_err(|e| format!("Không mở được tệp: {e}"))?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(extension);
    }
    let mut format = symphonia::default::get_probe()
        .format(&hint, stream, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(unreadable)?
        .format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some())
        .ok_or("Tệp này không có âm thanh.")?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(unreadable)?;

    let mut samples = Vec::new();
    let mut sample_rate = 0;
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(MediaError::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => break,
            Err(MediaError::ResetRequired) => break,
            Err(e) => return Err(unreadable(e)),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            // A damaged frame is skipped; the rest of the file is still usable.
            Err(MediaError::DecodeError(_)) => continue,
            Err(e) => return Err(unreadable(e)),
        };
        let spec = *decoded.spec();
        sample_rate = spec.rate;
        let channels = spec.channels.count().max(1);
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        samples.extend(buffer.samples().chunks_exact(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32));
    }
    if samples.is_empty() {
        return Err("Tệp này không có âm thanh.".into());
    }
    Ok(Audio { samples, sample_rate })
}

/// Writes 16-bit mono WAV, the format the TTS engine reads without ffmpeg.
pub fn write_wav(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    let spec = hound::WavSpec { channels: 1, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let write = || -> Result<(), hound::Error> {
        let mut writer = hound::WavWriter::create(path, spec)?;
        for sample in samples {
            writer.write_sample((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?;
        }
        writer.finalize()
    };
    write().map_err(|e| format!("Không ghi được tệp WAV: {e}"))
}

/// Splits audio into pieces of at most 20 seconds, cutting at the quietest
/// moment of each piece's last 8 seconds so words are not cut in half.
pub fn split_at_pauses(samples: &[f32], sample_rate: u32) -> Vec<Range<usize>> {
    let longest = 20 * sample_rate as usize;
    let mut pieces = Vec::new();
    let mut start = 0;
    while samples.len() - start > longest {
        let cut = start + quietest_moment(&samples[start..start + longest], sample_rate, 8);
        pieces.push(start..cut);
        start = cut;
    }
    if start < samples.len() {
        pieces.push(start..samples.len());
    }
    pieces
}

/// Where the last `seconds` of the samples are quietest: the best place to cut without halving a word.
pub fn quietest_moment(samples: &[f32], sample_rate: u32, seconds: usize) -> usize {
    let rate = sample_rate as usize;
    let frame = (rate / 10).max(1);
    let window = samples.len().saturating_sub(seconds * rate);
    let energy = |frame: &[f32]| frame.iter().map(|s| s * s).sum::<f32>();
    let frames = samples[window..].chunks_exact(frame).map(energy).enumerate();
    let quietest = frames.min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(i, _)| i);
    window + quietest * frame + frame / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 1000;

    #[test]
    fn short_audio_stays_in_one_piece() {
        assert_eq!(split_at_pauses(&vec![0.5; 5000], RATE), vec![0..5000]);
        assert!(split_at_pauses(&[], RATE).is_empty());
    }

    #[test]
    fn long_audio_is_cut_inside_the_pause_without_losing_samples() {
        let mut samples = vec![0.5; 45_000];
        samples[15_000..15_400].fill(0.0);
        let pieces = split_at_pauses(&samples, RATE);
        assert!((15_000..15_400).contains(&pieces[0].end), "cut at {}", pieces[0].end);
        assert!(pieces.iter().all(|p| p.len() <= 20_000));
        assert!(pieces.windows(2).all(|p| p[0].end == p[1].start));
        assert_eq!((pieces[0].start, pieces.last().unwrap().end), (0, samples.len()));
    }

    /// Where the cuts fall decides what the transcribe screen writes, so they must not move.
    #[test]
    fn transcribe_screen_still_gets_pieces_of_20_seconds() {
        let mut seed = 1_u32;
        let noise: Vec<f32> = std::iter::repeat_with(|| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as f32 / 65_536.0 - 0.5
        })
        .take(70_000)
        .collect();
        let ends: Vec<usize> = split_at_pauses(&noise, RATE).iter().map(|p| p.end).collect();
        assert_eq!(ends, [17_550, 31_800, 46_250, 59_200, 70_000]);
    }

    #[test]
    fn wav_round_trip_keeps_length_and_level() {
        let path = std::env::temp_dir().join(format!("speech-bee-{}.wav", uuid::Uuid::new_v4()));
        write_wav(&path, &[0.0, 0.5, -0.5, 2.0], 16_000).unwrap();
        let audio = decode(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((audio.samples.len(), audio.sample_rate), (4, 16_000));
        assert!((audio.samples[1] - 0.5).abs() < 0.001);
        assert!(audio.samples[3] <= 1.0);
    }

    #[test]
    fn slice_is_clamped() {
        let audio = Audio { samples: vec![0.0; 2000], sample_rate: RATE };
        assert_eq!(audio.slice(0.5, 1.5).len(), 1000);
        assert_eq!(audio.slice(-1.0, 99.0).len(), 2000);
        assert_eq!(audio.slice(1.5, 0.5).len(), 0);
    }
}
