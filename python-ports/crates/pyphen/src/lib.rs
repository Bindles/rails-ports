#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Liang hyphenation patterns and Hunspell `.dic` parsing, shaped like
//! `pyphen`.
//!
//! The crate provides a small curated English (US) hyphenation list and a
//! general Liang pattern engine that can load standard Hunspell `.dic`
//! pattern text.
//!
//! ```
//! use pyphen::Hyphenator;
//!
//! let hy = Hyphenator::english_us();
//! assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
//! assert_eq!(hy.inserted("hyphenation", "-"), "hy-phen-ation");
//! assert_eq!(
//!     hy.wrap("hyphenation", 8, "-"),
//!     Some(("hyphen-".to_string(), "ation".to_string()))
//! );
//! assert_eq!(
//!     hy.iterate("hyphenation"),
//!     vec![
//!         ("hyphen".to_string(), "ation".to_string()),
//!         ("hy".to_string(), "phenation".to_string()),
//!     ]
//! );
//! ```

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;

use thiserror::Error;

/// Errors returned by dictionary loading and language lookup.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PyphenError {
    /// The requested language is not available in the built-in dictionaries.
    #[error("unsupported language: {0}")]
    UnsupportedLanguage(String),
    /// The dictionary text is empty, malformed or has no usable patterns.
    #[error("invalid dictionary: {0}")]
    InvalidDictionary(String),
}

#[derive(Debug, Clone)]
struct Pattern {
    offset: usize,
    values: Vec<u32>,
}

