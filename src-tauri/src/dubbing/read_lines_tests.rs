use super::*;
use crate::dubbing::{
    fit::{Placed, FASTEST},
    project::{Kind, Line},
    remembered_answers::Remembered,
};
use crate::pronunciation::{table, SavedWord, Word};
use std::{cell::RefCell, path::PathBuf};
use tauri::async_runtime::block_on;

/// Reads 0.3 seconds for each word, with silence at both ends like the real engine.
#[derive(Default)]
struct FakeReader {
    asked: RefCell<Vec<String>>,
    /// Who read them.
    voices: RefCell<Vec<String>>,
    emotions: RefCell<Vec<Emotion>>,
    /// Texts that fail, and how often.
    failing: RefCell<Vec<(&'static str, usize)>>,
}

impl Reader for FakeReader {
    async fn read(&self, text: &str, voice: &str, emotion: Emotion) -> Result<Vec<u8>, String> {
        self.asked.borrow_mut().push(text.to_owned());
        self.voices.borrow_mut().push(voice.to_owned());
        self.emotions.borrow_mut().push(emotion);
        if let Some((_, left)) = self.failing.borrow_mut().iter_mut().find(|(failing, left)| text == *failing && *left > 0) {
            *left -= 1;
            return Err("bộ đọc hỏng".into());
        }
        // A number is one word on paper and many when read.
        let words: usize = text.split_whitespace().map(|word| if word.contains("42.000") { 9 } else { 1 }).sum();
        let (silence, voice) = (vec![0_i16; 9_600], (0..words * 14_400).map(|i| if i % 100 < 50 { 9_000 } else { -9_000 }));
        let mut bytes = std::io::Cursor::new(Vec::new());
        let mut wav = hound::WavWriter::new(&mut bytes, SPEC).unwrap();
        silence.iter().copied().chain(voice).chain(silence.iter().copied()).for_each(|s| wav.write_sample(s).unwrap());
        wav.finalize().unwrap();
        Ok(bytes.into_inner())
    }

