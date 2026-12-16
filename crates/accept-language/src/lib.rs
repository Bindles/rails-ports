#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Accept-Language header parsing and language negotiation.
//!
//! A small port of the `http_accept_language` Ruby gem: parse an
//! `Accept-Language` header into weighted language tags and choose the best
//! matching language from the list your application supports.
//!
//! ```
//! use accept_language::AcceptLanguage;
//!
//! let header = AcceptLanguage::parse("en-US,en;q=0.9,fr;q=0.8");
//! assert_eq!(header.user_preferred_languages(), vec!["en-US", "en", "fr"]);
//! assert_eq!(
//!     header.compatible_language_from(&["fr", "en"]).as_deref(),
//!     Some("en")
//! );
//! assert_eq!(header.compatible_language_from(&["de"]), None);
//! ```
//!
//! # Behaviour
//!
//! - Entries are comma-separated `tag;q=value` items. Tags are trimmed and
//!   `_` is replaced with `-`; letter case is kept as sent.
//! - The default quality is `1.0`. A quality that is missing, unparsable or
//!   outside `0.0..=1.0` becomes `0.0` (the entry stays in [`languages`] but is
//!   never preferred or matched).
//! - Entries with an empty tag, or with characters outside ASCII letters,
//!   digits, `-` and `*`, are skipped. Empty subtags (`en--US`) are invalid.
//! - [`languages`] is sorted by quality descending with a stable sort, so
//!   equal-quality entries keep their header order.
//! - [`user_preferred_languages`] drops quality `0.0` entries and removes
//!   duplicates case-insensitively, keeping the first occurrence.
//! - [`compatible_language_from`] walks preferred tags in order. For each tag
//!   it takes an exact case-insensitive match first, otherwise the longest
//!   available tag that shares a prefix at a `-` boundary in either direction
//!   (`en` matches `en-US`, `en-US` matches `en`); ties keep the earlier
//!   available entry. `*` matches the first available entry. The available
//!   entry is returned with its original spelling.
//!
//! # Limits
//!
//! - Only the first `q` parameter of an entry is used; other parameters are
//!   ignored.
//! - Non-ASCII tags and BCP 47 canonicalization (script/region casing rules)
//!   are not applied. Matching is ASCII case-insensitive.
//!
//! [`languages`]: AcceptLanguage::languages
//! [`user_preferred_languages`]: AcceptLanguage::user_preferred_languages
//! [`compatible_language_from`]: AcceptLanguage::compatible_language_from

use std::cmp::Ordering;

/// A parsed language tag with its quality value.
#[derive(Debug, Clone, PartialEq)]
pub struct Language {
    /// The normalized tag: trimmed, `_` replaced with `-`, original case kept.
    pub tag: String,
    /// The quality value in `0.0..=1.0`. Defaults to `1.0`.
    pub quality: f32,
}

/// A parsed `Accept-Language` header.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AcceptLanguage {
    languages: Vec<Language>,
}

impl AcceptLanguage {
    /// Parse an `Accept-Language` header value.
    ///
    /// Never fails: invalid entries are skipped, invalid quality values
    /// become `0.0`, and an empty header yields an empty list.
    #[must_use]
    pub fn parse(header: &str) -> AcceptLanguage {
        let mut languages = Vec::new();

        for raw_entry in header.split(',') {
            let entry = raw_entry.trim();
            if entry.is_empty() {
                continue;
            }

            let mut parts = entry.split(';');
            let tag = normalize_tag(parts.next().unwrap_or(""));
            if !is_valid_tag(&tag) {
                continue;
            }

            let mut quality = 1.0_f32;
            let mut saw_q = false;
            for parameter in parts {
                let parameter = parameter.trim();
                if parameter.is_empty() || saw_q {
                    continue;
                }
                let Some((key, value)) = parameter.split_once('=') else {
                    continue;
                };
                if key.trim().eq_ignore_ascii_case("q") {
                    saw_q = true;
                    quality = parse_quality(value.trim());
                }
            }

            languages.push(Language { tag, quality });
        }

        // `sort_by` is stable: equal qualities keep header order.
        languages.sort_by(|a, b| b.quality.partial_cmp(&a.quality).unwrap_or(Ordering::Equal));

        AcceptLanguage { languages }
    }

    /// All parsed entries, sorted by quality descending (stable).
    #[must_use]
    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    /// Parsed entries with a quality greater than zero, in preference order.
    #[must_use]
    pub fn preferred_languages(&self) -> Vec<Language> {
        self.languages
            .iter()
            .filter(|language| language.quality > 0.0)
            .cloned()
            .collect()
    }

    /// Preferred tags (quality greater than zero), deduplicated
    /// case-insensitively while keeping the first occurrence.
    #[must_use]
    pub fn user_preferred_languages(&self) -> Vec<String> {
        let mut seen: Vec<String> = Vec::new();
        let mut preferred = Vec::new();

        for language in &self.languages {
            if language.quality <= 0.0 {
                continue;
            }
            let key = language.tag.to_ascii_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            preferred.push(language.tag.clone());
        }

        preferred
    }

    /// Choose the best entry from `available` for this header.
    ///
    /// Exact case-insensitive matches win. Otherwise the longest available
    /// tag that matches the user tag at a `-` boundary in either direction is
    /// chosen; ties keep the earlier available entry. `*` matches the first
    /// available entry. Returns `None` when nothing matches or `available` is
    /// empty. The returned string is the available entry as given.
    #[must_use]
    pub fn compatible_language_from(&self, available: &[&str]) -> Option<String> {
        let candidates: Vec<(String, &str)> = available
            .iter()
            .filter_map(|original| {
                let normalized = normalize_available(original);
                if normalized.is_empty() {
                    None
                } else {
                    Some((normalized, *original))
                }
            })
            .collect();

        let first_available = candidates.first()?.1;

        for language in &self.languages {
            if language.quality <= 0.0 {
                continue;
            }

            let tag = language.tag.to_ascii_lowercase();

            if tag == "*" {
                return Some(first_available.to_string());
            }

            if let Some((_, original)) = candidates.iter().find(|(name, _)| *name == tag) {
                return Some((*original).to_string());
            }

            let mut best: Option<(usize, &str)> = None;
            for (name, original) in &candidates {
                if boundary_prefix_match(&tag, name) {
                    let length = name.len();
                    match best {
                        Some((best_length, _)) if best_length >= length => {}
                        _ => best = Some((length, *original)),
                    }
                }
            }

            if let Some((_, original)) = best {
                return Some(original.to_string());
            }
        }

        None
    }
}

fn normalize_tag(raw: &str) -> String {
    raw.trim().replace('_', "-")
}

fn normalize_available(raw: &str) -> String {
    raw.trim().replace('_', "-").to_ascii_lowercase()
}

fn is_valid_tag(tag: &str) -> bool {
    if tag.is_empty() {
        return false;
    }
    let bytes = tag.as_bytes();
    if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return false;
    }
    tag.split('-')
        .all(|subtag| !subtag.is_empty() && subtag.bytes().all(is_tag_byte))
}

fn is_tag_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'*'
}

fn parse_quality(raw: &str) -> f32 {
    match raw.parse::<f32>() {
        Ok(value) if value.is_finite() && (0.0..=1.0).contains(&value) => {
            if value == 0.0 {
                0.0
            } else {
                value
            }
        }
        _ => 0.0,
    }
}

fn boundary_prefix_match(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let a_prefix = a.strip_prefix(b).is_some_and(|rest| rest.starts_with('-'));
    if a_prefix {
        return true;
    }
    b.strip_prefix(a).is_some_and(|rest| rest.starts_with('-'))
}
