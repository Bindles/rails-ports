#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Dot-path access to nested JSON values, shaped like Python's
//! [`glom`](https://pypi.org/project/glom/).
//!
//! [`Path`] is a parsed dot-separated spec such as `users.0.name` or
//! `config.http.port`. It can read values ([`Path::get`]), read with a
//! fallback ([`Path::get_with_default`]), write values into a clone
//! ([`Path::set`]) and remove values from a clone ([`Path::delete`]).
//!
//! ```
//! use glom::Path;
//! use serde_json::json;
//!
//! let doc = json!({"users": [{"name": "Ada"}]});
//! let path = Path::new("users.0.name").unwrap();
//!
//! assert_eq!(path.get(&doc).unwrap(), &json!("Ada"));
//!
//! let updated = path.set(&doc, json!("Grace")).unwrap();
//! assert_eq!(updated, json!({"users": [{"name": "Grace"}]}));
//!
//! let deleted = Path::new("users.0").unwrap().delete(&updated).unwrap();
//! assert_eq!(deleted, json!({"users": []}));
//! ```
//!
//! # Specs
//!
//! A spec is split on `.` into segments. Each segment must be non-empty and
//! must not contain `[` or `]`. Segments are used verbatim (no trimming):
//! spaces, unicode and digits are ordinary characters. An empty or
//! whitespace-only spec, or any empty segment (leading dot, trailing dot, two
//! dots in a row), is [`GlomError::InvalidSpec`].
//!
//! # Traversal
//!
//! - On an object, a segment is a literal key, even when it looks numeric
//!   (so `doc.0` reads the `"0"` key of an object).
//! - On an array, a segment indexes the array when it consists only of ASCII
//!   digits (`0`, `1`, ...; leading zeros are allowed). A non-numeric segment,
//!   or a digit string too large for `usize`, is a [`GlomError::PathAccess`]
//!   with message `"invalid array index"`; an index past the end has message
//!   `"index out of range"`.
//! - On any other value (`null`, booleans, numbers, strings) further segments
//!   give a [`GlomError::PathAccess`] with message `"expected object or array"`.
//! - A missing object key is a [`GlomError::PathAccess`] with message
//!   `"missing key"`.
//!
//! Every `PathAccess` error carries the full `path` (the spec), the `segment`
//! where access failed, and a short `message`.
//!
//! # Writing
//!
//! [`Path::set`] clones the target and returns the new value. While walking
//! intermediate segments:
//!
//! - A missing key in an object creates an empty object (`{}`); later numeric
//!   segments in that new object become literal keys, not array indices.
//! - An array segment must be an existing index: array elements are never
//!   created implicitly, and an intermediate index equal to the array length
//!   is out of range.
//! - Reaching a primitive (including `null`) gives [`GlomError::TypeMismatch`].
//!
//! At the final segment, an object key is inserted or replaced; an array index
//! replaces an existing element, and an index equal to the array length
//! appends. Any larger index is `"index out of range"`.
//!
//! # Deleting
//!
//! [`Path::delete`] clones the target, walks all but the last segment, and
//! removes the final object key (missing key is an error) or removes the final
//! array element with `Vec::remove`, which shifts later elements left. It
//! cannot delete the root value itself.
//!
//! # Limits
//!
//! - Dot paths over JSON values only. glom's full spec language (`T`, `Iter`,
//!   `Spec` callables, `Match`, `Coalesce`, `Check` and friends) is not
//!   implemented, and there are no default-factory write modes.
//! - No bracket or quoted path syntax: keys that contain `.`, `[` or `]`
//!   cannot be addressed by a path.
//! - No trimming of whitespace around segments; `" a "` is one segment with
//!   spaces.

use serde_json::{Map, Value};
use thiserror::Error;

