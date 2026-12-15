//! Unfolded header storage with case-insensitive lookups.

use crate::encoding::decode_encoded_words;
use crate::MailError;

/// Raw, unfolded header values in their original order.
///
/// Lookups are case-insensitive; the original header name case is preserved
/// for [`Headers::iter`].
#[derive(Debug, Clone, Default)]
pub struct Headers {
    entries: Vec<(String, String)>,
}

impl Headers {
    /// Parse the header block (without the blank separator line). Folded
    /// lines are joined with a single space.
    pub(crate) fn parse_block(block: &str) -> Result<Headers, MailError> {
        let mut entries: Vec<(String, String)> = Vec::new();
        for raw_line in block.split('\n') {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if line.is_empty() {
                continue;
            }
            if line.starts_with(' ') || line.starts_with('\t') {
                let Some((_, value)) = entries.last_mut() else {
                    return Err(MailError::MalformedHeader(line.trim().to_string()));
                };
                let continuation = line.trim_start_matches([' ', '\t']).trim_end();
                if !continuation.is_empty() {
                    if !value.is_empty() {
                        value.push(' ');
                    }
                    value.push_str(continuation);
                }
                continue;
            }
            let Some(colon) = line.find(':') else {
                return Err(MailError::MalformedHeader(line.trim().to_string()));
            };
            let name = line[..colon].trim();
            if name.is_empty() || name.bytes().any(|byte| byte.is_ascii_whitespace()) {
                return Err(MailError::MalformedHeader(line.trim().to_string()));
            }
            let value = line[colon + 1..].trim().to_string();
            entries.push((name.to_string(), value));
        }
        Ok(Headers { entries })
    }

    /// First value for `name`, case-insensitive.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// All values for `name`, in header order.
    pub fn all(&self, name: &str) -> Vec<&str> {
        self.entries
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .collect()
    }

    /// Iterate over `(name, value)` pairs in original order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
    }

    /// Number of header fields.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when there are no header fields.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Decoded (RFC 2047) first value for `name`.
    pub(crate) fn decoded(&self, name: &str) -> Option<String> {
        self.get(name).map(decode_encoded_words)
    }
}
