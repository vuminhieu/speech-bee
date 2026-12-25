//! Makes the sound of the dubbed video out of the original sound, the background without voices, and the readings.

use super::{
    job::Job,
    mix::{Frame, Mixer, Plan, DUCK, RATE},
    project::Project,
};
use crate::ffmpeg::Ffmpeg;
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

/// Makes the reading clearer and more even, the way the channel does it.
const VOICE_FILTER: &str = "highpass=f=80,highshelf=f=3500:g=1.5,acompressor=threshold=-22dB:ratio=2.6:attack=6:release=110:makeup=3";
/// The voice is as loud as the original ones, within these limits, in LUFS. In old and quiet films a voice much louder
/// than the rest seems to come from somewhere else, so the lower limit only keeps it easy to understand.
const SOFTEST: f32 = -23.0;
const LOUDEST: f32 = -14.0;
/// The voice is measured as one channel, but heard from two, which makes it louder by this much.
const TWO_CHANNELS: f32 = 3.01;

/// All WAV: `original` and `voiceless` in stereo, 16 bits and 44.1 kHz, `voice` as `read_lines` writes it.
pub struct Sources<'a> {
    pub original: &'a Path,
    pub voiceless: &'a Path,
    pub voice: &'a Path,
}

/// Writes the finished sound, as long as the original or, when that ends before the video, as long as the readings.
pub fn mix(ffmpeg: &Ffmpeg, project: &Project, sources: &Sources, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    // Not cut to 16 bits: the filter makes it louder than fits, and only the mix brings it down again.
    let voice = out.with_extension("voice.wav");
    let rate = RATE.to_string();
    let args = ["-af", VOICE_FILTER, "-ar", &rate, "-ac", "1", "-c:a", "pcm_f32le", "-f", "wav"].map(Into::into);
    let made = ffmpeg
        .run(&[vec!["-i".into(), sources.voice.into()], args.to_vec()].concat(), 1.0, &voice, job, |_| {})
        .and_then(|()| {
            let speech = loudness(ffmpeg, sources.original, Some(sources.voiceless), job)?;
            let wanted = speech.clamp(SOFTEST, LOUDEST);
            let factor = |decibels: f32| 10_f32.powf(decibels / 20.0);
            let gain = factor(wanted - loudness(ffmpeg, &voice, None, job)? - TWO_CHANNELS);
            // Never louder than it was.
            let left = project.original_voice.below().map_or(0.0, |below| (factor(wanted - below - speech) / DUCK).min(1.0));
            let plan = Plan::new(&project.lines, left, gain);
            mix_files(&Sources { voice: &voice, ..*sources }, &plan, out, job, on_share)
        });
    let _ = fs::remove_file(&voice);
    if made.is_err() {
        let _ = fs::remove_file(out);
    }
    made
}

fn mix_files(sources: &Sources, plan: &Plan, out: &Path, job: &Job, on_share: impl Fn(f64)) -> Result<(), String> {
    let failed = |e: hound::Error| format!("Không trộn được tiếng: {e}");
    let open = |path: &Path| hound::WavReader::open(path).map_err(failed);
    let (mut original, mut voice) = (open(sources.original)?, open(sources.voice)?);
    let mut voiceless = open(sources.voiceless)?;
    let total = original.duration().max(voice.duration()) as usize;
    let mut writer = hound::WavWriter::create(out, original.spec()).map_err(failed)?;
    let mut mixer = Mixer::new(plan);
    let mut write = |frames: Vec<Frame>| -> Result<(), String> {
        // Rounded back to exactly the value that was read where nothing was mixed.
        frames.into_iter().flatten().try_for_each(|sample| writer.write_sample((sample * 32_768.0).round() as i16)).map_err(failed)
    };
    let mut done = 0;
    while done < total {
        job.check()?;
        let count = RATE.min(total - done);
        let sound = frames(&mut original, count).map_err(failed)?;
        let background = frames(&mut voiceless, count).map_err(failed)?;
        let mut spoken = voice.samples::<f32>().take(count).collect::<Result<Vec<_>, _>>().map_err(failed)?;
        spoken.resize(count, 0.0);
        write(mixer.add(&sound, &background, &spoken))?;
        done += count;
        on_share(done as f64 / total as f64);
    }
    write(mixer.finish())?;
    writer.finalize().map_err(failed)
}

/// Reads `count` stereo samples, with silence after the end.
fn frames(reader: &mut hound::WavReader<impl std::io::Read>, count: usize) -> Result<Vec<Frame>, hound::Error> {
    let samples = reader.samples::<i16>().take(2 * count).collect::<Result<Vec<_>, _>>()?;
    let mut frames: Vec<Frame> = samples.chunks_exact(2).map(|pair| [pair[0], pair[1]].map(|s| f32::from(s) / 32_768.0)).collect();
    frames.resize(count, [0.0; 2]);
    Ok(frames)
}

/// How loud a WAV file is as a whole, in LUFS, or what is in it but not in `without`.
fn loudness(ffmpeg: &Ffmpeg, sound: &Path, without: Option<&Path>, job: &Job) -> Result<f32, String> {
    const MEASURE: &str = "ebur128=metadata=1:framelog=quiet,ametadata=print:key=lavfi.r128.I:file=-";
    let mut command = std::process::Command::new(ffmpeg.program("ffmpeg"));
    command.args(["-nostdin", "-hide_banner", "-v", "error", "-i"]).arg(sound);
    match without {
        Some(without) => {
            command.arg("-i").arg(without).arg("-filter_complex");
            command.arg(format!("[0:a][1:a]amerge=inputs=2,pan=stereo|c0=c0-c2|c1=c1-c3,{MEASURE}"))
        }
        None => command.args(["-af", MEASURE]),
    };
    command.args(["-f", "null", "-"]);
    // Printed again and again for everything heard so far; the last one counts.
    let measured = Arc::new(Mutex::new(None));
    let latest = Arc::clone(&measured);
    let read = move |line: &str| {
        let value = line.strip_prefix("lavfi.r128.I=")?.trim().parse::<f32>().ok()?;
        *latest.lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
        None
    };
    job.run(&mut command, read, |_| {}).map_err(|e| if job.is_cancelled() { e } else { format!("Không đo được độ to: {e}") })?;
    let value = *measured.lock().unwrap_or_else(|e| e.into_inner());
    value.filter(|value| value.is_finite()).ok_or_else(|| "Không đo được độ to của tiếng.".into())
}

#[cfg(test)]
#[path = "sound_tests.rs"]
mod tests;