#[derive(Debug, Clone)]
enum Engine {
    Curated(&'static [(&'static str, &'static [usize])]),
    Patterns {
        patterns: HashMap<Vec<char>, Pattern>,
        maxlen: usize,
    },
}

/// A hyphenator built from curated English word positions or Liang patterns.
///
/// Positions are Unicode scalar-value (character) indices between characters.
/// The original word casing is preserved by [`Hyphenator::inserted`],
/// [`Hyphenator::iterate`] and [`Hyphenator::wrap`].
#[derive(Debug, Clone)]
pub struct Hyphenator {
    engine: Engine,
    left: usize,
    right: usize,
}

const CURATED_EN_US: &[(&str, &[usize])] = &[
    ("absolutely", &[2, 4, 8]),
    ("afternoon", &[2, 5]),
    ("algorithm", &[2, 4]),
    ("always", &[2]),
    ("another", &[2, 5]),
    ("answer", &[2]),
    ("application", &[2, 5, 7]),
    ("applications", &[2, 5, 7]),
    ("available", &[5]),
    ("beautiful", &[4, 6]),
    ("because", &[2]),
    ("before", &[2]),
    ("between", &[2]),
    ("browser", &[5]),
    ("business", &[4]),
    ("button", &[3]),
    ("careful", &[4]),
    ("children", &[4]),
    ("communication", &[3, 5, 7, 9]),
    ("computation", &[3, 5, 7]),
    ("computer", &[3, 6]),
    ("configuration", &[3, 6, 7, 9]),
    ("continue", &[3, 6]),
    ("conversation", &[3, 6, 8]),
    ("country", &[4]),
    ("create", &[3]),
    ("database", &[4]),
    ("describe", &[2]),
    ("development", &[2, 5, 7]),
    ("dictionary", &[3, 6]),
    ("different", &[3, 6]),
    ("difficult", &[3, 5]),
    ("display", &[3]),
    ("documentation", &[3, 4, 7, 9]),
    ("during", &[3]),
    ("english", &[3]),
    ("every", &[2]),
    ("example", &[2, 4]),
    ("family", &[3, 4]),
    ("following", &[3, 6]),
    ("format", &[3]),
    ("formatting", &[3, 6]),
    ("function", &[4]),
    ("future", &[2]),
    ("general", &[3, 5]),
    ("generation", &[3, 5, 6]),
    ("helpful", &[4]),
    ("history", &[3, 5]),
    ("however", &[3, 5]),
    ("hyphenation", &[2, 6]),
    ("immediately", &[2, 4, 6, 9]),
    ("implementation", &[2, 5, 8, 10]),
    ("important", &[2, 5]),
    ("include", &[2]),
    ("including", &[2, 6]),
    ("information", &[2, 5, 7]),
    ("international", &[2, 5, 7, 11]),
    ("internationalization", &[2, 5, 7, 11, 13, 16]),
    ("keyboard", &[3]),
    ("knowledge", &[5]),
    ("language", &[3]),
    ("later", &[3]),
    ("letter", &[3]),
    ("listening", &[3, 6]),
    ("little", &[3]),
    ("localization", &[2, 5, 8]),
    ("module", &[3]),
    ("moment", &[2]),
    ("morning", &[4]),
    ("nature", &[2]),
    ("necessary", &[3, 5]),
    ("network", &[3]),
    ("never", &[3]),
    ("number", &[3]),
    ("object", &[2]),
    ("often", &[2]),
    ("order", &[2]),
    ("other", &[3]),
    ("package", &[4]),
    ("particular", &[3, 6, 7]),
    ("people", &[3]),
    ("possible", &[3, 5]),
    ("probably", &[4, 5]),
    ("problem", &[4]),
    ("program", &[3]),
    ("programming", &[3, 7]),
    ("provide", &[3]),
    ("question", &[4]),
    ("quickly", &[5]),
    ("reading", &[4]),
    ("really", &[2, 4]),
    ("remember", &[2, 5]),
    ("representation", &[3, 5, 8, 10]),
    ("request", &[2]),
    ("response", &[2]),
    ("science", &[3]),
    ("second", &[3]),
    ("server", &[4]),
    ("service", &[3]),
    ("similar", &[3, 4]),
    ("simple", &[3]),
    ("slowly", &[4]),
    ("software", &[4]),
    ("something", &[4]),
    ("sometimes", &[4]),
    ("speaking", &[5]),
    ("student", &[3]),
    ("system", &[3]),
    ("table", &[2]),
    ("teacher", &[5]),
    ("telephone", &[4]),
    ("testing", &[4]),
    ("title", &[2]),
    ("today", &[2]),
    ("together", &[2, 6]),
    ("tomorrow", &[2, 5]),
    ("transformation", &[5, 8, 10]),
    ("under", &[2]),
    ("understand", &[2, 5]),
    ("understanding", &[2, 5, 10]),
    ("unicode", &[3]),
    ("useful", &[3]),
    ("usually", &[3, 5]),
    ("various", &[3, 4]),
    ("version", &[3]),
    ("weather", &[5]),
    ("window", &[3]),
    ("without", &[4]),
    ("wonderful", &[3, 6]),
    ("writing", &[4]),
    ("yesterday", &[3, 6]),
];

const IGNORED_PREFIXES: &[&str] = &[
    "%",
    "#",
    "LEFTHYPHENMIN",
    "RIGHTHYPHENMIN",
    "COMPOUNDLEFTHYPHENMIN",
    "COMPOUNDRIGHTHYPHENMIN",
];

fn invalid_dictionary(line_number: usize, message: &str) -> PyphenError {
    PyphenError::InvalidDictionary(format!("line {line_number}: {message}"))
}

fn is_english(language: &str) -> bool {
    let normalized = language.trim().replace('-', "_").to_ascii_lowercase();
    if normalized == "en" {
        return true;
    }
    let Some(suffix) = normalized.strip_prefix("en_") else {
        return false;
    };
    !suffix.is_empty()
        && suffix
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Get the fallback dictionary language name for a language tag.
///
/// Only the built-in English (US) dictionary exists in this crate. The tags
/// `en` and `en_` followed by one or more ASCII letters, digits or underscores
/// (after trimming, normalising `-` to `_` and lowercasing) fall back to
/// `Some("en_US")`; every other tag, including malformed prefixes such as
/// `enigma` or `en_`, returns `None`.
pub fn language_fallback(lang: &str) -> Option<&'static str> {
    if is_english(lang) {
        Some("en_US")
    } else {
        None
    }
}

fn hex_digit(character: char) -> Option<u32> {
    if character.is_ascii_hexdigit() {
        character.to_digit(16)
    } else {
        None
    }
}

fn decode_hex_escapes(line: &str, line_number: usize) -> Result<Cow<'_, str>, PyphenError> {
    if !line.contains("^^") {
        return Ok(Cow::Borrowed(line));
    }
    let mut decoded = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(first) = chars.next() {
        if first == '^' && chars.peek() == Some(&'^') {
            chars.next();
            let Some(high_char) = chars.next() else {
                return Err(invalid_dictionary(
                    line_number,
                    "malformed ^^ escape: expected two hex digits",
                ));
            };
            let Some(low_char) = chars.next() else {
                return Err(invalid_dictionary(
                    line_number,
                    "malformed ^^ escape: expected two hex digits",
                ));
            };
            let (Some(high), Some(low)) = (hex_digit(high_char), hex_digit(low_char)) else {
                return Err(invalid_dictionary(
                    line_number,
                    "malformed ^^ escape: expected two hex digits",
                ));
            };
            let Some(character) = char::from_u32(high * 16 + low) else {
                return Err(invalid_dictionary(
                    line_number,
                    "malformed ^^ escape: invalid code point",
                ));
            };
            decoded.push(character);
        } else {
            decoded.push(first);
        }
    }
    Ok(Cow::Owned(decoded))
}

