//! Translates the lines of a project, in groups so that each line is understood in its context.

use super::{
    han::has_cjk,
    japanese,
    job::Job,
    names,
    project::{Language, Line, Project},
    syllables::odd_word,
    translate_prompt as prompt,
};
use std::ops::Range;

const GROUP: usize = 10;
/// Tokens an answer may have, well above what a correct one needs.
const GROUP_TOKENS: u32 = 2000;
const LINE_TOKENS: u32 = 400;

/// A language model. Tests use another one than the app, whose model has 13 GB.
pub trait Translator {
    async fn ask(&self, prompt: &str, max_tokens: u32) -> Result<String, String>;
}

/// Fills in the lines without a translation. `save` is called after each group, so that little is lost when it stops.
pub async fn translate(
    project: &mut Project,
    translator: &impl Translator,
    job: &Job,
    mut save: impl FnMut(&Project) -> Result<(), String>,
    on_share: impl Fn(f64),
) -> Result<(), String> {
    // For the other languages the names are in the question instead.
    if project.language == Language::English {
        names::correct_lines(&mut project.lines, &project.names);
    }
    let background = prompt::background(project);
    let missing = |project: &Project| project.lines.iter().filter(|line| line.needs_translation()).count();
    let all = missing(project);
    while let Some(range) = next_group(project) {
        job.check()?;
        on_share(1.0 - missing(project) as f64 / all as f64);
        let background = prompt::background_for(project, &background, range.clone());
        let question = prompt::group(&background, &project.lines, range.clone());
        let answer = job.unless_cancelled(translator.ask(&question, GROUP_TOKENS)).await;
        let sources: Vec<_> = project.lines[range.clone()].iter().map(|line| line.en.as_str()).collect();
        // An error may be over by the next question; if not, that one reports it.
        match answer.ok().and_then(|answer| prompt::read_answer(&answer, range.clone(), &sources)) {
            Some(translations) => {
                for (line, vi) in project.lines[range.clone()].iter_mut().zip(translations) {
                    line.vi = vi;
                }
            }
            None => {
                job.check()?;
                one_by_one(project, range.clone(), &background, translator, job).await?;
            }
        }
        tidy(project, range.clone());
        replace_odd_words(project, range, &background, translator, job).await?;
        save(project)?;
    }
    Ok(())
}

/// Before words are checked, because "Shō" is none.
fn tidy(project: &mut Project, range: Range<usize>) {
    if project.language == Language::Japanese {
        let names: Vec<&str> = project.names.iter().map(|name| name.name.as_str()).collect();
        project.lines[range].iter_mut().filter(|line| !line.edited).for_each(|line| line.vi = japanese::tidy(&line.vi, &names));
    }
}

async fn one_by_one(project: &mut Project, range: Range<usize>, background: &str, translator: &impl Translator, job: &Job) -> Result<(), String> {
    let language = project.language;
    for line in &mut project.lines[range] {
        let mut answer = job.unless_cancelled(translator.ask(&prompt::single(background, line), LINE_TOKENS)).await?;
        if has_cjk(&answer) {
            answer = job.unless_cancelled(translator.ask(&prompt::single_without_original(background, line, language), LINE_TOKENS)).await?;
        }
        match prompt::read_single(&answer, &line.en) {
            Some(vi) => line.vi = vi,
            // Better the original voice than nonsense.
            None => line.skip = true,
        }
    }
    Ok(())
}

/// Asks again for lines with words that do not exist. What stays wrong is kept and pointed out: the rest of the line may
/// be right, and the user sees it before it is read.
async fn replace_odd_words(project: &mut Project, range: Range<usize>, background: &str, translator: &impl Translator, job: &Job) -> Result<(), String> {
    let names: Vec<String> = project.names.iter().map(|name| name.name.clone()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let is_japanese = project.language == Language::Japanese;
    let told: Vec<String> = project.names.iter().map(|name| name.name.clone()).chain([project.notes.clone()]).collect();
    for line in &mut project.lines[range] {
        let en = line.en.clone();
        let sources: Vec<&str> = told.iter().map(String::as_str).chain([en.as_str()]).collect();
        line.odd_word = odd_word(&line.vi, &sources);
        let Some(word) = &line.odd_word else { continue };
        let answer = job.unless_cancelled(translator.ask(&prompt::single_without_word(background, line, word), LINE_TOKENS)).await;
        job.check()?;
        // There already is a translation, so an error here is no reason to stop.
        let better = answer.ok().and_then(|answer| prompt::read_single(&answer, &en)).map(|vi| if is_japanese { japanese::tidy(&vi, &names) } else { vi }).filter(|vi| odd_word(vi, &sources).is_none());
        if let Some(vi) = better {
            (line.vi, line.odd_word) = (vi, None);
        }
    }
    Ok(())
}

/// The next neighbouring lines that still need a translation.
fn next_group(project: &Project) -> Option<Range<usize>> {
    let missing = |i: &usize| project.lines.get(*i).is_some_and(Line::needs_translation);
    let start = (0..project.lines.len()).find(missing)?;
    Some(start..start + (start..start + GROUP).take_while(missing).count())
}

#[cfg(test)]
#[path = "translate_tests.rs"]
mod tests;
