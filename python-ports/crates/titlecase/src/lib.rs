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
    matches!(
        c,
        '!' | '"'
            | '“'
            | '#'
            | '$'
            | '%'
            | '&'
            | '\''
            | '‘'
            | '('
            | ')'
            | '*'
            | '+'
            | ','
            | '-'
            | '–'
            | '‒'
            | '—'
            | '―'
            | '.'
            | '/'
            | ':'
            | ';'
            | '?'
            | '@'
            | '['
            | '\\'
            | ']'
            | '_'
            | '`'
            | '{'
            | '|'
            | '}'
            | '~'
    )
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
    let trimmed = word.strip_suffix('.').unwrap_or(word);
    !trimmed.is_empty()
        && small_words
            .iter()
            .any(|small| small.eq_ignore_ascii_case(trimmed))
}

fn capitalize_str(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = String::with_capacity(s.len() + 4);
            out.extend(first.to_uppercase());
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
            let mut out = String::with_capacity(s.len() + 4);
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
            out
        }
    }
}

/// Titlecase a string with the default Python titlecase 2.4.1 settings.
pub fn titlecase(text: &str) -> String {
    static DEFAULT: OnceLock<Titlecase> = OnceLock::new();
    DEFAULT.get_or_init(Titlecase::new).apply(text)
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
    space: Option<char>,
}

impl Token {
    fn plain(text: String, immutable: bool) -> Self {
        Self {
            text,
            immutable,
            space: None,
        }
    }
}

fn line_is_all_caps(line: &str) -> bool {
    if line.is_ascii() {
        !line.bytes().any(|byte| byte.is_ascii_lowercase())
    } else {
        line.to_uppercase() == line
    }
}

fn append_processed_line(
    out: &mut String,
    first: &mut bool,
    line: &str,
    callback: Option<Callback<'_>>,
    small_first_last: bool,
    normalise_space_characters: bool,
    small_words: &[String],
) {
    if !*first {
        out.push('\n');
    }
    *first = false;
    out.push_str(&process_line(
        line,
        callback,
        small_first_last,
        normalise_space_characters,
        small_words,
    ));
}

fn titlecase_internal(
    text: &str,
    callback: Option<Callback<'_>>,
    small_first_last: bool,
    preserve_blank_lines: bool,
    normalise_space_characters: bool,
    small_words: &[String],
) -> String {
    if !text.bytes().any(|byte| byte == b'\r' || byte == b'\n') {
        return process_line(
            text,
            callback,
            small_first_last,
            normalise_space_characters,
            small_words,
        );
    }

    let mut out = String::with_capacity(text.len() + 8);
    let mut first = true;
    let bytes = text.as_bytes();
    if preserve_blank_lines {
        let mut start = 0usize;
        for (index, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' {
                let mut line = &text[start..index];
                if let Some(stripped) = line.strip_suffix('\r') {
                    line = stripped;
                }
                append_processed_line(
                    &mut out,
                    &mut first,
                    line,
                    callback,
                    small_first_last,
                    normalise_space_characters,
                    small_words,
                );
                start = index + 1;
            }
        }
        append_processed_line(
            &mut out,
            &mut first,
            &text[start..],
            callback,
            small_first_last,
            normalise_space_characters,
            small_words,
        );
    } else {
        let mut start = 0usize;
        let mut index = 0usize;
        while index < bytes.len() {
            if bytes[index] == b'\r' || bytes[index] == b'\n' {
                append_processed_line(
                    &mut out,
                    &mut first,
                    &text[start..index],
                    callback,
                    small_first_last,
                    normalise_space_characters,
                    small_words,
                );
                index += 1;
                while index < bytes.len() && (bytes[index] == b'\r' || bytes[index] == b'\n') {
                    index += 1;
                }
                start = index;
            } else {
                index += 1;
            }
        }
        append_processed_line(
            &mut out,
            &mut first,
            &text[start..],
            callback,
            small_first_last,
            normalise_space_characters,
            small_words,
        );
    }
    out
}

