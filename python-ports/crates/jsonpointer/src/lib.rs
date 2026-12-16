#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! RFC 6901 JSON Pointer resolution and editing shaped like Python's
//! [`jsonpointer`](https://github.com/stefankoegl/python-json-pointer) package.
//!
//! A pointer is either the empty string (the whole document) or a sequence of
//! `/`-prefixed reference tokens. Tokens escape `~` as `~0` and `/` as `~1`.
//! [`resolve`] reads a value, [`set`] returns a changed document, [`remove`]
//! returns both the changed document and the removed value, and [`exists`]
//! answers a lookup without an error.
//!
//! ```
//! use jsonpointer::{resolve, set};
//! use serde_json::json;
//!
//! let doc = json!({"users": [{"name": "Ada"}, {"name": "Grace"}]});
//! assert_eq!(resolve(&doc, "/users/0/name").unwrap(), &json!("Ada"));
//! let updated = set(&doc, "/users/1/name", json!("Hopper")).unwrap();
//! assert_eq!(resolve(&updated, "/users/1/name").unwrap(), &json!("Hopper"));
//! ```
//!
//! # Limits
//!
//! - Pointers follow RFC 6901. URI fragment identifiers (`#/foo`) are not
//!   accepted; pass the decoded pointer text instead.
//! - Array tokens are decimal indices without leading zeros except `0`. A
//!   digit-only token that does not fit in `usize` returns
//!   [`PointerError::NotIndex`]. The `-` token appends only in [`set`]; it is
//!   not resolved by [`resolve`].
//! - [`set`] adds or replaces object members and replaces existing array
//!   elements. It does not create missing intermediate containers.
//! - [`remove`] cannot remove the root document.
//! - The document is cloned for edits. Inputs are never changed in place.

use serde_json::Value;
use std::borrow::Cow;
use std::fmt;

/// Errors returned by JSON Pointer functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerError {
    /// A pointer was neither empty nor started with `/`.
    InvalidPointer(String),
    /// A `~` escape was not followed by `0` or `1`.
    InvalidEscape(String),
    /// A token did not exist in an object or through an array index.
    NotFound(String),
    /// An array token was not a valid non-negative decimal index.
    NotIndex(String),
    /// An array index was past the end of the array.
    IndexOutOfBounds(String),
    /// A token tried to traverse through a scalar value.
    NotContainer(String),
    /// An attempt was made to remove the whole document.
    CannotRemoveRoot,
}

impl fmt::Display for PointerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPointer(pointer) => {
                write!(f, "pointer `{pointer}` must be empty or start with `/`")
            }
            Self::InvalidEscape(token) => {
                write!(f, "invalid `~` escape in token `{token}`")
            }
            Self::NotFound(pointer) => write!(f, "pointer `{pointer}` was not found"),
            Self::NotIndex(pointer) => {
                write!(f, "pointer `{pointer}` contains an invalid array index")
            }
            Self::IndexOutOfBounds(pointer) => {
                write!(f, "pointer `{pointer}` points past the end of an array")
            }
            Self::NotContainer(pointer) => {
                write!(f, "pointer `{pointer}` traverses through a scalar value")
            }
            Self::CannotRemoveRoot => write!(f, "the root document cannot be removed"),
        }
    }
}

impl std::error::Error for PointerError {}

/// Parse a JSON Pointer into unescaped reference tokens.
///
/// The empty pointer returns an empty token list. A non-empty pointer must
/// start with `/`; each token is split on `/` and unescaped.
///
/// ```
/// assert_eq!(jsonpointer::parse("/a~1b/m~0n"), Ok(vec!["a/b".to_string(), "m~n".to_string()]));
/// assert!(jsonpointer::parse("no-slash").is_err());
/// ```
pub fn parse(pointer: &str) -> Result<Vec<String>, PointerError> {
    if pointer.is_empty() {
        return Ok(Vec::new());
    }
    if !pointer.starts_with('/') {
        return Err(PointerError::InvalidPointer(pointer.to_string()));
    }
    let rest = &pointer[1..];
    let mut tokens = Vec::with_capacity(1 + rest.bytes().filter(|&byte| byte == b'/').count());
    for raw in rest.split('/') {
        tokens.push(unescape(raw)?);
    }
    Ok(tokens)
}

