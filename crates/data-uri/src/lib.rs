#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Data URI parsing and building.
//!
//! A small port of the `data_uri` Ruby gem: parse
//! `data:[<mediatype>][;param=value...][;base64],<data>` strings into their
//! media type, parameters and decoded bytes, and build canonical data URIs
//! again.
//!
//! ```
//! use data_uri::DataUri;
//!
//! let uri = DataUri::parse("data:text/plain;charset=utf-8,Hello%20World").unwrap();
//! assert_eq!(uri.media_type(), "text/plain");
//! assert_eq!(uri.charset(), Some("utf-8"));
//! assert_eq!(uri.text().as_deref(), Some("Hello World"));
//! assert_eq!(uri.to_uri(), "data:text/plain;charset=utf-8,Hello%20World");
//!
//! let png = DataUri::parse("data:image/png;base64,iVBORw0KGgo=").unwrap();
//! assert!(png.is_base64());
//! assert_eq!(png.data(), &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
//! ```
//!
//! # Behaviour
//!
//! - The `data:` scheme is matched case-insensitively. A missing prefix is
//!   [`DataUriError::MissingPrefix`]; a header without a comma is
//!   [`DataUriError::MissingComma`].
//! - The header before the separator comma is split on `;` outside
//!   double-quoted values; the separator comma itself is also the first comma
//!   outside quotes. The first segment is the media type (`""` becomes
//!   `text/plain`, otherwise it must be `type/subtype` with token characters
//!   and is lowercased). Later segments are `base64` (case-insensitive), or
//!   `key=value` parameters with trimmed, lowercased keys. `charset` is stored
//!   separately and lowercased; other parameters keep their order (duplicates
//!   are kept). Quoted values are unquoted.
//! - Base64 data ignores ASCII whitespace and accepts missing or partial
//!   padding. Excess, misplaced or otherwise malformed padding returns
//!   [`DataUriError::InvalidBase64`].
//!   Non-base64 data is percent-decoded (`%XX`); any other byte is kept.
//! - [`DataUri::to_uri`] emits `data:<type>[;charset=..][;params][;base64],`
//!   followed by standard padded base64, or by bytes percent-encoded except
//!   for ASCII alphanumerics and `-_.~`. Parsing the output yields an equal
//!   `DataUri`.
//! - [`DataUri::charset`] returns only an explicitly present charset
//!   parameter (no implicit `us-ascii` default is reported).
//!
//! # Limits
//!
//! - There is no size limit on input; callers handling untrusted data should
//!   cap input length before parsing.
//! - Parameter values that need quoting (empty, containing `;`, `,`, `"`, or
//!   leading/trailing whitespace) are emitted inside double quotes so they
//!   round-trip.

use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use base64::Engine;
use thiserror::Error;

/// Errors returned when parsing or building a data URI.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DataUriError {
    /// The input does not start with `data:`.
    #[error("data URI is missing the `data:` prefix")]
    MissingPrefix,
    /// The header is not followed by a comma.
    #[error("data URI is missing the `,` separator")]
    MissingComma,
    /// The media type or a parameter is malformed.
    #[error("invalid data URI header: {0}")]
    InvalidHeader(String),
    /// The base64 payload could not be decoded.
    #[error("invalid base64 data")]
    InvalidBase64,
    /// A percent escape was truncated or contained non-hex characters.
    #[error("invalid percent escape")]
    InvalidPercentEscape,
}

/// A parsed or built data URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataUri {
    media_type: String,
    charset: Option<String>,
    parameters: Vec<(String, String)>,
    is_base64: bool,
    data: Vec<u8>,
}

