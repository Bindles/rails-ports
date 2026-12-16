#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! RFC 6902 JSON Patch parsing and application shaped like Python's
//! [`jsonpatch`](https://github.com/stefankoegl/python-json-patch) package.
//!
//! A JSON Patch is an ordered array of operations: `add`, `remove`, `replace`,
//! `move`, `copy` and `test`. [`Patch`] holds typed [`Operation`] values, can
//! parse from and serialize to `serde_json::Value`, and applies all operations
//! in order. Application works on a clone, so a failed operation leaves the
//! caller's document untouched.
//!
//! ```
//! use jsonpatch::Patch;
//! use serde_json::json;
//!
//! let doc = json!({"name": "Ada", "tags": ["rust"]});
//! let patch = Patch::parse(&json!([
//!     {"op": "add", "path": "/tags/-", "value": "json"},
//!     {"op": "replace", "path": "/name", "value": "Grace"},
//!     {"op": "test", "path": "/tags/0", "value": "rust"}
//! ])).unwrap();
//! let result = patch.apply(&doc).unwrap();
//! assert_eq!(result, json!({"name": "Grace", "tags": ["rust", "json"]}));
//! ```
//!
//! # Limits
//!
//! - RFC 6902 operations only. RFC 6901 pointer syntax is implemented inside
//!   this crate so the standalone repository has no sibling crate dependency.
//! - `test` compares values with `serde_json::Value` equality and ignores
//!   object member order.
//! - `add` on an array may use an index from `0` through the array length, or
//!   `-` to append. `remove`, `replace`, `move` and `test` need an existing
//!   index.
//! - Moving a value into a child of itself is rejected. Moving a path onto
//!   itself is a no-op after checking that the source exists. A move resolves
//!   its destination after removing the source, so array indices follow the
//!   post-removal array (moving `/list/0` to `/list/2` in a three-item array
//!   gives `["b", "c", "a"]`).
//! - A patch document must be a JSON array. JSON Patch cannot remove or test
//!   the root as a value except where the operation rules allow (add/replace
//!   and test on `""` work; remove of `""` is rejected).
//! - Operation objects may contain extra members; they are ignored.

use serde_json::{Map, Value};
use std::borrow::Cow;
use std::fmt;

/// One typed JSON Patch operation.
#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    /// Insert or replace a value at `path`.
    Add {
        /// JSON Pointer path.
        path: String,
        /// Value to insert.
        value: Value,
    },
    /// Remove the value at `path`.
    Remove {
        /// JSON Pointer path.
        path: String,
    },
    /// Replace an existing value at `path`.
    Replace {
        /// JSON Pointer path.
        path: String,
        /// Replacement value.
        value: Value,
    },
    /// Remove a value from `from` and add it at `path`.
    Move {
        /// Source JSON Pointer.
        from: String,
        /// Destination JSON Pointer.
        path: String,
    },
    /// Copy a value from `from` to `path`.
    Copy {
        /// Source JSON Pointer.
        from: String,
        /// Destination JSON Pointer.
        path: String,
    },
    /// Assert that the value at `path` equals `value`.
    Test {
        /// JSON Pointer path.
        path: String,
        /// Expected value.
        value: Value,
    },
}

/// An ordered sequence of JSON Patch operations.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Patch {
    /// Operations in application order.
    pub operations: Vec<Operation>,
}