/// Errors returned by [`Path`] operations and [`get`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GlomError {
    /// The spec is empty, whitespace-only, or has an empty or bracketed
    /// segment.
    #[error("invalid glom spec: {0}")]
    InvalidSpec(String),
    /// Traversal failed at `segment` while evaluating `path`.
    #[error("could not access {path:?} at segment {segment:?}: {message}")]
    PathAccess {
        /// The full spec being evaluated.
        path: String,
        /// The segment where access failed.
        segment: String,
        /// Short reason: `"missing key"`, `"invalid array index"`,
        /// `"index out of range"` or `"expected object or array"`.
        message: String,
    },
    /// A write or delete operation needed an object or array and found another
    /// kind of value.
    #[error("type mismatch: {0}")]
    TypeMismatch(String),
}

/// A parsed dot-separated path spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    spec: String,
    segments: Vec<String>,
}

impl Path {
    /// Parse a dot-separated spec such as `users.0.name`.
    ///
    /// # Errors
    ///
    /// Returns [`GlomError::InvalidSpec`] when the spec is empty or
    /// whitespace-only, has an empty segment, or a segment contains `[` or
    /// `]`.
    pub fn new(spec: &str) -> Result<Path, GlomError> {
        if spec.trim().is_empty() {
            return Err(invalid_spec(spec, "spec is empty"));
        }

        let mut segments = Vec::new();
        for segment in spec.split('.') {
            if segment.is_empty() {
                return Err(invalid_spec(spec, "empty segment"));
            }
            if segment.contains('[') || segment.contains(']') {
                return Err(invalid_spec(spec, "segment contains '[' or ']'"));
            }
            segments.push(segment.to_string());
        }

        Ok(Path {
            spec: spec.to_string(),
            segments,
        })
    }

    /// The original spec text.
    pub fn spec(&self) -> &str {
        &self.spec
    }

