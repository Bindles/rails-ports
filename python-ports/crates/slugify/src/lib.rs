#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! URL-friendly slugs shaped like Python's `python-slugify` package.
//!
//! The crate exposes a small builder, [`Slugify`], and a convenience function,
//! [`slugify`]. Text is trimmed, stopword tokens are dropped, replacements are
//! applied, non-ASCII text is transliterated with `deunicode` (unless Unicode
//! is allowed), the result is lowercased, and every run of characters that is
//! not alphanumeric becomes one separator.
//!
//! ```
//! use slugify::{slugify, Slugify};
//!
//! assert_eq!(slugify("Hello, World!"), "hello-world");
//! assert_eq!(slugify("Café Münster"), "cafe-munster");
//!
//! let slug = Slugify::new()
//!     .separator("_")
//!     .stopwords(&["the", "a"])
//!     .slugify("The Hello World");
//! assert_eq!(slug, "hello_world");
//!
//! let short = Slugify::new().max_length(9).slugify("one two three");
//! assert_eq!(short, "two-three");
//! ```
//!
//! # Behaviour
//!
//! 1. Trim the input. Split it on whitespace and drop tokens whose lowercase
//!    form equals a stopword (whole tokens only, before replacements). The
//!    remaining tokens are joined with single spaces.
//! 2. Apply replacements in the order they were added. Empty search strings
//!    are ignored.
//! 3. Unless `allow_unicode` is set, transliterate to ASCII with `deunicode`.
//! 4. Lowercase the text unless `lowercase(false)` was set.
//! 5. Keep Unicode alphanumeric characters (ASCII alphanumerics when Unicode
//!    is not allowed). Each run of removed characters becomes one separator.
//!    Leading and trailing separators are never emitted. The contiguous
//!    alphanumeric runs are recorded as words.
//! 6. Truncate to `max_length` characters (`0` means unlimited). With
//!    `word_boundary(false)` the slug is hard-cut and trailing separators are
//!    removed. With word boundaries (the default), whole words that fit in
//!    the budget are kept using the recorded runs, so a separator that also
//!    appears inside a word cannot split it. `save_order(true)` keeps a greedy
//!    left-to-right prefix of words; `save_order(false)` picks the longest
//!    words that fit first (equal-length words: the later word is tried
//!    first), then puts the kept words back in their original order. When no
//!    word fits, the first word is hard-cut to `max_length`.
//!
//! # Limits
//!
//! - The HTML entity, decimal and hexadecimal options of `python-slugify` are
//!   not implemented; pass plain text.
//! - Custom regex patterns, alternative transliteration backends and the
//!   legacy `smart_truncate` helper are not implemented.
//! - Stopwords match whole whitespace-separated tokens, so a stopword with
//!   attached punctuation (for example `"the,"`) is not treated as a stopword.
//! - Transliteration uses `deunicode`, whose output differs from
//!   `text-unidecode` for some symbols and emoji (emoji become their ASCII
//!   descriptions).
//! - Truncation counts Unicode scalar values (`char`), not bytes.

use std::fmt;

/// Builder and engine for making URL-friendly slugs.
///
/// Defaults: separator `"-"`, no replacements, ASCII-only output (`allow_unicode`
/// off), lowercase on, no length limit, word-boundary truncation on, word order
/// not saved (longest words are preferred when truncating), no stopwords.
///
/// ```
/// use slugify::Slugify;
///
/// let slug = Slugify::new()
///     .replacement("&", "and")
///     .slugify("Salt & Pepper");
/// assert_eq!(slug, "salt-and-pepper");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slugify {
    separator: String,
    replacements: Vec<(String, String)>,
    allow_unicode: bool,
    lowercase: bool,
    max_length: usize,
    word_boundary: bool,
    save_order: bool,
    stopwords: Vec<String>,
}

impl Default for Slugify {
    fn default() -> Self {
        Self::new()
    }
}

impl Slugify {
    /// Create a builder with the default settings.
    pub fn new() -> Slugify {
        Slugify {
            separator: "-".to_string(),
            replacements: Vec::new(),
            allow_unicode: false,
            lowercase: true,
            max_length: 0,
            word_boundary: true,
            save_order: false,
            stopwords: Vec::new(),
        }
    }

    /// Set the string placed between words (default `"-"`). May be empty or
    /// several characters long.
    pub fn separator(mut self, separator: &str) -> Slugify {
        self.separator = separator.to_string();
        self
    }

    /// Add a literal replacement applied, in insertion order, before
    /// transliteration. An empty `old` string is ignored.
    pub fn replacement(mut self, old: &str, new: &str) -> Slugify {
        self.replacements.push((old.to_string(), new.to_string()));
        self
    }

    /// Keep Unicode letters and digits instead of transliterating to ASCII
    /// (default `false`).
    pub fn allow_unicode(mut self, allow: bool) -> Slugify {
        self.allow_unicode = allow;
        self
    }

    /// Lowercase the text before filtering characters (default `true`).
    pub fn lowercase(mut self, lowercase: bool) -> Slugify {
        self.lowercase = lowercase;
        self
    }

    /// Limit the slug to at most `max_length` characters; `0` means unlimited
    /// (default `0`).
    pub fn max_length(mut self, max_length: usize) -> Slugify {
        self.max_length = max_length;
        self
    }

    /// Truncate only at word boundaries (default `true`). When `false`, the
    /// slug is hard-cut at `max_length`.
    pub fn word_boundary(mut self, word_boundary: bool) -> Slugify {
        self.word_boundary = word_boundary;
        self
    }

    /// With word-boundary truncation, keep words in left-to-right order and
    /// stop at the first word that does not fit (default `false`, which picks
    /// the longest words that fit).
    pub fn save_order(mut self, save_order: bool) -> Slugify {
        self.save_order = save_order;
        self
    }

