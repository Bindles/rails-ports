//! Slug generation, uniqueness and history for Rust, shaped like the
//! [`friendly_id`](https://github.com/norman/friendly_id) gem.
//!
//! [`Slugger`] turns text into a URL-safe slug, truncates it at a word
//! boundary when a maximum length is set, avoids reserved words, and appends
//! `-2`, `-3`, ... until the slug is unique. [`SlugHistory`] keeps an
//! in-memory record of every slug a record has ever had, so an old URL still
//! resolves after a rename.
//!
//! ```
//! use friendly_id::{SlugHistory, Slugger};
//!
//! let slugger = Slugger::new().max_length(40).reserved(&["new", "admin"]);
//! assert_eq!(slugger.slugify("Café Münster!"), "cafe-munster");
//! assert_eq!(slugger.slugify("New"), "new"); // slugify never applies reserved words
//! assert_eq!(slugger.unique("New", &[]), "new-2");
//! assert_eq!(slugger.unique("Hello World", &["hello-world".into()]), "hello-world-2");
//!
//! let mut history = SlugHistory::new();
//! assert_eq!(history.create(1, "Hello, World!"), "hello-world");
//! assert_eq!(history.change(1, "Hello, Rust!"), Ok("hello-rust".into()));
//! assert_eq!(history.find("hello-world"), Some(1)); // old slug still resolves
//! assert_eq!(history.find("hello-rust"), Some(1));
//! assert_eq!(history.current(1), Some("hello-rust"));
//! ```
//!
//! # Behaviour
//!
//! - Slug text comes from [`inflector::parameterize`] with the configured
//!   separator: ASCII transliteration, lowercasing, runs of non-alphanumeric
//!   characters collapsed to the separator, and leading/trailing separators
//!   removed.
//! - [`Slugger::slugify`] applies the length limit but not reserved words or
//!   uniqueness. With a maximum length it keeps whole words while they fit,
//!   hard-cuts when the first word alone is too long, and trims trailing
//!   separators.
//! - [`Slugger::unique`] falls back to `"record"` when the text yields an
//!   empty slug, treats reserved words and `taken` entries (trimmed,
//!   case-insensitive) as unavailable, and tries `{base}{separator}2`,
//!   `{base}{separator}3`, ... starting at 2. When `max_length` leaves no room
//!   for a base, the numeric suffix is truncated to fit instead (for example
//!   `max_length(1)` gives `"2"`). `max_length(0)` yields `""`.
//! - [`SlugHistory`] never reuses a historical slug and excludes the record's
//!   own current slug when changing, so changing to the same text is a no-op.
//!
//! # Divergences and limits
//!
//! - The port covers the pure core of FriendlyId: slugging, sequence
//!   suffixes, reserved words and slug history. There is no ORM integration
//!   (ActiveRecord-style `find` by slug is up to the caller via
//!   [`SlugHistory::find`]), no scoped slugs, and no translations/locales
//!   beyond `deunicode` transliteration.
//! - Slugs are transient candidate sets kept in memory (`HashMap`/`BTreeSet`),
//!   not persisted; a database-backed store is a separate adapter concern.
//! - Collision suffixes use the configured separator
//!   (`post_2` with `separator("_")`), not a hard-coded `-`.
//! - If the candidate space is exhausted (for example `max_length(1)` with
//!   every digit taken), [`Slugger::unique`] returns an empty string after
//!   10,000 attempts rather than loop forever.
//! - A separator is expected to be punctuation (default `"-"`); an
//!   alphanumeric separator is allowed but can also split words that contain
//!   it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::{BTreeSet, HashMap};

use thiserror::Error;

/// Default separator between slug words.
const DEFAULT_SEPARATOR: &str = "-";
/// Base used by [`Slugger::unique`] when the input yields no characters.
const FALLBACK_BASE: &str = "record";
/// Upper bound on sequence attempts for [`Slugger::unique`].
const MAX_UNIQUE_ATTEMPTS: u64 = 10_000;

/// Builds and de-duplicates URL slugs.
///
/// ```
/// use friendly_id::Slugger;
///
/// let slugger = Slugger::new().reserved(&["new"]);
/// assert_eq!(slugger.slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugger.unique("new", &[]), "new-2");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slugger {
    separator: String,
    max_length: Option<usize>,
    reserved: BTreeSet<String>,
}

impl Slugger {
    /// Creates a slugger with separator `"-"`, no length limit and no
    /// reserved words.
    pub fn new() -> Slugger {
        Slugger {
            separator: DEFAULT_SEPARATOR.to_string(),
            max_length: None,
            reserved: BTreeSet::new(),
        }
    }