fn process_line(
    line: &str,
    callback: Option<Callback<'_>>,
    small_first_last: bool,
    normalise_space_characters: bool,
    small_words: &[String],
) -> String {
    let all_caps = line_is_all_caps(line);
    let mut tokens: Vec<Token> = Vec::new();
    let mut start = 0usize;
    for (index, ch) in line.char_indices() {
        if ch.is_whitespace() {
            let mut token = process_token(&line[start..index], all_caps, callback, small_words);
            token.space = Some(ch);
            tokens.push(token);
            start = index + ch.len_utf8();
        }
    }
    let mut tail = process_token(&line[start..], all_caps, callback, small_words);
    tail.space = None;
    tokens.push(tail);

    if small_first_last && !tokens.is_empty() {
        if !tokens[0].immutable {
            apply_small_first(&mut tokens[0].text, small_words);
        }
        let last_index = tokens.len() - 1;
        if !tokens[last_index].immutable {
            apply_small_last(&mut tokens[last_index].text, small_words);
        }
    }

    let mut assembled = String::with_capacity(line.len() + 8);
    if normalise_space_characters {
        for (index, token) in tokens.iter().enumerate() {
            if index > 0 {
                assembled.push(' ');
            }
            assembled.push_str(&token.text);
        }
    } else {
        for token in &tokens {
            assembled.push_str(&token.text);
            if let Some(space) = token.space {
                assembled.push(space);
            }
        }
    }
    apply_subphrase(assembled, small_words)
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
                return Token::plain(new_word, true);
            }
        }
    }

    if all_caps && is_uc_initials(word) {
        return Token::plain(word.to_string(), false);
    }

    if is_apos_second(word) {
        return Token::plain(apply_apostrophe_second(word), false);
    }

    if let Some((prefix, rest)) = mac_mc_split(word) {
        let canonical_prefix = capitalize_str(prefix);
        let title_rest = titlecase_internal(rest, callback, true, false, false, small_words);
        let mut text = String::with_capacity(canonical_prefix.len() + title_rest.len());
        text.push_str(&canonical_prefix);
        text.push_str(&title_rest);
        return Token::plain(text, false);
    }

    if is_title_abbreviation(word) {
        return Token::plain(uppercase_first_char(word), false);
    }

    if has_inline_period(word) || (!all_caps && has_uc_elsewhere(word)) {
        return Token::plain(word.to_string(), false);
    }

    if is_small_word(word, small_words) {
        return Token::plain(word.to_lowercase(), false);
    }

    if let Some(slash) = word.find('/') {
        if !word[slash..].contains("//") {
            let mut out = String::with_capacity(word.len() + 4);
            for (index, part) in word.split('/').enumerate() {
                if index > 0 {
                    out.push('/');
                }
                out.push_str(&titlecase_internal(
                    part,
                    callback,
                    false,
                    false,
                    false,
                    small_words,
                ));
            }
            return Token::plain(out, false);
        }
    }

    if word.contains('-') {
        let mut out = String::with_capacity(word.len() + 4);
        for (index, part) in word.split('-').enumerate() {
            if index > 0 {
                out.push('-');
            }
            out.push_str(&titlecase_internal(
                part,
                callback,
                false,
                false,
                false,
                small_words,
            ));
        }
        return Token::plain(out, false);
    }

    if is_consonant_acronym(word) {
        return Token::plain(word.to_ascii_uppercase(), false);
    }

    let processed = if all_caps {
        let lowered = if word.is_ascii() {
            word.to_ascii_lowercase()
        } else {
            word.to_lowercase()
        };
        capfirst(&lowered)
    } else {
        capfirst(word)
    };
    Token::plain(processed, false)
}

fn is_uc_initials(word: &str) -> bool {
    if word.is_ascii() {
        let bytes = word.as_bytes();
        if bytes.is_empty()
            || !bytes[0].is_ascii_uppercase()
            || !bytes.contains(&b'.')
            || !bytes
                .iter()
                .all(|byte| byte.is_ascii_uppercase() || *byte == b'.')
        {
            return false;
        }
    }
    re_uc_initials().is_match(word)
}

fn is_apos_second(word: &str) -> bool {
    if word.is_ascii() {
        let bytes = word.as_bytes();
        if bytes.len() < 3
            || !matches!(bytes[0].to_ascii_lowercase(), b'd' | b'o' | b'l')
            || bytes[1] != b'\''
        {
            return false;
        }
        let rest = &bytes[2..];
        if !rest.is_empty() && rest.iter().all(|byte| byte.is_ascii_alphabetic()) {
            return true;
        }
        return rest.len() >= 3
            && rest[..rest.len() - 2]
                .iter()
                .all(|byte| byte.is_ascii_alphabetic())
            && rest[rest.len() - 2..]
                .iter()
                .all(|byte| *byte == b'\'' || byte.eq_ignore_ascii_case(&b's'));
    }
    re_apos_second().is_match(word)
}

fn mac_mc_split(word: &str) -> Option<(&str, &str)> {
    if word.is_ascii() {
        let bytes = word.as_bytes();
        if bytes.len() >= 4
            && matches!(&bytes[..2], b"Mc" | b"mc" | b"MC")
            && (bytes[2].is_ascii_alphanumeric() || bytes[2] == b'_')
        {
            return Some((&word[..2], &word[2..]));
        }
        return None;
    }
    re_mac_mc()
        .captures(word)
        .and_then(|captures| Some((captures.get(1)?.as_str(), captures.get(2)?.as_str())))
}

fn has_inline_period(word: &str) -> bool {
    if word.is_ascii() {
        return word.as_bytes().windows(3).any(|window| {
            window[1] == b'.' && window[0].is_ascii_alphabetic() && window[2].is_ascii_alphabetic()
        });
    }
    re_inline_period().is_match(word)
}

