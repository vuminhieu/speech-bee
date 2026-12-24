//! Vietnamese typed with the TCVN3 (ABC) fonts such as .VnTime, from before
//! Unicode: each letter is stored as an unrelated Western European character.

/// Stored characters and, in the same order, the letters the fonts show for them.
/// 'ư' is stored as a soft hyphen. The all-capitals fonts use the same codes.
const STORED: &str = "¡¢£¤¥¦§¨©ª«¬\u{AD}®µ¶·¸¹»¼½¾ÆÇÈÉÊËÌÎÏÐÑÒÓÔÕÖ×ØÜÝÞßáâãäåæçèéêëìíîïñòóôõö÷øùúûüýþ";
const SHOWN: &str = "ĂÂÊÔƠƯĐăâêôơưđàảãáạằẳẵắặầẩẫấậèẻẽéẹềểễếệìỉĩíịòỏõóọồổỗốộờởỡớợùủũúụừửữứựỳỷỹýỵ";

/// Returns `None` when the text does not look like TCVN3: files often still
/// mention an old font after their text was converted.
pub fn to_unicode(text: &str) -> Option<String> {
    // Letters that practically every Vietnamese sentence has, stored as symbols that ordinary text rarely has.
    let marks = text.chars().map(as_byte_char).filter(|c| ('¨'..='¾').contains(c)).count();
    if marks == 0 || has_unicode_vietnamese(text) {
        return None;
    }
    let table: std::collections::HashMap<char, char> = STORED.chars().zip(SHOWN.chars()).collect();
    Some(
        text.chars()
            .map(|c| {
                let byte = as_byte_char(c);
                table.get(&byte).copied().unwrap_or(byte)
            })
            .collect(),
    )
}

/// Word keeps characters of fonts marked as symbol fonts at U+F000 + code.
fn as_byte_char(c: char) -> char {
    match u32::from(c) {
        code @ 0xF020..=0xF0FF => char::from((code - 0xF000) as u8),
        _ => c,
    }
}

/// Whether the text has letters that only exist in Vietnamese Unicode text.
pub fn has_unicode_vietnamese(text: &str) -> bool {
    text.chars().any(|c| matches!(c, 'Ă' | 'ă' | 'Đ' | 'đ' | 'Ĩ' | 'ĩ' | 'Ũ' | 'ũ' | 'Ơ' | 'ơ' | 'Ư' | 'ư' | '\u{1EA0}'..='\u{1EF9}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_its_own_code() {
        assert_eq!(STORED.chars().count(), SHOWN.chars().count());
        let unique: std::collections::HashSet<char> = STORED.chars().collect();
        assert_eq!(unique.len(), STORED.chars().count());
    }

    #[test]
    fn converts_text_and_keeps_quotes_and_digits() {
        assert_eq!(to_unicode("Céng hßa x· héi chñ nghÜa ViÖt Nam").unwrap(), "Cộng hòa xã hội chủ nghĩa Việt Nam");
        assert_eq!(to_unicode("“N\u{AD}íc” n¨m 2026 – ®Êt").unwrap(), "“Nước” năm 2026 – đất");
        assert_eq!(to_unicode("\u{F0AE}i häc").unwrap(), "đi học");
    }

    #[test]
    fn leaves_other_text_alone() {
        assert_eq!(to_unicode("Đã chuyển sang Unicode © 2026"), None);
        assert_eq!(to_unicode("Plain English, café"), None);
    }
}
