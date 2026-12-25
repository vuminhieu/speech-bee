//! Turns VietNote's raw output (lowercase, numbers as words) into finished text.

mod numbers;
mod punctuation;

pub use punctuation::Punctuator;

/// Finishes the text of consecutive pieces of one recording. Sentences may run across pieces, so punctuation
/// is decided on the whole text and then handed back piece by piece.
pub fn finish(raw_pieces: &[String], punctuator: &mut Punctuator) -> Result<Vec<String>, String> {
    let pieces: Vec<String> = raw_pieces.iter().map(|raw| numbers::spoken_to_digits(&raw.to_lowercase())).collect();
    let words: Vec<&str> = pieces.iter().flat_map(|piece| piece.split_whitespace()).collect();
    let mut finished = punctuator.restore(&words)?.into_iter();
    Ok(pieces.iter().map(|piece| finished.by_ref().take(piece.split_whitespace().count()).collect::<Vec<_>>().join(" ")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Going to viet-asr and back lets go of the model in between.
    #[test]
    #[ignore = "needs the downloaded models"]
    fn can_be_loaded_again() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for _ in 0..2 {
            let mut punctuator = Punctuator::load(&root.join("models/stt/vietnote-78m/punct"), &crate::paths::onnx_runtime_in(root), 4).unwrap();
            assert!(finish(&["xin chào các bạn".to_owned()], &mut punctuator).unwrap()[0].starts_with("Xin chào"));
        }
    }

    /// Needs the downloaded models: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the downloaded models"]
    fn matches_the_original_pipeline() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let runtime = crate::paths::onnx_runtime_in(root);
        let mut punctuator = Punctuator::load(&root.join("models/stt/vietnote-78m/punct"), &runtime, 4).unwrap();
        let cases = std::env::var("FINISHED_TEXT_TSV").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/finished-text.tsv").into());
        for line in std::fs::read_to_string(cases).unwrap().lines() {
            let (raw, want) = line.split_once('\t').unwrap();
            assert_eq!(finish(&[raw.to_owned()], &mut punctuator).unwrap(), [want]);
        }
        // A sentence split over two pieces is not capitalised in the middle.
        let pieces = ["xin chào các bạn hôm nay trời hà", "nội se lạnh mọi người nhớ mặc ấm"].map(str::to_owned);
        let finished = finish(&pieces, &mut punctuator).unwrap();
        assert!(finished[0].starts_with("Xin chào") && finished[1].starts_with("Nội se lạnh"), "{finished:?}");
    }
}