fn parse_pattern(
    line: &str,
    line_number: usize,
) -> Result<Option<(Vec<char>, Pattern)>, PyphenError> {
    let mut letters = Vec::with_capacity(line.len());
    let mut weights = Vec::with_capacity(line.len() + 1);
    let mut pending_digit: Option<u32> = None;

    for character in line.chars() {
        if character.is_ascii_digit() {
            if pending_digit.is_some() {
                return Err(invalid_dictionary(
                    line_number,
                    "consecutive digits in pattern",
                ));
            }
            pending_digit = character.to_digit(10);
        } else {
            if character.is_whitespace()
                || character.is_control()
                || character == '/'
                || character == '='
            {
                return Err(invalid_dictionary(
                    line_number,
                    "invalid character in pattern",
                ));
            }
            weights.push(pending_digit.take().unwrap_or(0));
            letters.push(character);
        }
    }

    if letters.is_empty() {
        return Err(invalid_dictionary(
            line_number,
            "pattern has no non-digit characters",
        ));
    }
    weights.push(pending_digit.unwrap_or(0));

    let Some(start) = weights.iter().position(|&weight| weight != 0) else {
        return Ok(None);
    };
    let Some(last) = weights.iter().rposition(|&weight| weight != 0) else {
        return Ok(None);
    };
    let values = weights[start..=last].to_vec();
    Ok(Some((
        letters,
        Pattern {
            offset: start,
            values,
        },
    )))
}

fn lowercase_word(word: &str) -> Cow<'_, str> {
    if word.is_ascii() {
        if word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(word.to_ascii_lowercase())
        } else {
            Cow::Borrowed(word)
        }
    } else {
        Cow::Owned(word.to_lowercase())
    }
}

fn positions_from_patterns(
    patterns: &HashMap<Vec<char>, Pattern>,
    maxlen: usize,
    word: &str,
) -> Vec<usize> {
    let lowered = lowercase_word(word);
    let mut padded = Vec::with_capacity(lowered.len() + 2);
    padded.push('.');
    padded.extend(lowered.chars());
    padded.push('.');
    let length = padded.len() - 2;
    if length == 0 {
        return Vec::new();
    }

    let mut references = vec![0u32; padded.len() + 1];
    let max_pattern_len = maxlen.min(padded.len());
    let start_limit = padded.len().saturating_sub(1);

    for start in 0..start_limit {
        let end_limit = start.saturating_add(max_pattern_len).min(padded.len());
        for end in (start + 1)..=end_limit {
            let Some(pattern) = patterns.get(&padded[start..end]) else {
                continue;
            };
            let Some(pattern_start) = start.checked_add(pattern.offset) else {
                continue;
            };
            for (offset, &weight) in pattern.values.iter().enumerate() {
                let Some(index) = pattern_start.checked_add(offset) else {
                    break;
                };
                let Some(slot) = references.get_mut(index) else {
                    break;
                };
                if weight > *slot {
                    *slot = weight;
                }
            }
        }
    }

    let mut positions = Vec::new();
    for (index, &reference) in references.iter().enumerate() {
        if reference % 2 == 1 {
            if let Some(position) = index.checked_sub(1) {
                if position > 0 && position < length {
                    positions.push(position);
                }
            }
        }
    }
    positions
}

