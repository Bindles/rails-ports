#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Smart title casing shaped like Python `titlecase` 2.4.1.
//!
//! The crate keeps the default New York Times small-word list, small words
//! at the start and end of a phrase, quote and punctuation handling, acronym
//! rules, hyphen and slash recursion, and callback overrides.
//!
//! ```
//! use titlecase::{titlecase, Titlecase};
//!
//! assert_eq!(
//!     titlecase("Q&A with steve jobs: 'that's what happens in technology'"),
//!     "Q&A With Steve Jobs: 'That's What Happens in Technology'"
//! );
//! assert_eq!(
//!     titlecase("a-b end-to-end two-not-three/three-by-four/five-and"),
//!     "A-B End-to-End Two-Not-Three/Three-by-Four/Five-And"
//! );
//!
//! let custom = Titlecase::new().small_words(&["foo"]).apply("a foo bar");
//! assert_eq!(custom, "A foo Bar");
//!
//! let lines = Titlecase::new()
//!     .preserve_blank_lines(true)
//!     .apply("one\n\ntwo");
//! assert_eq!(lines, "One\n\nTwo");
//! ```

use regex::Regex;
use std::sync::OnceLock;

type Callback<'a> = &'a dyn Fn(&str, bool) -> Option<String>;

/// Default small words, matching Python titlecase 2.4.1.
pub const DEFAULT_SMALL_WORDS: &[&str] = &[
    "a", "an", "and", "as", "at", "but", "by", "en", "for", "if", "in", "of", "on", "or", "the",
    "to", "v", "v.", "via", "vs", "vs.",
];

/// Punctuation characters handled like Python titlecase's `PUNCT` class.
/// These are the decoded characters; regex escaping is done separately.
const PUNCT_RAW: &str = "!\"“#$%&'‘()*+,-–‒—―./:;?@[\\]_`{|}~";

fn is_punct(c: char) -> bool {
    PUNCT_RAW.contains(c)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_subphrase_separator(c: char) -> bool {
    matches!(c, ':' | '.' | ';' | '?' | '!' | '-' | '–' | '‒' | '—' | '―')
}

fn punct_class() -> &'static str {
    static CLASS: OnceLock<String> = OnceLock::new();
    CLASS.get_or_init(|| {
        let mut out = String::from("[");
        for c in PUNCT_RAW.chars() {
            if matches!(c, '\\' | '[' | ']' | '-' | '^') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push(']');
        out
    })
}

fn re_capfirst() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let pattern = format!("^{}*?(\\p{{L}})", punct_class());
        Regex::new(&pattern).expect("static capfirst regex must compile")
    })
}

fn re_uc_initials() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:\p{Lu}\.|\p{Lu}\.\p{Lu})+$").expect("static initials regex must compile")
    })
}

fn re_inline_period() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\p{L}\.\p{L}").expect("static inline-period regex must compile"))
}

fn re_uc_elsewhere() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let pattern = format!("^{}*?\\p{{L}}+\\p{{Lu}}+?", punct_class());
        Regex::new(&pattern).expect("static uppercase-elsewhere regex must compile")
    })
}

fn re_apos_second() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^[dol]['‘]\p{L}+(?:['s]{2})?$")
            .expect("static apostrophe regex must compile")
    })
}

fn re_mac_mc() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^([Mm]c|MC)(\w.+)$").expect("static mac-mc regex must compile"))
}

fn normalize_small_word(word: &str) -> String {
    let trimmed = word.strip_suffix('.').unwrap_or(word);
    trimmed.to_ascii_lowercase()
}

fn small_words_from_list(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for word in words {
        let normalized = normalize_small_word(word);
        if !normalized.is_empty() && !out.contains(&normalized) {
            out.push(normalized);
        }
    }
    out
}

fn is_small_word(word: &str, small_words: &[String]) -> bool {
    let normalized = normalize_small_word(word);
    !normalized.is_empty() && small_words.iter().any(|small| small == &normalized)
}

fn capitalize_str(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            for c in chars {
                out.extend(c.to_lowercase());
            }
            out
        }
    }
}

fn uppercase_first_char(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(chars.as_str());
            out
        }
    }
}

/// Titlecase a string with the default Python titlecase 2.4.1 settings.
pub fn titlecase(text: &str) -> String {
    Titlecase::new().apply(text)
}

/// Builder for title casing options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Titlecase {
    small_words: Vec<String>,
    small_first_last: bool,
    preserve_blank_lines: bool,
    normalise_space_characters: bool,
}

impl Default for Titlecase {
    fn default() -> Self {
        Self::new()
    }
}

