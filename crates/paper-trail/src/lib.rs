//! Version snapshots, diffs and restore, shaped like the Ruby
//! [`paper_trail`](https://github.com/paper-trail-gem/paper_trail) gem.
//!
//! A [`Tracker`] records create, update and destroy events for JSON records in
//! a [`Store`]. Every event becomes a [`Version`] with a sequential id, a
//! snapshot of the record, a top-level field diff and a UTC timestamp. The
//! bundled [`MemoryStore`] is enough for tests and small tools; implement
//! [`Store`] to persist versions in a database or another backend.
//!
//! ```
//! use paper_trail::{Event, MemoryStore, Tracker};
//! use serde_json::json;
//!
//! let mut trail = Tracker::new(MemoryStore::new(), "Post");
//! let created = trail
//!     .create("1", json!({"title": "Draft", "published": false}))
//!     .expect("version is saved");
//! let updated = trail
//!     .update(
//!         "1",
//!         &json!({"title": "Draft", "published": false}),
//!         json!({"title": "Live", "published": true}),
//!     )
//!     .expect("version is saved");
//!
//! assert_eq!(updated.event, Event::Update);
//! assert_eq!(updated.changes.len(), 2);
//! assert_eq!(
//!     trail.restore(created.id).expect("version exists"),
//!     json!({"title": "Draft", "published": false})
//! );
//! assert_eq!(trail.versions("1").expect("store works").len(), 2);
//! ```
//!
//! # Limits
//!
//! - Records are JSON values. [`diff`] compares top-level fields only; a nested
//!   object or array that changes is recorded as one whole old/new value.
//! - There are no model macros, ORM hooks, `whodunnit` users, request metadata
//!   or callbacks. Call [`Tracker`] where you write the record.
//! - Versions live in the [`Store`] you choose. [`MemoryStore`] is not shared
//!   between trackers unless you pass the same store value; it is not a
//!   database.
//! - Timestamps are UTC. `create`, `update` and `destroy` read `Utc::now()`;
//!   the `_at` variants take an explicit timestamp for deterministic tests.
//! - Empty item ids are accepted and stored verbatim; this crate does not trim
//!   or validate ids, item types or actions.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The kind of record change stored in a [`Version`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    /// The record was created.
    Create,
    /// The record was updated.
    Update,
    /// The record was destroyed.
    Destroy,
}

impl Event {
    /// Lowercase event name used by the gem and in JSON: `"create"`,
    /// `"update"` or `"destroy"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Event::Create => "create",
            Event::Update => "update",
            Event::Destroy => "destroy",
        }
    }
}

/// One field's before/after values. `None` means the field was absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// Value before the event, or `None` when the field did not exist.
    pub before: Option<Value>,
    /// Value after the event, or `None` when the field was removed.
    pub after: Option<Value>,
}

/// Top-level field changes keyed by field name in sorted order.
pub type Changes = BTreeMap<String, Change>;

/// A saved version record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Version {
    /// Sequential version id assigned by the store.
    pub id: i64,
    /// Record type supplied to the tracker (for example `"Post"`).
    pub item_type: String,
    /// Record id supplied to the tracker.
    pub item_id: String,
    /// Event that produced this version.
    pub event: Event,
    /// Snapshot of the object: after state for create/update, before state for
    /// destroy.
    pub object: Value,
    /// Top-level field changes for this event.
    pub changes: Changes,
    /// UTC time when the version was created.
    pub created_at: DateTime<Utc>,
}

impl Version {
    /// Return the change for one top-level field, if that field changed.
    pub fn change(&self, field: &str) -> Option<&Change> {
        self.changes.get(field)
    }
}

/// A version before a store assigns its id.
#[derive(Debug, Clone, PartialEq)]
pub struct NewVersion {
    /// Record type supplied to the tracker.
    pub item_type: String,
    /// Record id supplied to the tracker.
    pub item_id: String,
    /// Event that produced this version.
    pub event: Event,
    /// Snapshot of the object.
    pub object: Value,
    /// Top-level field changes for this event.
    pub changes: Changes,
    /// UTC time when the version was created.
    pub created_at: DateTime<Utc>,
}

/// Errors returned by stores and trackers.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TrailError {
    /// A version with this id does not exist.
    #[error("version {0} was not found")]
    NotFound(i64),
    /// The backing store failed.
    #[error("store error: {0}")]
    Store(String),
}