fn cmp_ascii_curated(entry: &str, word: &str) -> Ordering {
    let entry_bytes = entry.as_bytes();
    let word_bytes = word.as_bytes();
    let common = entry_bytes.len().min(word_bytes.len());
    for index in 0..common {
        let left = entry_bytes[index];
        let right = word_bytes[index].to_ascii_lowercase();
        if left != right {
            return left.cmp(&right);
        }
    }
    entry_bytes.len().cmp(&word_bytes.len())
}

fn curated_positions(
    entries: &'static [(&'static str, &'static [usize])],
    word: &str,
) -> &'static [usize] {
    if word.is_ascii() {
        let mut low = 0usize;
        let mut high = entries.len();
        while low < high {
            let mid = low + (high - low) / 2;
            match cmp_ascii_curated(entries[mid].0, word) {
                Ordering::Less => low = mid + 1,
                Ordering::Greater => high = mid,
                Ordering::Equal => return entries[mid].1,
            }
        }
        return &[];
    }
    let lowered = lowercase_word(word);
    match entries.binary_search_by_key(&lowered.as_ref(), |(entry, _)| *entry) {
        Ok(index) => entries[index].1,
        Err(_) => &[],
    }
}

impl Hyphenator {
    /// Build the curated English (US) hyphenator.
    ///
    /// The default minimum left/right values are 2 characters. The built-in
    /// table is a small curated list rather than the full LibreOffice
    /// dictionary.
    pub fn english_us() -> Hyphenator {
        Hyphenator {
            engine: Engine::Curated(CURATED_EN_US),
            left: 2,
            right: 2,
        }
    }

    /// Build a hyphenator for a language tag.
    ///
    /// After trimming, replacing `-` with `_` and lowercasing, `en` and
    /// `en_` followed by one or more ASCII letters, digits or underscores map
    /// to [`Hyphenator::english_us`]. Every other tag, including malformed
    /// prefixes such as `enigma` or `en_`, returns
    /// [`PyphenError::UnsupportedLanguage`] with the original tag.
    pub fn for_language(lang: &str) -> Result<Hyphenator, PyphenError> {
        if is_english(lang) {
            Ok(Hyphenator::english_us())
        } else {
            Err(PyphenError::UnsupportedLanguage(lang.to_string()))
        }
    }

    /// Parse a Hunspell `.dic` pattern file from text.
    ///
    /// The first line is treated as an encoding/header line and skipped.
    /// Subsequent empty lines, comments (`%`, `#`) and header-minimum lines
    /// are ignored. Standard patterns are parsed; nonstandard `/...=`
    /// alternatives are rejected. At least one usable pattern is required.
    pub fn from_dic(dic: &str) -> Result<Hyphenator, PyphenError> {
        let mut patterns: HashMap<Vec<char>, Pattern> = HashMap::new();
        let mut lines = dic.lines();
        lines.next();

        for (line_index, raw_line) in lines.enumerate() {
            let line_number = line_index + 2;
            let line = raw_line.trim();
            if line.is_empty()
                || IGNORED_PREFIXES
                    .iter()
                    .any(|prefix| line.starts_with(prefix))
            {
                continue;
            }
            if line.bytes().any(|byte| byte == b'/' || byte == b'=') {
                return Err(invalid_dictionary(
                    line_number,
                    "nonstandard hyphenation alternatives are not supported",
                ));
            }
            let decoded = decode_hex_escapes(line, line_number)?;
            if let Some((key, pattern)) = parse_pattern(decoded.as_ref(), line_number)? {
                patterns.insert(key, pattern);
            }
        }

        if patterns.is_empty() {
            return Err(PyphenError::InvalidDictionary(
                "no usable patterns found".to_string(),
            ));
        }

        let maxlen = patterns.keys().map(Vec::len).max().unwrap_or(0);
        Ok(Hyphenator {
            engine: Engine::Patterns { patterns, maxlen },
            left: 2,
            right: 2,
        })
    }

