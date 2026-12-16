use crate::IcalError;

/// A parsed content line before it is interpreted as a property.
pub(crate) struct ContentLine {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub value: String,
}

/// Return the first value for `key` (case-insensitive).
pub(crate) fn param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.as_str())
}

/// Unfold physical lines into logical content lines.
///
/// Accepts CRLF or LF input. Blank/whitespace-only physical lines are skipped;
/// a line starting with a space or tab continues the previous logical line
/// with that first whitespace character removed.
pub(crate) fn unfold_lines(input: &str) -> Result<Vec<String>, IcalError> {
    let mut logical: Vec<String> = Vec::new();
    for raw in input.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            match logical.last_mut() {
                Some(previous) => previous.push_str(&line[1..]),
                None => {
                    return Err(IcalError::MalformedLine(
                        "continuation line without a previous line".to_string(),
                    ))
                }
            }
        } else {
            logical.push(line.to_string());
        }
    }
    Ok(logical)
}

/// Find the byte index of the first `needle` outside double quotes.
/// Backslash escapes inside quotes are respected.
fn find_unquoted(input: &str, needle: char) -> Option<usize> {
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && ch == needle {
            return Some(index);
        }
    }
    None
}

/// Split on a single-character separator outside quotes.
fn split_unquoted(input: &str, sep: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            current.push(ch);
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            current.push(ch);
            continue;
        }
        if !quoted && ch == sep {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    parts.push(current);
    parts
}

/// Remove surrounding quotes from a parameter value and unescape `\"` / `\\`.
fn unquote_param(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some(next) => out.push(next),
                    None => out.push('\\'),
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        trimmed.to_string()
    }
}

/// Parse one logical line as `NAME;PARAM=VALUE:value`.
pub(crate) fn parse_content_line(line: &str) -> Result<ContentLine, IcalError> {
    let colon =
        find_unquoted(line, ':').ok_or_else(|| IcalError::MalformedLine(line.to_string()))?;
    let (left, right) = (&line[..colon], &line[colon + 1..]);
    let segments = split_unquoted(left, ';');
    let name = segments[0].trim().to_ascii_uppercase();
    if name.is_empty() {
        return Err(IcalError::MalformedLine(line.to_string()));
    }
    let mut params = Vec::new();
    for segment in &segments[1..] {
        let segment = segment.trim();
        if segment.is_empty() {
            continue;
        }
        let equals = segment
            .find('=')
            .ok_or_else(|| IcalError::MalformedLine(line.to_string()))?;
        let key = segment[..equals].trim().to_ascii_uppercase();
        if key.is_empty() {
            return Err(IcalError::MalformedLine(line.to_string()));
        }
        let value = unquote_param(&segment[equals + 1..]);
        params.push((key, value));
    }
    Ok(ContentLine {
        name,
        params,
        value: right.to_string(),
    })
}

/// Unescape an iCalendar TEXT value.
pub(crate) fn unescape_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(',') => out.push(','),
                Some(';') => out.push(';'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Escape an iCalendar TEXT value.
pub(crate) fn escape_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str("\\n");
            }
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

/// Split on `sep`, ignoring separators escaped by a backslash.
/// Escape sequences are kept intact in the returned pieces.
pub(crate) fn split_unescaped(input: &str, sep: char) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            current.push(ch);
            escaped = true;
            continue;
        }
        if ch == sep {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    parts.push(current);
    parts
}

/// Replace control characters with spaces so user-supplied text cannot inject
/// a content line or embed invisible control bytes.
pub(crate) fn sanitize_single_line(input: &str) -> String {
    input
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect()
}

/// Quote a parameter value when it contains reserved characters.
pub(crate) fn quote_param(value: &str) -> String {
    let clean = sanitize_single_line(value);
    let needs_quotes = clean.is_empty()
        || clean
            .chars()
            .any(|ch| matches!(ch, ':' | ';' | ',' | '"' | ' ' | '\t'));
    if !needs_quotes {
        return clean;
    }
    let mut out = String::with_capacity(clean.len() + 2);
    out.push('"');
    for ch in clean.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

/// Render a property line `NAME;PARAM=VALUE...:raw_value`.
pub(crate) fn format_property(name: &str, params: &[(String, String)], value: &str) -> String {
    let mut line = sanitize_single_line(name);
    for (key, value) in params {
        line.push(';');
        line.push_str(&sanitize_single_line(key));
        line.push('=');
        line.push_str(&quote_param(value));
    }
    line.push(':');
    line.push_str(&sanitize_single_line(value));
    line
}

/// Fold one logical content line at 75 octets (continuation lines start with a
/// space and are also at most 75 octets). Never splits a UTF-8 character.
pub(crate) fn fold_line(line: &str) -> String {
    const LIMIT: usize = 75;
    let mut out = String::with_capacity(line.len() + 8);
    let mut used = 0usize;
    for ch in line.chars() {
        let width = ch.len_utf8();
        if used + width > LIMIT {
            out.push_str("\r\n ");
            used = 1;
        }
        out.push(ch);
        used += width;
    }
    out
}
