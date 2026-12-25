//! Finds out what is said in Chinese, and when.
//!
//! The recogniser writes marks but gives no times, so an aligner finds each character afterwards. That one goes wrong
//! at long pauses, which is why the recording is cut at them first.

use super::{
    han::{has_han, pieces, units},
    job::Job,
    names::spellings,
    project::Name,
    sentences::Word,
    timing::{times, Timed},
};
use crate::paths::DataRoot;
use sherpa_onnx::{
    ForcedAligner, ForcedAlignerConfig, OfflineQwen3ASRModelConfig, OfflineRecognizer, OfflineRecognizerConfig, SileroVadModelConfig, VadModelConfig,
    VoiceActivityDetector,
};
use std::{ops::Range, path::Path};

const RATE: u32 = 16_000;
/// Samples the voice detector looks at together.
const WINDOW: usize = 512;
/// Seconds of silence that cut the recording, and the longest part without any.
const PAUSE: f32 = 0.8;
const LONGEST: f32 = 20.0;
/// Samples kept before and after each part, because the detector notices quiet beginnings late.
const MARGIN: u32 = RATE * 3 / 20;
/// Part of the time that finding the voices takes.
const DETECTING: f64 = 0.02;
/// Tokens for one part, enough for quick speech. More would only be needed when the recogniser is stuck on a noise.
fn tokens_for(samples: usize) -> usize {
    32 + 16 * samples / RATE as usize
}
const PROMPT_AND_PART_TOKENS: i32 = 1024;
/// Characters of all hints together.
const HINT_CHARACTERS: usize = 300;
/// How far the aligner searches, at first and when it found nothing. Wide searches are slow.
const SEARCHES: [(f32, f32); 2] = [(10.0, 40.0), (100.0, 400.0)];

