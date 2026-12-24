//! Gets readable text out of the files people keep their writing in.

mod plain_text;
mod tcvn3;
mod word_binary;
mod word_xml;

use serde::Serialize;
use std::{fs, path::Path};
use unicode_normalization::UnicodeNormalization;

const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;
/// More than this makes the text box slow, and is far more than one reading can take.
const MAX_CHARS: usize = 1_000_000;

const DAMAGED: &str = "Tệp bị hỏng, không mở được.";
const PASSWORD: &str = "Tệp có mật khẩu. Hãy bỏ mật khẩu trong Word rồi mở lại.";
const UNSUPPORTED: &str = "Chưa đọc được loại tệp này. Hãy lưu lại thành .docx hoặc .txt.";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    name: String,
    text: String,
    /// The text as stored, when it was converted from a font older than Unicode.
    original_text: Option<String>,
    /// Written with an old font that cannot be converted, so the letters are probably wrong.
    legacy_font: bool,
}

/// Text as stored in a file, with the names of the fonts the file mentions.
#[derive(Debug, Default)]
struct RawText {
    text: String,
    fonts: Vec<String>,
}

pub fn read(path: &Path) -> Result<Document, String> {
    let extension = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if !["docx", "doc", "txt"].contains(&extension.as_str()) {
        return Err(UNSUPPORTED.into());
    }
    let cannot_open = |e: std::io::Error| format!("Không mở được tệp: {e}");
    if fs::metadata(path).map_err(cannot_open)?.len() > MAX_FILE_BYTES {
        return Err("Tệp quá lớn, tối đa 20 MB.".into());
    }
    let bytes = fs::read(path).map_err(cannot_open)?;
    let raw = if extension == "txt" { plain_text::read(&bytes)? } else { read_word(bytes)? };
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    finish(name, raw)
}

/// Goes by the content: files are often renamed between .doc and .docx.
fn read_word(bytes: Vec<u8>) -> Result<RawText, String> {
    if bytes.starts_with(b"PK") {
        word_xml::read(bytes)
    } else if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        word_binary::read(bytes)
    } else if bytes.starts_with(&[0xDB, 0xA5]) || bytes.starts_with(&[0xDC, 0xA5]) {
        Err(word_binary::TOO_OLD.into())
    } else if bytes.is_empty() {
        Err(DAMAGED.into())
    } else {
        // Web sites and office tools often save RTF or HTML under the name .doc.
        Err("Tệp không phải Word thật. Hãy mở bằng Word rồi lưu lại thành .docx.".into())
    }
}

fn finish(name: String, raw: RawText) -> Result<Document, String> {
    let has_font = |prefix: &str| raw.fonts.iter().any(|font| font.to_lowercase().starts_with(prefix));
    let converted = if has_font(".vn") { tcvn3::to_unicode(&raw.text) } else { None };
    let text = tidy(converted.as_deref().unwrap_or(&raw.text)).replace('\u{AD}', "");
    if !text.chars().any(char::is_alphanumeric) {
        return Err("Không tìm thấy chữ trong tệp. Tệp chỉ có ảnh thì chưa đọc được.".into());
    }
    if text.chars().count() > MAX_CHARS {
        return Err("Văn bản quá dài, tối đa 1 triệu ký tự. Hãy chia thành nhiều tệp.".into());
    }
    let legacy_font = has_font("vni") && !text.is_ascii() && !tcvn3::has_unicode_vietnamese(&text);
    Ok(Document { name, text, original_text: converted.map(|_| tidy(&raw.text)), legacy_font })
}

/// Composed letters, plain spaces and line ends, and at most one blank line in a row.
/// Keeps soft hyphens, which are the letter 'ư' in TCVN3 text.
fn tidy(text: &str) -> String {
    let unified = text.replace("\r\n", "\n").replace(['\r', '\u{2028}', '\u{2029}'], "\n");
    let clean: String = unified
        .nfc()
        .filter(|c| !matches!(c, '\u{200B}' | '\u{FEFF}'))
        .map(|c| if c == '\u{A0}' { ' ' } else { c })
        .collect();
    let mut lines: Vec<&str> = Vec::new();
    for line in clean.lines().map(str::trim_end) {
        if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
            lines.push(line);
        }
    }
    lines.join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests;
