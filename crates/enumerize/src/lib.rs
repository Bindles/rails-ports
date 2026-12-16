#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Enum attributes shaped like the enumerize gem.
//!
//! ```
//! use enumerize::Enumerize;
//!
//! let status = Enumerize::new()
//!     .value("active", "active", Some("Active"))
//!     .value("archived", "archived", None);
//! assert!(status.valid_value("active"));
//! assert_eq!(status.label("active"), Some("Active"));
//! assert_eq!(status.label("archived"), Some("archived"));
//! assert!(status.predicate("archived", "archived"));
//! ```

/// One named value of an enum attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumValue {
    /// Name used by predicates and lookups.
    pub name: String,
    /// Stored value associated with the name.
    pub value: String,
    /// Display label, defaulting to the name when not set.
    pub label: String,
}

/// Definition of an enum attribute: named values with labels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Enumerize {
    values: Vec<EnumValue>,
}

impl Enumerize {
    /// Create an empty enum attribute definition.
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the number of defined values.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return true when no values are defined.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Add a value. The label falls back to the name when it is `None`.
    pub fn value(mut self, name: &str, value: &str, label: Option<&str>) -> Self {
        self.values.push(EnumValue {
            name: name.to_string(),
            value: value.to_string(),
            label: label.unwrap_or(name).to_string(),
        });
        self
    }

    /// Return all defined values in insertion order.
    pub fn values(&self) -> &[EnumValue] {
        &self.values
    }

    /// Find the first value with the given name.
    pub fn from_name(&self, name: &str) -> Option<&EnumValue> {
        self.values.iter().find(|entry| entry.name == name)
    }

    /// Find the first value with the given stored value.
    pub fn from_value(&self, value: &str) -> Option<&EnumValue> {
        self.values.iter().find(|entry| entry.value == value)
    }

    /// Return true when `value` is defined.
    pub fn valid_value(&self, value: &str) -> bool {
        self.from_value(value).is_some()
    }

    /// Return the label for a stored value, if defined.
    pub fn label(&self, value: &str) -> Option<&str> {
        self.from_value(value).map(|entry| entry.label.as_str())
    }

    /// Check whether a stored value is the named enum value.
    pub fn predicate(&self, value: &str, candidate: &str) -> bool {
        self.from_value(value)
            .is_some_and(|entry| entry.name == candidate)
    }

    /// Return ids of records whose stored value equals `value`, in input order.
    pub fn matching<'a>(&self, records: &[(&'a str, &'a str)], value: &str) -> Vec<&'a str> {
        records
            .iter()
            .filter(|(_, record_value)| *record_value == value)
            .map(|(id, _)| *id)
            .collect()
    }
}