/// Reads a mono WAV file part by part, so that a long film does not have to fit into memory. The recogniser is told how
/// `names` are written.
pub fn transcribe_chinese(root: &DataRoot, wav: &Path, names: &[Name], job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Word>, String> {
    let models = Models::new(root)?;
    let mut reader = hound::WavReader::open(wav).map_err(unreadable)?;
    let total = f64::from(reader.duration().max(1));
    let parts = voices(&models.voice, &mut reader, job, |share| on_share(DETECTING * share))?;
    let recognizer = models.recognizer()?;
    let mut aligners = Aligners::new(&models.aligner)?;
    let hints = hints(names);
    let mut words = Vec::new();
    for part in parts {
        job.check()?;
        let seconds = f64::from(part.end - part.start) / f64::from(RATE);
        reader.seek(part.start).map_err(|e| unreadable(e.into()))?;
        let mut samples = reader.samples::<i16>().take((part.end - part.start) as usize).map(to_float).collect::<Result<Vec<_>, _>>()?;
        // Recognisers of this library end the whole program when they get too little.
        samples.resize(samples.len().max(RATE as usize), 0.0);
        let mut text = hear(&recognizer, &samples, &hints);
        if !hints.is_empty() && (repeats_hints(&text, &hints) || is_too_much(&text, seconds)) {
            text = hear(&recognizer, &samples, &[]);
        }
        if is_too_much(&text, seconds) {
            // It got stuck on a noise.
            text.clear();
        }
        job.check()?;
        let pieces = pieces(&text);
        let aligned = if has_han(&text) { aligners.align(&samples, &text) } else { Vec::new() };
        let offset = f64::from(part.start) / f64::from(RATE);
        // Whole milliseconds keep the project file readable.
        let at = |time: f64| ((offset + time.min(seconds)) * 1000.0).round() / 1000.0;
        let said = times(&pieces, &aligned, seconds).into_iter().zip(pieces).map(|((start, end), text)| Word { text, start: at(start), end: at(end) });
        words.extend(without_gaps(said.collect()));
        on_share(DETECTING + (1.0 - DETECTING) * f64::from(part.end) / total);
    }
    on_share(1.0);
    Ok(words)
}

/// The recording was cut at every long pause, so one inside a part is a mistake of the aligner. Left there, it would cut
/// a sentence in the middle of a word.
fn without_gaps(mut said: Vec<Word>) -> Vec<Word> {
    for i in 1..said.len() {
        let next = said[i].start;
        let word = &mut said[i - 1];
        if !word.text.ends_with(['。', '！', '？', '…']) {
            word.end = next.max(word.end);
        }
    }
    said
}

fn unreadable(e: hound::Error) -> String {
    format!("Không đọc được tiếng của video: {e}")
}

fn to_float(sample: Result<i16, hound::Error>) -> Result<f32, String> {
    sample.map(|sample| f32::from(sample) / -f32::from(i16::MIN)).map_err(unreadable)
}

/// Windows does not accept `/` in paths that start with `\\?\`, as the app gets its folder, and the library puts them there.
fn plain(path: &Path) -> String {
    let path = path.to_string_lossy();
    match path.strip_prefix(r"\\?\") {
        Some(short) if !short.starts_with("UNC") => short.to_owned(),
        _ => path.into_owned(),
    }
}

struct Models {
    voice: String,
    aligner: String,
    recognizer: OfflineQwen3ASRModelConfig,
}

impl Models {
    fn new(root: &DataRoot) -> Result<Self, String> {
        let models = root.path().join("models");
        let find = |path: &str| {
            let path = models.join(path);
            if path.exists() { Ok(plain(&path)) } else { Err(format!("Chưa có mô hình tiếng Trung tại {}.", path.display())) }
        };
        let recognizer = OfflineQwen3ASRModelConfig {
            conv_frontend: Some(find("stt/qwen3-asr/conv_frontend.onnx")?),
            encoder: Some(find("stt/qwen3-asr/encoder.int8.onnx")?),
            decoder: Some(find("stt/qwen3-asr/decoder.int8.onnx")?),
            tokenizer: Some(find("stt/qwen3-asr/tokenizer")?),
            max_total_len: PROMPT_AND_PART_TOKENS,
            ..Default::default()
        };
        Ok(Self { voice: find("vad/silero_vad.onnx")?, aligner: find("align/zh")?, recognizer })
    }

    fn recognizer(&self) -> Result<OfflineRecognizer, String> {
        let mut config = OfflineRecognizerConfig::default();
        config.model_config.qwen3_asr = self.recognizer.clone();
        config.model_config.tokens = Some(String::new());
        config.model_config.num_threads = 4;
        OfflineRecognizer::create(&config).ok_or_else(|| "Không nạp được mô hình chép lời tiếng Trung. Tệp mô hình có thể bị hỏng.".into())
    }
}

/// Where somebody speaks, in samples.
fn voices(model: &str, reader: &mut hound::WavReader<impl std::io::Read>, job: &Job, on_share: impl Fn(f64)) -> Result<Vec<Range<u32>>, String> {
    let silero_vad = SileroVadModelConfig {
        model: Some(model.to_owned()),
        threshold: 0.5,
        min_silence_duration: PAUSE,
        min_speech_duration: 0.1,
        window_size: WINDOW as i32,
        max_speech_duration: LONGEST,
    };
    let config = VadModelConfig { silero_vad, sample_rate: RATE as i32, num_threads: 1, ..Default::default() };
    let detector = VoiceActivityDetector::create(&config, 60.0).ok_or("Không nạp được bộ tìm tiếng nói. Tệp mô hình có thể bị hỏng.")?;
    let total = reader.duration();
    let mut found = Vec::new();
    let mut collect = || {
        while let Some(part) = detector.front() {
            let start = part.start().max(0) as u32;
            found.push(start..start + part.n() as u32);
            detector.pop();
        }
    };
    let mut window = Vec::with_capacity(WINDOW);
    for (i, sample) in reader.samples::<i16>().enumerate() {
        window.push(to_float(sample)?);
        if window.len() == WINDOW {
            detector.accept_waveform(&window);
            window.clear();
            collect();
        }
        if i % (RATE as usize * 10) == 0 {
            job.check()?;
            on_share(i as f64 / f64::from(total));
        }
    }
    window.resize(WINDOW, 0.0);
    detector.accept_waveform(&window);
    detector.flush();
    collect();
    Ok(with_margins(found, total))
}

/// Parts never overlap: where two are close, each gets half of what is between them.
fn with_margins(parts: Vec<Range<u32>>, total: u32) -> Vec<Range<u32>> {
    let middle = |a: u32, b: u32| a + b.saturating_sub(a) / 2;
    let widened = |i: usize| {
        let part = &parts[i];
        let from = if i == 0 { 0 } else { middle(parts[i - 1].end, part.start) };
        let until = parts.get(i + 1).map_or(total, |next| middle(part.end, next.start));
        part.start.saturating_sub(MARGIN).max(from)..(part.end + MARGIN).min(until).min(total)
    };
    (0..parts.len()).map(widened).filter(|part| part.start < part.end).collect()
}

fn hear(recognizer: &OfflineRecognizer, samples: &[f32], hints: &[String]) -> String {
    let stream = recognizer.create_stream();
    if !hints.is_empty() {
        stream.set_option("hotwords", &hints.join(","));
    }
    stream.set_option("max_new_tokens", &tokens_for(samples.len()).to_string());
    stream.accept_waveform(RATE as i32, samples);
    recognizer.decode(&stream);
    stream.get_result().map(|found| found.text.trim().to_owned()).unwrap_or_default()
}

/// How the names are written, as many as fit: what the recogniser is told takes room from what it hears.
fn hints(names: &[Name]) -> Vec<String> {
    let mut room = HINT_CHARACTERS;
    let fits = |spelling: &&str| {
        room = room.saturating_sub(spelling.chars().count() + 1);
        room > 0
    };
    names.iter().flat_map(spellings).take_while(fits).map(str::to_owned).collect()
}

/// More than anybody could say in this time. Quick speech has about seven characters in a second.
fn is_too_much(text: &str, seconds: f64) -> bool {
    units(text) as f64 > 5.0 + 10.0 * seconds
}

/// For noises and very short words the recogniser sometimes writes down the hints instead of what it hears.
fn repeats_hints(text: &str, hints: &[String]) -> bool {
    let mut others = text.to_owned();
    let mut repeated = 0;
    // The longest first, because one may be part of another.
    let mut hints: Vec<_> = hints.iter().collect();
    hints.sort_by_key(|hint| std::cmp::Reverse(hint.len()));
    for hint in hints {
        if others.contains(hint.as_str()) {
            others = others.replace(hint.as_str(), " ");
            repeated += 1;
        }
    }
    let letters = |text: &str| units(&text.replace(|c: char| !c.is_alphanumeric(), " "));
    // Two names may well be called one after the other.
    repeated >= 3 && letters(&others) * 5 <= letters(text)
}

fn aligner(folder: &str, (beam, retry_beam): (f32, f32)) -> Option<ForcedAligner> {
    let mut config = ForcedAlignerConfig { model_dir: Some(folder.to_owned()), lexicon: Some(format!("{folder}/lexicon.txt")), ..Default::default() };
    (config.options.beam, config.options.retry_beam) = (beam, retry_beam);
    ForcedAligner::create(&config)
}

/// The same aligner with narrow and wide search. The second one is only made when it is needed.
struct Aligners<'a> {
    folder: &'a str,
    made: Vec<Option<ForcedAligner>>,
}

