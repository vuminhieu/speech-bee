use super::*;
use std::path::PathBuf;

/// The real models, on videos that `make_styles.py` of the trial wrote, or any other one. Runs the work itself, not in
/// a process of its own. Set `SPEECH_BEE_VIDEO`, `SPEECH_BEE_SECONDS` to its length, and `SPEECH_BEE_LANGUAGE` to `english` for that.
#[test]
#[ignore = "needs the models and a video"]
fn a_real_video_is_read() {
    let root = DataRoot::at(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
    let video = PathBuf::from(std::env::var_os("SPEECH_BEE_VIDEO").expect("set SPEECH_BEE_VIDEO"));
    let out = std::env::temp_dir().join(format!("speech-bee-screen-{}.json", std::process::id()));
    let started = std::time::Instant::now();
    let args = [
        runtime(&root).into_os_string(),
        root.path().join("models").join("ocr").into_os_string(),
        Ffmpeg::in_root(&root).program("ffmpeg").into_os_string(),
        video.into_os_string(),
        std::env::var_os("SPEECH_BEE_SECONDS").expect("set SPEECH_BEE_SECONDS"),
        std::env::var_os("SPEECH_BEE_LANGUAGE").unwrap_or(Language::Chinese.id().into()),
        out.clone().into_os_string(),
        std::env::var_os("SPEECH_BEE_WHAT").unwrap_or(READ.into()),
    ];
    work(&args).unwrap();
    println!("RESULT {:.1}s {}", started.elapsed().as_secs_f64(), fs::read_to_string(&out).unwrap());
    let _ = fs::remove_file(out);
}

#[test]
#[ignore = "needs ffmpeg"]
fn a_picture_of_a_video_with_10_bits_is_taken() {
    let setup = crate::ffmpeg::tests::Setup::new();
    let path = setup.make("film.mkv", "-f lavfi -i testsrc2=size=320x180:rate=10:duration=2 -c:v libx265 -x265-params log-level=error -pix_fmt yuv420p10le");
    let ffmpeg = setup.tools.program("ffmpeg");
    let film = Film { ffmpeg: &ffmpeg, path: &path, seconds: 2.0, language: Language::Chinese };
    let mut file = Vec::new();
    film.take_picture(1.0).unwrap().stdout.take().unwrap().read_to_end(&mut file).unwrap();
    let picture = Picture::from_ppm(&file).unwrap();
    assert_eq!((picture.width, picture.height), (WIDTH, 720));
}

#[test]
fn a_broken_call_is_an_error() {
    assert!(work(&[]).is_err());
}

/// What becomes of the lines of a real Chinese video. Reads `SPEECH_BEE_SHOWN`, the file the test above can write.
#[test]
#[ignore = "needs the models and a video"]
fn a_real_video_is_corrected() {
    use crate::dubbing::{project::Name, screen_correct::{correct, Sounds}, sentences::sentences, transcribe_chinese::transcribe_chinese};
    let root = DataRoot::at(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
    let shown = ScreenText::open(Path::new(&std::env::var_os("SPEECH_BEE_SHOWN").expect("set SPEECH_BEE_SHOWN")), Language::Chinese).unwrap().shown;
    let video = Ffmpeg::in_root(&root).probe(Path::new(&std::env::var_os("SPEECH_BEE_VIDEO").expect("set SPEECH_BEE_VIDEO"))).unwrap();
    let wav = std::env::temp_dir().join(format!("speech-bee-screen-{}.wav", std::process::id()));
    let job = Job::default();
    Ffmpeg::in_root(&root).extract_audio(&video, 16_000, 1, &wav, &job, |_| {}).unwrap();
    let started = std::time::Instant::now();
    let words = transcribe_chinese(&root, &wav, &Vec::<Name>::new(), &job, |_| {}).unwrap();
    println!("heard in {:.1}s", started.elapsed().as_secs_f64());
    let _ = fs::remove_file(wav);
    let sounds = Sounds::load(&root.path().join("models/align/zh/lexicon.txt")).unwrap();
    let started = std::time::Instant::now();
    let corrected = correct(words, &shown, &sounds);
    println!("corrected in {:.3}s", started.elapsed().as_secs_f64());
    for line in sentences(&corrected) {
        println!("LINE {:.1}\t{}\t{}\t{}", line.start, line.en, line.heard.unwrap_or_default(), line.on_screen.unwrap_or_default());
    }
}