/// Errors from parsing or applying a JSON Patch.
#[derive(Debug, Clone, PartialEq)]
pub enum PatchError {
    /// The patch value is not a JSON array.
    NotArray,
    /// An operation object is malformed or has an unknown `op`.
    InvalidOperation {
        /// Zero-based operation index.
        index: usize,
        /// Human-readable reason.
        message: String,
    },
    /// A JSON Pointer path is invalid.
    Pointer {
        /// Zero-based operation index.
        index: usize,
        /// Pointer text that failed.
        path: String,
        /// Human-readable reason.
        message: String,
    },
    /// A referenced object member, array index or source path does not exist.
    NotFound {
        /// Zero-based operation index.
        index: usize,
        /// Pointer text that failed.
        path: String,
    },
    /// A `test` operation found a different value.
    TestFailed {
        /// Zero-based operation index.
        index: usize,
        /// Pointer text that was tested.
        path: String,
    },
    /// A `remove` operation tried to remove the root document.
    CannotRemoveRoot {
        /// Zero-based operation index.
        index: usize,
    },
    /// A `move` operation tried to move a value into one of its own children.
    CannotMoveIntoChild {
        /// Zero-based operation index.
        index: usize,
        /// Source JSON Pointer.
        from: String,
        /// Destination JSON Pointer.
        path: String,
    },
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotArray => write!(f, "patch must be a JSON array"),
            Self::InvalidOperation { index, message } => {
                write!(f, "operation {index}: {message}")
            }
            Self::Pointer {
                index,
                path,
                message,
            } => write!(f, "operation {index}: pointer `{path}`: {message}"),
            Self::NotFound { index, path } => {
                write!(f, "operation {index}: path `{path}` was not found")
            }
            Self::TestFailed { index, path } => {
                write!(f, "operation {index}: test failed at `{path}`")
            }
            Self::CannotRemoveRoot { index } => {
                write!(f, "operation {index}: the root document cannot be removed")
            }
            Self::CannotMoveIntoChild { index, from, path } => {
                write!(
                    f,
                    "operation {index}: cannot move `{from}` into its child `{path}`"
                )
            }
        }
    }
}

impl std::error::Error for PatchError {}

impl Patch {
    /// Create an empty patch.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an `add` operation.
    pub fn add(mut self, path: impl Into<String>, value: Value) -> Self {
        self.operations.push(Operation::Add {
            path: path.into(),
            value,
        });
        self
    }

    /// Append a `remove` operation.
    pub fn remove(mut self, path: impl Into<String>) -> Self {
        self.operations
            .push(Operation::Remove { path: path.into() });
        self
    }

    /// Append a `replace` operation.
    pub fn replace(mut self, path: impl Into<String>, value: Value) -> Self {
        self.operations.push(Operation::Replace {
            path: path.into(),
            value,
        });
        self
    }

    /// Append a `move` operation from `from` to `path`.
    pub fn move_to(mut self, from: impl Into<String>, path: impl Into<String>) -> Self {
        self.operations.push(Operation::Move {
            from: from.into(),
            path: path.into(),
        });
        self
    }

    /// Append a `copy` operation from `from` to `path`.
    pub fn copy_from(mut self, from: impl Into<String>, path: impl Into<String>) -> Self {
        self.operations.push(Operation::Copy {
            from: from.into(),
            path: path.into(),
        });
        self
    }

    /// Append a `test` operation.
    pub fn test(mut self, path: impl Into<String>, value: Value) -> Self {
        self.operations.push(Operation::Test {
            path: path.into(),
            value,
        });
        self
    }

    /// Number of operations in the patch.
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// True when the patch has no operations.
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    /// Parse a JSON array of operations into a typed patch.
    ///
    /// ```
    /// use jsonpatch::{Operation, Patch};
    /// use serde_json::json;
    ///
    /// let patch = Patch::parse(&json!([{"op": "remove", "path": "/old"}])).unwrap();
    /// assert_eq!(patch.operations, vec![Operation::Remove { path: "/old".into() }]);
    /// ```
    pub fn parse(value: &Value) -> Result<Self, PatchError> {
        let items = value.as_array().ok_or(PatchError::NotArray)?;
        let mut operations = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            operations.push(parse_operation(item, index)?);
        }
        Ok(Self { operations })
    }

    /// Convert the typed patch back to a JSON array of operation objects.
    pub fn to_value(&self) -> Value {
        Value::Array(
            self.operations
                .iter()
                .map(operation_to_value)
                .collect::<Vec<_>>(),
        )
    }

    /// Apply every operation in order and return the new document.
    ///
    /// The input document is not changed. If any operation fails, the whole
    /// call returns an error and no partial result is returned.
    pub fn apply(&self, document: &Value) -> Result<Value, PatchError> {
        let mut current = document.clone();
        for (index, operation) in self.operations.iter().enumerate() {
            apply_operation(&mut current, operation, index)?;
        }
        Ok(current)
    }
}

/// Parse and apply a JSON Patch value in one call.
///
/// ```
/// use serde_json::json;
///
/// let doc = json!({"a": 1});
/// let patch = json!([{"op": "replace", "path": "/a", "value": 2}]);
/// assert_eq!(jsonpatch::apply(&doc, &patch).unwrap(), json!({"a": 2}));
/// ```
pub fn apply(document: &Value, patch: &Value) -> Result<Value, PatchError> {
    Patch::parse(patch)?.apply(document)
}

