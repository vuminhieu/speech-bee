use super::{
    super::{project::{Kind, Line}, translate_prompt},
    *,
};
use std::{cell::RefCell, path::PathBuf};
use tauri::async_runtime::block_on;

/// Answers with `reply` and remembers what it was asked.
struct FakeTranslator<F> {
    asked: RefCell<Vec<String>>,
    reply: F,
}

impl<F: Fn(usize, &str) -> Result<String, String>> Translator for FakeTranslator<F> {
    async fn ask(&self, prompt: &str, _max_tokens: u32) -> Result<String, String> {
        self.asked.borrow_mut().push(prompt.to_owned());
        (self.reply)(self.asked.borrow().len(), prompt)
    }
}

fn fake<F: Fn(usize, &str) -> Result<String, String>>(reply: F) -> FakeTranslator<F> {
    FakeTranslator { asked: RefCell::default(), reply }
}

/// "12| Hello" becomes "12| <Hello>"; a prompt for one line gives "<Hello>".
fn translate_all(prompt: &str) -> String {
    let source = prompt.rsplit("\n\n").next().unwrap().trim_start_matches("[Source Text]\n");
    source.lines().map(|line| line.split_once("| ").map_or(format!("<{line}>"), |(n, text)| format!("{n}| <{text}>"))).collect::<Vec<_>>().join("\n")
}

fn project(lines: usize) -> Project {
    let mut project = Project::new(PathBuf::from("film.mp4"), Kind::Film, "voice".into());
    project.lines = (1..=lines).map(|i| Line::new(i as f64, i as f64 + 0.9, format!("line {i}"))).collect();
    project
}

fn run(project: &mut Project, translator: &impl Translator, job: &Job) -> Result<(), String> {
    block_on(translate(project, translator, job, |_| Ok(()), |_| {}))
}

#[test]
fn the_answer_is_read_by_number() {
    let sources = ["one", "two", "three"];
    let want = Some(vec!["một".to_owned(), "hai".into(), "3.5 dặm".into()]);
    assert_eq!(translate_prompt::read_answer("12| một\n\n 13. hai\n14) 3.5 dặm\n", 11..14, &sources), want);
    assert_eq!(translate_prompt::read_answer("Đây là bản dịch:\n14: 3.5 dặm\n12| một\n13| hai", 11..14, &sources), want);
}

#[test]
fn a_missing_or_doubled_number_is_refused() {
    for answer in ["1| một", "1| một\n1| hai", "1| một\n2|", "một\nhai", ""] {
        assert_eq!(translate_prompt::read_answer(answer, 0..2, &["one", "two"]), None, "{answer}");
    }
}

#[test]
fn a_runaway_answer_is_refused() {
    let endless = "và ".repeat(60);
    assert_eq!(translate_prompt::read_answer(&format!("1| {endless}"), 0..1, &["Yes, sir."]), None);
    // A long line may have a long translation.
    let source = "word ".repeat(30);
    assert!(translate_prompt::read_answer(&format!("1| {endless}"), 0..1, &[&source]).is_some());
}

#[test]
fn a_refused_group_is_done_line_by_line() {
    let translator = fake(|call, prompt| match call {
        1 => Ok("1| chỉ có một câu".into()),
        _ => Ok(translate_all(prompt)),
    });
    let mut project = project(3);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!(translator.asked.borrow().len(), 4);
    assert_eq!(project.lines.iter().map(|l| l.vi.as_str()).collect::<Vec<_>>(), ["<line 1>", "<line 2>", "<line 3>"]);
}

#[test]
fn a_line_that_cannot_be_translated_keeps_its_original_voice() {
    let endless = "và ".repeat(100);
    let translator = fake(|call, prompt| Ok(if call == 1 || prompt.ends_with("line 2") { endless.clone() } else { translate_all(prompt) }));
    let mut project = project(3);
    run(&mut project, &translator, &Job::default()).unwrap();
    let got: Vec<_> = project.lines.iter().map(|l| (l.vi.as_str(), l.skip)).collect();
    assert_eq!(got, [("<line 1>", false), ("", true), ("<line 3>", false)]);
}

