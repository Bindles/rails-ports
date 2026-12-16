#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Structured diffs and patches for JSON values, shaped like Python's
//! [`deepdiff`](https://pypi.org/project/deepdiff/).
//!
//! [`diff`] walks two `serde_json::Value` documents and reports added, removed
//! and changed values with deterministic paths. [`patch`] applies such a list
//! of diffs in order to a clone of the input value.
//!
//! ```
//! use deepdiff::{diff, patch};
//! use serde_json::json;
//!
//! let old = json!({"user": {"name": "Ada", "age": 36}, "tags": ["rust", "axum"]});
//! let new = json!({"user": {"name": "Ada"}, "tags": ["rust", "axum", "python"]});
//!
//! let diffs = diff(&old, &new);
//! assert_eq!(diffs[0].path, "root['tags'][2]");
//! assert_eq!(diffs[1].path, "root['user']['age']");
//! assert_eq!(patch(&old, &diffs).unwrap(), new);
//! ```
//!
//! # Paths
//!
//! The root value is `root`. An object member appends `['key']` with `'` and
//! `\` inside the key escaped as `\'` and `\\`. An array element appends
//! `[N]`, where `N` is a zero-based index. Examples: `root['a']['b']`,
//! `root['items'][2]`, `root['it\'s']`.
//!
//! # Behaviour
//!
//! - Objects are compared key by key in byte-wise sorted key order. Keys only
//!   in the new value give [`DiffKind::Added`], keys only in the old value give
//!   [`DiffKind::Removed`], keys in both values recurse or give
//!   [`DiffKind::Changed`] at leaves.
//! - Arrays are compared index by index up to the shorter length. Extra
//!   elements in the new array give `Added` diffs in ascending index order.
//!   Extra elements in the old array give `Removed` diffs in **descending**
//!   index order (highest old index first), so that the list applies in order
//!   with [`patch`] and every removal path refers to the old array.
//! - Values of different JSON kinds (or equal kinds that are not both objects
//!   or both arrays) give a single `Changed` diff at the current path.
//!   Numbers compare by `serde_json::Value` equality, so `1` and `1.0` differ.
//! - `Diff` prints as `"{path}: {old} => {new}"` for changes,
//!   `"{path}: added {new}"` for additions and `"{path}: removed {old}"` for
//!   removals, with compact JSON for the values.
//!
//! # Limits
//!
//! - Only JSON values are supported. There are no sets, dates, custom objects,
//!   Python-style operators or `ignore_order` / `significant_digits` options.
//! - Comparison is exact: no epsilon for floats, no type coercion, no
//!   normalization of `-0.0` and `0.0`.
//! - Path parsing accepts only the syntax produced by [`diff`]: `root`
//!   followed by `['...']` (with `\'` and `\\` escapes) and `[N]` segments.
//! - Patches apply sequentially. Hidden removals that would refer to elements
//!   already shifted by a previous removal are not re-indexed.

use std::collections::BTreeSet;
use std::fmt;

use serde_json::Value;
use thiserror::Error;

/// The kind of change recorded at a path.
#[derive(Debug, Clone, PartialEq)]
pub enum DiffKind {
    /// A value present only in the new document.
    Added(Value),
    /// A value present only in the old document.
    Removed(Value),
    /// A value present in both documents with a different value.
    Changed {
        /// Value in the old document.
        old: Value,
        /// Value in the new document.
        new: Value,
    },
}

/// One change between two JSON documents.
#[derive(Debug, Clone, PartialEq)]
pub struct Diff {
    /// Path of the changed location, starting with `root`.
    pub path: String,
    /// What happened at `path`.
    pub kind: DiffKind,
}

impl fmt::Display for Diff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            DiffKind::Added(new) => write!(f, "{}: added {}", self.path, new),
            DiffKind::Removed(old) => write!(f, "{}: removed {}", self.path, old),
            DiffKind::Changed { old, new } => {
                write!(f, "{}: {} => {}", self.path, old, new)
            }
        }
    }
}

/// Errors returned by [`patch`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PatchError {
    /// The path text cannot be parsed, or a diff tries to add or remove the
    /// root value.
    #[error("invalid patch path: {0}")]
    InvalidPath(String),
    /// The path is valid but the target key or array index does not exist.
    #[error("path not found: {0}")]
    PathNotFound(String),
    /// A path segment was applied to a container of the wrong kind.
    #[error("type mismatch at {path}: {message}")]
    TypeMismatch {
        /// Path of the container where the mismatch was found.
        path: String,
        /// Short description of what was expected and what was found.
        message: String,
    },
}

