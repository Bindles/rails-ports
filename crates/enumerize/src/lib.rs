#![forbid(unsafe_code)]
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
    pub name: String,
    pub value: String,
    pub label: String,
}

/// Definition of an enum attribute: named values with labels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Enumerize {
    values: Vec<EnumValue>,
}

impl Enumerize {
    pub fn new() -> Self {
        Self::default()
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

    pub fn values(&self) -> &[EnumValue] {
        &self.values
    }

    pub fn from_name(&self, name: &str) -> Option<&EnumValue> {
        self.values.iter().find(|entry| entry.name == name)
    }

    pub fn from_value(&self, value: &str) -> Option<&EnumValue> {
        self.values.iter().find(|entry| entry.value == value)
    }

    pub fn valid_value(&self, value: &str) -> bool {
        self.from_value(value).is_some()
    }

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