#[test]
fn earlier_translations_and_notes_are_in_the_prompt() {
    let translator = fake(|_, prompt| Ok(translate_all(prompt)));
    let mut project = project(25);
    project.notes = "Peter gọi Reggie là em".into();
    run(&mut project, &translator, &Job::default()).unwrap();
    let asked = translator.asked.borrow();
    assert_eq!(asked.len(), 3);
    assert!(asked.iter().all(|prompt| prompt.contains("Peter gọi Reggie là em") && prompt.contains("Dialogue of a film")));
    assert!(asked[1].contains("line 5 => <line 5>") && asked[1].contains("line 10 => <line 10>") && !asked[1].contains("line 4 =>"));
    assert!(asked[1].contains("line 21 line 22 line 23 line 24") && !asked[1].contains("line 25"));
}

#[test]
fn translation_goes_on_where_it_stopped() {
    let job = Job::default();
    let mut project = project(35);
    let translator = fake(|call, prompt| {
        if call == 3 {
            job.cancel();
        }
        Ok(translate_all(prompt))
    });
    let mut saved = Vec::new();
    let stopped = block_on(translate(&mut project, &translator, &job, |p| { saved.push(p.lines.iter().filter(|l| !l.vi.is_empty()).count()); Ok(()) }, |_| {}));
    assert!(stopped.is_err());
    assert_eq!(saved, [10, 20, 30]);

    let translator = fake(|_, prompt| Ok(translate_all(prompt)));
    run(&mut project, &translator, &Job::default()).unwrap();
    let asked = translator.asked.borrow();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("\n31| line 31\n") && asked[0].contains("\n35| line 35") && !asked[0].contains("\n30| "));
    assert!(project.lines.iter().enumerate().all(|(i, l)| l.vi == format!("<line {}>", i + 1)));
}

#[test]
fn an_edited_line_is_not_translated_again() {
    let mut project = project(5);
    project.lines[2].vi = "do người dùng viết".into();
    let translator = fake(|_, prompt| Ok(translate_all(prompt)));
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!(project.lines[2].vi, "do người dùng viết");
    let asked = translator.asked.borrow();
    // The two parts around it, and it serves as context for the second one.
    assert_eq!(asked.len(), 2);
    assert!(asked[1].contains("line 3 => do người dùng viết"));
}

#[test]
fn a_translator_that_does_not_work_is_reported() {
    let translator = fake(|_, _| Err("không mở được".into()));
    let mut project = project(5);
    assert_eq!(run(&mut project, &translator, &Job::default()), Err("không mở được".into()));
    assert!(project.lines.iter().all(|l| l.vi.is_empty() && !l.skip));
}

#[test]
fn a_cancelled_question_is_not_waited_for() {
    struct Slow;
    impl Translator for Slow {
        async fn ask(&self, _: &str, _: u32) -> Result<String, String> {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            Ok(String::new())
        }
    }
    let job = Job::default();
    let started = std::time::Instant::now();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(200));
            job.cancel();
        });
        assert!(run(&mut project(5), &Slow, &job).is_err());
    });
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
}

#[test]
fn a_line_the_user_emptied_stays_empty() {
    let mut project = project(3);
    project.lines[1].edited = true;
    run(&mut project, &fake(|_, prompt| Ok(translate_all(prompt))), &Job::default()).unwrap();
    assert_eq!(project.lines.iter().map(|l| l.vi.as_str()).collect::<Vec<_>>(), ["<line 1>", "", "<line 3>"]);
}

#[test]
fn names_are_corrected_before_they_are_translated() {
    let mut project = project(2);
    project.names = vec![super::super::project::Name { name: "Dyle".into(), heard: "Dial".into() }];
    project.lines[1].en = "Mr. Dial?".into();
    let translator = fake(|_, prompt| Ok(translate_all(prompt)));
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[1].en.as_str(), project.lines[1].vi.as_str()), ("Mr. Dyle?", "<Mr. Dyle?>"));
    assert!(translator.asked.borrow()[0].contains("exactly like this: Dyle."));
}