/// Storage backend used by [`Tracker`].
///
/// Implementations assign ids in [`Store::insert`] and return matching
/// versions in ascending id order from [`Store::list`].
pub trait Store {
    /// Save a new version and return it with its assigned id.
    fn insert(&mut self, version: NewVersion) -> Result<Version, TrailError>;
    /// Look up one version by id.
    fn get(&self, id: i64) -> Result<Option<Version>, TrailError>;
    /// List versions for one record in ascending id order.
    fn list(&self, item_type: &str, item_id: &str) -> Result<Vec<Version>, TrailError>;
    /// Delete a version; return `true` only when it existed.
    fn delete(&mut self, id: i64) -> Result<bool, TrailError>;
}

/// In-memory [`Store`]. Ids start at 1 and increase even after deletes.
#[derive(Debug, Clone)]
pub struct MemoryStore {
    versions: Vec<Version>,
    next_id: i64,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    /// Create an empty store with the next id set to 1.
    pub fn new() -> Self {
        Self {
            versions: Vec::new(),
            next_id: 1,
        }
    }

    /// All stored versions in insertion order.
    pub fn all(&self) -> &[Version] {
        &self.versions
    }

    /// Number of stored versions across all records.
    pub fn len(&self) -> usize {
        self.versions.len()
    }

    /// `true` when the store has no versions.
    pub fn is_empty(&self) -> bool {
        self.versions.is_empty()
    }
}

impl Store for MemoryStore {
    fn insert(&mut self, version: NewVersion) -> Result<Version, TrailError> {
        let id = self.next_id.max(1);
        self.next_id = id
            .checked_add(1)
            .ok_or_else(|| TrailError::Store("version id overflow".to_owned()))?;
        let saved = Version {
            id,
            item_type: version.item_type,
            item_id: version.item_id,
            event: version.event,
            object: version.object,
            changes: version.changes,
            created_at: version.created_at,
        };
        self.versions.push(saved.clone());
        Ok(saved)
    }

    fn get(&self, id: i64) -> Result<Option<Version>, TrailError> {
        Ok(self
            .versions
            .iter()
            .find(|version| version.id == id)
            .cloned())
    }

    fn list(&self, item_type: &str, item_id: &str) -> Result<Vec<Version>, TrailError> {
        let mut versions: Vec<Version> = self
            .versions
            .iter()
            .filter(|version| version.item_type == item_type && version.item_id == item_id)
            .cloned()
            .collect();
        versions.sort_by_key(|version| version.id);
        Ok(versions)
    }

    fn delete(&mut self, id: i64) -> Result<bool, TrailError> {
        let Some(index) = self.versions.iter().position(|version| version.id == id) else {
            return Ok(false);
        };
        self.versions.remove(index);
        Ok(true)
    }
}

/// Compare two JSON values at the top level.
///
/// Two objects are compared key by key in sorted order; added, removed and
/// changed fields are recorded, unchanged fields are omitted. If either value
/// is not an object, equal values produce no changes and different values
/// produce one entry under the key `"$"`.
pub fn diff(before: &Value, after: &Value) -> Changes {
    let mut changes = Changes::new();
    match (before, after) {
        (Value::Object(before_map), Value::Object(after_map)) => {
            let mut keys = BTreeSet::new();
            keys.extend(before_map.keys());
            keys.extend(after_map.keys());
            for key in keys {
                match (before_map.get(key), after_map.get(key)) {
                    (None, Some(after_value)) => {
                        changes.insert(
                            key.clone(),
                            Change {
                                before: None,
                                after: Some(after_value.clone()),
                            },
                        );
                    }
                    (Some(before_value), None) => {
                        changes.insert(
                            key.clone(),
                            Change {
                                before: Some(before_value.clone()),
                                after: None,
                            },
                        );
                    }
                    (Some(before_value), Some(after_value)) if before_value != after_value => {
                        changes.insert(
                            key.clone(),
                            Change {
                                before: Some(before_value.clone()),
                                after: Some(after_value.clone()),
                            },
                        );
                    }
                    _ => {}
                }
            }
        }
        (before_value, after_value) if before_value == after_value => {}
        (before_value, after_value) => {
            changes.insert(
                "$".to_owned(),
                Change {
                    before: Some(before_value.clone()),
                    after: Some(after_value.clone()),
                },
            );
        }
    }
    changes
}

fn create_changes(after: &Value) -> Changes {
    let mut changes = Changes::new();
    match after {
        Value::Object(map) => {
            for (key, value) in map {
                changes.insert(
                    key.clone(),
                    Change {
                        before: None,
                        after: Some(value.clone()),
                    },
                );
            }
        }
        other => {
            changes.insert(
                "$".to_owned(),
                Change {
                    before: None,
                    after: Some(other.clone()),
                },
            );
        }
    }
    changes
}