fn has_uc_elsewhere(word: &str) -> bool {
    if word.is_ascii() {
        let bytes = word.as_bytes();
        let mut index = 0usize;
        while index < bytes.len() && is_punct(bytes[index] as char) {
            index += 1;
        }
        if index >= bytes.len() || !bytes[index].is_ascii_alphabetic() {
            return false;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
            if bytes[index].is_ascii_uppercase() {
                return true;
            }
            index += 1;
        }
        return false;
    }
    re_uc_elsewhere().is_match(word)
}

fn is_title_abbreviation(word: &str) -> bool {
    word.eq_ignore_ascii_case("mr")
        || word.eq_ignore_ascii_case("mrs")
        || word.eq_ignore_ascii_case("ms")
        || word.eq_ignore_ascii_case("dr")
}

fn apply_apostrophe_second(word: &str) -> String {
    let mut chars = word.chars();
    let (Some(first), Some(second), Some(third)) = (chars.next(), chars.next(), chars.next())
    else {
        return word.to_string();
    };
    let mut out = String::with_capacity(word.len() + 4);
    if matches!(
        first,
        'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U'
    ) {
        out.extend(first.to_uppercase());
    } else {
        out.extend(first.to_lowercase());
    }
    out.push(second);
    out.extend(third.to_uppercase());
    out.extend(chars);
    out
}

fn is_consonant_acronym(word: &str) -> bool {
    let mut count = 0usize;
    for c in word.chars() {
        count += 1;
        if !(c.is_ascii_alphabetic()
            && !matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y'))
        {
            return false;
        }
    }
    count > 2
}

fn capfirst(word: &str) -> String {
    if word.is_ascii() {
        let bytes = word.as_bytes();
        let mut start = 0usize;
        while start < bytes.len() && is_punct(bytes[start] as char) {
            start += 1;
        }
        if start >= bytes.len() || !bytes[start].is_ascii_alphabetic() {
            return word.to_string();
        }
        let mut out = String::with_capacity(word.len() + 4);
        out.push_str(&word[..start]);
        out.push(bytes[start].to_ascii_uppercase() as char);
        out.push_str(&word[start + 1..]);
        return out;
    }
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
        let matched_bytes = if small.is_ascii() {
            let small_bytes = small.as_bytes();
            if small_bytes.is_empty()
                || text.len() < small_bytes.len()
                || !text.as_bytes()[..small_bytes.len()].eq_ignore_ascii_case(small_bytes)
            {
                continue;
            }
            small_bytes.len()
        } else {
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
            matched_bytes
        };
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

fn apply_small_first(token: &mut String, small_words: &[String]) {
    if token.is_empty() {
        return;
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
        return;
    }
    let rest = &token[punct_end..];
    let Some(matched_len) = match_small_at_boundary(rest, small_words) else {
        return;
    };
    let mut out = String::with_capacity(token.len() + 4);
    out.push_str(&token[..punct_end]);
    out.push_str(&capitalize_str(&rest[..matched_len]));
    out.push_str(&rest[matched_len..]);
    *token = out;
}

fn match_prefix_ci(text: &str, small: &str) -> Option<usize> {
    if small.is_empty() {
        return None;
    }
    if small.is_ascii() {
        let len = small.len();
        if text.len() >= len && text.as_bytes()[..len].eq_ignore_ascii_case(small.as_bytes()) {
            return Some(len);
        }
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

fn apply_small_last(token: &mut String, small_words: &[String]) {
    let original = token.as_str();
    if original.is_empty() {
        return;
    }
    for (start, _) in original.char_indices() {
        let prev = original[..start].chars().next_back();
        let curr = original[start..].chars().next();
        let prev_word = prev.map(is_word_char).unwrap_or(false);
        let curr_word = curr.map(is_word_char).unwrap_or(false);
        if prev_word == curr_word {
            continue;
        }
        let suffix_text = &original[start..];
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
            let mut out = String::with_capacity(original.len() + 4);
            out.push_str(&original[..start]);
            out.push_str(&capitalize_str(suffix_text));
            *token = out;
            return;
        }
    }
}

fn longest_small_prefix(text: &str, small_words: &[String]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for small in small_words {
        let len = small.len();
        if len > 0 && text.starts_with(small.as_str()) && best.is_none_or(|best_len| len > best_len)
        {
            best = Some(len);
        }
    }
    best
}

fn apply_subphrase(text: String, small_words: &[String]) -> String {
    let mut out: Option<String> = None;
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
                        let out = out.get_or_insert_with(|| String::with_capacity(text.len() + 4));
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
    match out {
        Some(mut out) => {
            if cursor < text.len() {
                out.push_str(&text[cursor..]);
            }
            out
        }
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::{is_uc_initials, re_uc_initials};

    #[test]
    fn ascii_initials_fast_path_matches_regex() {
        for word in [
            "A.", "A.B", "U.S.A", "A.B.", "U.S.A.", "A.B.C.D.", "A.BC.D", "A..B", "AB", "NASA",
            "É.U", "É.U.S", "A.1",
        ] {
            assert_eq!(
                is_uc_initials(word),
                re_uc_initials().is_match(word),
                "word: {word:?}"
            );
        }
    }
}