    /// Sets the word separator. An empty string falls back to `"-"`.
    pub fn separator(mut self, separator: &str) -> Slugger {
        self.separator = if separator.is_empty() {
            DEFAULT_SEPARATOR.to_string()
        } else {
            separator.to_string()
        };
        self
    }

    /// Limits slugs to `max` characters (Unicode scalar values).
    ///
    /// Zero means every slug is empty.
    pub fn max_length(mut self, max: usize) -> Slugger {
        self.max_length = Some(max);
        self
    }

    /// Adds reserved slugs. Each word is normalized with the current separator
    /// and lowercased before it is stored; repeats are ignored.
    pub fn reserved(mut self, words: &[&str]) -> Slugger {
        for word in words {
            let normalized = inflector::parameterize(word, &self.separator);
            if !normalized.is_empty() {
                self.reserved.insert(normalized);
            }
        }
        self
    }

    /// Returns true when `slug` (trimmed, compared case-insensitively) is a
    /// reserved word.
    pub fn is_reserved(&self, slug: &str) -> bool {
        self.reserved.contains(&slug.trim().to_lowercase())
    }

    /// Turns `text` into a lowercase ASCII slug with the configured separator.
    ///
    /// Applies `max_length` but not reserved words or uniqueness. Text with no
    /// alphanumeric characters yields `""`.
    pub fn slugify(&self, text: &str) -> String {
        let slug = inflector::parameterize(text, &self.separator);
        match self.max_length {
            Some(max) => self.truncate(&slug, max),
            None => slug,
        }
    }

    /// Returns a slug for `text` that is neither reserved nor in `taken`.
    ///
    /// `taken` entries are trimmed and compared case-insensitively. When the
    /// base slug is unavailable, tries `{base}{separator}2`,
    /// `{base}{separator}3`, ... until one is free. Empty input falls back to
    /// `"record"`. With a tight `max_length`, the base is shortened so the
    /// suffix fits; if no room is left for a base, the numeric suffix is
    /// truncated to fit (`max_length(1)` gives `"2"`). `max_length(0)` returns
    /// `""`.
    ///
    /// ```
    /// use friendly_id::Slugger;
    ///
    /// let slugger = Slugger::new();
    /// assert_eq!(slugger.unique("Hello World", &[]), "hello-world");
    /// assert_eq!(
    ///     slugger.unique("Hello World", &["hello-world".into()]),
    ///     "hello-world-2"
    /// );
    /// assert_eq!(
    ///     slugger.unique("Hello World", &["hello-world".into(), "hello-world-2".into()]),
    ///     "hello-world-3"
    /// );
    /// assert_eq!(slugger.unique("!!!", &[]), "record");
    /// ```
    pub fn unique(&self, text: &str, taken: &[String]) -> String {
        if self.max_length == Some(0) {
            return String::new();
        }

        let taken: BTreeSet<String> = taken
            .iter()
            .map(|slug| slug.trim().to_lowercase())
            .collect();

        let mut base = self.slugify(text);
        if base.is_empty() {
            base = self.slugify(FALLBACK_BASE);
        }

        if self.is_available(&base, &taken) {
            return base;
        }

        for counter in 2u64..(2 + MAX_UNIQUE_ATTEMPTS) {
            let candidate = self.with_suffix(&base, counter);
            if self.is_available(&candidate, &taken) {
                return candidate;
            }
        }

        String::new()
    }

    /// Truncates a non-empty slug to at most `max` chars, keeping whole words
    /// when possible.
    fn truncate(&self, slug: &str, max: usize) -> String {
        if max == 0 || slug.is_empty() {
            return String::new();
        }
        if slug.chars().count() <= max {
            return slug.to_string();
        }

        let separator_len = self.separator.chars().count();
        let mut out = String::new();
        let mut used = 0usize;

        for word in slug.split(&self.separator).filter(|word| !word.is_empty()) {
            let word_len = word.chars().count();
            let extra = if out.is_empty() {
                word_len
            } else {
                separator_len + word_len
            };

            if used + extra <= max {
                if !out.is_empty() {
                    out.push_str(&self.separator);
                }
                out.push_str(word);
                used += extra;
            } else {
                if out.is_empty() {
                    // The first word alone is too long: hard-cut it.
                    out.extend(word.chars().take(max));
                }
                break;
            }
        }

        self.trim_trailing_separators(&mut out);
        out
    }

    /// Builds the candidate for sequence number `counter`.
    fn with_suffix(&self, base: &str, counter: u64) -> String {
        let suffix = format!("{}{counter}", self.separator);
        match self.max_length {
            None => format!("{base}{suffix}"),
            Some(0) => String::new(),
            Some(max) => {
                let suffix_len = suffix.chars().count();
                if suffix_len >= max {
                    // Too little room for the separator plus a base: keep as
                    // many digits as fit (max 1 with counter 2 gives "2").
                    let digits = counter.to_string();
                    digits.chars().take(max).collect()
                } else {
                    let shortened = self.truncate(base, max - suffix_len);
                    format!("{shortened}{suffix}")
                }
            }
        }
    }