    /// The parsed segments, in order.
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// Read the value at this path.
    ///
    /// # Errors
    ///
    /// Returns [`GlomError::PathAccess`] when a key or index is missing, an
    /// array segment is not a non-negative integer, or a segment meets a
    /// primitive value.
    pub fn get<'a>(&self, target: &'a Value) -> Result<&'a Value, GlomError> {
        let mut current = target;
        for segment in &self.segments {
            current = match current {
                Value::Object(map) => map
                    .get(segment)
                    .ok_or_else(|| self.access_error(segment, "missing key"))?,
                Value::Array(items) => {
                    let index = parse_index(segment)
                        .ok_or_else(|| self.access_error(segment, "invalid array index"))?;
                    items
                        .get(index)
                        .ok_or_else(|| self.access_error(segment, "index out of range"))?
                }
                Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
                    return Err(self.access_error(segment, "expected object or array"));
                }
            };
        }
        Ok(current)
    }

    /// Read the value at this path, or return `default` when access fails.
    pub fn get_with_default(&self, target: &Value, default: Value) -> Value {
        match self.get(target) {
            Ok(value) => value.clone(),
            Err(_) => default,
        }
    }

    /// Set the value at this path and return a new document.
    ///
    /// The target is not changed. Missing intermediate object keys are
    /// created as empty objects; intermediate array indexes must already
    /// exist. On the final segment an object key is inserted or replaced, an
    /// array index replaces the element, and an index equal to the array
    /// length appends.
    ///
    /// # Errors
    ///
    /// - [`GlomError::PathAccess`] for an invalid or out-of-range array index
    ///   (including `index == len` on an intermediate segment).
    /// - [`GlomError::TypeMismatch`] when an intermediate or final container is
    ///   not an object or array.
    pub fn set(&self, target: &Value, value: Value) -> Result<Value, GlomError> {
        let mut result = target.clone();
        let Some((last, parents)) = self.segments.split_last() else {
            return Err(GlomError::InvalidSpec(self.spec.clone()));
        };

        let mut current: &mut Value = &mut result;
        for segment in parents {
            current = match current {
                Value::Object(map) => map
                    .entry(segment.clone())
                    .or_insert_with(|| Value::Object(Map::new())),
                Value::Array(items) => {
                    let index = parse_index(segment)
                        .ok_or_else(|| self.access_error(segment, "invalid array index"))?;
                    items
                        .get_mut(index)
                        .ok_or_else(|| self.access_error(segment, "index out of range"))?
                }
                other => return Err(self.type_mismatch(segment, other)),
            };
        }

        match current {
            Value::Object(map) => {
                map.insert(last.clone(), value);
            }
            Value::Array(items) => {
                let index = parse_index(last)
                    .ok_or_else(|| self.access_error(last, "invalid array index"))?;
                if index > items.len() {
                    return Err(self.access_error(last, "index out of range"));
                }
                if index == items.len() {
                    items.push(value);
                } else {
                    items[index] = value;
                }
            }
            other => return Err(self.type_mismatch(last, other)),
        }

        Ok(result)
    }

    /// Delete the value at this path and return a new document.
    ///
    /// The target is not changed. Deleting an object key removes the key;
    /// deleting an array index removes the element and shifts later elements
    /// left. Intermediate segments must exist.
    ///
    /// # Errors
    ///
    /// - [`GlomError::PathAccess`] for a missing key, an invalid or
    ///   out-of-range array index, or a non-container intermediate value.
    /// - [`GlomError::TypeMismatch`] when a container, including the root, is
    ///   not an object or array.
    pub fn delete(&self, target: &Value) -> Result<Value, GlomError> {
        let mut result = target.clone();
        let Some((last, parents)) = self.segments.split_last() else {
            return Err(GlomError::InvalidSpec(self.spec.clone()));
        };

        let mut current: &mut Value = &mut result;
        for segment in parents {
            current = match current {
                Value::Object(map) => map
                    .get_mut(segment)
                    .ok_or_else(|| self.access_error(segment, "missing key"))?,
                Value::Array(items) => {
                    let index = parse_index(segment)
                        .ok_or_else(|| self.access_error(segment, "invalid array index"))?;
                    items
                        .get_mut(index)
                        .ok_or_else(|| self.access_error(segment, "index out of range"))?
                }
                other => return Err(self.type_mismatch(segment, other)),
            };
        }

        match current {
            Value::Object(map) => {
                if map.remove(last).is_none() {
                    return Err(self.access_error(last, "missing key"));
                }
            }
            Value::Array(items) => {
                let index = parse_index(last)
                    .ok_or_else(|| self.access_error(last, "invalid array index"))?;
                if index >= items.len() {
                    return Err(self.access_error(last, "index out of range"));
                }
                items.remove(index);
            }
            other => return Err(self.type_mismatch(last, other)),
        }

        Ok(result)
    }

    fn access_error(&self, segment: &str, message: &str) -> GlomError {
        GlomError::PathAccess {
            path: self.spec.clone(),
            segment: segment.to_string(),
            message: message.to_string(),
        }
    }

    fn type_mismatch(&self, segment: &str, found: &Value) -> GlomError {
        GlomError::TypeMismatch(format!(
            "{}: segment {:?} requires an object or array, found {}",
            self.spec,
            segment,
            type_name(found)
        ))
    }
}

/// Parse `spec` and read the value at it from `target`.
///
/// Equivalent to `Path::new(spec)?.get(target)`.
///
/// # Errors
///
/// Returns [`GlomError::InvalidSpec`] for a malformed spec and
/// [`GlomError::PathAccess`] when traversal fails.
pub fn get<'a>(target: &'a Value, spec: &str) -> Result<&'a Value, GlomError> {
    Path::new(spec)?.get(target)
}

fn invalid_spec(spec: &str, reason: &str) -> GlomError {
    GlomError::InvalidSpec(format!("{spec:?}: {reason}"))
}

fn parse_index(segment: &str) -> Option<usize> {
    if segment.is_empty() || !segment.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    segment.parse::<usize>().ok()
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