impl Titlecase {
    /// Create a builder with the Python titlecase 2.4.1 defaults.
    pub fn new() -> Self {
        Self {
            small_words: small_words_from_list(DEFAULT_SMALL_WORDS),
            small_first_last: true,
            preserve_blank_lines: false,
            normalise_space_characters: false,
        }
    }

    /// Replace the small-word list. Entries are compared ASCII
    /// case-insensitively after trimming one trailing period.
    pub fn small_words(mut self, words: &[&str]) -> Self {
        self.small_words = small_words_from_list(words);
        self
    }

    /// Capitalize small words at the start and end of each line. Default
    /// `true`.
    pub fn small_first_last(mut self, enabled: bool) -> Self {
        self.small_first_last = enabled;
        self
    }

    /// Keep blank lines in the output. Default `false`.
    pub fn preserve_blank_lines(mut self, enabled: bool) -> Self {
        self.preserve_blank_lines = enabled;
        self
    }

    /// Convert whitespace separators to ASCII spaces. Default `false`.
    pub fn normalise_space_characters(mut self, enabled: bool) -> Self {
        self.normalise_space_characters = enabled;
        self
    }

    /// Apply title casing to `text`.
    pub fn apply(&self, text: &str) -> String {
        titlecase_internal(
            text,
            None,
            self.small_first_last,
            self.preserve_blank_lines,
            self.normalise_space_characters,
            &self.small_words,
        )
    }

    /// Apply title casing with a callback receiving `(word, all_caps)`.
    ///
    /// A callback returning `Some(non_empty)` marks that word immutable: it
    /// is kept verbatim and skips later token casing and first/last edge
    /// rules. The line-level subphrase pass still runs, as in Python
    /// titlecase.
    pub fn apply_with<F>(&self, text: &str, callback: F) -> String
    where
        F: Fn(&str, bool) -> Option<String>,
    {
        let callback_ref: &dyn Fn(&str, bool) -> Option<String> = &callback;
        titlecase_internal(
            text,
            Some(callback_ref),
            self.small_first_last,
            self.preserve_blank_lines,
            self.normalise_space_characters,
            &self.small_words,
        )
    }
}

#[derive(Clone)]
struct Token {
    text: String,
    immutable: bool,
}

fn split_lines(text: &str, preserve_blank_lines: bool) -> Vec<String> {
    if preserve_blank_lines {
        let normalized = text.replace("\r\n", "\n");
        return normalized.split('\n').map(str::to_string).collect();
    }

    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' || ch == '\n' {
            lines.push(std::mem::take(&mut current));
            while let Some(&next) = chars.peek() {
                if next == '\r' || next == '\n' {
                    chars.next();
                } else {
                    break;
                }
            }
        } else {
            current.push(ch);
        }
    }
    lines.push(current);
    lines
}

fn split_words_and_spaces(line: &str) -> (Vec<String>, Vec<char>) {
    let mut words = Vec::new();
    let mut spaces = Vec::new();
    let mut current = String::new();
    for ch in line.chars() {
        if ch.is_whitespace() {
            words.push(std::mem::take(&mut current));
            spaces.push(ch);
        } else {
            current.push(ch);
        }
    }
    words.push(current);
    (words, spaces)
}

fn titlecase_internal(
    text: &str,
    callback: Option<Callback<'_>>,
    small_first_last: bool,
    preserve_blank_lines: bool,
    normalise_space_characters: bool,
    small_words: &[String],
) -> String {
    let lines = split_lines(text, preserve_blank_lines);
    let mut processed = Vec::with_capacity(lines.len());
    for line in lines {
        processed.push(process_line(
            &line,
            callback,
            small_first_last,
            normalise_space_characters,
            small_words,
        ));
    }
    processed.join("\n")
}

fn process_line(
    line: &str,
    callback: Option<Callback<'_>>,
    small_first_last: bool,
    normalise_space_characters: bool,
    small_words: &[String],
) -> String {
    let all_caps = line.to_uppercase() == line;
    let (words, spaces) = split_words_and_spaces(line);
    let mut tokens: Vec<Token> = words
        .iter()
        .map(|word| process_token(word, all_caps, callback, small_words))
        .collect();

    if small_first_last && !tokens.is_empty() {
        if !tokens[0].immutable {
            tokens[0].text = apply_small_first(&tokens[0].text, small_words);
        }
        let last_index = tokens.len() - 1;
        if !tokens[last_index].immutable {
            tokens[last_index].text = apply_small_last(&tokens[last_index].text, small_words);
        }
    }

    let mut result = String::new();
    if normalise_space_characters {
        for (index, token) in tokens.iter().enumerate() {
            if index > 0 {
                result.push(' ');
            }
            result.push_str(&token.text);
        }
    } else {
        for (index, token) in tokens.iter().enumerate() {
            result.push_str(&token.text);
            if let Some(space) = spaces.get(index) {
                result.push(*space);
            }
        }
    }

    apply_subphrase(result, small_words)
}

