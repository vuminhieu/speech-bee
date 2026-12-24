//! Builds small Word files in memory, so no binary files are kept in the project.

use super::*;
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

fn zipped(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn body(content: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><w:body>{content}</w:body></w:document>"#
    )
}

fn docx(content: &str) -> Result<Document, String> {
    open_word(zipped(&[("word/document.xml", &body(content))]))
}

fn open_word(bytes: Vec<u8>) -> Result<Document, String> {
    finish("tep".into(), read_word(bytes)?)
}

fn paragraph(text: &str) -> String {
    format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
}

/// `pieces`: text and whether it is stored with one byte per character.
struct Doc<'a> {
    pieces: &'a [(&'a str, bool)],
    /// Characters after the main text, such as footnotes.
    extra: usize,
    font: &'a str,
    version: u16,
    flags: u16,
}

impl Default for Doc<'_> {
    fn default() -> Self {
        Self { pieces: &[("Xin chào\r", false)], extra: 0, font: "Times New Roman", version: 0xC1, flags: 0x0200 }
    }
}

impl Doc<'_> {
    fn streams(&self) -> (Vec<u8>, Vec<u8>) {
        let mut document = vec![0_u8; 0x400];
        let (mut positions, mut details, mut length) = (vec![0_u32], Vec::new(), 0);
        for (text, one_byte) in self.pieces {
            let offset = document.len() as u32;
            length += text.encode_utf16().count();
            positions.push(length as u32);
            details.extend([0, 0]);
            if *one_byte {
                document.extend_from_slice(&encoding_rs::WINDOWS_1252.encode(text).0);
                details.extend((offset * 2 | 0x4000_0000).to_le_bytes());
            } else {
                document.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
                details.extend(offset.to_le_bytes());
            }
            details.extend([0, 0]);
        }
        // A formatting entry comes first, as in files saved with "fast save".
        let mut table = vec![1, 2, 0, 9, 9, 2];
        table.extend(((positions.len() * 4 + details.len()) as u32).to_le_bytes());
        table.extend(positions.iter().flat_map(|p| p.to_le_bytes()));
        table.extend(details);
        let fonts_at = table.len() as u32;
        let name: Vec<u8> = self.font.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        table.extend([1, 0, 0, 0, 39 + name.len() as u8]);
        table.extend([0; 39]);
        table.extend(name);
        let mut put = |at: usize, value: u32| document[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(0, 0xA5EC | u32::from(self.version) << 16);
        put(0x4C, (length - self.extra) as u32);
        put(0x112, fonts_at);
        put(0x116, table.len() as u32 - fonts_at);
        put(0x1A2, 0);
        put(0x1A6, fonts_at);
        document[0x0A..0x0C].copy_from_slice(&self.flags.to_le_bytes());
        (document, table)
    }

    fn read(&self) -> Result<Document, String> {
        let (document, table) = self.streams();
        open_word(ole(&[("/WordDocument", &document), ("/1Table", &table)]))
    }
}

fn ole(streams: &[(&str, &[u8])]) -> Vec<u8> {
    let mut file = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    for (name, bytes) in streams {
        file.create_stream(name).unwrap().write_all(bytes).unwrap();
    }
    file.flush().unwrap();
    file.into_inner().into_inner()
}

#[test]
fn docx_keeps_order_tables_and_special_characters() {
    let text = docx(&format!(
        "{}<w:tbl><w:tr><w:tc>{}</w:tc><w:tc>{}</w:tc></w:tr></w:tbl><w:p><w:pPr><w:tabs><w:tab/></w:tabs></w:pPr><w:r><w:t>Trước</w:t><w:tab/><w:t xml:space=\"preserve\">sau </w:t></w:r><w:r><w:t>A &amp; B&#33;</w:t><w:br/><w:t>dòng mới</w:t></w:r></w:p>",
        paragraph("Tiếng Việt"),
        paragraph("ô một"),
        paragraph("ô hai"),
    ))
    .unwrap()
    .text;
    assert_eq!(text, "Tiếng Việt\nô một\nô hai\nTrước sau A & B!\ndòng mới");
}

#[test]
fn docx_leaves_out_text_that_is_not_visible() {
    let text = docx(
        "<w:p><w:moveFrom><w:r><w:t>chuyển đi</w:t></w:r></w:moveFrom><w:del><w:r><w:delText>đã xóa</w:delText></w:r></w:del>\
         <w:r><w:instrText>PAGE</w:instrText></w:r><m:oMath><m:r><m:t>x+y</m:t></m:r></m:oMath>\
         <mc:AlternateContent><mc:Choice><w:r><w:t>khung</w:t></w:r></mc:Choice><mc:Fallback><w:r><w:t>khung</w:t></w:r></mc:Fallback></mc:AlternateContent></w:p>",
    )
    .unwrap()
    .text;
    assert_eq!(text, "khung");
}