/// Compute the differences between `old` and `new`.
///
/// The returned diffs are ordered deterministically: object keys in sorted
/// order, array indices ascending for changes and added tail elements,
/// descending for removed tail elements. Equal documents give an empty list.
pub fn diff(old: &Value, new: &Value) -> Vec<Diff> {
    let mut diffs = Vec::new();
    diff_at("root", old, new, &mut diffs);
    diffs
}

fn diff_at(path: &str, old: &Value, new: &Value, diffs: &mut Vec<Diff>) {
    match (old, new) {
        (Value::Object(old_map), Value::Object(new_map)) => {
            let mut keys: BTreeSet<&str> = BTreeSet::new();
            keys.extend(old_map.keys().map(String::as_str));
            keys.extend(new_map.keys().map(String::as_str));
            for key in keys {
                let child = format!("{path}{}", key_segment(key));
                match (old_map.get(key), new_map.get(key)) {
                    (None, Some(new_value)) => diffs.push(Diff {
                        path: child,
                        kind: DiffKind::Added(new_value.clone()),
                    }),
                    (Some(old_value), None) => diffs.push(Diff {
                        path: child,
                        kind: DiffKind::Removed(old_value.clone()),
                    }),
                    (Some(old_value), Some(new_value)) => {
                        diff_at(&child, old_value, new_value, diffs);
                    }
                    (None, None) => {}
                }
            }
        }
        (Value::Array(old_items), Value::Array(new_items)) => {
            let common = old_items.len().min(new_items.len());
            for index in 0..common {
                let child = format!("{path}[{index}]");
                diff_at(&child, &old_items[index], &new_items[index], diffs);
            }
            if new_items.len() > old_items.len() {
                for (index, item) in new_items.iter().enumerate().skip(common) {
                    diffs.push(Diff {
                        path: format!("{path}[{index}]"),
                        kind: DiffKind::Added(item.clone()),
                    });
                }
            } else if old_items.len() > new_items.len() {
                // Highest old index first: in-order patching then removes the
                // right elements, with paths referring to the old array.
                for (index, item) in old_items.iter().enumerate().skip(common).rev() {
                    diffs.push(Diff {
                        path: format!("{path}[{index}]"),
                        kind: DiffKind::Removed(item.clone()),
                    });
                }
            }
        }
        _ => {
            if old != new {
                diffs.push(Diff {
                    path: path.to_string(),
                    kind: DiffKind::Changed {
                        old: old.clone(),
                        new: new.clone(),
                    },
                });
            }
        }
    }
}

