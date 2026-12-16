//! Mailbox parsing for address headers.

use std::fmt;

use crate::encoding::decode_encoded_words;

/// A single mailbox: optional display name plus the bare address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// Optional decoded display name, without surrounding quotes.
    pub name: Option<String>,
    /// Bare mailbox address without angle brackets.
    pub address: String,
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.name.as_deref() {
            Some(name) if !name.is_empty() => write!(f, "{name} <{}>", self.address),
            _ => f.write_str(&self.address),
        }
    }
}

/// Parse an address list (From, To, Cc, Bcc, Reply-To) into mailboxes.
///
/// Supports bare addresses, `Name <addr>`, quoted display names with escapes
/// and commas, `(comments)` (stripped), RFC 2047 encoded display names, and
/// best-effort group syntax (`Group: a@x, b@x;` — the group label is dropped
/// and the members are kept).
pub fn parse_addresses(input: &str) -> Vec<Address> {
    let stripped = strip_comments(input);
    split_entries(&stripped)
        .iter()
        .filter_map(|entry| parse_mailbox(entry))
        .collect()
}

/// If `s` starts with something shaped like `=?charset?enc?text?=`, return its
/// byte length so scanners can skip over it.
fn encoded_word_len(s: &str) -> Option<usize> {
    let rest = s.strip_prefix("=?")?;
    let q1 = rest.find('?')?;
    let after = rest.get(q1 + 1..)?;
    let mut chars = after.chars();
    let encoding = chars.next()?;
    if !matches!(encoding, 'B' | 'b' | 'Q' | 'q') {
        return None;
    }
    if chars.next()? != '?' {
        return None;
    }
    let tail = &after[2..];
    let end = tail.find("?=")?;
    Some(2 + q1 + 3 + end + 2)
}

/// Remove `(comments)` outside quoted strings and angle brackets, replacing
/// each with a single space. Quoted strings, angle-bracket content and
/// encoded words are preserved.
fn strip_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut idx = 0;
    let mut in_quote = false;
    let mut angle_depth = 0usize;
    while idx < input.len() {
        let rest = &input[idx..];
        if !in_quote {
            if let Some(len) = encoded_word_len(rest) {
                out.push_str(&rest[..len]);
                idx += len;
                continue;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if in_quote {
            out.push(ch);
            idx += ch.len_utf8();
            if ch == '\\' {
                if let Some(next) = input[idx..].chars().next() {
                    out.push(next);
                    idx += next.len_utf8();
                }
            } else if ch == '"' {
                in_quote = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_quote = true;
                out.push(ch);
                idx += 1;
            }
            '<' => {
                angle_depth += 1;
                out.push(ch);
                idx += 1;
            }
            '>' => {
                angle_depth = angle_depth.saturating_sub(1);
                out.push(ch);
                idx += 1;
            }
            '(' if angle_depth == 0 => {
                idx += 1;
                let mut depth = 1usize;
                while idx < input.len() && depth > 0 {
                    let Some(inner) = input[idx..].chars().next() else {
                        break;
                    };
                    idx += inner.len_utf8();
                    match inner {
                        '\\' => {
                            if let Some(next) = input[idx..].chars().next() {
                                idx += next.len_utf8();
                            }
                        }
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                }
                out.push(' ');
            }
            _ => {
                out.push(ch);
                idx += ch.len_utf8();
            }
        }
    }
    out
}

/// Split an address list at top-level commas and semicolons, respecting
/// quotes, angle brackets and encoded words. A top-level colon starts a group
/// and drops the label collected so far.
fn split_entries(input: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut current = String::new();
    let mut idx = 0;
    let mut in_quote = false;
    let mut angle_depth = 0usize;
    while idx < input.len() {
        let rest = &input[idx..];
        if !in_quote {
            if let Some(len) = encoded_word_len(rest) {
                current.push_str(&rest[..len]);
                idx += len;
                continue;
            }
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if in_quote {
            current.push(ch);
            idx += ch.len_utf8();
            if ch == '\\' {
                if let Some(next) = input[idx..].chars().next() {
                    current.push(next);
                    idx += next.len_utf8();
                }
            } else if ch == '"' {
                in_quote = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_quote = true;
                current.push(ch);
                idx += 1;
            }
            '<' => {
                angle_depth += 1;
                current.push(ch);
                idx += 1;
            }
            '>' => {
                angle_depth = angle_depth.saturating_sub(1);
                current.push(ch);
                idx += 1;
            }
            ':' if angle_depth == 0 => {
                // Group syntax: "Team: a@x, b@x;" — drop the group label.
                current.clear();
                idx += 1;
            }
            ',' | ';' if angle_depth == 0 => {
                let trimmed = current.trim();
                if !trimmed.is_empty() {
                    entries.push(trimmed.to_string());
                }
                current.clear();
                idx += 1;
            }
            _ => {
                current.push(ch);
                idx += ch.len_utf8();
            }
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        entries.push(trimmed.to_string());
    }
    entries
}

fn parse_mailbox(entry: &str) -> Option<Address> {
    let (name, address) = match find_unquoted(entry, '<') {
        Some(lt) => {
            let name_raw = &entry[..lt];
            let after = &entry[lt + 1..];
            let address_raw = match find_unquoted(after, '>') {
                Some(gt) => &after[..gt],
                None => after,
            };
            (parse_display_name(name_raw), address_raw.trim().to_string())
        }
        None => (None, entry.trim().to_string()),
    };
    if address.is_empty() {
        return None;
    }
    Some(Address { name, address })
}

fn find_unquoted(s: &str, target: char) -> Option<usize> {
    let mut idx = 0;
    let mut in_quote = false;
    while idx < s.len() {
        let rest = &s[idx..];
        if !in_quote {
            if let Some(len) = encoded_word_len(rest) {
                idx += len;
                continue;
            }
        }
        let ch = rest.chars().next()?;
        if in_quote {
            idx += ch.len_utf8();
            if ch == '\\' {
                if let Some(next) = s[idx..].chars().next() {
                    idx += next.len_utf8();
                }
            } else if ch == '"' {
                in_quote = false;
            }
            continue;
        }
        if ch == '"' {
            in_quote = true;
            idx += 1;
        } else if ch == target {
            return Some(idx);
        } else {
            idx += ch.len_utf8();
        }
    }
    None
}

fn parse_display_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let decoded = if trimmed.starts_with('"') {
        decode_encoded_words(&read_quoted(trimmed))
    } else {
        let collapsed = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
        decode_encoded_words(&collapsed)
    };
    let name = decoded.trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Read a quoted string starting at the opening quote, unescaping `\x` pairs.
fn read_quoted(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s[1..].chars();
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