impl DataUri {
    /// Parse a `data:` URI.
    pub fn parse(input: &str) -> Result<DataUri, DataUriError> {
        let Some(rest) = strip_scheme(input) else {
            return Err(DataUriError::MissingPrefix);
        };
        let comma = find_data_comma(rest).ok_or(DataUriError::MissingComma)?;
        let header = &rest[..comma];
        let raw_data = &rest[comma + 1..];

        let mut segments = split_header_segments(header).into_iter();
        let media_type = parse_media_type(segments.next().unwrap_or(""))?;

        let mut charset: Option<String> = None;
        let mut parameters: Vec<(String, String)> = Vec::new();
        let mut is_base64 = false;

        for segment in segments {
            let segment = segment.trim();
            if segment.is_empty() {
                continue;
            }
            if segment.eq_ignore_ascii_case("base64") {
                is_base64 = true;
                continue;
            }

            let Some((raw_key, raw_value)) = segment.split_once('=') else {
                return Err(DataUriError::InvalidHeader(format!(
                    "parameter `{segment}` is neither `base64` nor `key=value`"
                )));
            };

            let key = raw_key.trim().to_ascii_lowercase();
            if key.is_empty() || !key.bytes().all(is_token_byte) {
                return Err(DataUriError::InvalidHeader(format!(
                    "invalid parameter name `{}`",
                    raw_key.trim()
                )));
            }

            let value = unquote(raw_value.trim());
            if key == "charset" {
                if value.is_empty() {
                    return Err(DataUriError::InvalidHeader(
                        "empty charset parameter".to_string(),
                    ));
                }
                charset = Some(value.to_ascii_lowercase());
            } else {
                parameters.push((key, value));
            }
        }

        let data = if is_base64 {
            decode_base64(raw_data)?
        } else {
            percent_decode(raw_data)?
        };

        Ok(DataUri {
            media_type,
            charset,
            parameters,
            is_base64,
            data,
        })
    }

    /// Build a base64 data URI from raw bytes.
    ///
    /// `media_type` must be a plain `type/subtype` without parameters.
    pub fn from_bytes(media_type: &str, bytes: &[u8]) -> Result<DataUri, DataUriError> {
        if media_type.contains(';') {
            return Err(DataUriError::InvalidHeader(format!(
                "media type must not contain parameters: `{media_type}`"
            )));
        }
        let media_type = parse_media_type(media_type)?;
        Ok(DataUri {
            media_type,
            charset: None,
            parameters: Vec::new(),
            is_base64: true,
            data: bytes.to_vec(),
        })
    }

    /// Build a base64 data URI from UTF-8 text.
    ///
    /// This is the base64 form (not percent-encoded); documented for
    /// simplicity and because it preserves any text unchanged.
    pub fn from_text(media_type: &str, text: &str) -> Result<DataUri, DataUriError> {
        Self::from_bytes(media_type, text.as_bytes())
    }

    /// The lowercase media type (`type/subtype`). Defaults to `text/plain`.
    #[must_use]
    pub fn media_type(&self) -> &str {
        &self.media_type
    }

    /// The explicit `charset` parameter, lowercased, when present.
    #[must_use]
    pub fn charset(&self) -> Option<&str> {
        self.charset.as_deref()
    }

    /// Non-charset parameters in header order.
    #[must_use]
    pub fn parameters(&self) -> &[(String, String)] {
        &self.parameters
    }

    /// Whether the payload was declared `;base64`.
    #[must_use]
    pub fn is_base64(&self) -> bool {
        self.is_base64
    }

    /// The decoded payload bytes.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Number of decoded payload bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether the decoded payload is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The payload decoded as UTF-8, replacing invalid sequences.
    #[must_use]
    pub fn text(&self) -> Option<String> {
        Some(String::from_utf8_lossy(&self.data).into_owned())
    }

    /// Render the canonical data URI.
    ///
    /// Emits `data:<type>[;charset=..][;params][;base64],<payload>`. Base64
    /// payloads use standard padded base64. Other payloads percent-encode
    /// every byte except ASCII alphanumerics and `-_.~`.
    #[must_use]
    pub fn to_uri(&self) -> String {
        let mut out = String::from("data:");
        out.push_str(&self.media_type);

        if let Some(charset) = &self.charset {
            out.push_str(";charset=");
            out.push_str(&quote_parameter_value(charset));
        }

        for (key, value) in &self.parameters {
            out.push(';');
            out.push_str(key);
            out.push('=');
            out.push_str(&quote_parameter_value(value));
        }

        if self.is_base64 {
            out.push_str(";base64,");
            out.push_str(&STANDARD.encode(&self.data));
        } else {
            out.push(',');
            out.push_str(&percent_encode(&self.data));
        }

        out
    }
}