fn process_token(
    word: &str,
    all_caps: bool,
    callback: Option<Callback<'_>>,
    small_words: &[String],
) -> Token {
    if let Some(cb) = callback {
        if let Some(new_word) = cb(word, all_caps) {
            if !new_word.is_empty() {
                return Token {
                    text: new_word,
                    immutable: true,
                };
            }
        }
    }

    if all_caps && re_uc_initials().is_match(word) {
        return Token {
            text: word.to_string(),
            immutable: false,
        };
    }

    if re_apos_second().is_match(word) {
        return Token {
            text: apply_apostrophe_second(word),
            immutable: false,
        };
    }

    if let Some(captures) = re_mac_mc().captures(word) {
        if let (Some(prefix), Some(rest)) = (captures.get(1), captures.get(2)) {
            let canonical_prefix = capitalize_str(prefix.as_str());
            let title_rest =
                titlecase_internal(rest.as_str(), callback, true, false, false, small_words);
            return Token {
                text: format!("{}{}", canonical_prefix, title_rest),
                immutable: false,
            };
        }
    }

    if is_title_abbreviation(word) {
        return Token {
            text: uppercase_first_char(word),
            immutable: false,
        };
    }

    if re_inline_period().is_match(word) || (!all_caps && re_uc_elsewhere().is_match(word)) {
        return Token {
            text: word.to_string(),
            immutable: false,
        };
    }

    if is_small_word(word, small_words) {
        return Token {
            text: word.to_lowercase(),
            immutable: false,
        };
    }

    if word.contains('/') && !word.contains("//") {
        let parts: Vec<String> = word
            .split('/')
            .map(|part| titlecase_internal(part, callback, false, false, false, small_words))
            .collect();
        return Token {
            text: parts.join("/"),
            immutable: false,
        };
    }

    if word.contains('-') {
        let parts: Vec<String> = word
            .split('-')
            .map(|part| titlecase_internal(part, callback, false, false, false, small_words))
            .collect();
        return Token {
            text: parts.join("-"),
            immutable: false,
        };
    }

    let mut processed = if all_caps {
        word.to_lowercase()
    } else {
        word.to_string()
    };

    if is_consonant_acronym(&processed) {
        return Token {
            text: processed.to_ascii_uppercase(),
            immutable: false,
        };
    }

    processed = capfirst(&processed);
    Token {
        text: processed,
        immutable: false,
    }
}

fn is_title_abbreviation(word: &str) -> bool {
    word.eq_ignore_ascii_case("mr")
        || word.eq_ignore_ascii_case("mrs")
        || word.eq_ignore_ascii_case("ms")
        || word.eq_ignore_ascii_case("dr")
}

fn apply_apostrophe_second(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    if chars.len() < 3 {
        return word.to_string();
    }
    let first = chars[0];
    let mut out = String::new();
    if matches!(
        first,
        'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U'
    ) {
        out.extend(first.to_uppercase());
    } else {
        out.extend(first.to_lowercase());
    }
    out.push(chars[1]);
    out.extend(chars[2].to_uppercase());
    for c in chars.iter().skip(3) {
        out.push(*c);
    }
    out
}

fn is_consonant_acronym(word: &str) -> bool {
    if word.chars().count() <= 2 {
        return false;
    }
    word.chars().all(|c| {
        c.is_ascii_alphabetic()
            && !matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
    })
}

fn capfirst(word: &str) -> String {
    let Some(captures) = re_capfirst().captures(word) else {
        return word.to_string();
    };
    let Some(letter_match) = captures.get(1) else {
        return word.to_string();
    };
    let start = letter_match.start();
    let mut chars = word[start..].chars();
    let Some(letter) = chars.next() else {
        return word.to_string();
    };
    let mut out = String::with_capacity(word.len() + 4);
    out.push_str(&word[..start]);
    out.extend(letter.to_uppercase());
    out.push_str(&word[start + letter.len_utf8()..]);
    out
}

