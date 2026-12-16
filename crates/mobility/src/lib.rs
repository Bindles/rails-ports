#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Translated attributes shaped like the mobility gem.
//!
//! ```
//! use mobility::Mobility;
//!
//! let mut mobility = Mobility::new("en").add_fallback("fr");
//! mobility.write(1, "en", "title", "Hello").unwrap();
//! mobility.write(1, "fr", "title", "Bonjour").unwrap();
//! assert_eq!(mobility.read(1, "fr", "title").as_deref(), Some("Bonjour"));
//! assert_eq!(
//!     mobility.read_with_fallback(1, "de", "title").as_deref(),
//!     Some("Bonjour")
//! );
//! ```
use std::collections::{BTreeSet, HashMap};

/// Storage backend for translated attributes.
pub trait Backend {
    /// Read the stored value for one record, locale and attribute.
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String>;
    /// Store or replace a value for one record, locale and attribute.
    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str);
    /// Remove a translation and return whether a value existed.
    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool;
    /// Return all locales that have a translation for the record.
    fn locales(&self, id: u64) -> Vec<String>;
}

/// In-memory translation table keyed by id, locale and attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryBackend {
    entries: HashMap<u64, HashMap<String, HashMap<String, String>>>,
}

impl Backend for MemoryBackend {
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        self.entries.get(&id)?.get(locale)?.get(attribute).cloned()
    }

    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str) {
        self.entries
            .entry(id)
            .or_default()
            .entry(locale.to_string())
            .or_default()
            .insert(attribute.to_string(), value.to_string());
    }

    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        let Some(locales) = self.entries.get_mut(&id) else {
            return false;
        };
        let Some(attributes) = locales.get_mut(locale) else {
            return false;
        };
        let removed = attributes.remove(attribute).is_some();
        if attributes.is_empty() {
            locales.remove(locale);
        }
        if locales.is_empty() {
            self.entries.remove(&id);
        }
        removed
    }

    fn locales(&self, id: u64) -> Vec<String> {
        self.entries
            .get(&id)
            .map(|locales| {
                locales
                    .keys()
                    .cloned()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Translation errors for empty keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MobilityError {
    /// The locale argument was an empty string.
    EmptyLocale,
    /// The attribute argument was an empty string.
    EmptyAttribute,
}

impl std::fmt::Display for MobilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyLocale => f.write_str("locale is empty"),
            Self::EmptyAttribute => f.write_str("attribute is empty"),
        }
    }
}

impl std::error::Error for MobilityError {}

/// Translated attributes with a default locale and fallback order.
///
/// `Mobility` defaults to [`MemoryBackend`], so `Mobility` and
/// `Mobility<MemoryBackend>` name the same type. Pass another [`Backend`]
/// implementation to [`Mobility::with_backend`] to store translations
/// elsewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mobility<B = MemoryBackend> {
    backend: B,
    /// Locale used last when no requested or fallback translation exists.
    pub default_locale: String,
    /// Fallback locales checked in order before the default locale.
    pub fallbacks: Vec<String>,
}

impl Mobility<MemoryBackend> {
    /// Create an empty in-memory store with the given default locale.
    pub fn new(default_locale: &str) -> Self {
        Self {
            backend: MemoryBackend::default(),
            default_locale: default_locale.to_string(),
            fallbacks: Vec::new(),
        }
    }
}

impl<B: Backend> Mobility<B> {
    /// Wrap an existing backend with the given default locale.
    pub fn with_backend(backend: B, default_locale: &str) -> Self {
        Self {
            backend,
            default_locale: default_locale.to_string(),
            fallbacks: Vec::new(),
        }
    }

    /// Add one fallback locale. Duplicate locales are ignored.
    pub fn add_fallback(mut self, locale: &str) -> Self {
        if !self.fallbacks.iter().any(|entry| entry == locale) {
            self.fallbacks.push(locale.to_string());
        }
        self
    }

    /// Store a translation after rejecting an empty locale or attribute.
    ///
    /// Empty values are allowed. Failed validation does not change the backend.
    pub fn write(
        &mut self,
        id: u64,
        locale: &str,
        attribute: &str,
        value: &str,
    ) -> Result<(), MobilityError> {
        if locale.is_empty() {
            return Err(MobilityError::EmptyLocale);
        }
        if attribute.is_empty() {
            return Err(MobilityError::EmptyAttribute);
        }
        self.backend.write(id, locale, attribute, value);
        Ok(())
    }

    /// Read a translation for exactly the requested locale, without fallbacks.
    pub fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        self.backend.read(id, locale, attribute)
    }

    /// Read the locale, then configured fallbacks in order, then the default locale.
    pub fn read_with_fallback(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        if let Some(value) = self.backend.read(id, locale, attribute) {
            return Some(value);
        }
        for fallback in &self.fallbacks {
            if let Some(value) = self.backend.read(id, fallback, attribute) {
                return Some(value);
            }
        }
        if locale != self.default_locale {
            return self.backend.read(id, &self.default_locale, attribute);
        }
        None
    }

    /// Remove a translation and return whether one was present.
    pub fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        self.backend.delete(id, locale, attribute)
    }

    /// Locales that have at least one translation for this record, sorted.
    pub fn locales(&self, id: u64) -> Vec<String> {
        self.backend.locales(id)
    }
}