#[test]
fn only_corrected_lines_are_translated_again() {
    let mut project = project(25);
    run(&mut project, &fake(|_, prompt| Ok(translate_all(prompt))), &Job::default()).unwrap();
    let before = project.lines.clone();
    project.names = vec![super::super::project::Name { name: "Dyle".into(), heard: "Dial".into() }];
    project.lines[2].recognised = Some("line 3".into());
    let own = "Dial 911";
    project.finish(super::super::project::Step::Translate);
    project.approved = false;
    let english = |index, en: &str| super::super::edit::LineChange { index, vi: None, skip: None, en: Some(en.into()), voice: None, emotion: None };
    project.change_lines(vec![english(2, own), english(16, "seventeenth")]).unwrap();
    let translator = fake(|_, prompt| Ok(translate_all(prompt)));
    let shares = RefCell::new(Vec::new());
    block_on(translate(&mut project, &translator, &Job::default(), |_| Ok(()), |share| shares.borrow_mut().push(share))).unwrap();
    let asked = translator.asked.borrow();
    assert_eq!(asked.len(), 2);
    assert!(asked[1].contains("line 16 => <line 16>") && asked[1].contains("line 18 line 19") && asked[1].ends_with("17| seventeenth"));
    for (i, (old, new)) in before.iter().zip(&project.lines).enumerate() {
        match i {
            // Neither what was recognised at first nor the name it sounds like.
            2 => assert_eq!((new.en.as_str(), new.vi.as_str()), (own, "<Dial 911>")),
            16 => assert_eq!(new.vi, "<seventeenth>"),
            _ => assert_eq!(old, new),
        }
    }
    // Shares of these two, not of the whole video.
    assert_eq!(*shares.borrow(), [0.0, 0.5]);
}

fn chinese(lines: &[&str]) -> Project {
    in_language(Language::Chinese, lines)
}

fn japanese(lines: &[&str]) -> Project {
    in_language(Language::Japanese, lines)
}

fn in_language(language: Language, lines: &[&str]) -> Project {
    let mut project = Project::new(PathBuf::from("film.mp4"), Kind::Film, "voice".into());
    project.language = language;
    project.lines = lines.iter().enumerate().map(|(i, text)| Line::new(i as f64, i as f64 + 0.9, (*text).into())).collect();
    project
}

#[test]
fn what_is_asked_about_an_english_film_stays_as_it_was() {
    let mut project = project(1);
    project.notes = " Peter gọi Reggie là em ".into();
    project.names = vec![super::super::project::Name { name: "Dyle".into(), heard: "Dial".into() }];
    let want = "Dialogue of a film for Vietnamese voice-over. Use natural spoken Vietnamese and consistent forms of address.\nPeter gọi Reggie là em\nNames, always written exactly like this: Dyle.";
    assert_eq!(translate_prompt::background(&project), want);
}

#[test]
fn what_is_asked_about_a_chinese_film_stays_as_it_was() {
    let project = chinese(&["先生，お疲れ様"]);
    let want = "Dialogue of a film for Vietnamese voice-over. Use natural spoken Vietnamese and consistent forms of address.\nThe source is Chinese, written down by a machine, so some characters may be homophones of the right ones. Write names of people and places in Sino-Vietnamese (Hán Việt), never in pinyin. Translate idioms by their meaning.";
    let background = translate_prompt::background(&project);
    assert_eq!((background.as_str(), translate_prompt::background_for(&project, &background, 0..1)), (want, want.to_owned()));
}

#[test]
fn a_long_translation_of_japanese_without_chinese_characters_is_kept() {
    let source = "そんなことをいわれてもこまるんですけどねえわたしにはどうしようもないですから";
    assert!(translate_prompt::read_single(&"từ ".repeat(45), source).is_some());
    assert!(translate_prompt::read_single(&"từ ".repeat(200), source).is_none());
}

