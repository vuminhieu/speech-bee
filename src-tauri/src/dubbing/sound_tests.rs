use super::*;
use crate::{
    dubbing::{fit::Placed, project::{Kind, Line, OriginalVoice}},
    ffmpeg::tests::Setup,
};

fn samples(path: &Path) -> Vec<i16> {
    hound::WavReader::open(path).unwrap().into_samples().map(Result::unwrap).collect()
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn loudness_is_measured_for_a_file_and_for_a_difference() {
    let setup = Setup::new();
    let tone = |name: &str, level: &str| setup.make(name, &format!("-f lavfi -i sine=frequency=1000:duration=3 -af volume={level} -ac 2 -ar 44100"));
    let (loud, soft) = (tone("a.wav", "1"), tone("b.wav", "0.5"));
    let measure = |sound: &Path, without: Option<&Path>| loudness(&setup.tools, sound, without, &Job::default()).unwrap();
    let level = measure(&loud, None);
    assert!((-24.0..-14.0).contains(&level), "{level}");
    assert!((level - measure(&soft, None) - 6.0).abs() < 0.2);
    // What is left of the loud one without the soft one is another soft one.
    assert!((level - measure(&loud, Some(&soft)) - 6.0).abs() < 0.2);
    assert!(measure(&loud, Some(&loud)) < -60.0);
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_mix_is_as_long_as_the_original_and_the_same_where_nothing_is_read() {
    let setup = Setup::new();
    let original = setup.make("original.wav", "-f lavfi -i sine=frequency=300:duration=10.123 -af volume=2 -ac 2 -ar 44100");
    let voiceless = setup.make("voiceless.wav", "-f lavfi -i anullsrc=r=44100:cl=stereo -t 10.123 -c:a pcm_s16le");
    // The voice track of the app has another rate and may end a little earlier.
    let voice = setup.make("voice.wav", "-f lavfi -i sine=frequency=900:duration=1 -af adelay=4000:all=1,apad=whole_dur=10.1 -ac 1 -ar 48000");
    let mut project = Project::new("film.mp4".into(), Kind::Film, "voice".into());
    project.lines = vec![Line { placed: Some(Placed { at: 4.0, until: 5.0, speed: 1.0 }), ..Line::new(4.0, 5.0, "Hello.".into()) }];
    let out = setup.folder.join("mix.wav");
    let sources = Sources { original: &original, voiceless: &voiceless, voice: &voice };
    mix(&setup.tools, &project, &sources, &out, &Job::default(), |_| {}).unwrap();
    let (before, after) = (samples(&original), samples(&out));
    assert_eq!(before.len(), after.len());
    let at = |seconds: f64| (seconds * RATE as f64) as usize * 2;
    assert!(before[..at(3.8)] == after[..at(3.8)] && before[at(5.4)..] == after[at(5.4)..]);
    assert!(before[at(4.1)..at(4.9)] != after[at(4.1)..at(4.9)]);
    assert!(!setup.files().iter().any(|name| name.contains("mix.voice")));

    // A film whose sound ends early still gets all of its last line.
    let short = setup.make("short.wav", "-f lavfi -i sine=frequency=300:duration=4.5 -ac 2 -ar 44100");
    let shorter = Sources { original: &short, voiceless: &voiceless, voice: &voice };
    mix(&setup.tools, &project, &shorter, &out, &Job::default(), |_| {}).unwrap();
    let whole = samples(&out);
    assert!(whole.len() >= at(10.0) && whole[at(4.8)..at(4.95)].iter().any(|s| s.abs() > 1_000));
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn the_new_voice_is_as_loud_as_the_original_one() {
    let setup = Setup::new();
    let silence = setup.make("silence.wav", "-f lavfi -i anullsrc=r=44100:cl=stereo -t 10 -c:a pcm_s16le");
    let voice = setup.make("voice.wav", "-f lavfi -i sine=frequency=1000:duration=10 -ac 1 -ar 48000");
    let mut project = Project::new("film.mp4".into(), Kind::Film, "voice".into());
    project.lines = vec![Line { placed: Some(Placed { at: 0.0, until: 10.0, speed: 1.0 }), ..Line::new(0.0, 10.0, "Hello.".into()) }];
    let out = setup.folder.join("mix.wav");
    project.original_voice = OriginalVoice::Removed;
    for (level, softest) in [(1, false), (-15, true)] {
        let original = setup.make(&format!("original{level}.wav"), &format!("-f lavfi -i sine=frequency=1000:duration=10 -af volume={level}dB -ac 2 -ar 44100"));
        let measure = |sound: &Path| loudness(&setup.tools, sound, None, &Job::default()).unwrap();
        mix(&setup.tools, &project, &Sources { original: &original, voiceless: &silence, voice: &voice }, &out, &Job::default(), |_| {}).unwrap();
        let (before, after) = (measure(&original), measure(&out));
        assert_eq!(before < SOFTEST, softest, "{before}");
        assert!((after - before.max(SOFTEST)).abs() < 0.3, "{after} for an original of {before}");
    }
}

#[test]
#[ignore = "needs the downloaded ffmpeg"]
fn a_quiet_original_voice_stays_well_below_the_new_one() {
    let setup = Setup::new();
    let silence = setup.make("silence.wav", "-f lavfi -i anullsrc=r=44100:cl=stereo -t 10 -c:a pcm_s16le");
    let voice = setup.make("voice.wav", "-f lavfi -i sine=frequency=1000:duration=10 -ac 1 -ar 48000");
    let mut project = Project::new("film.mp4".into(), Kind::Film, "voice".into());
    project.lines = vec![Line { placed: Some(Placed { at: 0.0, until: 10.0, speed: 1.0 }), ..Line::new(0.0, 10.0, "Hello.".into()) }];
    let measure = |sound: &Path, without: Option<&Path>| loudness(&setup.tools, sound, without, &Job::default()).unwrap();
    // The same distance in a loud video and in a quiet film.
    for (level, kept) in [(1, OriginalVoice::Clear), (1, OriginalVoice::Quiet), (1, OriginalVoice::Faint), (-8, OriginalVoice::Clear)] {
        let original = setup.make(&format!("original{level}{kept:?}.wav"), &format!("-f lavfi -i sine=frequency=1500:duration=10 -af volume={level}dB -ac 2 -ar 44100"));
        let mut mixed = |kept: OriginalVoice, name: &str| {
            project.original_voice = kept;
            let out = setup.folder.join(name);
            mix(&setup.tools, &project, &Sources { original: &original, voiceless: &silence, voice: &voice }, &out, &Job::default(), |_| {}).unwrap();
            out
        };
        let (quiet, removed) = (mixed(kept, "quiet.wav"), mixed(OriginalVoice::Removed, "removed.wav"));
        let below = measure(&removed, None) - measure(&quiet, Some(&removed));
        assert!((below - kept.below().unwrap()).abs() < 0.5, "{below} LU for {kept:?} at {level} dB");
    }
}