impl std::fmt::Display for DataUri {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.to_uri())
    }
}

/// Find the comma that separates the header from the payload, ignoring
/// commas that appear inside double-quoted parameter values.
fn find_data_comma(input: &str) -> Option<usize> {
    let mut in_quotes = false;
    let mut escaped = false;
    for (index, ch) in input.char_indices() {
        if in_quotes {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quotes = false;
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            return Some(index);
        }
    }
    None
}

/// Split the header on semicolons that are outside double-quoted values.
fn split_header_segments(header: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    let mut escaped = false;

    for (index, ch) in header.char_indices() {
        if in_quotes {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quotes = false;
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ';' {
            segments.push(&header[start..index]);
            start = index + 1;
        }
    }

    segments.push(&header[start..]);
    segments
}

fn strip_scheme(input: &str) -> Option<&str> {
    let prefix = input.get(..5)?;
    if prefix.eq_ignore_ascii_case("data:") {
        Some(&input[5..])
    } else {
        None
    }
}

fn parse_media_type(raw: &str) -> Result<String, DataUriError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("text/plain".to_string());
    }

    let mut parts = trimmed.split('/');
    let type_part = parts.next().unwrap_or("");
    let subtype_part = parts.next().unwrap_or("");

    let valid = parts.next().is_none()
        && !type_part.is_empty()
        && !subtype_part.is_empty()
        && type_part.bytes().all(is_token_byte)
        && subtype_part.bytes().all(is_token_byte);

    if !valid {
        return Err(DataUriError::InvalidHeader(format!(
            "invalid media type `{trimmed}`"
        )));
    }

    Ok(format!(
        "{}/{}",
        type_part.to_ascii_lowercase(),
        subtype_part.to_ascii_lowercase()
    ))
}

fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn unquote(raw: &str) -> String {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"' {
        let inner = &raw[1..raw.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                } else {
                    out.push('\\');
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        raw.to_string()
    }
}

fn quote_parameter_value(value: &str) -> String {
    let needs_quotes = value.is_empty()
        || value.contains(';')
        || value.contains(',')
        || value.contains('"')
        || value.starts_with(char::is_whitespace)
        || value.ends_with(char::is_whitespace);

    if !needs_quotes {
        return value.to_string();
    }

    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

fn decode_base64(raw: &str) -> Result<Vec<u8>, DataUriError> {
    let cleaned: Vec<u8> = raw
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();

    if let Ok(bytes) = STANDARD.decode(&cleaned) {
        return Ok(bytes);
    }

    let padding = cleaned
        .iter()
        .rev()
        .take_while(|&&byte| byte == b'=')
        .count();
    if padding > 2 {
        return Err(DataUriError::InvalidBase64);
    }
    let unpadded = &cleaned[..cleaned.len() - padding];
    if unpadded.contains(&b'=') || unpadded.len() % 4 == 1 {
        return Err(DataUriError::InvalidBase64);
    }
    let expected_padding = (4 - (unpadded.len() % 4)) % 4;
    if padding > expected_padding {
        return Err(DataUriError::InvalidBase64);
    }

    STANDARD_NO_PAD
        .decode(unpadded)
        .map_err(|_| DataUriError::InvalidBase64)
}

fn percent_decode(input: &str) -> Result<Vec<u8>, DataUriError> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(DataUriError::InvalidPercentEscape);
            }
            let high = hex_value(bytes[index + 1]).ok_or(DataUriError::InvalidPercentEscape)?;
            let low = hex_value(bytes[index + 2]).ok_or(DataUriError::InvalidPercentEscape)?;
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }

    Ok(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(bytes.len());

    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }

    out
}