    fn speed_up(&self, from: &Path, to: &Path, speed: f64) -> Result<(), String> {
        let samples: Vec<i16> = hound::WavReader::open(from).unwrap().into_samples().map(Result::unwrap).collect();
        let mut wav = hound::WavWriter::create(to, SPEC).unwrap();
        (0..(samples.len() as f64 / speed) as usize).for_each(|i| wav.write_sample(samples[(i as f64 * speed) as usize]).unwrap());
        wav.finalize().unwrap();
        Ok(())
    }
}

/// Gives these answers one after another; asking more often is a mistake.
struct Answers(RefCell<Vec<&'static str>>, RefCell<Vec<String>>);

impl Translator for Answers {
    async fn ask(&self, prompt: &str, _: u32) -> Result<String, String> {
        self.1.borrow_mut().push(prompt.to_owned());
        assert!(!self.0.borrow().is_empty(), "asked too often: {prompt}");
        Ok(self.0.borrow_mut().remove(0).to_owned())
    }
}

struct Setup {
    folder: PathBuf,
    project: Project,
    reader: FakeReader,
    translator: Answers,
    words: Words,
}

impl Setup {
    /// Lines given as start, English and Vietnamese, in a video of 60 seconds.
    fn new(lines: &[(f64, &str, &str)], answers: &[&'static str]) -> Self {
        let mut project = Project::new("film.mp4".into(), Kind::Film, "voice".into());
        project.lines = lines.iter().map(|&(start, en, vi)| Line { vi: vi.into(), ..Line::new(start, start + 1.0, en.into()) }).collect();
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        Self { folder, project, reader: FakeReader::default(), translator: Answers(RefCell::new(answers.to_vec()), RefCell::default()), words: Words::default() }
    }

    fn run(&mut self) -> Result<(), String> {
        let reading = ReadLines { reader: &self.reader, translator: &self.translator, words: &self.words, folder: &self.folder, job: &Job::default() };
        block_on(reading.run(&mut self.project, 60.0, |_| Ok(()), |_| {}))
    }

    /// Reads a copy, as the app does while the translation waits for the approval.
    fn run_ahead(&self) -> Result<(), String> {
        let translator = Remembered::new(&self.translator, &self.folder);
        let reading = ReadLines { reader: &self.reader, translator: &translator, words: &self.words, folder: &self.folder, job: &Job::default() };
        block_on(reading.run_ahead(&mut self.project.clone(), 60.0, |_| {}))
    }

    /// Like `run`, with what was remembered.
    fn run_remembering(&mut self) -> Result<(), String> {
        let translator = Remembered::new(&self.translator, &self.folder);
        let reading = ReadLines { reader: &self.reader, translator: &translator, words: &self.words, folder: &self.folder, job: &Job::default() };
        block_on(reading.run(&mut self.project, 60.0, |_| Ok(()), |_| {}))
    }

    fn asked(&self) -> Vec<String> {
        self.reader.asked.take()
    }

    fn spoken(&self, line: usize) -> &str {
        self.project.lines[line].spoken.as_deref().unwrap()
    }

    fn placed(&self, line: usize) -> Placed {
        self.project.lines[line].placed.unwrap()
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn lines_are_read_into_one_track_as_long_as_the_video() {
    let mut setup = Setup::new(&[(1.0, "One two.", "một hai"), (10.0, "Three four five.", "ba bốn năm")], &[]);
    setup.run().unwrap();
    let samples: Vec<i16> = hound::WavReader::open(setup.folder.join(VOICE_TRACK)).unwrap().into_samples().map(Result::unwrap).collect();
    assert_eq!(samples.len(), 60 * 48_000);
    let is_loud = |from: f64, to: f64| samples[(from * 48e3) as usize..(to * 48e3) as usize].iter().any(|s| s.abs() > 8_000);
    // The silence around a reading is removed, so it starts when the line starts.
    assert!(!is_loud(0.0, 1.0) && is_loud(1.0, 1.1) && is_loud(1.5, 1.6) && !is_loud(1.75, 10.0) && is_loud(10.7, 10.9) && !is_loud(11.1, 60.0));
    assert_eq!((setup.placed(0).at, setup.placed(1).at, setup.placed(0).speed), (1.0, 10.0, 1.0));
}

#[test]
fn the_measured_length_decides_not_the_word_count() {
    // Eight words fit into four seconds easily, but this number takes nine words of time by itself.
    let mut setup = Setup::new(&[(0.0, "42,000 pounds of cargo arrived.", "42.000 pound hàng hóa đã đến"), (3.2, "Next.", "tiếp")], &["42.000 pound đã đến"]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), "42.000 pound đã đến");
    assert!(setup.translator.1.borrow()[0].contains("42,000 pounds of cargo arrived."));
}

const LONG: &str = "một hai ba bốn năm sáu bảy tám chín mười";

#[test]
fn at_most_two_rewrites_and_the_shortest_wins() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (1.5, "Next.", "tiếp")], &["một hai ba bốn năm sáu bảy", "một hai ba bốn năm sáu bảy tám"]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), "một hai ba bốn năm sáu bảy");
    assert_eq!(setup.placed(0).speed, FASTEST);
    // Settled: doing it again asks nobody.
    setup.asked();
    setup.run().unwrap();
    assert_eq!((setup.asked().len(), setup.spoken(0)), (0, "một hai ba bốn năm sáu bảy"));
}

#[test]
fn a_longer_rewrite_is_ignored() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &["một hai ba bốn năm sáu bảy tám chín mười mười một", ""]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), LONG);
    // It was not even read.
    assert_eq!(setup.asked(), [LONG, "tiếp"]);
}

#[test]
fn a_rewrite_may_not_add_abbreviations() {
    let vi = "khoa học và công nghệ của NASA đã tiến rất xa";
    let mut setup = Setup::new(&[(0.0, "NASA's science and technology went far.", vi), (2.0, "Next.", "tiếp")], &["KHCN của NASA tiến xa", "công nghệ NASA tiến xa"]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), "công nghệ NASA tiến xa");
    assert!(setup.translator.1.borrow()[0].contains("abbreviations"));
}

const NOT_SOLD: &str = "tôi nhất quyết không bán cho ông ấy đâu nhé";

#[test]
fn a_rewrite_that_says_something_else_is_asked_for_again_with_more_words() {
    let mut setup = Setup::new(&[(0.0, "I did not sell it to him.", NOT_SOLD), (2.0, "Next.", "tiếp")], &["tôi không bán ông", "tôi không bán cho ông ấy"]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), "tôi không bán cho ông ấy");
    // The wrong one was not even read.
    assert_eq!(setup.asked(), [NOT_SOLD, "tôi không bán cho ông ấy", "tiếp"]);
    let asked = setup.translator.1.borrow();
    assert!(asked[0].contains("to about 6 words") && asked[1].contains("to about 7 words"), "{asked:?}");
}