    /// Set the whole-word stopword list (replaces any previous list).
    /// Matching is case-insensitive and happens before replacements.
    pub fn stopwords(mut self, words: &[&str]) -> Slugify {
        self.stopwords = words.iter().map(|word| word.to_lowercase()).collect();
        self
    }

    /// Make a slug from `text`.
    pub fn slugify(&self, text: &str) -> String {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return String::new();
        }

        // 1. Drop stopword tokens (whole whitespace-separated tokens, before
        //    replacements).
        let filtered = if self.stopwords.is_empty() {
            trimmed.to_string()
        } else {
            let kept: Vec<&str> = trimmed
                .split_whitespace()
                .filter(|token| {
                    let lower = token.to_lowercase();
                    !self
                        .stopwords
                        .iter()
                        .any(|word| word.as_str() == lower.as_str())
                })
                .collect();
            if kept.is_empty() {
                return String::new();
            }
            kept.join(" ")
        };

        // 2. Replacements, in order.
        let mut text = filtered;
        for (old, new) in &self.replacements {
            if !old.is_empty() {
                text = text.replace(old.as_str(), new.as_str());
            }
        }

        // 3. Transliterate to ASCII unless Unicode is allowed.
        if !self.allow_unicode {
            text = deunicode::deunicode(&text);
        }

        // 4. Lowercase.
        if self.lowercase {
            text = text.to_lowercase();
        }

        // 5. Keep alphanumerics; every run of dropped characters becomes one
        //    separator. Record byte ranges into `text` so truncation never
        //    splits a word when the separator text also appears inside a word,
        //    without allocating an owned string per word.
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        let mut start: Option<usize> = None;
        let mut end = 0usize;
        for (index, ch) in text.char_indices() {
            let keep = if self.allow_unicode {
                ch.is_alphanumeric()
            } else {
                ch.is_ascii_alphanumeric()
            };
            if keep {
                if start.is_none() {
                    start = Some(index);
                }
                end = index + ch.len_utf8();
            } else if let Some(begin) = start.take() {
                ranges.push((begin, end));
            }
        }
        if let Some(begin) = start {
            ranges.push((begin, end));
        }
        if ranges.is_empty() {
            return String::new();
        }

        let words: Vec<&str> = ranges
            .iter()
            .map(|&(begin, end)| &text[begin..end])
            .collect();
        let slug = words.join(self.separator.as_str());

        // 6. Truncate.
        if self.max_length == 0 || slug.chars().count() <= self.max_length {
            return slug;
        }
        self.truncate(&slug, &words)
    }

    fn truncate(&self, slug: &str, words_filtered: &[&str]) -> String {
        let max = self.max_length;
        let separator = self.separator.as_str();

        if !self.word_boundary {
            let mut cut: String = slug.chars().take(max).collect();
            trim_trailing_separator(&mut cut, separator);
            return cut;
        }

        let single = [slug];
        let words: &[&str] = if separator.is_empty() {
            // With no separator the slug behaves as one word.
            &single
        } else {
            words_filtered
        };
        if words.is_empty() {
            return String::new();
        }

        let lengths: Vec<usize> = words.iter().map(|word| word.chars().count()).collect();
        let separator_len = separator.chars().count();

        if self.save_order {
            let mut kept: Vec<&str> = Vec::new();
            let mut used = 0usize;
            for (index, word) in words.iter().enumerate() {
                let extra = lengths[index] + if kept.is_empty() { 0 } else { separator_len };
                if used.saturating_add(extra) <= max {
                    used += extra;
                    kept.push(word);
                } else {
                    break;
                }
            }
            if kept.is_empty() {
                return words[0].chars().take(max).collect();
            }
            return kept.join(separator);
        }

        // Default: prefer the longest words that fit, then restore the
        // original word order. Equal-length words are tried later word first.
        let mut order: Vec<usize> = (0..words.len()).collect();
        order.sort_by(|&a, &b| lengths[b].cmp(&lengths[a]).then(b.cmp(&a)));

        let mut selected = vec![false; words.len()];
        let mut used = 0usize;
        let mut count = 0usize;
        for index in order {
            let extra = lengths[index] + if count == 0 { 0 } else { separator_len };
            if used.saturating_add(extra) <= max {
                selected[index] = true;
                used += extra;
                count += 1;
            }
        }
        if count == 0 {
            return words[0].chars().take(max).collect();
        }

        let mut out = String::new();
        let mut emitted = 0usize;
        for (index, word) in words.iter().enumerate() {
            if selected[index] {
                if emitted > 0 {
                    out.push_str(separator);
                }
                out.push_str(word);
                emitted += 1;
            }
        }
        out
    }
}

impl fmt::Display for Slugify {
    /// Shows the current configuration in a compact, human-readable form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Slugify {{ separator: {:?}, allow_unicode: {}, lowercase: {}, max_length: {}, word_boundary: {}, save_order: {}, stopwords: {}, replacements: {} }}",
            self.separator,
            self.allow_unicode,
            self.lowercase,
            self.max_length,
            self.word_boundary,
            self.save_order,
            self.stopwords.len(),
            self.replacements.len()
        )
    }
}

/// Make a slug from `text` with the default settings.
///
/// Equivalent to `Slugify::new().slugify(text)`.
///
/// ```
/// assert_eq!(slugify::slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugify::slugify("  Café   Münster  "), "cafe-munster");
/// ```
pub fn slugify(text: &str) -> String {
    Slugify::new().slugify(text)
}

fn trim_trailing_separator(text: &mut String, separator: &str) {
    if separator.is_empty() {
        return;
    }
    while text.ends_with(separator) {
        let new_len = text.len() - separator.len();
        text.truncate(new_len);
    }
}