#[test]
fn docx_text_box_is_apart_from_the_text_around_it() {
    let text = docx(&format!("<w:p><w:r><w:t>Tiêu đề</w:t></w:r><w:r>{}</w:r><w:r><w:t>tiếp</w:t></w:r></w:p>", paragraph("Khung"))).unwrap().text;
    assert_eq!(text, "Tiêu đề\nKhung\ntiếp");
}

#[test]
fn docx_main_part_can_have_another_name() {
    let rels = r#"<Relationships><Relationship Id="r" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="/word/document2.xml"/></Relationships>"#;
    let file = zipped(&[("_rels/.rels", rels), ("word/document2.xml", &body(&paragraph("Chào")))]);
    assert_eq!(open_word(file).unwrap().text, "Chào");
}

#[test]
fn decomposed_letters_and_blank_lines_are_tidied() {
    let empty = "<w:p/>".repeat(4);
    let text = docx(&format!("{}{empty}{}", paragraph("Tie\u{302}\u{301}ng"), paragraph("Vie\u{323}\u{302}t"))).unwrap().text;
    assert_eq!(text, "Tiếng\n\nViệt");
}

#[test]
fn damaged_docx_files_are_refused() {
    assert_eq!(open_word(b"PK\x03\x04rubbish".to_vec()).unwrap_err(), DAMAGED);
    let cut_off = body(&paragraph("Chào")).replace("</w:body></w:document>", "");
    assert_eq!(open_word(zipped(&[("word/document.xml", &cut_off)])).unwrap_err(), DAMAGED);
    assert!(docx("<w:p/>").unwrap_err().contains("Không tìm thấy chữ"));
    let bomb = body(&" ".repeat(51 * 1024 * 1024));
    assert!(open_word(zipped(&[("word/document.xml", &bomb)])).unwrap_err().contains("quá lớn"));
}

#[test]
fn doc_joins_pieces_and_stops_before_footnotes() {
    let doc = Doc { pieces: &[("Caf\u{e9} \u{201c}m\u{1edb}i\u{201d}\r", false), ("one byte \u{201c}caf\u{e9}\u{201d}\r", true), ("chú thích", false)], extra: 9, ..Doc::default() };
    assert_eq!(doc.read().unwrap().text, "Café “mới”\none byte “café”");
}

#[test]
fn doc_shows_results_of_fields_not_their_codes() {
    let text = "Xem \u{13} HYPERLINK \"http://a\" \u{14}trang này\u{15}.\u{1}\rô một\u{7}ô hai\u{7}\u{7}A\u{1E}B\u{C}hết\r";
    assert_eq!(Doc { pieces: &[(text, false)], ..Doc::default() }.read().unwrap().text, "Xem trang này.\nô một\nô hai\n\nA-B\nhết");
}

#[test]
fn doc_with_password_or_too_old_says_so() {
    assert_eq!(Doc { flags: 0x0300, ..Doc::default() }.read().unwrap_err(), PASSWORD);
    assert_eq!(Doc { version: 0x68, ..Doc::default() }.read().unwrap_err(), word_binary::TOO_OLD);
    assert_eq!(open_word(ole(&[("/EncryptedPackage", b"x")])).unwrap_err(), PASSWORD);
    assert!(open_word(b"{\\rtf1 abc}".to_vec()).unwrap_err().contains("không phải Word thật"));
}

/// Changes each byte that steers the reader. Any result is fine except a crash.
#[test]
fn doc_with_wrong_positions_does_not_crash() {
    let (document, table) = Doc::default().streams();
    let read = |document: &[u8], table: &[u8]| open_word(ole(&[("/WordDocument", document), ("/1Table", table)]));
    for at in (0x4C..0x50).chain(0x112..0x11A).chain(0x1A2..0x1AA) {
        let mut broken = document.clone();
        broken[at] = 0xFF;
        let _ = read(&broken, &table);
    }
    for at in 0..table.len() {
        let mut broken = table.clone();
        broken[at] = 0xFF;
        let _ = read(&document, &broken);
        let _ = read(&document, &table[..at]);
    }
    assert_eq!(read(&document[..0x100], &table).unwrap_err(), DAMAGED);
}