#[test]
fn a_line_that_only_gets_shorter_with_another_meaning_keeps_its_words() {
    let mut setup = Setup::new(&[(0.0, "I did not sell it to him.", NOT_SOLD), (2.0, "Next.", "tiếp")], &["tôi không bán ông", "tôi bán cho ông ấy"]);
    setup.run().unwrap();
    assert_eq!((setup.spoken(0), setup.placed(0).speed), (NOT_SOLD, FASTEST));
}

#[test]
fn the_full_translation_is_kept_next_to_the_short_one() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &["một hai ba"]);
    setup.run().unwrap();
    assert_eq!((setup.project.lines[0].vi.as_str(), setup.spoken(0)), (LONG, "một hai ba"));
}

#[test]
fn an_edited_line_is_never_rewritten() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &[]);
    setup.project.lines[0].edited = true;
    setup.run().unwrap();
    assert_eq!((setup.spoken(0), setup.placed(0).speed), (LONG, FASTEST));
}

#[test]
fn only_the_changed_line_is_read_again() {
    let mut setup = Setup::new(&[(0.0, "One.", "một"), (5.0, "Two.", "hai"), (10.0, "Three.", "ba")], &[]);
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["một", "hai", "ba"]);
    setup.project.lines[1].vi = "số hai".into();
    setup.project.lines[1].spoken = None;
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["số hai"]);
}

#[test]
fn a_skipped_line_is_not_read() {
    let mut setup = Setup::new(&[(0.0, "One.", "một"), (5.0, "La la la.", "la la la"), (10.0, "...", "...")], &[]);
    setup.project.lines[1].skip = true;
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["một"]);
    assert!(setup.project.lines[1].placed.is_none() && setup.project.lines[2].placed.is_none());
}

#[test]
fn a_late_line_does_not_run_into_original_speech() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (1.0, "Original voice.", ""), (2.5, "Next.", "tiếp")], &["", ""]);
    setup.project.lines[1].skip = true;
    setup.project.lines[1].end = 2.8;
    setup.run().unwrap();
    assert!(setup.placed(2).at >= 2.8, "{:?}", setup.placed(2));
    // The line before it was read as fast as allowed, which marks it for the user.
    assert_eq!(setup.placed(0).speed, FASTEST);
}

#[test]
fn a_failed_reading_is_tried_once_more_and_then_named() {
    let lines = [(0.0, "One.", "một"), (5.0, "Two.", "hai")];
    let mut setup = Setup::new(&lines, &[]);
    setup.reader.failing.replace(vec![("hai", 1)]);
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["một", "hai", "hai"]);
    let mut setup = Setup::new(&lines, &[]);
    setup.reader.failing.replace(vec![("hai", 2)]);
    let error = setup.run().unwrap_err();
    assert!(error.contains("câu 2") && error.contains("bộ đọc hỏng"), "{error}");
}

#[test]
fn a_failed_question_for_a_shorter_wording_is_asked_once_more() {
    struct Unsteady(RefCell<usize>, usize);
    impl Translator for Unsteady {
        async fn ask(&self, _: &str, _: u32) -> Result<String, String> {
            *self.0.borrow_mut() += 1;
            if *self.0.borrow() <= self.1 { Err("bộ dịch hỏng".into()) } else { Ok("một hai ba".into()) }
        }
    }
    let run = |failures: usize| {
        let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &[]);
        let reading = ReadLines { reader: &setup.reader, translator: &Unsteady(RefCell::new(0), failures), words: &setup.words, folder: &setup.folder, job: &Job::default() };
        let done = block_on(reading.run(&mut setup.project, 60.0, |_| Ok(()), |_| {}));
        done.map(|()| setup.spoken(0).to_owned())
    };
    assert_eq!(run(1).unwrap(), "một hai ba");
    assert!(run(2).unwrap_err().contains("bộ dịch hỏng"));
}

#[test]
fn subtitles_keep_the_written_form() {
    let mut setup = Setup::new(&[(0.0, "It costs one USD.", "giá một USD")], &[]);
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["giá một đô la Mỹ"]);
    assert_eq!(setup.spoken(0), "giá một USD");
}

/// The words of the app, and one of the user.
fn with_word(written: &str, spoken: &str) -> Words {
    let word = Word { id: "1".into(), written: written.into(), spoken: spoken.into(), english: false, enabled: true, built_in: false, changed: false };
    Words::new(&table(vec![SavedWord { word, built_in: None }]))
}

