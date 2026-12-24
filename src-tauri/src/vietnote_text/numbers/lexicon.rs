//! Word lists for reading spoken Vietnamese numbers, taken from VietNote.

/// Words that only continue a number; a span never starts with them.
pub const NO_START: &[&str] = &[
    "chục", "linh", "lăm", "lẻ", "mươi", "mốt", "nghìn", "ngàn", "nhăm", "rưỡi", "triệu", "trăm", "tư", "tỉ", "tỷ",
];

/// Digit words that only appear in shortened readings ("hai mươi mốt", "triệu tư").
pub const SHORT_ONLY: &[&str] = &[
    "lăm", "mốt", "nhăm", "tư",
];

/// A scale word before one of these is part of another word ("tỷ lệ").
pub const SCALE_COMPOUND: &[&str] = &[
    "chứng", "dân", "giá", "gọi", "hồi", "lệ", "muội", "phú", "suất", "số", "trọng", "tập",
];

/// "tư" starts a number only after these ("tháng tư").
pub const TU_CONTEXT: &[&str] = &[
    "chương", "hạng", "khoản", "lần", "lớp", "mùng", "mồng", "ngày", "phần", "số", "tháng", "thứ", "điều",
];

/// "tư" before one of these is a word ("tư vấn").
pub const TU_COMPOUND: &[&str] = &[
    "bản", "cách", "duy", "liệu", "lệnh", "nhân", "pháp", "sản", "thế", "thục", "trang", "tưởng", "vấn",
];

/// Filler sounds that may sit inside a number.
pub const FILLERS: &[&str] = &[
    "hừm", "à", "ơ", "ư", "ầm", "ờ", "ừ", "ừa", "ừm",
];

/// Words that make a following small number a numeral ("tháng hai").
pub const BEFORE: &[&str] = &[
    "bài", "bản", "bảng", "cccd", "chuyến", "chương", "cmnd", "code", "covid", "câu", "cấp", "cổng", "dãy", "hiệp",
    "hotline", "hình", "hạng", "hẻm", "khoá", "khoản", "khu", "khóa", "kiệt", "kì", "kỳ", "level", "lô", "lúc", "lầu",
    "lớp", "mã", "mùa", "mùng", "mồng", "mục", "ngày", "ngõ", "otp", "phiên", "phòng", "phường", "phẩy", "pin",
    "quận", "stk", "sđt", "số", "tháng", "thứ", "top", "trang", "tuyến", "tầng", "tập", "version", "vít", "vòng",
    "zalo", "điều", "điểm", "đt", "đường", "đợt",
];

/// Context words that win over a counting word after the number.
pub const STRONG_BEFORE: &[&str] = &[
    "code", "mã", "mùng", "mồng", "ngày", "otp", "phẩy", "pin", "số", "tháng", "thứ",
];

/// Compounds whose second word would otherwise be a context word ("cung cấp một").
pub const NOT_BEFORE_PAIR: &[&str] = &[
    "bất kì", "bất kỳ", "chu kỳ", "con đường", "cung cấp", "có lúc", "cùng lúc", "cấp cấp", "dọc đường", "khẩn cấp",
    "mọi lúc", "nhiều lúc", "nhược điểm", "nâng cấp", "phân cấp", "phần mềm", "quan điểm", "ra đường", "thí điểm",
    "thời kỳ", "thời điểm", "trên đường", "trợ cấp", "tuyến đường", "điểm điểm", "đôi lúc", "đúng lúc", "đặc điểm",
    "địa điểm", "định kỳ", "ưu điểm",
];

/// Two-word context words ("nghị định bảy").
pub const BEFORE_PAIR: &[&str] = &[
    "cao tốc", "chỉ thị", "công văn", "công điện", "giai đoạn", "học kì", "học kỳ", "nghị quyết", "nghị định",
    "quyết định", "quốc lộ", "số nhà", "thông tư", "tài khoản", "tỉnh lộ", "ví dụ", "điện thoại",
];

/// Units after a number that make it a numeral ("hai giờ").
pub const AFTER: &[&str] = &[
    "%", "cm", "fps", "g", "gam", "gb", "ghz", "giây", "giờ", "hz", "inch", "k", "kg", "ki", "km", "kw", "lít", "m",
    "mah", "mb", "ml", "mm", "mp", "mét", "phút", "phẩy", "tb", "tuổi", "usd", "đô", "đồng", "độ",
];

