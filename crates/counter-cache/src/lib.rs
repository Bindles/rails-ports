#![forbid(unsafe_code)]
//! Counter caches shaped like counter_culture.
//!
//! ```
//! use counter_cache::{CounterCache, CounterConfig};
//!
//! let mut cache = CounterCache::new();
//! cache.add_config(CounterConfig::new("comments_count"));
//! cache.increment("comments_count", 10).unwrap();
//! cache.increment("comments_count", 10).unwrap();
//! assert_eq!(cache.count("comments_count", 10), 2);
//! cache.decrement("comments_count", 10).unwrap();
//! assert_eq!(cache.count("comments_count", 10), 1);
//! ```
use std::collections::HashMap;

/// One counter column and an optional condition on the child record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterConfig {
    pub column: String,
    pub condition: Option<(String, String)>,
}

impl CounterConfig {
    pub fn new(column: &str) -> Self {
        Self {
            column: column.to_string(),
            condition: None,
        }
    }

    pub fn condition(mut self, attribute: &str, value: &str) -> Self {
        self.condition = Some((attribute.to_string(), value.to_string()));
        self
    }
}

/// A child record with a parent id and attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub attrs: Vec<(String, String)>,
}

impl Record {
    pub fn new(id: u64, parent_id: u64) -> Self {
        Self {
            id,
            parent_id: Some(parent_id),
            attrs: Vec::new(),
        }
    }

    pub fn attr(mut self, key: &str, value: &str) -> Self {
        self.attrs.push((key.to_string(), value.to_string()));
        self
    }

    pub fn attr_value(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// Counter cache errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterError {
    UnknownColumn(String),
    MissingParent,
    Underflow,
}

impl std::fmt::Display for CounterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownColumn(name) => write!(f, "no counter config for: {name}"),
            Self::MissingParent => f.write_str("record has no parent id"),
            Self::Underflow => f.write_str("counter cannot go below zero"),
        }
    }
}

impl std::error::Error for CounterError {}

/// In-memory counter cache keyed by column and parent id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CounterCache {
    configs: Vec<CounterConfig>,
    counts: HashMap<(String, u64), i64>,
}

impl CounterCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_config(&mut self, config: CounterConfig) {
        self.configs.push(config);
    }

    pub fn increment(&mut self, column: &str, parent_id: u64) -> Result<i64, CounterError> {
        self.ensure_column(column)?;
        let value = self
            .counts
            .entry((column.to_string(), parent_id))
            .or_insert(0);
        *value += 1;
        Ok(*value)
    }

    pub fn decrement(&mut self, column: &str, parent_id: u64) -> Result<i64, CounterError> {
        self.ensure_column(column)?;
        if self.count(column, parent_id) == 0 {
            return Err(CounterError::Underflow);
        }
        let value = self
            .counts
            .entry((column.to_string(), parent_id))
            .or_insert(0);
        *value -= 1;
        Ok(*value)
    }

    pub fn count(&self, column: &str, parent_id: u64) -> i64 {
        self.counts
            .get(&(column.to_string(), parent_id))
            .copied()
            .unwrap_or(0)
    }

    /// Rebuild one counter column from records. Atomic: an error leaves counts unchanged.
    pub fn rebuild<'a>(
        &mut self,
        column: &str,
        records: impl IntoIterator<Item = &'a Record>,
    ) -> Result<usize, CounterError> {
        let config = self.config(column)?.clone();
        let mut new_counts: HashMap<u64, i64> = HashMap::new();
        let mut matched = 0;
        for record in records {
            if !matches(&config, record) {
                continue;
            }
            let parent_id = record.parent_id.ok_or(CounterError::MissingParent)?;
            *new_counts.entry(parent_id).or_insert(0) += 1;
            matched += 1;
        }
        self.counts.retain(|(name, _), _| name != column);
        for (parent_id, value) in new_counts {
            self.counts.insert((column.to_string(), parent_id), value);
        }
        Ok(matched)
    }

    /// Apply one added or removed child to every matching counter config.
    /// Returns the counter columns that changed.
    pub fn apply(&mut self, record: &Record, added: bool) -> Result<Vec<String>, CounterError> {
        let parent_id = record.parent_id.ok_or(CounterError::MissingParent)?;
        let columns: Vec<String> = self
            .configs
            .iter()
            .filter(|config| matches(config, record))
            .map(|config| config.column.clone())
            .collect();
        if columns.is_empty() {
            return Err(CounterError::UnknownColumn(
                "no counter config matches the record".to_string(),
            ));
        }
        for column in &columns {
            if added {
                self.increment(column, parent_id)?;
            } else {
                self.decrement(column, parent_id)?;
            }
        }
        Ok(columns)
    }

    fn ensure_column(&self, column: &str) -> Result<(), CounterError> {
        if self.configs.iter().any(|config| config.column == column) {
            Ok(())
        } else {
            Err(CounterError::UnknownColumn(column.to_string()))
        }
    }

    fn config(&self, column: &str) -> Result<&CounterConfig, CounterError> {
        self.configs
            .iter()
            .find(|config| config.column == column)
            .ok_or_else(|| CounterError::UnknownColumn(column.to_string()))
    }
}

fn matches(config: &CounterConfig, record: &Record) -> bool {
    match &config.condition {
        Some((attribute, value)) => record.attr_value(attribute) == Some(value.as_str()),
        None => true,
    }
}