#[test]
fn only_lines_with_a_changed_word_are_read_again() {
    let mut setup = Setup::new(&[(0.0, "Zalo.", "Zalo đây"), (5.0, "Two.", "hai"), (10.0, "???", "Zalo")], &[]);
    setup.project.lines[2].skip = true;
    setup.run().unwrap();
    assert_eq!(setup.asked().len(), 2);
    setup.words = with_word("Zalo", "da lô");
    setup.run().unwrap();
    assert_eq!(setup.asked(), ["da lô đây"]);
    assert_eq!((setup.spoken(0), &*setup.project.lines[0].vi), ("Zalo đây", "Zalo đây"));
}

#[test]
fn a_finished_reading_knows_whether_its_words_changed() {
    let mut setup = Setup::new(&[(0.0, "Zalo.", "Zalo đây"), (5.0, "Grab.", "Grab")], &[]);
    setup.project.lines[1].skip = true;
    setup.run().unwrap();
    let old = |setup: &Setup, words: &Words| reads_other_words(&setup.folder, &setup.project, words);
    let new = with_word("Zalo", "da lô");
    // Not finished: it will be read by the new words anyway.
    assert!(!old(&setup, &new));
    setup.project.finish(Step::Read);
    assert!(!old(&setup, &Words::default()) && old(&setup, &new));
    // Neither words that are not said, nor lines with the original voice.
    assert!(!old(&setup, &with_word("Grab", "gờ ráp")) && !old(&setup, &with_word("zalo", "x")));
    setup.words = with_word("Zalo", "da lô");
    setup.run().unwrap();
    assert!(!old(&setup, &new));
    // Taken back: the first reading is still on the disk, but not in the voice of the video.
    assert!(old(&setup, &Words::default()));
    setup.words = Words::default();
    setup.run().unwrap();
    assert!(!old(&setup, &Words::default()) && old(&setup, &new));
    // Trimming removes neither the readings nor the voice.
    setup.project.trimmed = true;
    assert!(old(&setup, &new));
    // Dubbings from before the app remembered it.
    fs::remove_file(setup.folder.join(VOICE_READINGS)).unwrap();
    assert!(!old(&setup, &Words::default()) && old(&setup, &with_word("đây", "x")));
}

#[test]
fn looking_for_changed_words_is_quick() {
    let lines: Vec<_> = (0..2000).map(|i| (f64::from(i), "One.", "một câu dài vừa phải của phim có OpenAI")).collect();
    let mut setup = Setup::new(&lines, &[]);
    setup.project.lines.iter_mut().enumerate().for_each(|(i, line)| {
        (line.spoken, line.placed) = (Some(format!("{} {i}", line.vi)), Some(Placed { at: 0.0, until: 1.0, speed: 1.0 }));
    });
    setup.project.finish(Step::Read);
    fs::create_dir_all(setup.folder.join(READINGS)).unwrap();
    for line in &setup.project.lines {
        fs::write(reading_file(&setup.folder, "voice", Emotion::Usual, &setup.words.spoken_form(line.spoken.as_ref().unwrap())), "").unwrap();
    }
    let started = std::time::Instant::now();
    assert!(!reads_other_words(&setup.folder, &setup.project, &setup.words));
    println!("2000 lines: {:?}", started.elapsed());
}

#[test]
fn every_reading_has_its_own_file() {
    let mut setup = Setup::new(&[(0.0, "One.", "một"), (5.0, "One.", "một"), (10.0, "Two.", "hai")], &[]);
    setup.run().unwrap();
    let names: HashSet<_> = fs::read_dir(setup.folder.join(READINGS)).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!((names.len(), setup.asked().len()), (2, 2));
}

#[test]
fn a_short_line_keeps_its_words() {
    // Five words do not get shorter without losing their meaning. Nobody is asked.
    let mut setup = Setup::new(&[(0.0, "How can I?", "làm sao tôi tin được"), (1.0, "Next.", "tiếp")], &[]);
    setup.run().unwrap();
    assert_eq!((setup.spoken(0), setup.placed(0).speed), ("làm sao tôi tin được", FASTEST));
}

#[test]
fn a_rewrite_without_words_is_ignored() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &["...", "một hai ba"]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), "một hai ba");
}