/// Escape one reference token (`~` becomes `~0`, `/` becomes `~1`).
///
/// ```
/// assert_eq!(jsonpointer::escape("a/b~c"), "a~1b~0c");
/// ```
pub fn escape(token: &str) -> String {
    let mut out = String::with_capacity(token.len());
    push_escaped(&mut out, token);
    out
}

fn push_escaped(out: &mut String, token: &str) {
    let bytes = token.as_bytes();
    let mut start = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        let replacement = match byte {
            b'~' => "~0",
            b'/' => "~1",
            _ => continue,
        };
        if start < index {
            out.push_str(&token[start..index]);
        }
        out.push_str(replacement);
        start = index + 1;
    }
    if start < bytes.len() {
        out.push_str(&token[start..]);
    }
}

/// Unescape one reference token back to its literal text.
///
/// ```
/// assert_eq!(jsonpointer::unescape("a~1b~0c").unwrap(), "a/b~c");
/// assert!(jsonpointer::unescape("a~2b").is_err());
/// ```
pub fn unescape(token: &str) -> Result<String, PointerError> {
    Ok(unescape_cow(token)?.into_owned())
}

fn validate_escapes(token: &str) -> Result<(), PointerError> {
    let mut chars = token.chars();
    while let Some(ch) = chars.next() {
        if ch == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return Err(PointerError::InvalidEscape(token.to_string()));
        }
    }
    Ok(())
}

fn unescape_cow(token: &str) -> Result<Cow<'_, str>, PointerError> {
    validate_escapes(token)?;
    if !token.contains('~') {
        return Ok(Cow::Borrowed(token));
    }
    let mut out = String::with_capacity(token.len());
    let mut chars = token.chars();
    while let Some(ch) = chars.next() {
        if ch == '~' {
            if chars.next() == Some('0') {
                out.push('~');
            } else {
                out.push('/');
            }
        } else {
            out.push(ch);
        }
    }
    Ok(Cow::Owned(out))
}

/// Build a pointer from unescaped reference tokens.
///
/// An empty token list gives the empty root pointer.
///
/// ```
/// assert_eq!(jsonpointer::build(&["a/b", "m~n", ""]), "/a~1b/m~0n/");
/// assert_eq!(jsonpointer::build::<&str>(&[]), "");
/// ```
pub fn build<S: AsRef<str>>(tokens: &[S]) -> String {
    let capacity = tokens.iter().map(|token| 1 + token.as_ref().len()).sum();
    let mut out = String::with_capacity(capacity);
    for token in tokens {
        out.push('/');
        push_escaped(&mut out, token.as_ref());
    }
    out
}

/// Resolve a pointer and return a reference to the value it points to.
///
/// The empty pointer returns `document` itself.
///
/// ```
/// use serde_json::json;
///
/// let doc = json!({"a": [10, 20]});
/// assert_eq!(jsonpointer::resolve(&doc, "/a/1").unwrap(), &json!(20));
/// assert!(jsonpointer::resolve(&doc, "/a/2").is_err());
/// ```
pub fn resolve<'a>(document: &'a Value, pointer: &str) -> Result<&'a Value, PointerError> {
    let mut node = document;
    if pointer.is_empty() {
        return Ok(node);
    }
    if !pointer.starts_with('/') {
        return Err(PointerError::InvalidPointer(pointer.to_string()));
    }
    for raw in pointer[1..].split('/') {
        validate_escapes(raw)?;
    }
    for raw in pointer[1..].split('/') {
        let token = unescape_cow(raw)?;
        node = match node {
            Value::Object(map) => map
                .get(token.as_ref())
                .ok_or_else(|| PointerError::NotFound(pointer.to_string()))?,
            Value::Array(items) => {
                let index = parse_index(token.as_ref(), pointer)?;
                if index >= items.len() {
                    return Err(PointerError::IndexOutOfBounds(pointer.to_string()));
                }
                items
                    .get(index)
                    .ok_or_else(|| PointerError::IndexOutOfBounds(pointer.to_string()))?
            }
            _ => return Err(PointerError::NotContainer(pointer.to_string())),
        };
    }
    Ok(node)
}

/// Return `true` when `pointer` resolves in `document`.
///
/// Invalid pointers, missing members and bad indices return `false`.
pub fn exists(document: &Value, pointer: &str) -> bool {
    resolve(document, pointer).is_ok()
}

