//! Header and body decoding: RFC 2047 encoded words, transfer encodings and
//! the charsets supported by this crate.

use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use base64::Engine as _;

/// Windows-1252 characters for bytes `0x80..=0x9F`.
const CP1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Decode standard base64, ignoring ASCII whitespace. Padded and unpadded
/// input are both accepted; anything else is an error string.
pub(crate) fn decode_base64_bytes(input: &[u8]) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input
        .iter()
        .copied()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }
    match STANDARD.decode(&cleaned) {
        Ok(bytes) => Ok(bytes),
        Err(first) => STANDARD_NO_PAD
            .decode(&cleaned)
            .map_err(|_| first.to_string()),
    }
}

/// Decode quoted-printable data. Soft line breaks (`=\r\n`, `=\n`) are
/// removed, `=XX` becomes a byte, and malformed `=` sequences stay literal.
pub(crate) fn decode_quoted_printable(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        if byte == b'=' {
            if i + 1 < input.len() && input[i + 1] == b'\n' {
                i += 2;
                continue;
            }
            if i + 2 < input.len() && input[i + 1] == b'\r' && input[i + 2] == b'\n' {
                i += 3;
                continue;
            }
            if i + 2 < input.len() {
                if let (Some(high), Some(low)) = (hex_val(input[i + 1]), hex_val(input[i + 2])) {
                    out.push((high << 4) | low);
                    i += 3;
                    continue;
                }
            }
            out.push(b'=');
            i += 1;
        } else {
            out.push(byte);
            i += 1;
        }
    }
    out
}

fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| byte as char).collect()
}

fn decode_windows_1252(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &byte in bytes {
        if (0x80..=0x9F).contains(&byte) {
            out.push(CP1252_HIGH[(byte - 0x80) as usize]);
        } else {
            out.push(byte as char);
        }
    }
    out
}

/// Decode bytes to text using the named charset. UTF-8, US-ASCII, ISO-8859-1
/// and Windows-1252 are supported; anything else decodes as lossy UTF-8. A
/// missing charset also decodes as lossy UTF-8.
pub(crate) fn decode_charset(bytes: &[u8], charset: Option<&str>) -> String {
    let name = charset
        .map(|value| value.trim().trim_matches('"').to_ascii_lowercase())
        .unwrap_or_default();
    match name.as_str() {
        "utf-8" | "utf8" => String::from_utf8_lossy(bytes).into_owned(),
        "us-ascii" | "ascii" | "ansi_x3.4-1968" => String::from_utf8_lossy(bytes).into_owned(),
        "iso-8859-1" | "iso8859-1" | "iso_8859-1" | "latin1" | "latin-1" | "l1" | "cp819" => {
            decode_latin1(bytes)
        }
        "windows-1252" | "cp1252" | "win-1252" | "win1252" | "x-cp1252" => {
            decode_windows_1252(bytes)
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// Decode RFC 2047 encoded words (`=?charset?B?...?=` and `=?charset?Q?...?=`)
/// in an unstructured header value. Adjacent encoded words separated only by
/// whitespace are joined; text between words is preserved. Malformed encoded
/// words are left as literal text.
pub fn decode_encoded_words(input: &str) -> String {
    let mut out = String::new();
    let mut pending_ws = String::new();
    let mut last_was_word = false;
    let mut idx = 0;
    while idx < input.len() {
        let rest = &input[idx..];
        if rest.starts_with("=?") {
            if let Some((consumed, decoded)) = parse_encoded_word(rest) {
                if last_was_word {
                    pending_ws.clear();
                } else {
                    out.push_str(&pending_ws);
                    pending_ws.clear();
                }
                out.push_str(&decoded);
                last_was_word = true;
                idx += consumed;
                continue;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if ch.is_whitespace() {
            pending_ws.push(ch);
        } else {
            out.push_str(&pending_ws);
            pending_ws.clear();
            out.push(ch);
            last_was_word = false;
        }
        idx += ch.len_utf8();
    }
    out.push_str(&pending_ws);
    out
}

fn parse_encoded_word(input: &str) -> Option<(usize, String)> {
    let bytes = input.as_bytes();
    if !input.starts_with("=?") {
        return None;
    }
    let q1 = 2 + input[2..].find('?')?;
    let charset_raw = &input[2..q1];
    // RFC 2231 language suffix: charset*language
    let charset = charset_raw.split('*').next().unwrap_or("");
    if charset.is_empty() {
        return None;
    }
    let encoding = *bytes.get(q1 + 1)?;
    if !matches!(encoding, b'B' | b'b' | b'Q' | b'q') {
        return None;
    }
    if *bytes.get(q1 + 2)? != b'?' {
        return None;
    }
    let text_start = q1 + 3;
    let end_rel = input[text_start..].find("?=")?;
    let text = &input[text_start..text_start + end_rel];
    let consumed = text_start + end_rel + 2;
    let raw = if matches!(encoding, b'B' | b'b') {
        let cleaned: Vec<u8> = text
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        decode_base64_bytes(&cleaned).ok()?
    } else {
        decode_q_text(text)
    };
    Some((consumed, decode_charset(&raw, Some(charset))))
}

fn decode_q_text(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'_' {
            out.push(b' ');
            i += 1;
        } else if byte == b'=' {
            if i + 2 < bytes.len() {
                if let (Some(high), Some(low)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((high << 4) | low);
                    i += 3;
                    continue;
                }
            }
            out.push(b'=');
            i += 1;
        } else {
            out.push(byte);
            i += 1;
        }
    }
    out
}