/// Counting words: the number before one stays a word ("một cái").
pub const COUNTERS: &[&str] = &[
    "anh", "buổi", "bà", "bài", "bên", "bước", "bạn", "bản", "bộ", "bữa", "ca", "chai", "chiếc", "chú", "chút", "chị",
    "chỗ", "chữ", "con", "cuốn", "cuộc", "cách", "cái", "câu", "cây", "cô", "căn", "cặp", "cốc", "cột", "cục", "dòng",
    "dạng", "em", "gói", "hiệp", "hàng", "hộp", "khâu", "khúc", "khối", "kiểu", "kỳ", "liều", "lon", "loại", "ly",
    "lượt", "lần", "lớp", "miếng", "môn", "mùa", "mũi", "mặt", "ngày", "người", "nhóm", "năm", "nơi", "phía", "phòng",
    "phần", "quyển", "quả", "sao", "series", "tháng", "thằng", "thứ", "tiếng", "tiết", "trang", "trái", "trận",
    "tuần", "tí", "tấm", "tầng", "tờ", "viên", "việc", "ván", "vòng", "vấn", "vị", "ít", "ô", "ông", "ý", "điều",
    "điểm", "đoạn", "đêm", "đôi", "đời", "đợt", "đứa",
];

/// English words after which a number is still a quantity ("ok hai người").
pub const EN_FUNCTION: &[&str] = &[
    "about", "an", "and", "are", "as", "at", "be", "but", "by", "bye", "for", "from", "hello", "hi", "hmm", "if",
    "in", "is", "it", "just", "like", "maybe", "my", "no", "not", "now", "of", "oh", "ok", "okay", "on", "only", "or",
    "our", "please", "really", "right", "so", "sorry", "thanks", "that", "the", "then", "they", "this", "uh", "um",
    "very", "we", "well", "with", "wow", "yeah", "yep", "yes", "you", "your",
];

/// After "một" these make it the article "a" ("một số").
pub const MOT_ARTICLE: &[&str] = &[
    "chiều", "chút", "cách", "hơi", "hồi", "khi", "khác", "kiểu", "loạt", "lát", "lèo", "lúc", "mai", "mình", "mạch",
    "mực", "nửa", "phát", "số", "thôi", "thời", "trong", "tí", "tẹo", "vài", "xíu", "ít",
];

/// Weekdays keep their word form after "thứ".
pub const KEEP_AFTER_THU: &[&str] = &[
    "ba", "bảy", "hai", "năm", "sáu", "tư",
];

/// Words before a time noun that make the next number a rate.
pub const RATE: &[&str] = &[
    "ba", "bảy", "bốn", "chín", "hai", "mười", "mấy", "mỗi", "một", "năm", "sáu", "tám", "vài",
];

/// Time nouns used in rates.
pub const TIME_NOUN: &[&str] = &[
    "buổi", "ngày", "năm", "tháng", "tuần",
];

/// Kinship words: a number after one is a name ("anh Tư").
pub const KIN: &[&str] = &[
    "anh", "bà", "bác", "chú", "chị", "con", "cô", "cậu", "cụ", "dì", "dượng", "má", "mợ", "o", "thím", "thằng",
    "tía", "ông", "út", "ả",
];

/// Units counted in rates ("mỗi ngày một lần").
pub const RATE_UNITS: &[&str] = &[
    "buổi", "bữa", "ca", "cốc", "cữ", "gói", "liều", "ly", "lượt", "lần", "viên", "đợt",
];

/// Before these "năm" is the noun year ("năm nay").
pub const YEAR_NOUN_NEXT: &[&str] = &[
    "cuối", "học", "kia", "kế", "mới", "nay", "ngoái", "nào", "này", "qua", "rồi", "sau", "trước", "tài", "tới",
    "xưa", "đó", "đầu", "ấy",
];

/// After these a run of "không" is zeros.
pub const ID_PREV: &[&str] = &[
    "code", "hotline", "khoản", "mã", "otp", "phẩy", "pin", "stk", "sđt", "số", "thoại", "zalo",
];

/// First two words of spelled-out units ("ghi ga bai").
pub const UNIT_STARTS: &[&str] = &[
    "am pe", "ghi ga", "héc ta", "ki lô", "mi li", "mê ga", "tê ra", "xen ti", "độ xê",
];

/// Titles before a name such as "anh Thắng".
pub const TITLES: &[&str] = &[
    "anh", "bà", "bác", "bạn", "cháu", "chú", "chị", "con", "cô", "cậu", "dì", "em", "thầy", "ông",
];

