//! MIME tree parsing: header/body splitting, content-type parameters,
//! multipart boundary splitting and leaf parts.

use crate::encoding;
use crate::{decode_encoded_words, Headers, MailError};

/// A leaf body part with its headers and decoding helpers.
#[derive(Debug, Clone)]
pub struct Part {
    /// Parsed headers for this leaf part.
    pub headers: Headers,
    /// Lowercase media type, defaulting to `text/plain` when absent or invalid.
    pub content_type: String,
    /// Lowercase charset parameter, when the part specifies one.
    pub charset: Option<String>,
    /// Raw `Content-Transfer-Encoding` value, when present.
    pub content_transfer_encoding: Option<String>,
    /// Raw `Content-Disposition` value, when present.
    pub content_disposition: Option<String>,
    /// Decoded attachment filename from disposition or the Content-Type `name` parameter.
    pub filename: Option<String>,
    /// Raw `Content-ID` value, when present.
    pub content_id: Option<String>,
    /// Raw body bytes of this leaf part, before transfer decoding.
    pub body: Vec<u8>,
}

impl Part {
    /// Apply the part's `Content-Transfer-Encoding` to its raw body.
    pub fn decoded_body(&self) -> Result<Vec<u8>, MailError> {
        let encoding = self
            .content_transfer_encoding
            .as_deref()
            .map(|value| value.trim().to_ascii_lowercase());
        match encoding.as_deref() {
            Some("base64") => {
                encoding::decode_base64_bytes(&self.body).map_err(MailError::InvalidBase64)
            }
            Some("quoted-printable") => Ok(encoding::decode_quoted_printable(&self.body)),
            _ => Ok(self.body.clone()),
        }
    }

    /// Decode the body with its transfer encoding and charset. Returns `None`
    /// when the transfer encoding is invalid (for example bad base64).
    pub fn text(&self) -> Option<String> {
        let bytes = self.decoded_body().ok()?;
        Some(encoding::decode_charset(&bytes, self.charset.as_deref()))
    }
}

/// Split raw message bytes at the first blank line. Accepts CRLF and bare LF.
/// Without a blank line, the whole input is headers and the body is empty.
pub(crate) fn split_headers_body(raw: &[u8]) -> (&[u8], &[u8]) {
    let mut line_start = 0usize;
    loop {
        if line_start >= raw.len() {
            return (raw, &[]);
        }
        match raw[line_start..].iter().position(|&byte| byte == b'\n') {
            Some(rel) => {
                let nl = line_start + rel;
                let mut line = &raw[line_start..nl];
                if line.last() == Some(&b'\r') {
                    line = &line[..line.len() - 1];
                }
                if line.is_empty() {
                    let header_block = strip_trailing_newline(&raw[..line_start]);
                    return (header_block, &raw[nl + 1..]);
                }
                line_start = nl + 1;
            }
            None => {
                let mut line = &raw[line_start..];
                if line.last() == Some(&b'\r') {
                    line = &line[..line.len() - 1];
                }
                if line.is_empty() {
                    let header_block = strip_trailing_newline(&raw[..line_start]);
                    return (header_block, &[]);
                }
                return (raw, &[]);
            }
        }
    }
}

fn strip_trailing_newline(bytes: &[u8]) -> &[u8] {
    if bytes.ends_with(b"\r\n") {
        &bytes[..bytes.len() - 2]
    } else if bytes.ends_with(b"\n") {
        &bytes[..bytes.len() - 1]
    } else {
        bytes
    }
}

/// Recursively flatten a part into leaf parts. Multipart containers are split
/// on their boundary; everything else becomes one leaf.
pub(crate) fn parse_part(headers: Headers, body: Vec<u8>) -> Result<Vec<Part>, MailError> {
    let (content_type, params) = match headers.get("Content-Type") {
        Some(value) => parse_content_type(value),
        None => ("text/plain".to_string(), Vec::new()),
    };

    if content_type.starts_with("multipart/") {
        let boundary = params
            .iter()
            .find(|(key, _)| key == "boundary")
            .map(|(_, value)| value.as_str());
        let Some(boundary) = boundary.filter(|value| !value.is_empty()) else {
            return Err(MailError::MissingBoundary);
        };
        let chunks = split_multipart(&body, boundary)?;
        let mut leaves = Vec::new();
        for chunk in chunks {
            let (header_block, child_body) = split_headers_body(&chunk);
            let header_text = String::from_utf8_lossy(header_block);
            let child_headers = Headers::parse_block(&header_text)?;
            let mut child_leaves = parse_part(child_headers, child_body.to_vec())?;
            leaves.append(&mut child_leaves);
        }
        return Ok(leaves);
    }

    let charset = params
        .iter()
        .find(|(key, _)| key == "charset")
        .map(|(_, value)| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            if content_type.starts_with("text/") {
                Some("us-ascii".to_string())
            } else {
                None
            }
        });

    let content_transfer_encoding = headers
        .get("Content-Transfer-Encoding")
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty());

    let (content_disposition, disposition_params) = match headers.get("Content-Disposition") {
        Some(value) => parse_disposition(value),
        None => (None, Vec::new()),
    };

    let filename_raw = disposition_params
        .iter()
        .find(|(key, _)| key == "filename")
        .map(|(_, value)| value.clone())
        .or_else(|| {
            params
                .iter()
                .find(|(key, _)| key == "name")
                .map(|(_, value)| value.clone())
        });
    let filename = filename_raw
        .map(|value| decode_encoded_words(value.trim()))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let content_id = headers
        .get("Content-ID")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    Ok(vec![Part {
        headers,
        content_type,
        charset,
        content_transfer_encoding,
        content_disposition,
        filename,
        content_id,
        body,
    }])
}