#[test]
fn japanese_characters_do_not_stay_in_a_translation() {
    let translator = fake(|call, _| Ok(match call { 1 => "1| Tôi xinです", 2 => "Tôi xinです", _ => "Tôi xin" }.into()));
    let mut project = japanese(&["お願いです"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[0].vi.as_str(), translator.asked.borrow().len()), ("Tôi xin", 3));
    assert!(translator.asked.borrow()[2].contains("must not contain any Japanese"));
}

#[test]
fn japanese_names_and_set_phrases_are_explained_where_they_are_said() {
    let texts: Vec<_> = (0..12).map(|i| match i { 0 => "先輩、お疲れ様です。", 11 => "お邪魔します。", _ => "灰原!" }).collect();
    let mut project = japanese(&texts);
    let name = |name: &str, heard: &str| super::super::project::Name { name: name.into(), heard: heard.into() };
    project.names = vec![name("Haibara", "灰原"), name("senpai", "先輩")];
    let translator = fake(|_, prompt| Ok(translate_all(prompt).replace(|c: char| !c.is_ascii() || "<>".contains(c), "") .lines().map(|line| format!("{line}x")).collect::<Vec<_>>().join("\n")));
    run(&mut project, &translator, &Job::default()).unwrap();
    let asked = translator.asked.borrow();
    assert!(asked[0].contains("灰原 translates to Haibara; 先輩 translates to senpai.") && asked[0].contains("お疲れ様 translates to Vất vả rồi.") && !asked[0].contains("khóa trên"), "{}", asked[0]);
    assert!(asked[1].contains("お邪魔します translates to Xin phép vào nhà.") && !asked[1].contains("Vất vả"), "{}", asked[1]);
    assert!(asked[0].contains("romaji") && !asked[0].contains("Hán Việt"));
    assert_eq!(project.lines[1].en, "灰原!");
}

#[test]
fn what_japanese_leaves_in_vietnamese_is_tidied_before_words_are_checked() {
    let translator = fake(|_, _| Ok("1| Này Shō-kun!".into()));
    let mut project = japanese(&["翔君!"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[0].vi.as_str(), project.lines[0].odd_word.as_deref(), translator.asked.borrow().len()), ("Này Sho!", None, 1));
}

#[test]
fn a_better_answer_is_tidied_before_it_is_checked() {
    let translator = fake(|call, _| Ok(if call == 1 { "1| Shō Quánguyên!" } else { "Shō-kun đến rồi!" }.into()));
    let mut project = japanese(&["翔君が来た!"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[0].vi.as_str(), project.lines[0].odd_word.as_deref()), ("Sho đến rồi!", None));
}

#[test]
fn a_cough_keeps_the_original_sound() {
    let mut project = japanese(&["ゴホッ!", "え?"]);
    (project.lines[0].skip, project.lines[0].only_sounds) = (true, true);
    // That one could not be translated.
    project.lines[1].skip = true;
    project.lines.iter_mut().for_each(Line::forget_translation);
    assert_eq!(project.lines.iter().map(|line| line.skip).collect::<Vec<_>>(), [true, false]);
    // The user wants it after all.
    project.lines[0].skip = false;
    project.lines.iter_mut().for_each(Line::forget_translation);
    assert!(project.lines[0].needs_translation());
}

#[test]
fn a_long_translation_of_a_long_chinese_line_is_kept() {
    let source = "很多企业一上来就想自己训练一个大模型，结果花了几千万，买了一堆显卡，招了一批工程师，最后发现做出来的东西还不如直接调用别人的接口。";
    let long = "từ ".repeat(70);
    assert!(translate_prompt::read_answer(&format!("1| {long}"), 0..1, &[source]).is_some());
    assert!(translate_prompt::read_single(&"từ ".repeat(400), source).is_none());
    assert!(translate_prompt::read_single(&long, "什么条件？").is_none());
}