#[test]
fn a_rewrite_that_cannot_be_read_leaves_the_first_wording() {
    let mut setup = Setup::new(&[(0.0, "A long line.", LONG), (2.0, "Next.", "tiếp")], &["một hai ba", ""]);
    setup.reader.failing.replace(vec![("một hai ba", 2)]);
    setup.run().unwrap();
    assert_eq!(setup.spoken(0), LONG);
}

/// The second line is too long for its second, and gets a shorter wording.
const AHEAD: [(f64, &str, &str); 3] = [(1.0, "One.", "Một câu."), (3.0, "Two.", "Hai ba bốn năm sáu bảy tám chín mười."), (5.0, "Three.", "Câu cuối.")];
const SHORTER: &str = "Hai ba bốn năm sáu.";

#[test]
fn what_was_read_ahead_is_not_read_again() {
    let mut plain = Setup::new(&AHEAD, &[SHORTER, SHORTER]);
    plain.run().unwrap();
    // As many answers as are asked for the first time: a question that comes again would fail.
    let answers = plain.translator.1.borrow().len();
    assert!(answers > 0);
    let mut ahead = Setup::new(&AHEAD, &[SHORTER, SHORTER][..answers]);
    let before = ahead.project.clone();
    ahead.run_ahead().unwrap();
    assert!(ahead.project == before && !ahead.folder.join(VOICE_TRACK).exists() && !ahead.folder.join(VOICE_READINGS).exists());
    assert_eq!(ahead.asked(), plain.asked());

    ahead.run_remembering().unwrap();
    assert!(ahead.asked().is_empty());
    assert_eq!(ahead.project.lines, plain.project.lines);
    for file in [VOICE_TRACK, VOICE_READINGS] {
        assert!(fs::read(ahead.folder.join(file)).unwrap() == fs::read(plain.folder.join(file)).unwrap(), "{file}");
    }
}

#[test]
fn after_reading_ahead_only_what_changed_is_read() {
    let mut setup = Setup::new(&AHEAD, &[SHORTER, SHORTER]);
    setup.run_ahead().unwrap();
    setup.asked();
    setup.project.lines[2].vi = "Câu khác.".into();
    setup.project.lines[2].edited = true;
    setup.run_ahead().unwrap();
    assert_eq!(setup.asked(), ["Câu khác."]);
    setup.run_remembering().unwrap();
    assert!(setup.asked().is_empty() && setup.spoken(2) == "Câu khác.");
    // Another voice shares nothing with the first.
    setup.project.voice = "other".into();
    setup.project.lines.iter_mut().for_each(|line| line.spoken = None);
    setup.run_ahead().unwrap();
    assert!(setup.asked().contains(&"Một câu.".into()));
}

#[test]
fn a_line_can_have_an_emotion() {
    let mut setup = Setup::new(&AHEAD[..2], &[]);
    setup.project.lines.iter_mut().for_each(|line| line.edited = true);
    setup.run().unwrap();
    setup.project.finish(Step::Read);
    assert_eq!(setup.reader.emotions.take(), [Emotion::Usual; 2]);
    setup.project.lines[1].emotion = Emotion::Angry;
    assert!(reads_other_words(&setup.folder, &setup.project, &setup.words));
    setup.run().unwrap();
    assert_eq!(setup.reader.emotions.take(), [Emotion::Angry], "only that line is read again");
    assert!(!reads_other_words(&setup.folder, &setup.project, &setup.words));
    // Without it, the reading from before is still there.
    setup.project.lines[1].emotion = Emotion::Usual;
    setup.run().unwrap();
    assert_eq!(setup.reader.emotions.take(), []);
}

#[test]
fn readings_from_before_emotions_keep_their_names() {
    let name = |emotion| reading_file(Path::new(""), "voice", emotion, "Xin chào.").file_stem().unwrap().to_string_lossy().into_owned();
    let before: String = Sha256::digest("1|voice|Xin chào.").iter().take(16).map(|b| format!("{b:02x}")).collect();
    assert_eq!(name(Emotion::Usual), before);
    let names: HashSet<_> = [Emotion::Usual, Emotion::Happy, Emotion::Sad, Emotion::Angry].map(name).into();
    assert_eq!(names.len(), 4);
}

