//! Plain text files, in the encodings Vietnamese text is commonly saved in.

use super::RawText;
use encoding_rs::{Encoding, WINDOWS_1258};

pub fn read(bytes: &[u8]) -> Result<RawText, String> {
    let text = match (Encoding::for_bom(bytes), std::str::from_utf8(bytes)) {
        (Some((encoding, _)), _) => encoding.decode(bytes).0.into_owned(),
        (None, Ok(text)) => text.to_owned(),
        (None, Err(_)) => WINDOWS_1258.decode(bytes).0.into_owned(),
    };
    if text.contains('\0') {
        return Err("Tệp này không phải văn bản.".into());
    }
    Ok(RawText { text, fonts: Vec::new() })
}
