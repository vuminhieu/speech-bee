//! Word 2007 and later (.docx): XML files packed into a ZIP file.

use super::{RawText, DAMAGED};
use encoding_rs::UTF_8;
use quick_xml::{
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
    name::{Namespace, ResolveResult},
    NsReader,
};
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Guards against small files that unpack to something enormous.
const MAX_XML_BYTES: u64 = 50 * 1024 * 1024;

const WORD: [&str; 2] =
    ["http://schemas.openxmlformats.org/wordprocessingml/2006/main", "http://purl.oclc.org/ooxml/wordprocessingml/main"];
const COMPATIBILITY: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

type Archive = ZipArchive<Cursor<Vec<u8>>>;

pub fn read(bytes: Vec<u8>) -> Result<RawText, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| DAMAGED)?;
    let main = main_part(&mut archive).unwrap_or_else(|| "word/document.xml".into());
    let xml = unpack(&mut archive, &main)?.ok_or("Tệp không phải tài liệu Word.")?;
    let mut raw = body_text(&xml).map_err(|_| DAMAGED)?;
    if let Ok(Some(xml)) = unpack(&mut archive, "word/fontTable.xml") {
        raw.fonts.extend(font_names(&xml));
    }
    Ok(raw)
}

fn unpack(archive: &mut Archive, name: &str) -> Result<Option<String>, String> {
    if archive.index_for_name(name).is_none() {
        return Ok(None);
    }
    let file = archive.by_name(name).map_err(|_| DAMAGED)?;
    let mut bytes = Vec::new();
    // The size stated in the ZIP file cannot be trusted.
    file.take(MAX_XML_BYTES + 1).read_to_end(&mut bytes).map_err(|_| DAMAGED)?;
    if bytes.len() as u64 > MAX_XML_BYTES {
        return Err("Nội dung tệp quá lớn, không mở được.".into());
    }
    Ok(Some(UTF_8.decode(&bytes).0.into_owned()))
}

/// Some editors do not call the main part `word/document.xml`.
fn main_part(archive: &mut Archive) -> Option<String> {
    let xml = unpack(archive, "_rels/.rels").ok()??;
    let mut reader = NsReader::from_str(&xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) if attribute(&e, "Type").is_some_and(|t| t.ends_with("/officeDocument")) => {
                return attribute(&e, "Target").map(|target| target.trim_start_matches('/').to_owned());
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn body_text(xml: &str) -> Result<RawText, quick_xml::Error> {
    let mut reader = NsReader::from_str(xml);
    let mut raw = RawText::default();
    let mut in_text = false;
    let mut open_elements = 0_usize;
    loop {
        let (namespace, event) = reader.read_resolved_event()?;
        let is_word = matches!(namespace, ResolveResult::Bound(Namespace(ns)) if WORD.contains(&ns));
        let is_compatibility = matches!(namespace, ResolveResult::Bound(Namespace(COMPATIBILITY)));
        match event {
            Event::Start(e) => {
                let name = e.local_name().into_inner().to_owned();
                // Text moved elsewhere, paragraph settings (which also have "tab" elements),
                // and the second copy of text boxes kept for old versions of Word.
                if (is_word && matches!(name.as_str(), "moveFrom" | "pPr")) || (is_compatibility && name == "Fallback") {
                    reader.read_to_end(e.name())?;
                    continue;
                }
                open_elements += 1;
                if is_word {
                    in_text = name == "t";
                    // A text box starts its own paragraph inside another one.
                    if name == "p" && !raw.text.is_empty() && !raw.text.ends_with('\n') {
                        raw.text.push('\n');
                    }
                    mark(&name, &e, &mut raw);
                }
            }
            Event::Empty(e) if is_word => {
                let name = e.local_name().into_inner().to_owned();
                mark(&name, &e, &mut raw);
                if name == "p" {
                    raw.text.push('\n');
                }
            }
            Event::End(e) => {
                open_elements = open_elements.saturating_sub(1);
                in_text = false;
                if is_word && e.local_name().into_inner() == "p" {
                    raw.text.push('\n');
                }
            }
            Event::Text(t) if in_text => raw.text.push_str(&t.xml10_content()),
            Event::CData(t) if in_text => raw.text.push_str(&t.xml10_content()),
            Event::GeneralRef(r) if in_text => {
                if let Some(c) = r.resolve_char_ref()? {
                    raw.text.push(c);
                } else if let Some(known) = resolve_predefined_entity(&r) {
                    raw.text.push_str(known);
                }
            }
            Event::Eof if open_elements > 0 => {
                return Err(quick_xml::Error::Io(std::sync::Arc::new(std::io::ErrorKind::UnexpectedEof.into())));
            }
            Event::Eof => return Ok(raw),
            _ => {}
        }
    }
}

/// Elements that stand for a character, or that name a font.
fn mark(name: &str, element: &BytesStart, raw: &mut RawText) {
    match name {
        "tab" | "ptab" => raw.text.push(' '),
        "br" | "cr" => raw.text.push('\n'),
        "noBreakHyphen" => raw.text.push('-'),
        // Dropped later, except in TCVN3 text where it is the letter 'ư'.
        "softHyphen" => raw.text.push('\u{AD}'),
        "rFonts" => {
            for font in ["w:ascii", "w:hAnsi"].iter().filter_map(|key| attribute(element, key)) {
                if !raw.fonts.contains(&font) {
                    raw.fonts.push(font);
                }
            }
        }
        _ => {}
    }
}

fn font_names(xml: &str) -> Vec<String> {
    let mut reader = NsReader::from_str(xml);
    let mut names = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().into_inner() == "font" => {
                names.extend(attribute(&e, "w:name"));
            }
            Ok(Event::Eof) | Err(_) => return names,
            _ => {}
        }
    }
}

fn attribute(element: &BytesStart, key: &str) -> Option<String> {
    element.attributes().flatten().find(|a| a.key.0 == key).map(|a| a.value.into_owned())
}
