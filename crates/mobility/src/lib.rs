#![forbid(unsafe_code)]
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
use std::collections::HashMap;

/// Storage backend for translated attributes.
pub trait Backend {
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String>;
    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str);
    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool;
    fn locales(&self, id: u64) -> Vec<String>;
}

/// In-memory translation table keyed by id, locale and attribute.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryBackend {
    entries: HashMap<(u64, String, String), String>,
}

impl Backend for MemoryBackend {
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        self.entries
            .get(&(id, locale.to_string(), attribute.to_string()))
            .cloned()
    }

    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str) {
        self.entries.insert(
            (id, locale.to_string(), attribute.to_string()),
            value.to_string(),
        );
    }

    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        self.entries
            .remove(&(id, locale.to_string(), attribute.to_string()))
            .is_some()
    }

    fn locales(&self, id: u64) -> Vec<String> {
        let mut locales: Vec<String> = Vec::new();
        for (entry_id, locale, _) in self.entries.keys() {
            if *entry_id == id && !locales.contains(locale) {
                locales.push(locale.clone());
            }
        }
        locales.sort();
        locales
    }
}

/// Translation errors for empty keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MobilityError {
    EmptyLocale,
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mobility {
    backend: MemoryBackend,
    pub default_locale: String,
    pub fallbacks: Vec<String>,
}

impl Mobility {
    pub fn new(default_locale: &str) -> Self {
        Self {
            backend: MemoryBackend::default(),
            default_locale: default_locale.to_string(),
            fallbacks: Vec::new(),
        }
    }

    pub fn with_backend(backend: MemoryBackend, default_locale: &str) -> Self {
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

    pub fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        self.backend.delete(id, locale, attribute)
    }

    /// Locales that have at least one translation for this record, sorted.
    pub fn locales(&self, id: u64) -> Vec<String> {
        self.backend.locales(id)
    }
}
