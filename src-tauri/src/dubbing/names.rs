//! Corrects names the recogniser heard wrong, before they are translated.

use super::project::{Line, Name};
use fancy_regex::{Captures, Regex};

/// Writes the names in the English lines the way the user does. Starts from what was recognised each time, so that a
/// wrong entry can be taken back.
pub fn correct_lines(lines: &mut [Line], names: &[Name]) {
    for line in lines.iter_mut().filter(|line| !line.en_edited) {
        let recognised = line.recognised.take().unwrap_or_else(|| line.en.clone());
        line.en = correct(&recognised, names);
        line.recognised = (line.en != recognised).then_some(recognised);
    }
}

/// How a name is written in a Chinese video.
pub fn spellings(name: &Name) -> impl Iterator<Item = &str> {
    name.heard.split([',', '，', '、']).map(str::trim).filter(|spelling| !spelling.is_empty())
}

/// Only what the user lists is replaced. Guessing would turn "Water" into "Walter".
fn correct(text: &str, names: &[Name]) -> String {
    let mut known: Vec<(&str, &str)> = Vec::new();
    for Name { name, heard } in names {
        let name = name.trim();
        let wrong: Vec<_> = heard.split(',').map(str::trim).filter(|heard| !heard.is_empty() && !name.is_empty()).collect();
        if !wrong.is_empty() {
            // The right name comes along, so that nothing inside it is replaced.
            known.push((name, name));
            known.extend(wrong.into_iter().map(|heard| (heard, meant(heard, name))));
        }
    }
    if known.is_empty() {
        return text.to_owned();
    }
    // "Jean Lewis" before "Lewis".
    known.sort_by_key(|(heard, _)| std::cmp::Reverse(heard.len()));
    let all = known.iter().map(|(heard, _)| regex::escape(heard)).collect::<Vec<_>>().join("|");
    let pattern = Regex::new(&format!(r"(?<!\w)(?:{all})(?!\w)")).expect("names are escaped");
    let right = |found: &Captures| known.iter().find(|(heard, _)| *heard == &found[0]).expect("one of them was found").1.to_owned();
    pattern.replace_all(text, right).into_owned()
}

/// "Lambert" stands for one word of "Regina Lampert": the one that is most like it.
fn meant<'a>(heard: &str, name: &'a str) -> &'a str {
    if heard.contains(' ') {
        return name;
    }
    let alike = |word: &str| {
        let before = word.chars().zip(heard.chars()).take_while(|(a, b)| a == b).count();
        before + word.chars().skip(before).collect::<Vec<_>>().iter().rev().zip(heard.chars().rev()).take_while(|(a, b)| **a == *b).count()
    };
    name.split(' ').max_by_key(|word| alike(word)).filter(|word| alike(word) > 0).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[(&str, &str)]) -> Vec<Name> {
        list.iter().map(|&(name, heard)| Name { name: name.into(), heard: heard.into() }).collect()
    }

    #[test]
    fn names_are_written_the_same_everywhere() {
        let names = names(&[("Regina Lampert", "Lambert, Lampet"), ("Dyle", "Dial, Dahl"), ("Jean-Louis", "Jean Lewis")]);
        assert_eq!(correct("Mrs. Lambert, Carson Dial is dead.", &names), "Mrs. Lampert, Carson Dyle is dead.");
        assert_eq!(correct("Regina Lambert's bag. Dahl? Jean Lewis!", &names), "Regina Lampert's bag. Dyle? Jean-Louis!");
    }

    #[test]
    fn a_part_of_the_name_does_not_double_it() {
        let names = names(&[("Jean-Louis Gaudel", "Jean, Louis")]);
        assert_eq!(correct("Jean-Louis Gaudel is here.", &names), "Jean-Louis Gaudel is here.");
    }

    #[test]
    fn other_words_stay() {
        let names = names(&[("Walter", ""), ("Dyle", "Dial"), ("", "Lambert")]);
        for text in ["Water is cold. Waiter!", "I dial, Dials and Dialled", "Mrs. Lambert", ""] {
            assert_eq!(correct(text, &names), text);
        }
    }

    #[test]
    fn a_wrong_entry_can_be_taken_back() {
        let mut lines = vec![Line::new(0.0, 1.0, "Will you come?".into())];
        let wrong = names(&[("Bill", "Will")]);
        for _ in 0..2 {
            correct_lines(&mut lines, &wrong);
            assert_eq!(lines[0].en, "Bill you come?");
        }
        correct_lines(&mut lines, &[]);
        assert_eq!((lines[0].en.as_str(), lines[0].recognised.as_ref()), ("Will you come?", None));
    }
}