impl<'a> Aligners<'a> {
    /// Fails when the files are damaged. Otherwise the whole film would silently get wrong times.
    fn new(folder: &'a str) -> Result<Self, String> {
        let narrow = aligner(folder, SEARCHES[0]).ok_or("Không nạp được bộ căn thời gian tiếng Trung. Tệp mô hình có thể bị hỏng.")?;
        Ok(Self { folder, made: vec![Some(narrow)] })
    }

    /// Nothing when the text does not fit to what is heard.
    fn align(&mut self, samples: &[f32], text: &str) -> Vec<Timed> {
        for (i, &search) in SEARCHES.iter().enumerate() {
            if self.made.len() == i {
                self.made.push(aligner(self.folder, search));
            }
            let Some(aligner) = &self.made[i] else { continue };
            let stream = aligner.create_stream();
            stream.accept_waveform(RATE as i32, samples);
            let found = aligner.compute(&stream, text).and_then(|found| found.tiers.into_iter().find(|tier| tier.name == "words"));
            let timed = |tier: sherpa_onnx::AlignmentTier| tier.intervals.into_iter().filter(|word| !word.text.is_empty());
            let words: Vec<_> = found.into_iter().flat_map(timed).map(|word| Timed { text: word.text, start: word.start.into(), end: word.end.into() }).collect();
            if !words.is_empty() {
                return words;
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio, dubbing::sentences::sentences};
    use std::path::PathBuf;

    #[test]
    fn repeated_hints_are_noticed() {
        let hints: Vec<String> = ["祝枝山", "枝山", "素鼎录", "明英宗"].map(String::from).into();
        assert!(repeats_hints("祝枝山 素鼎录 明英宗", &hints) && repeats_hints("祝枝山,枝山。素鼎录", &hints));
        // Names that are really said.
        for text in ["祝枝山。", "祝枝山！明英宗！", "祝枝山、明英宗，是的。", "祝枝山和明英宗都是明朝人。", "这是素鼎录。", ""] {
            assert!(!repeats_hints(text, &hints), "{text}");
        }
        assert!(!repeats_hints("哎。", &[]));
    }

    #[test]
    fn a_long_table_leaves_room_for_the_recording() {
        let names: Vec<_> = (0..200).map(|i| Name { name: "x".into(), heard: format!("名字{i}") }).collect();
        let hints = hints(&names);
        assert!((40..100).contains(&hints.len()) && hints[0] == "名字0", "{}", hints.len());
    }

    #[test]
    fn nobody_speaks_that_fast() {
        assert!(is_too_much(&"士料".repeat(100), 0.7));
        assert!(!is_too_much("你你怎么说菜就菜呀？", 0.6) && !is_too_much(&"很快的话".repeat(20), 10.0) && !is_too_much("", 0.0));
    }

    #[test]
    fn a_gap_of_the_aligner_does_not_cut_a_sentence() {
        let word = |text: &str, start: f64| Word { text: text.into(), start, end: start + 0.2 };
        let said = without_gaps(vec![word("这", 0.0), word("八", 0.2), word("国。", 1.5), word("好", 3.0)]);
        assert_eq!(said.iter().map(|word| word.end).collect::<Vec<_>>(), [0.2, 1.5, 1.7, 3.2]);
        assert_eq!(sentences(&said).iter().map(|line| line.en.as_str()).collect::<Vec<_>>(), ["这八国。", "好"]);
    }

    #[test]
    fn parts_get_margins_without_overlapping() {
        assert_eq!(with_margins(vec![1_000..20_000, 21_000..40_000, 60_000..70_000], 71_000), [0..20_500, 20_500..42_400, 57_600..71_000]);
        assert!(with_margins(Vec::new(), 0).is_empty());
    }

    #[test]
    fn missing_models_are_named() {
        let error = transcribe_chinese(&DataRoot::at(Path::new("nowhere")), Path::new("x.wav"), &[], &Job::default(), |_| {}).unwrap_err();
        assert!(error.starts_with("Chưa có mô hình tiếng Trung"), "{error}");
    }

    #[test]
    fn the_library_can_read_the_paths() {
        for (path, want) in [(r"\\?\D:\Speech Bee\models", r"D:\Speech Bee\models"), (r"D:\models", r"D:\models"), (r"\\?\UNC\nas\models", r"\\?\UNC\nas\models")] {
            assert_eq!(plain(Path::new(path)), want);
        }
    }

    /// In the long form that the app gets.
    fn home() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize().unwrap()
    }

    #[test]
    #[ignore = "needs the downloaded Chinese models"]
    fn recordings_of_any_length_are_read() {
        for samples in [0, 1, 160, 800, 16_000, 480_010] {
            let wav = std::env::temp_dir().join(format!("speech-bee-{}.wav", uuid::Uuid::new_v4()));
            audio::write_wav(&wav, &vec![0.0; samples], RATE).unwrap();
            let words = transcribe_chinese(&DataRoot::at(&home()), &wav, &[], &Job::default(), |_| {});
            std::fs::remove_file(&wav).unwrap();
            assert!(words.unwrap().is_empty(), "{samples}");
        }
    }

    /// `SPEECH_BEE_WAV` is a mono recording with 16 kHz, `SPEECH_BEE_NAMES` Chinese names with commas between them.
    #[test]
    #[ignore = "needs the downloaded Chinese models and a recording"]
    fn real_recording() {
        let wav = std::env::var("SPEECH_BEE_WAV").unwrap();
        let names = [Name { name: "x".into(), heard: std::env::var("SPEECH_BEE_NAMES").unwrap_or_default() }];
        let started = std::time::Instant::now();
        let shares = std::cell::RefCell::new(Vec::new());
        let words = transcribe_chinese(&DataRoot::at(&home()), Path::new(&wav), &names, &Job::default(), |share| shares.borrow_mut().push(share)).unwrap();
        println!("{:.1} s", started.elapsed().as_secs_f64());
        assert!(shares.borrow().windows(2).all(|pair| pair[0] <= pair[1]) && words.windows(2).all(|pair| pair[0].start <= pair[1].start));
        for line in sentences(&words) {
            println!("LINE\t{:.2}\t{:.2}\t{}", line.start, line.end, line.en);
        }
    }
}