#[test]
fn a_line_can_have_a_voice_of_its_own() {
    let mut setup = Setup::new(&AHEAD[..1], &[]);
    setup.project.lines.push(Line { vi: "Câu hai.".into(), voice: Some("other".into()), ..Line::new(5.0, 7.0, "Two.".into()) });
    setup.run().unwrap();
    assert_eq!(setup.reader.voices.take(), ["voice", "other"]);
    assert!(!reads_other_words(&setup.folder, &setup.project, &setup.words));
    // Another voice for the video leaves that line alone.
    setup.project.voice = "third".into();
    setup.project.lines[0].spoken = None;
    setup.run().unwrap();
    assert_eq!(setup.reader.voices.take(), ["third"]);
}

#[test]
fn words_from_a_file_of_the_user_are_never_shortened() {
    let long = "một hai ba bốn năm sáu bảy tám chín mười mười một mười hai";
    // Without the original words there was nothing to translate.
    let mut setup = Setup::new(&[(1.0, "", long), (2.0, "", "tiếp theo")], &["ngắn hơn nhiều"]);
    setup.run().unwrap();
    assert_eq!((setup.spoken(0), setup.translator.0.borrow().len()), (long, 1));
}

#[test]
fn lines_to_read_counts_edited_lines_and_changed_shortened_text_accurately() {
    let mut setup = Setup::new(
        &[
            (0.0, "One.", "Một."),
            (2.0, "Two.", "Hai."),
            (4.0, "Three.", "Ba."),
            (6.0, "Four.", "Bốn."),
            (8.0, "...", "..."),
            (10.0, "Skip.", "Bỏ qua."),
        ],
        &[],
    );
    setup.project.lines[5].skip = true;
    setup.run().unwrap();
    setup.project.finish(Step::Read);

    // Nothing to read once the read step is finished; punctuation-only and skipped lines are excluded from total.
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 4));

    // Edit 3 lines and undo Read -> exactly 3 lines need reading.
    for (i, text) in [(0, "Một mới."), (1, "Hai mới."), (2, "Ba mới.")] {
        setup.project.lines[i].vi = text.into();
        setup.project.lines[i].spoken = None;
    }
    setup.project.undo(&[Step::Read]);
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (3, 4));

    // Reverting a line back to its previously cached text drops the count back down.
    setup.project.lines[2].vi = "Ba.".into();
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (2, 4));

    // Shortened line whose `spoken` changed while `vi` still has a cached reading file on disk must still be counted.
    setup.project.lines[3].spoken = Some("Bốn ngắn mới.".into());
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (3, 4));

    // Subtitles-only mode needs zero readings.
    setup.project.adds = crate::dubbing::project::Adds::Subtitles;
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 0));
}

#[test]
fn lines_to_read_reflects_read_ahead_cache_and_pronunciation_changes() {
    let setup = Setup::new(&[(0.0, "Zalo.", "Zalo đây."), (4.0, "Two.", "Hai.")], &[]);
    // Before reading ahead, both lines need reading.
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (2, 2));

    // After reading ahead, cached readings exist on disk so 0 lines remain to read.
    setup.run_ahead().unwrap();
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 2));

    // When a pronunciation word changes and Read is not finished, affected lines are counted.
    let changed = with_word("Zalo", "da lô");
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &changed), (1, 2));
}

#[test]
fn lines_to_read_respects_custom_line_voice_emotion_and_finished_read_step() {
    let mut setup = Setup::new(&[(0.0, "One.", "Một."), (4.0, "Two.", "Hai."), (8.0, "Three.", "Ba.")], &[]);
    // First cache readings with the default project voice and Usual emotion so those files exist on disk.
    setup.run().unwrap();
    // Next cache readings with a custom voice on line 1 and Happy emotion on line 2.
    setup.project.lines[1].voice = Some("other_voice".into());
    setup.project.lines[2].emotion = Emotion::Happy;
    setup.run().unwrap();
    setup.project.finish(Step::Read);
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 3));

    // Switching to an uncached voice & emotion requires reading those 2 lines once Read is undone.
    setup.project.lines[1].voice = Some("third_voice".into());
    setup.project.lines[2].emotion = Emotion::Sad;
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 3), "finished Read step reports 0");

    setup.project.undo(&[Step::Read]);
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (2, 3));

    // Switching back to the already-cached custom voice and Happy emotion drops the count to 0
    // (proving `lines_to_read` hashes each line's own voice and emotion rather than always using project defaults).
    setup.project.lines[1].voice = Some("other_voice".into());
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (1, 3));
    setup.project.lines[2].emotion = Emotion::Happy;
    assert_eq!(lines_to_read(&setup.folder, &setup.project, &setup.words), (0, 3));
}