fn match_small_at_boundary(text: &str, small_words: &[String]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for small in small_words {
        let mut text_iter = text.char_indices();
        let mut matched_bytes = 0usize;
        let mut matched = true;
        for target in small.chars() {
            match text_iter.next() {
                Some((index, c)) if c.to_ascii_lowercase() == target => {
                    matched_bytes = index + c.len_utf8();
                }
                _ => {
                    matched = false;
                    break;
                }
            }
        }
        if !matched || matched_bytes == 0 {
            continue;
        }
        let before_word = text[..matched_bytes]
            .chars()
            .next_back()
            .map(is_word_char)
            .unwrap_or(false);
        let after_word = text[matched_bytes..]
            .chars()
            .next()
            .map(is_word_char)
            .unwrap_or(false);
        if before_word != after_word && best.is_none_or(|best_len| matched_bytes > best_len) {
            best = Some(matched_bytes);
        }
    }
    best
}

fn apply_small_first(token: &str, small_words: &[String]) -> String {
    if token.is_empty() {
        return String::new();
    }
    let mut punct_end = 0usize;
    for (index, ch) in token.char_indices() {
        if is_punct(ch) {
            punct_end = index + ch.len_utf8();
        } else {
            break;
        }
    }
    if punct_end >= token.len() {
        return token.to_string();
    }
    let rest = &token[punct_end..];
    let Some(matched_len) = match_small_at_boundary(rest, small_words) else {
        return token.to_string();
    };
    let mut out = String::with_capacity(token.len() + 4);
    out.push_str(&token[..punct_end]);
    out.push_str(&capitalize_str(&rest[..matched_len]));
    out.push_str(&rest[matched_len..]);
    out
}

fn match_prefix_ci(text: &str, small: &str) -> Option<usize> {
    if small.is_empty() {
        return None;
    }
    let mut text_chars = text.char_indices();
    let mut matched_bytes = 0usize;
    for target in small.chars() {
        match text_chars.next() {
            Some((index, c)) if c.to_ascii_lowercase() == target => {
                matched_bytes = index + c.len_utf8();
            }
            _ => return None,
        }
    }
    Some(matched_bytes)
}

fn is_single_punct_suffix(suffix: &str) -> bool {
    let mut chars = suffix.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if is_punct(c))
}

fn apply_small_last(token: &str, small_words: &[String]) -> String {
    let starts: Vec<usize> = token.char_indices().map(|(index, _)| index).collect();
    for start in starts {
        let prev = token[..start].chars().next_back();
        let curr = token[start..].chars().next();
        let prev_word = prev.map(is_word_char).unwrap_or(false);
        let curr_word = curr.map(is_word_char).unwrap_or(false);
        if prev_word == curr_word {
            continue;
        }
        let suffix_text = &token[start..];
        let mut best: Option<usize> = None;
        for small in small_words {
            if let Some(len) = match_prefix_ci(suffix_text, small) {
                let suffix = &suffix_text[len..];
                if (suffix.is_empty() || is_single_punct_suffix(suffix))
                    && best.is_none_or(|best_len| len > best_len)
                {
                    best = Some(len);
                }
            }
        }
        if best.is_some() {
            let mut out = String::with_capacity(token.len() + 4);
            out.push_str(&token[..start]);
            out.push_str(&capitalize_str(suffix_text));
            return out;
        }
    }
    token.to_string()
}

fn match_prefix_exact(text: &str, small: &str) -> Option<usize> {
    if small.is_empty() {
        return None;
    }
    let mut text_chars = text.chars();
    let mut matched_bytes = 0usize;
    for target in small.chars() {
        match text_chars.next() {
            Some(c) if c == target => matched_bytes += c.len_utf8(),
            _ => return None,
        }
    }
    Some(matched_bytes)
}

fn longest_small_prefix(text: &str, small_words: &[String]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for small in small_words {
        if let Some(len) = match_prefix_exact(text, small) {
            if len > 0 && best.is_none_or(|best_len| len > best_len) {
                best = Some(len);
            }
        }
    }
    best
}

fn apply_subphrase(text: String, small_words: &[String]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    let mut pos = 0usize;
    while pos < text.len() {
        let Some(ch) = text[pos..].chars().next() else {
            break;
        };
        let ch_len = ch.len_utf8();
        if is_subphrase_separator(ch) {
            let space_pos = pos + ch_len;
            if space_pos < text.len() && text.as_bytes()[space_pos] == b' ' {
                let small_start = space_pos + 1;
                if small_start < text.len() {
                    if let Some(len) = longest_small_prefix(&text[small_start..], small_words) {
                        let small_end = small_start + len;
                        out.push_str(&text[cursor..small_start]);
                        out.push_str(&capitalize_str(&text[small_start..small_end]));
                        cursor = small_end;
                        pos = small_end;
                        continue;
                    }
                }
            }
        }
        pos += ch_len;
    }
    if cursor < text.len() {
        out.push_str(&text[cursor..]);
    }
    out
}