fn parse_operation(item: &Value, index: usize) -> Result<Operation, PatchError> {
    let object = item
        .as_object()
        .ok_or_else(|| PatchError::InvalidOperation {
            index,
            message: "operation must be an object".to_string(),
        })?;
    let op =
        object
            .get("op")
            .and_then(Value::as_str)
            .ok_or_else(|| PatchError::InvalidOperation {
                index,
                message: "operation needs a string `op`".to_string(),
            })?;
    let path = object
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| PatchError::InvalidOperation {
            index,
            message: "operation needs a string `path`".to_string(),
        })?
        .to_string();
    let value = |index: usize| -> Result<Value, PatchError> {
        object
            .get("value")
            .cloned()
            .ok_or_else(|| PatchError::InvalidOperation {
                index,
                message: format!("`{op}` operation needs a `value` member"),
            })
    };
    let from = |index: usize| -> Result<String, PatchError> {
        object
            .get("from")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| PatchError::InvalidOperation {
                index,
                message: format!("`{op}` operation needs a string `from` member"),
            })
    };
    match op {
        "add" => Ok(Operation::Add {
            path,
            value: value(index)?,
        }),
        "remove" => Ok(Operation::Remove { path }),
        "replace" => Ok(Operation::Replace {
            path,
            value: value(index)?,
        }),
        "test" => Ok(Operation::Test {
            path,
            value: value(index)?,
        }),
        "move" => Ok(Operation::Move {
            from: from(index)?,
            path,
        }),
        "copy" => Ok(Operation::Copy {
            from: from(index)?,
            path,
        }),
        other => Err(PatchError::InvalidOperation {
            index,
            message: format!("unknown operation `{other}`"),
        }),
    }
}

fn operation_to_value(operation: &Operation) -> Value {
    let mut object = Map::with_capacity(3);
    match operation {
        Operation::Add { path, value } => {
            object.insert("op".into(), Value::String("add".into()));
            object.insert("path".into(), Value::String(path.clone()));
            object.insert("value".into(), value.clone());
        }
        Operation::Remove { path } => {
            object.insert("op".into(), Value::String("remove".into()));
            object.insert("path".into(), Value::String(path.clone()));
        }
        Operation::Replace { path, value } => {
            object.insert("op".into(), Value::String("replace".into()));
            object.insert("path".into(), Value::String(path.clone()));
            object.insert("value".into(), value.clone());
        }
        Operation::Move { from, path } => {
            object.insert("op".into(), Value::String("move".into()));
            object.insert("from".into(), Value::String(from.clone()));
            object.insert("path".into(), Value::String(path.clone()));
        }
        Operation::Copy { from, path } => {
            object.insert("op".into(), Value::String("copy".into()));
            object.insert("from".into(), Value::String(from.clone()));
            object.insert("path".into(), Value::String(path.clone()));
        }
        Operation::Test { path, value } => {
            object.insert("op".into(), Value::String("test".into()));
            object.insert("path".into(), Value::String(path.clone()));
            object.insert("value".into(), value.clone());
        }
    }
    Value::Object(object)
}

fn apply_operation(
    document: &mut Value,
    operation: &Operation,
    index: usize,
) -> Result<(), PatchError> {
    match operation {
        Operation::Add { path, value } => {
            let tokens = parse_pointer(path, index)?;
            add_at(document, &tokens, value.clone(), index, path)
        }
        Operation::Remove { path } => {
            let tokens = parse_pointer(path, index)?;
            remove_at(document, &tokens, index, path).map(|_| ())
        }
        Operation::Replace { path, value } => {
            let tokens = parse_pointer(path, index)?;
            replace_at(document, &tokens, value.clone(), index, path)
        }
        Operation::Test { path, value } => {
            let tokens = parse_pointer(path, index)?;
            let actual = resolve_tokens(document, &tokens, index, path)?;
            if actual == value {
                Ok(())
            } else {
                Err(PatchError::TestFailed {
                    index,
                    path: path.clone(),
                })
            }
        }
        Operation::Copy { from, path } => {
            let from_tokens = parse_pointer(from, index)?;
            let value = resolve_tokens(document, &from_tokens, index, from)?.clone();
            let path_tokens = parse_pointer(path, index)?;
            add_at(document, &path_tokens, value, index, path)
        }
        Operation::Move { from, path } => {
            let from_tokens = parse_pointer(from, index)?;
            let path_tokens = parse_pointer(path, index)?;
            if path_tokens.len() > from_tokens.len() && path_tokens.starts_with(&from_tokens) {
                return Err(PatchError::CannotMoveIntoChild {
                    index,
                    from: from.clone(),
                    path: path.clone(),
                });
            }
            resolve_tokens(document, &from_tokens, index, from)?;
            if from_tokens == path_tokens {
                return Ok(());
            }
            let value = remove_at(document, &from_tokens, index, from)?;
            add_at(document, &path_tokens, value, index, path)
        }
    }
}