    fn is_available(&self, candidate: &str, taken: &BTreeSet<String>) -> bool {
        !candidate.is_empty()
            && !self.is_reserved(candidate)
            && !taken.contains(&candidate.trim().to_lowercase())
    }

    fn trim_trailing_separators(&self, value: &mut String) {
        while !value.is_empty() && value.ends_with(&self.separator) {
            let new_len = value.len() - self.separator.len();
            value.truncate(new_len);
        }
    }
}

impl Default for Slugger {
    fn default() -> Slugger {
        Slugger::new()
    }
}

/// Errors from [`SlugHistory`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FriendlyIdError {
    /// `change` was called for an id that has never been created.
    #[error("unknown record: {0}")]
    UnknownRecord(u64),
}

/// In-memory slug registry with history.
///
/// Every slug a record has ever had stays mapped to that record, so old URLs
/// keep resolving after a rename. Historical slugs are never handed out to
/// another record.
///
/// ```
/// use friendly_id::SlugHistory;
///
/// let mut history = SlugHistory::new();
/// assert_eq!(history.create(1, "Hello World"), "hello-world");
/// assert_eq!(history.create(2, "Hello World"), "hello-world-2");
/// assert_eq!(history.change(1, "Welcome"), Ok("welcome".into()));
/// assert_eq!(history.find("hello-world"), Some(1));
/// assert_eq!(history.find("hello-world-2"), Some(2));
/// assert_eq!(history.find("welcome"), Some(1));
/// assert_eq!(history.current(1), Some("welcome"));
/// assert_eq!(history.change(9, "Nobody"), Err(friendly_id::FriendlyIdError::UnknownRecord(9)));
/// ```
#[derive(Debug, Clone)]
pub struct SlugHistory {
    slugger: Slugger,
    current: HashMap<u64, String>,
    history: HashMap<String, u64>,
}

impl SlugHistory {
    /// Creates an empty history with the default [`Slugger`].
    pub fn new() -> SlugHistory {
        SlugHistory::with_slugger(Slugger::new())
    }

    /// Creates an empty history with a custom [`Slugger`].
    pub fn with_slugger(slugger: Slugger) -> SlugHistory {
        SlugHistory {
            slugger,
            current: HashMap::new(),
            history: HashMap::new(),
        }
    }

    /// Generates and records a unique slug for `id`.
    ///
    /// All current and historical slugs are treated as taken, so a historical
    /// slug is never reused by a new record. Calling `create` for an `id` that
    /// already exists replaces its current slug; earlier slugs stay resolvable
    /// through [`SlugHistory::find`].
    pub fn create(&mut self, id: u64, text: &str) -> String {
        let taken: Vec<String> = self.history.keys().cloned().collect();
        let slug = self.slugger.unique(text, &taken);
        self.current.insert(id, slug.clone());
        self.history.insert(slug.clone(), id);
        slug
    }

    /// Changes the slug for `id`, keeping the old slug in history.
    ///
    /// Returns [`FriendlyIdError::UnknownRecord`] when `id` has never been
    /// created. When the requested text produces the record's current slug,
    /// that slug is returned unchanged (no sequence suffix is added). A new
    /// slug is generated against all slugs except the record's own current
    /// slug.
    pub fn change(&mut self, id: u64, text: &str) -> Result<String, FriendlyIdError> {
        let Some(old_slug) = self.current.get(&id).cloned() else {
            return Err(FriendlyIdError::UnknownRecord(id));
        };

        let desired = self.slugger.slugify(text);
        if !desired.is_empty() && desired == old_slug {
            return Ok(old_slug);
        }

        let taken: Vec<String> = self
            .history
            .keys()
            .filter(|slug| slug.as_str() != old_slug.as_str())
            .cloned()
            .collect();
        let slug = self.slugger.unique(text, &taken);

        if slug == old_slug {
            return Ok(old_slug);
        }

        self.history.insert(slug.clone(), id);
        self.current.insert(id, slug.clone());
        Ok(slug)
    }

    /// Resolves a current or historical slug to its record id.
    pub fn find(&self, slug: &str) -> Option<u64> {
        self.history.get(slug).copied()
    }

    /// Returns the current slug for `id`, if the record exists.
    pub fn current(&self, id: u64) -> Option<&str> {
        self.current.get(&id).map(String::as_str)
    }

    /// Returns the configured slugger.
    pub fn slugger(&self) -> &Slugger {
        &self.slugger
    }
}

impl Default for SlugHistory {
    fn default() -> SlugHistory {
        SlugHistory::new()
    }
}