/// Return a new document with `value` at `pointer`.
///
/// The root pointer replaces the whole document. Object members are inserted
/// or replaced. Existing array elements are replaced; the final token `-`
/// appends to an array. Missing intermediate containers are an error.
///
/// ```
/// use jsonpointer::set;
/// use serde_json::json;
///
/// let doc = json!({"tags": ["a"]});
/// let updated = set(&doc, "/tags/-", json!("b")).unwrap();
/// assert_eq!(updated, json!({"tags": ["a", "b"]}));
/// ```
pub fn set(document: &Value, pointer: &str, value: Value) -> Result<Value, PointerError> {
    let tokens = parse(pointer)?;
    let mut root = document.clone();
    if tokens.is_empty() {
        return Ok(value);
    }
    let Some((last, parents)) = tokens.split_last() else {
        return Ok(value);
    };
    let parent = navigate_mut(&mut root, parents, pointer)?;
    match parent {
        Value::Object(map) => {
            map.insert(last.clone(), value);
        }
        Value::Array(items) => {
            if last == "-" {
                items.push(value);
            } else {
                let index = parse_index(last, pointer)?;
                if index >= items.len() {
                    return Err(PointerError::IndexOutOfBounds(pointer.to_string()));
                }
                if let Some(slot) = items.get_mut(index) {
                    *slot = value;
                }
            }
        }
        _ => return Err(PointerError::NotContainer(pointer.to_string())),
    }
    Ok(root)
}

/// Remove the value at `pointer` and return `(new_document, removed_value)`.
///
/// Object members are removed by key and array elements are removed by index,
/// shifting later elements left. Removing the root document is an error.
///
/// ```
/// use jsonpointer::remove;
/// use serde_json::json;
///
/// let doc = json!({"a": [1, 2, 3]});
/// let (updated, removed) = remove(&doc, "/a/1").unwrap();
/// assert_eq!(removed, json!(2));
/// assert_eq!(updated, json!({"a": [1, 3]}));
/// ```
pub fn remove(document: &Value, pointer: &str) -> Result<(Value, Value), PointerError> {
    let tokens = parse(pointer)?;
    let Some((last, parents)) = tokens.split_last() else {
        return Err(PointerError::CannotRemoveRoot);
    };
    let mut root = document.clone();
    let parent = navigate_mut(&mut root, parents, pointer)?;
    let removed = match parent {
        Value::Object(map) => map
            .remove(last)
            .ok_or_else(|| PointerError::NotFound(pointer.to_string()))?,
        Value::Array(items) => {
            if last == "-" {
                return Err(PointerError::NotFound(pointer.to_string()));
            }
            let index = parse_index(last, pointer)?;
            if index >= items.len() {
                return Err(PointerError::IndexOutOfBounds(pointer.to_string()));
            }
            items.remove(index)
        }
        _ => return Err(PointerError::NotContainer(pointer.to_string())),
    };
    Ok((root, removed))
}

fn parse_index(token: &str, pointer: &str) -> Result<usize, PointerError> {
    if token.is_empty()
        || !token.bytes().all(|byte| byte.is_ascii_digit())
        || (token.len() > 1 && token.starts_with('0'))
    {
        return Err(PointerError::NotIndex(pointer.to_string()));
    }
    token
        .parse::<usize>()
        .map_err(|_| PointerError::NotIndex(pointer.to_string()))
}

fn navigate_mut<'a>(
    node: &'a mut Value,
    tokens: &[String],
    pointer: &str,
) -> Result<&'a mut Value, PointerError> {
    let Some((first, rest)) = tokens.split_first() else {
        return Ok(node);
    };
    let child = match node {
        Value::Object(map) => map
            .get_mut(first)
            .ok_or_else(|| PointerError::NotFound(pointer.to_string()))?,
        Value::Array(items) => {
            let index = parse_index(first, pointer)?;
            if index >= items.len() {
                return Err(PointerError::IndexOutOfBounds(pointer.to_string()));
            }
            items
                .get_mut(index)
                .ok_or_else(|| PointerError::IndexOutOfBounds(pointer.to_string()))?
        }
        _ => return Err(PointerError::NotContainer(pointer.to_string())),
    };
    navigate_mut(child, rest, pointer)
}