/// Idioms and names that contain number words.
pub const FIXED: &[&str] = &[
    "trăm nghe không bằng một thấy", "mười phân vẹn mười", "nhất cử lưỡng tiện", "năm châu bốn biển",
    "chín người mười ý", "một sớm một chiều", "một chín một mười", "năm thì mười họa", "một vừa hai phải",
    "tam sao thất bản", "ba chìm bảy nổi", "bảy nổi ba chìm", "một mất một còn", "ba mặt một lời", "năm bè bảy mối",
    "ba bề bốn bên", "lầu năm góc", "chín suối", "mười mươi", "ba phải", "ba hoa", "ba que",
];

/// Self-correction markers between two numbers ("ba à không bốn"), tried in order.
pub const CORRECTIONS: &[&[&str]] = &[
    &["à", "không"],
    &["ờ", "không"],
    &["ơ", "không"],
    &["à", "nhầm"],
    &["ờ", "nhầm"],
    &["nhầm"],
    &["à", "lộn"],
    &["ờ", "lộn"],
    &["ý", "lộn"],
    &["lộn"],
    &["à", "quên"],
    &["ý", "nhầm"],
];

/// Spelled-out units and their symbols, longest first.
pub const UNITS: &[(&str, &str)] = &[
    ("ki lô mét trên giờ", "km/h"),
    ("xen ti mét vuông", "cm2"),
    ("ki lô mét vuông", "km2"),
    ("ki lô oát giờ", "kWh"),
    ("xen ti mét", "cm"),
    ("mi li giây", "ms"),
    ("ghi ga bai", "GB"),
    ("ghi ga héc", "GHz"),
    ("ki lô mét", "km"),
    ("ki lô gam", "kg"),
    ("ki lô oát", "kW"),
    ("mét vuông", "m2"),
    ("mi li mét", "mm"),
    ("mi li lít", "ml"),
    ("mi li gam", "mg"),
    ("mê ga oát", "MW"),
    ("mê ga bai", "MB"),
    ("mê ga bít", "Mb"),
    ("tê ra bai", "TB"),
    ("mê ga héc", "MHz"),
    ("ki lô héc", "kHz"),
    ("mét khối", "m3"),
    ("héc ta", "ha"),
    ("ki lô", "kg"),
    ("am pe", "A"),
    ("độ xê", "°C"),
    ("oát", "W"),
    ("vôn", "V"),
];

/// Words after a unit that make it part of another word ("đồng chí", "độ tuổi").
pub fn unit_compound(unit: &str) -> &'static [&'static str] {
    match unit {
        "đồng" => &[
             "bào", "bằng", "bộ", "ca", "chí", "cảm", "dao", "dạng", "hành", "hương", "hồ", "khởi", "loại", "lòng", "lúa",
            "minh", "môn", "nai", "nghiệp", "nghĩa", "nhất", "nát", "phạm", "phục", "quê", "ruộng", "sáng", "thanh", "thuận",
            "thời", "tác", "tâm", "tình", "vọng", "ý", "đều", "đội",
        ],
        "tuổi" => &[
             "già", "học", "teen", "thơ", "thọ", "trẻ", "tác", "tên", "xế", "đời",
        ],
        "độ" => &[
             "an", "bền", "cao", "chính", "cứng", "dài", "dày", "khó", "lệch", "lớn", "mặn", "nhạy", "nhớt", "phân", "phủ",
            "rộng", "sáng", "sâu", "tin", "trễ", "tuổi", "tương", "đặc", "ẩm",
        ],
        "phút" => &[
             "chốc", "cuối", "giây",
        ],
        "giây" => &[
             "lát", "phút",
        ],
        "giờ" => &[
             "giấc", "đây",
        ],
        _ => &[],
    }
}

pub fn has(list: &[&str], word: &str) -> bool {
    list.contains(&word)
}

pub fn digit(word: &str) -> Option<i64> {
    Some(match word {
        "không" | "linh" | "lẻ" => 0,
        "một" | "mốt" => 1,
        "hai" => 2,
        "ba" => 3,
        "bốn" | "tư" => 4,
        "năm" | "lăm" | "nhăm" => 5,
        "sáu" => 6,
        "bảy" | "bẩy" => 7,
        "tám" => 8,
        "chín" => 9,
        _ => return None,
    })
}

pub fn scale(word: &str) -> Option<i64> {
    Some(match word {
        "nghìn" | "ngàn" => 1_000,
        "triệu" => 1_000_000,
        "tỷ" | "tỉ" => 1_000_000_000,
        _ => return None,
    })
}

/// Words that give a number its structure, as opposed to reading digits one by one.
pub fn is_structure(word: &str) -> bool {
    matches!(word, "mười" | "mươi" | "trăm" | "chục") || scale(word).is_some()
}

pub fn is_number_word(word: &str) -> bool {
    word == "rưỡi" || digit(word).is_some() || is_structure(word)
}