fn parse_pointer<'a>(path: &'a str, index: usize) -> Result<Vec<Cow<'a, str>>, PatchError> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    if !path.starts_with('/') {
        return Err(PatchError::Pointer {
            index,
            path: path.to_string(),
            message: "pointer must be empty or start with `/`".to_string(),
        });
    }
    let rest = &path[1..];
    let capacity = 1 + rest.bytes().filter(|&byte| byte == b'/').count();
    let mut tokens = Vec::with_capacity(capacity);
    for raw in rest.split('/') {
        tokens.push(unescape_token(raw, path, index)?);
    }
    Ok(tokens)
}

fn unescape_token<'a>(raw: &'a str, path: &str, index: usize) -> Result<Cow<'a, str>, PatchError> {
    if !raw.contains('~') {
        return Ok(Cow::Borrowed(raw));
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '~' {
            match chars.next() {
                Some('0') => out.push('~'),
                Some('1') => out.push('/'),
                _ => {
                    return Err(PatchError::Pointer {
                        index,
                        path: path.to_string(),
                        message: format!("invalid `~` escape in token `{raw}`"),
                    });
                }
            }
        } else {
            out.push(ch);
        }
    }
    Ok(Cow::Owned(out))
}

fn parse_array_index(token: &str, index: usize, path: &str) -> Result<usize, PatchError> {
    if token.is_empty()
        || !token.bytes().all(|byte| byte.is_ascii_digit())
        || (token.len() > 1 && token.starts_with('0'))
    {
        return Err(PatchError::Pointer {
            index,
            path: path.to_string(),
            message: format!("`{token}` is not a valid array index"),
        });
    }
    token.parse::<usize>().map_err(|_| PatchError::Pointer {
        index,
        path: path.to_string(),
        message: format!("array index `{token}` is too large"),
    })
}

fn resolve_tokens<'a>(
    document: &'a Value,
    tokens: &[Cow<'_, str>],
    index: usize,
    path: &str,
) -> Result<&'a Value, PatchError> {
    let mut node = document;
    for token in tokens {
        let token = token.as_ref();
        node = match node {
            Value::Object(map) => map.get(token).ok_or_else(|| PatchError::NotFound {
                index,
                path: path.to_string(),
            })?,
            Value::Array(items) => {
                if token == "-" {
                    return Err(PatchError::NotFound {
                        index,
                        path: path.to_string(),
                    });
                }
                let array_index = parse_array_index(token, index, path)?;
                if array_index >= items.len() {
                    return Err(PatchError::Pointer {
                        index,
                        path: path.to_string(),
                        message: format!("array index {array_index} is out of bounds"),
                    });
                }
                items.get(array_index).ok_or_else(|| PatchError::NotFound {
                    index,
                    path: path.to_string(),
                })?
            }
            _ => {
                return Err(PatchError::Pointer {
                    index,
                    path: path.to_string(),
                    message: format!("cannot resolve `{token}` through a scalar"),
                });
            }
        };
    }
    Ok(node)
}