    /// Set the minimum number of characters before the first allowed break.
    pub fn left(mut self, left: usize) -> Self {
        self.left = left;
        self
    }

    /// Set the minimum number of characters after the last allowed break.
    pub fn right(mut self, right: usize) -> Self {
        self.right = right;
        self
    }

    /// Get the minimum number of characters before the first allowed break.
    pub fn left_min(&self) -> usize {
        self.left
    }

    /// Get the minimum number of characters after the last allowed break.
    pub fn right_min(&self) -> usize {
        self.right
    }

    /// Get the possible hyphenation positions in a word.
    ///
    /// Positions are ascending character indices strictly between characters
    /// (`0 < position < word.chars().count()`), filtered by the left and
    /// right minima.
    pub fn positions(&self, word: &str) -> Vec<usize> {
        if word.is_empty() {
            return Vec::new();
        }
        let character_count = if word.is_ascii() {
            word.len()
        } else {
            word.chars().count()
        };
        if character_count < self.left.saturating_add(self.right) {
            return Vec::new();
        }
        let lower = self.left.max(1);
        let Some(upper) = character_count.checked_sub(self.right) else {
            return Vec::new();
        };
        let upper = upper.min(character_count - 1);
        if lower > upper {
            return Vec::new();
        }
        match &self.engine {
            Engine::Curated(entries) => {
                let raw = curated_positions(entries, word);
                if raw.is_empty() {
                    return Vec::new();
                }
                let mut positions = Vec::with_capacity(raw.len());
                positions.extend(
                    raw.iter()
                        .copied()
                        .filter(|&position| position >= lower && position <= upper),
                );
                positions
            }
            Engine::Patterns { patterns, maxlen } => {
                let raw = positions_from_patterns(patterns, *maxlen, word);
                let mut positions = Vec::new();
                for position in raw {
                    if position >= lower && position <= upper {
                        positions.push(position);
                    }
                }
                positions
            }
        }
    }

    /// Insert a hyphen string at every possible position in the word.
    pub fn inserted(&self, word: &str, hyphen: &str) -> String {
        let positions = self.positions(word);
        if positions.is_empty() {
            return word.to_string();
        }
        let mut result = String::with_capacity(word.len() + hyphen.len() * positions.len());
        let mut next_position = 0usize;
        for (index, character) in word.chars().enumerate() {
            if next_position < positions.len() && positions[next_position] == index {
                result.push_str(hyphen);
                next_position += 1;
            }
            result.push(character);
        }
        result
    }

    /// Return all splits, longest first (descending position order).
    pub fn iterate(&self, word: &str) -> Vec<(String, String)> {
        let positions = self.positions(word);
        if positions.is_empty() {
            return Vec::new();
        }
        let mut byte_positions = Vec::with_capacity(positions.len());
        let mut next_position = 0usize;
        for (char_index, (byte_index, _)) in word.char_indices().enumerate() {
            if next_position < positions.len() && positions[next_position] == char_index {
                byte_positions.push(byte_index);
                next_position += 1;
            }
        }
        let mut splits = Vec::with_capacity(byte_positions.len());
        for byte_index in byte_positions.into_iter().rev() {
            splits.push((
                word[..byte_index].to_string(),
                word[byte_index..].to_string(),
            ));
        }
        splits
    }

    /// Split a word so the first part plus the hyphen fits within `width`.
    ///
    /// Returns `None` when there is no hyphenation position before the width
    /// or when the word has no positions. Width and hyphen length are counted
    /// in Unicode characters.
    pub fn wrap(&self, word: &str, width: usize, hyphen: &str) -> Option<(String, String)> {
        let hyphen_length = hyphen.chars().count();
        if width <= hyphen_length {
            return None;
        }
        let first_limit = width - hyphen_length;
        let positions = self.positions(word);
        let position = positions
            .iter()
            .rev()
            .copied()
            .find(|&position| position <= first_limit)?;
        let byte_index = word
            .char_indices()
            .nth(position)
            .map(|(index, _)| index)
            .unwrap_or(word.len());
        let mut left = String::with_capacity(byte_index + hyphen.len());
        left.push_str(&word[..byte_index]);
        left.push_str(hyphen);
        Some((left, word[byte_index..].to_string()))
    }
}