fn destroy_changes(before: &Value) -> Changes {
    let mut changes = Changes::new();
    match before {
        Value::Object(map) => {
            for (key, value) in map {
                changes.insert(
                    key.clone(),
                    Change {
                        before: Some(value.clone()),
                        after: None,
                    },
                );
            }
        }
        other => {
            changes.insert(
                "$".to_owned(),
                Change {
                    before: Some(other.clone()),
                    after: None,
                },
            );
        }
    }
    changes
}

/// Record create, update and destroy versions for one item type.
#[derive(Debug, Clone)]
pub struct Tracker<S: Store> {
    store: S,
    item_type: String,
}

impl<S: Store> Tracker<S> {
    /// Create a tracker that stores versions of `item_type` in `store`.
    pub fn new(store: S, item_type: impl Into<String>) -> Self {
        Self {
            store,
            item_type: item_type.into(),
        }
    }

    /// Borrow the backing store.
    pub fn store(&self) -> &S {
        &self.store
    }

    /// Mutably borrow the backing store.
    pub fn store_mut(&mut self) -> &mut S {
        &mut self.store
    }

    /// Consume the tracker and return its store.
    pub fn into_store(self) -> S {
        self.store
    }

    /// Record a create event using the current UTC time.
    pub fn create(&mut self, item_id: &str, after: Value) -> Result<Version, TrailError> {
        self.create_at(item_id, after, Utc::now())
    }

    /// Record a create event with an explicit timestamp.
    pub fn create_at(
        &mut self,
        item_id: &str,
        after: Value,
        at: DateTime<Utc>,
    ) -> Result<Version, TrailError> {
        let changes = create_changes(&after);
        let version = NewVersion {
            item_type: self.item_type.clone(),
            item_id: item_id.to_owned(),
            event: Event::Create,
            object: after,
            changes,
            created_at: at,
        };
        self.store.insert(version)
    }

    /// Record an update event using the current UTC time.
    pub fn update(
        &mut self,
        item_id: &str,
        before: &Value,
        after: Value,
    ) -> Result<Version, TrailError> {
        self.update_at(item_id, before, after, Utc::now())
    }

    /// Record an update event with an explicit timestamp.
    pub fn update_at(
        &mut self,
        item_id: &str,
        before: &Value,
        after: Value,
        at: DateTime<Utc>,
    ) -> Result<Version, TrailError> {
        let changes = diff(before, &after);
        let version = NewVersion {
            item_type: self.item_type.clone(),
            item_id: item_id.to_owned(),
            event: Event::Update,
            object: after,
            changes,
            created_at: at,
        };
        self.store.insert(version)
    }

    /// Record a destroy event using the current UTC time.
    pub fn destroy(&mut self, item_id: &str, before: Value) -> Result<Version, TrailError> {
        self.destroy_at(item_id, before, Utc::now())
    }

    /// Record a destroy event with an explicit timestamp.
    pub fn destroy_at(
        &mut self,
        item_id: &str,
        before: Value,
        at: DateTime<Utc>,
    ) -> Result<Version, TrailError> {
        let changes = destroy_changes(&before);
        let version = NewVersion {
            item_type: self.item_type.clone(),
            item_id: item_id.to_owned(),
            event: Event::Destroy,
            object: before,
            changes,
            created_at: at,
        };
        self.store.insert(version)
    }

    /// All versions for one item id of this tracker's item type, ascending by
    /// id.
    pub fn versions(&self, item_id: &str) -> Result<Vec<Version>, TrailError> {
        self.store.list(&self.item_type, item_id)
    }

    /// Look up one version by id.
    pub fn version(&self, id: i64) -> Result<Option<Version>, TrailError> {
        self.store.get(id)
    }

    /// Return the stored snapshot for a version.
    ///
    /// For create and update versions this is the after state; for destroy
    /// versions it is the before state.
    pub fn restore(&self, id: i64) -> Result<Value, TrailError> {
        match self.store.get(id)? {
            Some(version) => Ok(version.object),
            None => Err(TrailError::NotFound(id)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn insert_reports_id_overflow_instead_of_reusing_ids() {
        let mut store = MemoryStore::new();
        store.next_id = i64::MAX;
        let version = NewVersion {
            item_type: "Post".to_owned(),
            item_id: "1".to_owned(),
            event: Event::Create,
            object: json!({"title": "Draft"}),
            changes: Changes::new(),
            created_at: Utc::now(),
        };

        assert_eq!(
            store.insert(version),
            Err(TrailError::Store("version id overflow".to_owned()))
        );
        assert!(store.is_empty());
        assert!(store.all().is_empty());
    }
}