/// Such a file could otherwise grow to gigabytes in memory.
#[test]
fn doc_repeating_one_piece_is_refused() {
    let text = "a".repeat(2000);
    let (mut document, mut table) = Doc { pieces: &[(&text, true), (&text, true), (&text, true)], ..Doc::default() }.streams();
    let positions = 10; // after the formatting entry and the size
    for (i, position) in [0_u32, 2000, 0, 2000].iter().enumerate() {
        table[positions + i * 4..][..4].copy_from_slice(&position.to_le_bytes());
    }
    let read = |document: &[u8], table: &[u8]| open_word(ole(&[("/WordDocument", document), ("/1Table", table)]));
    assert_eq!(read(&document, &table).unwrap_err(), DAMAGED);
    // In order, but all three pieces claim the whole file.
    let whole = document.len() as u32;
    document[0x4C..0x50].copy_from_slice(&u32::MAX.to_le_bytes());
    for i in 0..4_u32 {
        table[positions + i as usize * 4..][..4].copy_from_slice(&(i * whole).to_le_bytes());
        if i < 3 {
            table[positions + 16 + i as usize * 8 + 2..][..4].copy_from_slice(&0x4000_0000_u32.to_le_bytes());
        }
    }
    assert_eq!(read(&document, &table).unwrap_err(), DAMAGED);
}

#[test]
fn old_fonts_are_converted_or_reported() {
    let doc = Doc { pieces: &[("N\u{1F}íc ViÖt Nam ®Ñp", false)], font: ".VnTime", ..Doc::default() }.read().unwrap();
    assert_eq!(doc.text, "Nước Việt Nam đẹp");
    assert_eq!(doc.original_text.as_deref(), Some("N\u{AD}íc ViÖt Nam ®Ñp"));

    let run = r#"<w:p><w:r><w:rPr><w:rFonts w:ascii=".VnTime"/></w:rPr><w:t>TiÕng</w:t><w:softHyphen/><w:t> ViÖt ®Ñp</w:t></w:r></w:p>"#;
    assert_eq!(docx(run).unwrap().text, "Tiếngư Việt đẹp");

    let converted_before = Doc { pieces: &[("Đã là Unicode", false)], font: ".VnTime", ..Doc::default() }.read().unwrap();
    assert!(converted_before.original_text.is_none() && converted_before.text == "Đã là Unicode");

    let vni = Doc { pieces: &[("Vieät Nam", false)], font: "VNI-Times", ..Doc::default() }.read().unwrap();
    assert!(vni.legacy_font && !doc.legacy_font && !converted_before.legacy_font);
}

#[test]
fn txt_encodings() {
    let text = |bytes: &[u8]| finish("tep".into(), plain_text::read(bytes).unwrap()).unwrap().text;
    let utf16: Vec<u8> = "\u{FEFF}Tiếng Việt".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(text("Tiếng Việt".as_bytes()), "Tiếng Việt");
    assert_eq!(text("\u{FEFF}Tiếng Việt\r\n\r\n\r\n\r\nhết".as_bytes()), "Tiếng Việt\n\nhết");
    assert_eq!(text(&utf16), "Tiếng Việt");
    // Windows-1258 keeps the tone mark apart from the letter.
    assert_eq!(text(b"Ti\xEA\xECng Vi\xEA\xF2t"), "Tiếng Việt");
    assert!(plain_text::read(b"a\0b").is_err());
}

#[test]
fn files_are_checked_by_name_and_size() {
    let folder = std::env::temp_dir().join(format!("speech-bee-document-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, bytes: &[u8]| {
        let path = folder.join(name);
        fs::write(&path, bytes).unwrap();
        read(&path)
    };
    assert_eq!(write("a.TXT", "Chào".as_bytes()).unwrap().name, "a.TXT");
    assert_eq!(write("a.pdf", b"%PDF").unwrap_err(), UNSUPPORTED);
    assert!(write("lon.txt", &vec![b'a'; MAX_FILE_BYTES as usize + 1]).unwrap_err().contains("20 MB"));
    assert!(write("dai.txt", &vec![b'a'; MAX_CHARS + 1]).unwrap_err().contains("1 triệu"));
    // A .docx saved under the old extension still opens.
    assert_eq!(write("doi-ten.doc", &zipped(&[("word/document.xml", &body(&paragraph("Chào")))])).unwrap().text, "Chào");
    fs::remove_dir_all(&folder).unwrap();
}

/// Shows what is read from real files:
/// `SPEECH_BEE_DOCUMENTS=<folder> cargo test --lib -- --ignored --nocapture real_documents`
#[test]
#[ignore = "needs a folder with Word files"]
fn real_documents() {
    let folder = std::env::var("SPEECH_BEE_DOCUMENTS").expect("SPEECH_BEE_DOCUMENTS is not set");
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        println!("\n=== {}", path.display());
        match read(&path) {
            Ok(d) => println!("converted {}, unknown font {}\n{}", d.original_text.is_some(), d.legacy_font, d.text.chars().take(1500).collect::<String>()),
            Err(e) => println!("ERROR {e}"),
        }
    }
}