fn navigate_parent_mut<'a>(
    node: &'a mut Value,
    tokens: &[Cow<'_, str>],
    index: usize,
    path: &str,
) -> Result<&'a mut Value, PatchError> {
    let Some((first, rest)) = tokens.split_first() else {
        return Ok(node);
    };
    let first = first.as_ref();
    let child = match node {
        Value::Object(map) => map.get_mut(first).ok_or_else(|| PatchError::NotFound {
            index,
            path: path.to_string(),
        })?,
        Value::Array(items) => {
            if first == "-" {
                return Err(PatchError::Pointer {
                    index,
                    path: path.to_string(),
                    message: "`-` is only valid as the final add token".to_string(),
                });
            }
            let array_index = parse_array_index(first, index, path)?;
            if array_index >= items.len() {
                return Err(PatchError::Pointer {
                    index,
                    path: path.to_string(),
                    message: format!("array index {array_index} is out of bounds"),
                });
            }
            items
                .get_mut(array_index)
                .ok_or_else(|| PatchError::NotFound {
                    index,
                    path: path.to_string(),
                })?
        }
        _ => {
            return Err(PatchError::Pointer {
                index,
                path: path.to_string(),
                message: format!("cannot resolve `{first}` through a scalar"),
            });
        }
    };
    navigate_parent_mut(child, rest, index, path)
}

fn add_at(
    document: &mut Value,
    tokens: &[Cow<'_, str>],
    value: Value,
    index: usize,
    path: &str,
) -> Result<(), PatchError> {
    let Some((last, parents)) = tokens.split_last() else {
        *document = value;
        return Ok(());
    };
    let parent = navigate_parent_mut(document, parents, index, path)?;
    let last = last.as_ref();
    match parent {
        Value::Object(map) => {
            map.insert(last.to_owned(), value);
        }
        Value::Array(items) => {
            if last == "-" {
                items.push(value);
            } else {
                let array_index = parse_array_index(last, index, path)?;
                if array_index > items.len() {
                    return Err(PatchError::Pointer {
                        index,
                        path: path.to_string(),
                        message: format!("array index {array_index} is out of bounds"),
                    });
                }
                items.insert(array_index, value);
            }
        }
        _ => {
            return Err(PatchError::Pointer {
                index,
                path: path.to_string(),
                message: "target parent is not an object or array".to_string(),
            });
        }
    }
    Ok(())
}

fn remove_at(
    document: &mut Value,
    tokens: &[Cow<'_, str>],
    index: usize,
    path: &str,
) -> Result<Value, PatchError> {
    let Some((last, parents)) = tokens.split_last() else {
        return Err(PatchError::CannotRemoveRoot { index });
    };
    let parent = navigate_parent_mut(document, parents, index, path)?;
    let last = last.as_ref();
    match parent {
        Value::Object(map) => map.remove(last).ok_or_else(|| PatchError::NotFound {
            index,
            path: path.to_string(),
        }),
        Value::Array(items) => {
            if last == "-" {
                return Err(PatchError::NotFound {
                    index,
                    path: path.to_string(),
                });
            }
            let array_index = parse_array_index(last, index, path)?;
            if array_index >= items.len() {
                return Err(PatchError::Pointer {
                    index,
                    path: path.to_string(),
                    message: format!("array index {array_index} is out of bounds"),
                });
            }
            Ok(items.remove(array_index))
        }
        _ => Err(PatchError::Pointer {
            index,
            path: path.to_string(),
            message: "target parent is not an object or array".to_string(),
        }),
    }
}

fn replace_at(
    document: &mut Value,
    tokens: &[Cow<'_, str>],
    value: Value,
    index: usize,
    path: &str,
) -> Result<(), PatchError> {
    let Some((last, parents)) = tokens.split_last() else {
        *document = value;
        return Ok(());
    };
    let parent = navigate_parent_mut(document, parents, index, path)?;
    let last = last.as_ref();
    match parent {
        Value::Object(map) => {
            if map.contains_key(last) {
                map.insert(last.to_owned(), value);
                Ok(())
            } else {
                Err(PatchError::NotFound {
                    index,
                    path: path.to_string(),
                })
            }
        }
        Value::Array(items) => {
            if last == "-" {
                return Err(PatchError::NotFound {
                    index,
                    path: path.to_string(),
                });
            }
            let array_index = parse_array_index(last, index, path)?;
            let Some(slot) = items.get_mut(array_index) else {
                return Err(PatchError::Pointer {
                    index,
                    path: path.to_string(),
                    message: format!("array index {array_index} is out of bounds"),
                });
            };
            *slot = value;
            Ok(())
        }
        _ => Err(PatchError::Pointer {
            index,
            path: path.to_string(),
            message: "target parent is not an object or array".to_string(),
        }),
    }
}
