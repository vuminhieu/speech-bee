//! Word 97 to 2003 (.doc), as described in Microsoft's [MS-DOC] specification.
//!
//! The text lies in pieces all over the "WordDocument" stream; a piece table in
//! a second stream gives their order. Offsets come from the file, so every one is checked.

use super::{RawText, DAMAGED, PASSWORD};
use cfb::CompoundFile;
use encoding_rs::WINDOWS_1252;
use std::io::{Cursor, Read};

pub const TOO_OLD: &str = "Tệp Word quá cũ. Hãy mở bằng Word rồi lưu lại thành .docx.";

const WORD_97: u16 = 0x00C0;
/// Positions of fields in the header of the "WordDocument" stream.
const VERSION: usize = 0x02;
const FLAGS: usize = 0x0A;
const BODY_LENGTH: usize = 0x4C;
const FONT_TABLE: usize = 0x112;
const PIECE_TABLE: usize = 0x1A2;

const ENCRYPTED: u16 = 0x0100;
const USES_TABLE_1: u16 = 0x0200;
/// Set in a piece's position when its characters take one byte instead of two.
const ONE_BYTE: u32 = 0x4000_0000;

pub fn read(bytes: Vec<u8>) -> Result<RawText, String> {
    let mut file = CompoundFile::open(Cursor::new(bytes)).map_err(|_| DAMAGED)?;
    if file.is_stream("/EncryptedPackage") {
        return Err(PASSWORD.into());
    }
    let document = stream(&mut file, "/WordDocument").ok_or("Tệp không phải tài liệu Word.")?;
    if u16_at(&document, VERSION).ok_or(DAMAGED)? < WORD_97 {
        return Err(TOO_OLD.into());
    }
    let flags = u16_at(&document, FLAGS).ok_or(DAMAGED)?;
    if flags & ENCRYPTED != 0 {
        return Err(PASSWORD.into());
    }
    let table = stream(&mut file, if flags & USES_TABLE_1 != 0 { "/1Table" } else { "/0Table" }).ok_or(DAMAGED)?;
    let text = body(&document, &table).ok_or(DAMAGED)?;
    let fonts = section(&document, &table, FONT_TABLE).map(font_names).unwrap_or_default();
    Ok(RawText { text: visible(&text), fonts })
}

fn stream(file: &mut CompoundFile<Cursor<Vec<u8>>>, name: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    file.open_stream(name).ok()?.read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// The main text only: headers, footnotes and comments are stored after it.
fn body(document: &[u8], table: &[u8]) -> Option<String> {
    let length = u32_at(document, BODY_LENGTH)? as usize;
    let mut rest = section(document, table, PIECE_TABLE)?;
    // Formatting entries may come before the piece table.
    while *rest.first()? == 1 {
        rest = rest.get(3 + usize::from(u16_at(rest, 1)?)..)?;
    }
    if rest[0] != 2 {
        return None;
    }
    let pieces = rest.get(5..)?.get(..u32_at(rest, 1)? as usize)?;
    // One more text position than pieces, 4 bytes each, then 8 bytes per piece.
    let count = pieces.len().checked_sub(4)? / 12;
    let mut units: Vec<u16> = Vec::new();
    for i in 0..count {
        let start = u32_at(pieces, i * 4)? as usize;
        let next = u32_at(pieces, i * 4 + 4)? as usize;
        let end = next.min(length);
        // Pieces follow each other and do not share text. Without this check, a
        // small file could repeat one piece until the memory runs out.
        if next < start || units.len() + end.saturating_sub(start) > document.len() {
            return None;
        }
        if start >= end {
            continue;
        }
        let position = u32_at(pieces, (count + 1) * 4 + i * 8 + 2)?;
        let offset = (position & (ONE_BYTE - 1)) as usize;
        if position & ONE_BYTE != 0 {
            let bytes = document.get(offset / 2..)?.get(..end - start)?;
            units.extend(WINDOWS_1252.decode_without_bom_handling(bytes).0.encode_utf16());
        } else {
            let bytes = document.get(offset..)?.get(..(end - start) * 2)?;
            units.extend(bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])));
        }
    }
    Some(String::from_utf16_lossy(&units))
}

/// Replaces Word's control characters and leaves out field codes such as
/// `HYPERLINK "…"`, keeping the text the field shows.
fn visible(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    // For each open field, whether its code is still going on.
    let mut fields: Vec<bool> = Vec::new();
    for c in text.chars() {
        match c {
            '\u{13}' => fields.push(true),
            '\u{14}' => {
                if let Some(in_code) = fields.last_mut() {
                    *in_code = false;
                }
            }
            '\u{15}' => {
                fields.pop();
            }
            _ if fields.contains(&true) => {}
            // End of a paragraph, table cell, line, page or column.
            '\r' | '\u{7}' | '\u{B}' | '\u{C}' | '\u{E}' => result.push('\n'),
            '\t' => result.push(' '),
            '\u{1E}' => result.push('-'),
            // Dropped later, except in TCVN3 text where it is the letter 'ư'.
            '\u{1F}' => result.push('\u{AD}'),
            // Places of pictures, notes and comments.
            c if c < ' ' => {}
            c => result.push(c),
        }
    }
    result
}

fn font_names(table: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    // Count and extra size, then for each font its length and 39 bytes of details before the name.
    let mut at = 4;
    while let Some(&length) = table.get(at) {
        let Some(font) = table.get(at + 1..at + 1 + usize::from(length)) else { break };
        let units = font.get(39..).unwrap_or_default().chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        names.push(String::from_utf16_lossy(&units.take_while(|&u| u != 0).collect::<Vec<_>>()));
        at += 1 + usize::from(length);
    }
    names
}

/// The part of the table stream whose position and size are stored at `field`.
fn section<'a>(document: &[u8], table: &'a [u8], field: usize) -> Option<&'a [u8]> {
    table.get(u32_at(document, field)? as usize..)?.get(..u32_at(document, field + 4)? as usize)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}
