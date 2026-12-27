//! Dc-Notepad — text encoding and line-ending conversion.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::i18n::Lang;
use encoding_rs::{Encoding, BIG5, EUC_KR, GB18030, GBK, SHIFT_JIS, WINDOWS_1252};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LineEnding {
    Crlf,
    Lf,
    Cr,
}

impl LineEnding {
    pub fn as_str(self) -> &'static str {
        match self {
            LineEnding::Crlf => "\r\n",
            LineEnding::Lf => "\n",
            LineEnding::Cr => "\r",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            LineEnding::Crlf => "CRLF",
            LineEnding::Lf => "LF",
            LineEnding::Cr => "CR",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (LineEnding::Crlf, Lang::Zh) => "Windows (CR LF)",
            (LineEnding::Crlf, Lang::En) => "Windows (CR LF)",
            (LineEnding::Lf, Lang::Zh) => "Unix (LF)",
            (LineEnding::Lf, Lang::En) => "Unix (LF)",
            (LineEnding::Cr, Lang::Zh) => "Macintosh (CR)",
            (LineEnding::Cr, Lang::En) => "Macintosh (CR)",
        }
    }

    pub fn default_for_os() -> Self {
        if cfg!(windows) {
            LineEnding::Crlf
        } else {
            LineEnding::Lf
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextEncoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Gb18030,
    Gbk,
    Big5,
    ShiftJis,
    EucKr,
    Windows1252,
    Latin1,
}

impl TextEncoding {
    pub const ALL: [TextEncoding; 11] = [
        TextEncoding::Utf8,
        TextEncoding::Utf8Bom,
        TextEncoding::Utf16Le,
        TextEncoding::Utf16Be,
        TextEncoding::Gb18030,
        TextEncoding::Gbk,
        TextEncoding::Big5,
        TextEncoding::ShiftJis,
        TextEncoding::EucKr,
        TextEncoding::Windows1252,
        TextEncoding::Latin1,
    ];

    /// Short technical name shown in the status bar.
    pub fn short(self) -> &'static str {
        match self {
            TextEncoding::Utf8 => "UTF-8",
            TextEncoding::Utf8Bom => "UTF-8-BOM",
            TextEncoding::Utf16Le => "UTF-16 LE",
            TextEncoding::Utf16Be => "UTF-16 BE",
            TextEncoding::Gb18030 => "GB18030",
            TextEncoding::Gbk => "GBK",
            TextEncoding::Big5 => "Big5",
            TextEncoding::ShiftJis => "Shift-JIS",
            TextEncoding::EucKr => "EUC-KR",
            TextEncoding::Windows1252 => "Windows-1252",
            TextEncoding::Latin1 => "ISO-8859-1",
        }
    }

    /// Menu label, mirroring Notepad++ wording.
    pub fn menu_label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (TextEncoding::Utf8, Lang::Zh) => "UTF-8",
            (TextEncoding::Utf8, Lang::En) => "UTF-8",
            (TextEncoding::Utf8Bom, Lang::Zh) => "UTF-8-BOM",
            (TextEncoding::Utf8Bom, Lang::En) => "UTF-8-BOM",
            (TextEncoding::Utf16Le, _) => "UTF-16 LE",
            (TextEncoding::Utf16Be, _) => "UTF-16 BE",
            (TextEncoding::Gb18030, Lang::Zh) => "GB18030 (简体中文)",
            (TextEncoding::Gb18030, Lang::En) => "GB18030 (Simplified Chinese)",
            (TextEncoding::Gbk, Lang::Zh) => "GBK (简体中文)",
            (TextEncoding::Gbk, Lang::En) => "GBK (Simplified Chinese)",
            (TextEncoding::Big5, Lang::Zh) => "Big5 (繁体中文)",
            (TextEncoding::Big5, Lang::En) => "Big5 (Traditional Chinese)",
            (TextEncoding::ShiftJis, Lang::Zh) => "Shift-JIS (日文)",
            (TextEncoding::ShiftJis, Lang::En) => "Shift-JIS (Japanese)",
            (TextEncoding::EucKr, Lang::Zh) => "EUC-KR (韩文)",
            (TextEncoding::EucKr, Lang::En) => "EUC-KR (Korean)",
            (TextEncoding::Windows1252, _) => "Windows-1252",
            (TextEncoding::Latin1, _) => "ISO-8859-1",
        }
    }

    fn encoding_rs(self) -> Option<&'static Encoding> {
        match self {
            TextEncoding::Gb18030 => Some(GB18030),
            TextEncoding::Gbk => Some(GBK),
            TextEncoding::Big5 => Some(BIG5),
            TextEncoding::ShiftJis => Some(SHIFT_JIS),
            TextEncoding::EucKr => Some(EUC_KR),
            TextEncoding::Windows1252 => Some(WINDOWS_1252),
            _ => None,
        }
    }

    pub fn detect(bytes: &[u8]) -> Self {
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return TextEncoding::Utf8Bom;
        }
        if bytes.starts_with(&[0xFF, 0xFE]) {
            return TextEncoding::Utf16Le;
        }
        if bytes.starts_with(&[0xFE, 0xFF]) {
            return TextEncoding::Utf16Be;
        }
        if std::str::from_utf8(bytes).is_ok() {
            return TextEncoding::Utf8;
        }
        let mut detector = chardetng::EncodingDetector::new();
        detector.feed(bytes, true);
        let guessed = detector.guess(None, true);
        if guessed == GBK || guessed == GB18030 {
            TextEncoding::Gbk
        } else if guessed == BIG5 {
            TextEncoding::Big5
        } else if guessed == SHIFT_JIS {
            TextEncoding::ShiftJis
        } else if guessed == EUC_KR {
            TextEncoding::EucKr
        } else if guessed == WINDOWS_1252 {
            // Short GBK files are sometimes guessed as windows-1252. If a
            // sizeable part of the bytes are high bytes, prefer GBK.
            let high = bytes.iter().filter(|b| **b >= 0x80).count();
            let (_, had_errors) = GBK.decode_without_bom_handling(bytes);
            if high * 4 >= bytes.len() && !had_errors {
                TextEncoding::Gb18030
            } else {
                TextEncoding::Windows1252
            }
        } else {
            TextEncoding::Gb18030
        }
    }

    pub fn decode(bytes: &[u8]) -> (String, TextEncoding) {
        let enc = TextEncoding::detect(bytes);
        let raw = match enc {
            TextEncoding::Utf8Bom => String::from_utf8_lossy(&bytes[3..]).into_owned(),
            TextEncoding::Utf16Le | TextEncoding::Utf16Be => decode_utf16(&bytes[2..], enc == TextEncoding::Utf16Le),
            TextEncoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
            TextEncoding::Latin1 => bytes.iter().map(|b| *b as char).collect(),
            _ => {
                let encoding = enc.encoding_rs().unwrap_or(GB18030);
                let (text, _) = encoding.decode_without_bom_handling(bytes);
                text.into_owned()
            }
        };
        (raw, enc)
    }

    pub fn encode(self, text: &str) -> (Vec<u8>, bool) {
        match self {
            TextEncoding::Utf8 => (text.as_bytes().to_vec(), false),
            TextEncoding::Utf8Bom => {
                let mut out = vec![0xEF, 0xBB, 0xBF];
                out.extend_from_slice(text.as_bytes());
                (out, false)
            }
            TextEncoding::Utf16Le => {
                let mut out = vec![0xFF, 0xFE];
                for unit in text.encode_utf16() {
                    out.extend_from_slice(&unit.to_le_bytes());
                }
                (out, false)
            }
            TextEncoding::Utf16Be => {
                let mut out = vec![0xFE, 0xFF];
                for unit in text.encode_utf16() {
                    out.extend_from_slice(&unit.to_be_bytes());
                }
                (out, false)
            }
            TextEncoding::Latin1 => {
                let mut had_errors = false;
                let out = text
                    .chars()
                    .map(|c| {
                        let code = c as u32;
                        if code <= 0xFF {
                            code as u8
                        } else {
                            had_errors = true;
                            b'?'
                        }
                    })
                    .collect();
                (out, had_errors)
            }
            _ => {
                let encoding = self.encoding_rs().unwrap_or(GB18030);
                let (cow, _, had_errors) = encoding.encode(text);
                (cow.into_owned(), had_errors)
            }
        }
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| {
            if little_endian {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

/// Detect the dominant line ending of already-decoded text.
pub fn detect_line_ending(text: &str) -> Option<LineEnding> {
    let bytes = text.as_bytes();
    let mut crlf = 0usize;
    let mut lf = 0usize;
    let mut cr = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                    crlf += 1;
                    i += 2;
                    continue;
                }
                cr += 1;
            }
            b'\n' => lf += 1,
            _ => {}
        }
        i += 1;
    }
    match (crlf, lf, cr) {
        (0, 0, 0) => None,
        (a, b, c) => {
            if a >= b && a >= c {
                Some(LineEnding::Crlf)
            } else if b >= c {
                Some(LineEnding::Lf)
            } else {
                Some(LineEnding::Cr)
            }
        }
    }
}

/// Normalize all line endings to `\n` for the in-memory editor buffer.
pub fn normalize_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// Apply the chosen line ending to the in-memory `\n` buffer.
pub fn apply_line_ending(text: &str, eol: LineEnding) -> String {
    match eol {
        LineEnding::Lf => text.to_string(),
        LineEnding::Crlf => text.replace('\n', "\r\n"),
        LineEnding::Cr => text.replace('\n', "\r"),
    }
}
