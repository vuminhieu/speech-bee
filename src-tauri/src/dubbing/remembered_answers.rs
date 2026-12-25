//! Keeps what the translator answered, so that the same question is not asked twice.
//!
//! Reading ahead asks for shorter wordings while the user still looks at the translation. After the approval the same
//! questions come again for every line that was not changed.

use super::translate::Translator;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Inside the project's folder.
const ANSWERS: &str = "answers";
/// Goes into the names of answers. Raise it when another model, or other values for it, would answer differently.
const ANSWER_VERSION: &str = "1";

pub struct Remembered<'a, T> {
    translator: &'a T,
    folder: PathBuf,
}

impl<'a, T> Remembered<'a, T> {
    /// `project` is the folder of the project.
    pub fn new(translator: &'a T, project: &Path) -> Self {
        Self { translator, folder: project.join(ANSWERS) }
    }

    fn file(&self, prompt: &str, max_tokens: u32) -> PathBuf {
        let question = format!("{ANSWER_VERSION}|{max_tokens}|{prompt}");
        let name: String = Sha256::digest(question).iter().take(16).map(|b| format!("{b:02x}")).collect();
        self.folder.join(name + ".txt")
    }
}

impl<T: Translator> Translator for Remembered<'_, T> {
    async fn ask(&self, prompt: &str, max_tokens: u32) -> Result<String, String> {
        let file = self.file(prompt, max_tokens);
        if let Ok(known) = fs::read_to_string(&file) {
            return Ok(known);
        }
        let answer = self.translator.ask(prompt, max_tokens).await?;
        // Under another name first: an answer that was cut off must not be taken for a whole one. When it cannot be
        // kept, it is only asked for again.
        let part = file.with_extension("part");
        let _ = fs::create_dir_all(&self.folder).and_then(|()| fs::write(&part, &answer)).and_then(|()| fs::rename(&part, &file));
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use tauri::async_runtime::block_on;

    /// Fails the first time, and then answers with how often it was asked.
    struct Counting(Cell<usize>);

    impl Translator for Counting {
        async fn ask(&self, _: &str, _: u32) -> Result<String, String> {
            self.0.set(self.0.get() + 1);
            if self.0.get() == 1 { Err("bộ dịch hỏng".into()) } else { Ok(format!("câu {}", self.0.get())) }
        }
    }

    #[test]
    fn only_an_answer_to_the_same_question_is_remembered() {
        let folder = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        let translator = Counting(Cell::new(0));
        let ask = |prompt: &str, tokens: u32| block_on(Remembered::new(&translator, &folder).ask(prompt, tokens));
        assert!(ask("một", 160).is_err());
        assert_eq!(ask("một", 160).unwrap(), "câu 2");
        assert_eq!(ask("một", 160).unwrap(), "câu 2");
        assert_eq!((ask("hai", 160).unwrap(), ask("một", 400).unwrap()), ("câu 3".into(), "câu 4".into()));
        assert_eq!(fs::read_dir(folder.join(ANSWERS)).unwrap().count(), 3);
        fs::remove_dir_all(folder).unwrap();
    }
}