/// Apply `diffs` in order to a clone of `value`.
///
/// The input value is never changed. `Changed` on the path `root` replaces the
/// whole value. `Added` and `Removed` on `root` return
/// [`PatchError::InvalidPath`].
///
/// # Errors
///
/// - [`PatchError::InvalidPath`] when a diff path is malformed or tries to add
///   or remove the root.
/// - [`PatchError::PathNotFound`] when a parent or target key/index is
///   missing, or an added array index is greater than the array length.
/// - [`PatchError::TypeMismatch`] when a path segment meets a value of the
///   wrong kind. The error `path` is the container path where the mismatch was
///   found.
pub fn patch(value: &Value, diffs: &[Diff]) -> Result<Value, PatchError> {
    let mut root = value.clone();
    for diff in diffs {
        let segments = parse_path(&diff.path)?;
        apply(&mut root, &segments, diff)?;
    }
    Ok(root)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Segment {
    Key(String),
    Index(usize),
}

fn parse_path(path: &str) -> Result<Vec<Segment>, PatchError> {
    let invalid = || PatchError::InvalidPath(path.to_string());
    let rest = path.strip_prefix("root").ok_or_else(invalid)?;
    let mut chars = rest.chars().peekable();
    let mut segments = Vec::new();

    while let Some(next) = chars.peek().copied() {
        if next != '[' {
            return Err(invalid());
        }
        chars.next();

        match chars.peek().copied() {
            Some('\'') => {
                chars.next();
                let mut key = String::new();
                let mut closed = false;
                while let Some(ch) = chars.next() {
                    match ch {
                        '\\' => match chars.next() {
                            Some('\'') => key.push('\''),
                            Some('\\') => key.push('\\'),
                            _ => return Err(invalid()),
                        },
                        '\'' => {
                            if chars.next() == Some(']') {
                                closed = true;
                                break;
                            }
                            return Err(invalid());
                        }
                        other => key.push(other),
                    }
                }
                if !closed {
                    return Err(invalid());
                }
                segments.push(Segment::Key(key));
            }
            Some(first) if first.is_ascii_digit() => {
                let mut digits = String::new();
                while let Some(ch) = chars.peek().copied() {
                    if ch.is_ascii_digit() {
                        digits.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if chars.next() != Some(']') {
                    return Err(invalid());
                }
                let index = digits.parse::<usize>().map_err(|_| invalid())?;
                segments.push(Segment::Index(index));
            }
            _ => return Err(invalid()),
        }
    }

    Ok(segments)
}

fn apply(root: &mut Value, segments: &[Segment], diff: &Diff) -> Result<(), PatchError> {
    let Some((last, parents)) = segments.split_last() else {
        return match &diff.kind {
            DiffKind::Changed { new, .. } => {
                *root = new.clone();
                Ok(())
            }
            _ => Err(PatchError::InvalidPath(
                "cannot add or remove root".to_string(),
            )),
        };
    };

    let mut current = root;
    let mut parent_path = String::from("root");
    for segment in parents {
        match segment {
            Segment::Key(key) => match current {
                Value::Object(map) => match map.get_mut(key) {
                    Some(next) => {
                        parent_path = format!("{parent_path}{}", key_segment(key));
                        current = next;
                    }
                    None => return Err(PatchError::PathNotFound(diff.path.clone())),
                },
                other => {
                    return Err(PatchError::TypeMismatch {
                        path: parent_path,
                        message: format!(
                            "expected object for key {key:?}, found {}",
                            type_name(other)
                        ),
                    });
                }
            },
            Segment::Index(index) => match current {
                Value::Array(items) => match items.get_mut(*index) {
                    Some(next) => {
                        parent_path = format!("{parent_path}[{index}]");
                        current = next;
                    }
                    None => return Err(PatchError::PathNotFound(diff.path.clone())),
                },
                other => {
                    return Err(PatchError::TypeMismatch {
                        path: parent_path,
                        message: format!(
                            "expected array for index {index}, found {}",
                            type_name(other)
                        ),
                    });
                }
            },
        }
    }

    let path = &diff.path;
    match (&diff.kind, last, current) {
        (DiffKind::Added(new_value), Segment::Key(key), Value::Object(map)) => {
            map.insert(key.clone(), new_value.clone());
            Ok(())
        }
        (DiffKind::Added(new_value), Segment::Index(index), Value::Array(items)) => {
            if *index <= items.len() {
                items.insert(*index, new_value.clone());
                Ok(())
            } else {
                Err(PatchError::PathNotFound(path.clone()))
            }
        }
        (DiffKind::Removed(_), Segment::Key(key), Value::Object(map)) => {
            if map.remove(key).is_some() {
                Ok(())
            } else {
                Err(PatchError::PathNotFound(path.clone()))
            }
        }
        (DiffKind::Removed(_), Segment::Index(index), Value::Array(items)) => {
            if *index < items.len() {
                items.remove(*index);
                Ok(())
            } else {
                Err(PatchError::PathNotFound(path.clone()))
            }
        }
        (DiffKind::Changed { new, .. }, Segment::Key(key), Value::Object(map)) => {
            match map.get_mut(key) {
                Some(slot) => {
                    *slot = new.clone();
                    Ok(())
                }
                None => Err(PatchError::PathNotFound(path.clone())),
            }
        }
        (DiffKind::Changed { new, .. }, Segment::Index(index), Value::Array(items)) => {
            match items.get_mut(*index) {
                Some(slot) => {
                    *slot = new.clone();
                    Ok(())
                }
                None => Err(PatchError::PathNotFound(path.clone())),
            }
        }
        (kind, segment, other) => {
            let message = match (kind, segment) {
                (DiffKind::Added(_), Segment::Index(index)) => format!(
                    "expected array for index {index} at the end of the path, found {}",
                    type_name(other)
                ),
                (DiffKind::Added(_), Segment::Key(key)) => format!(
                    "expected object for key {key:?} at the end of the path, found {}",
                    type_name(other)
                ),
                (DiffKind::Removed(_), Segment::Index(index)) => format!(
                    "expected array for index {index} at the end of the path, found {}",
                    type_name(other)
                ),
                (DiffKind::Removed(_), Segment::Key(key)) => format!(
                    "expected object for key {key:?} at the end of the path, found {}",
                    type_name(other)
                ),
                (DiffKind::Changed { .. }, Segment::Index(index)) => format!(
                    "expected array for index {index} at the end of the path, found {}",
                    type_name(other)
                ),
                (DiffKind::Changed { .. }, Segment::Key(key)) => format!(
                    "expected object for key {key:?} at the end of the path, found {}",
                    type_name(other)
                ),
            };
            Err(PatchError::TypeMismatch {
                path: parent_path,
                message,
            })
        }
    }
}

fn key_segment(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 4);
    out.push_str("['");
    for ch in key.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            other => out.push(other),
        }
    }
    out.push_str("']");
    out
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