#[test]
fn chinese_characters_do_not_stay_in_a_translation() {
    // The group, then the line alone, then once more with a reminder.
    let translator = fake(|call, _| Ok(match call { 1 => "1| tôi xin先 trò chuyện", 2 => "tôi xin先 nói", _ => "tôi xin nói trước" }.into()));
    let mut project = chinese(&["我先聊聊"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[0].vi.as_str(), project.lines[0].skip), ("tôi xin nói trước", false));
    assert!(translator.asked.borrow()[2].contains("must not contain any Chinese"));

    let translator = fake(|_, _| Ok("先".into()));
    let mut project = chinese(&["我先聊聊"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((project.lines[0].vi.as_str(), project.lines[0].skip, translator.asked.borrow().len()), ("", true, 3));
}

#[test]
fn chinese_names_are_translated_and_not_put_into_the_lines() {
    let mut project = chinese(&["祝枝山，你来了。"]);
    project.names = vec![super::super::project::Name { name: "Chúc Chi Sơn".into(), heard: "祝枝山，枝山".into() }, super::super::project::Name { name: "".into(), heard: "他".into() }];
    let translator = fake(|_, _| Ok("1| Chúc Chi Sơn, anh đến rồi.".into()));
    run(&mut project, &translator, &Job::default()).unwrap();
    let asked = &translator.asked.borrow()[0];
    assert!(asked.contains("translations: 祝枝山 translates to Chúc Chi Sơn; 枝山 translates to Chúc Chi Sơn.") && asked.contains("Hán Việt"), "{asked}");
    assert_eq!(project.lines[0].en, "祝枝山，你来了。");
}

#[test]
fn a_line_with_a_word_that_does_not_exist_is_asked_again() {
    let translator = fake(|call, _| Ok(match call { 1 => "1| Chào anh.\n2| Họ đốt Diên Quánguyên.", _ => "Họ đốt Viên Minh Viên." }.into()));
    let mut project = chinese(&["你好。", "火烧圆明园。"]);
    run(&mut project, &translator, &Job::default()).unwrap();
    let got: Vec<_> = project.lines.iter().map(|l| (l.vi.as_str(), l.odd_word.as_deref())).collect();
    assert_eq!(got, [("Chào anh.", None), ("Họ đốt Viên Minh Viên.", None)]);
    let asked = translator.asked.borrow();
    assert!(asked.len() == 2 && asked[1].contains("\"Quánguyên\" is not a word") && asked[1].ends_with("火烧圆明园。"), "{asked:?}");
}

#[test]
fn a_word_that_stays_wrong_is_pointed_out() {
    for second in [Ok("Diên Quánguyên cháy."), Ok(""), Err("lỗi".to_owned())] {
        let translator = fake(|call, _| if call == 1 { Ok("1| Họ đốt Diên Quánguyên.".into()) } else { second.clone().map(str::to_owned) });
        let mut project = chinese(&["火烧圆明园。"]);
        run(&mut project, &translator, &Job::default()).unwrap();
        let line = &mut project.lines[0];
        assert_eq!((line.vi.as_str(), line.odd_word.as_deref(), line.skip), ("Họ đốt Diên Quánguyên.", Some("Quánguyên"), false));
        assert_eq!(translator.asked.borrow().len(), 2);
        line.forget_translation();
        assert_eq!(line.odd_word, None);
    }
}

#[test]
fn a_name_the_user_gave_is_not_odd() {
    let mut project = chinese(&["他来了。"]);
    project.names = vec![super::super::project::Name { name: "Zoë Brön".into(), heard: "他".into() }];
    let translator = fake(|_, _| Ok("1| Zoë Brön đến rồi.".into()));
    run(&mut project, &translator, &Job::default()).unwrap();
    assert_eq!((translator.asked.borrow().len(), project.lines[0].odd_word.as_ref()), (1, None));
}

#[test]
fn a_shorter_wording_with_a_word_that_does_not_exist_is_refused() {
    let line = Line { vi: "Họ đã đốt cháy Viên Minh Viên rồi.".into(), ..Line::new(0.0, 1.0, "火烧圆明园。".into()) };
    assert_eq!(translate_prompt::read_shorter("Họ đốt Quánguyên.", &line, &line.vi), None);
    assert!(translate_prompt::read_shorter("Họ đốt Viên Minh Viên.", &line, &line.vi).is_some());
}