/// Split `value` on `;` outside quoted strings.
fn split_semicolons(value: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quote {
            current.push(ch);
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            } else if ch == '"' {
                in_quote = false;
            }
        } else if ch == '"' {
            in_quote = true;
            current.push(ch);
        } else if ch == ';' {
            segments.push(current.clone());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    segments.push(current);
    segments
}

fn parse_param_value(raw: &str) -> String {
    let raw = raw.trim();
    let Some(rest) = raw.strip_prefix('"') else {
        return raw.to_string();
    };
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            '"' => break,
            _ => out.push(ch),
        }
    }
    out
}

fn parse_params(segments: &[String]) -> Vec<(String, String)> {
    let mut params = Vec::new();
    for segment in segments.iter().skip(1) {
        let segment = segment.trim();
        if segment.is_empty() {
            continue;
        }
        let Some(eq) = segment.find('=') else {
            continue;
        };
        let key = segment[..eq].trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        let value = parse_param_value(&segment[eq + 1..]);
        params.push((key, value));
    }
    params
}

fn normalize_media_type(main: &str) -> Option<String> {
    let trimmed = main.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (type_part, subtype_part) = trimmed.split_once('/')?;
    let type_part = type_part.trim().to_ascii_lowercase();
    let subtype_part = subtype_part.trim().to_ascii_lowercase();
    if type_part.is_empty()
        || subtype_part.is_empty()
        || type_part.contains('/')
        || subtype_part.contains('/')
        || type_part
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
        || subtype_part
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return None;
    }
    Some(format!("{type_part}/{subtype_part}"))
}

/// Parse a Content-Type value into a normalized `type/subtype` (falling back
/// to `text/plain` when the header is invalid) and its lowercase-keyed params.
fn parse_content_type(value: &str) -> (String, Vec<(String, String)>) {
    let segments = split_semicolons(value);
    let media_type = segments
        .first()
        .and_then(|main| normalize_media_type(main))
        .unwrap_or_else(|| "text/plain".to_string());
    let params = parse_params(&segments);
    (media_type, params)
}

/// Parse a Content-Disposition value into its lowercase disposition type and
/// lowercase-keyed params.
fn parse_disposition(value: &str) -> (Option<String>, Vec<(String, String)>) {
    let segments = split_semicolons(value);
    let disposition = segments
        .first()
        .map(|main| main.trim().to_ascii_lowercase())
        .filter(|main| !main.is_empty());
    let params = parse_params(&segments);
    (disposition, params)
}

/// Split a multipart body into its raw part chunks. Requires a closing
/// `--boundary--` line; preamble and epilogue are ignored.
fn split_multipart(body: &[u8], boundary: &str) -> Result<Vec<Vec<u8>>, MailError> {
    let delimiter = format!("--{boundary}");
    let delimiter = delimiter.as_bytes();
    let mut parts: Vec<Vec<u8>> = Vec::new();
    let mut current_start: Option<usize> = None;
    let mut closed = false;
    let mut pos = 0usize;

    while pos < body.len() {
        let (line_end, next_pos) = match body[pos..].iter().position(|&byte| byte == b'\n') {
            Some(rel) => (pos + rel, pos + rel + 1),
            None => (body.len(), body.len()),
        };
        let mut line = &body[pos..line_end];
        if line.last() == Some(&b'\r') {
            line = &line[..line.len() - 1];
        }

        let mut is_open = false;
        let mut is_close = false;
        if let Some(rest) = line.strip_prefix(delimiter) {
            if let Some(after_close) = rest.strip_prefix(b"--") {
                if after_close.iter().all(u8::is_ascii_whitespace) {
                    is_close = true;
                }
            } else if rest.iter().all(u8::is_ascii_whitespace) {
                is_open = true;
            }
        }

        if is_open || is_close {
            if let Some(start) = current_start.take() {
                let mut end = pos;
                // The line ending right before a delimiter belongs to the
                // delimiter, not to the preceding part.
                if end >= start + 2 && &body[end - 2..end] == b"\r\n" {
                    end -= 2;
                } else if end > start && body[end - 1] == b'\n' {
                    end -= 1;
                }
                parts.push(body[start..end].to_vec());
            }
            if is_close {
                closed = true;
                break;
            }
            current_start = Some(next_pos);
        }
        pos = next_pos;
    }

    if !closed {
        return Err(MailError::InvalidMultipart(
            "missing closing boundary".to_string(),
        ));
    }
    Ok(parts)
}
