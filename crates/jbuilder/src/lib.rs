#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! JSON object builder shaped like the jbuilder gem.
//!
//! ```
//! use jbuilder::{Jbuilder, Value};
//!
//! let json = Jbuilder::new()
//!     .int("id", 7)
//!     .str("name", "Ada")
//!     .array("tags", vec![Value::Str("rust".to_string())])
//!     .render();
//! assert_eq!(json, r#"{"id":7,"name":"Ada","tags":["rust"]}"#);
//! ```

/// A JSON value used by [`Jbuilder`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// JSON `null`.
    Null,
    /// JSON boolean value.
    Bool(bool),
    /// Signed 64-bit JSON integer.
    Int(i64),
    /// JSON string value.
    Str(String),
    /// Ordered JSON array of values.
    Array(Vec<Value>),
    /// Ordered JSON object as key/value pairs; duplicate keys stay in place.
    Object(Vec<(String, Value)>),
}

impl Value {
    /// Render this value as compact JSON.
    ///
    /// Object entries keep their stored order, duplicate keys included.
    /// Strings are escaped per RFC 8259: quotes, backslashes, newlines,
    /// carriage returns, tabs and other control characters below `U+0020`.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out);
        out
    }

    /// Look up a key when this value is an object.
    ///
    /// Returns the first matching pair for duplicate keys and `None` for
    /// non-object values or missing keys.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn write_json(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Self::Int(value) => out.push_str(&value.to_string()),
            Self::Str(value) => write_string(value, out),
            Self::Array(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write_json(out);
                }
                out.push(']');
            }
            Self::Object(pairs) => write_object(pairs, out),
        }
    }
}

fn write_object(pairs: &[(String, Value)], out: &mut String) {
    out.push('{');
    for (index, (key, value)) in pairs.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_string(key, out);
        out.push(':');
        value.write_json(out);
    }
    out.push('}');
}

fn write_string(value: &str, out: &mut String) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch < ' ' => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let code = ch as usize;
                out.push_str("\\u00");
                out.push(char::from(HEX[(code >> 4) & 0x0f]));
                out.push(char::from(HEX[code & 0x0f]));
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
}

/// Builder for one JSON object.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Jbuilder {
    pairs: Vec<(String, Value)>,
}

impl Jbuilder {
    /// Create an empty JSON object builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a key. A later set for the same key replaces the value in place.
    pub fn set(&mut self, key: &str, value: Value) {
        if let Some(pair) = self.pairs.iter_mut().find(|(k, _)| k == key) {
            pair.1 = value;
        } else {
            self.pairs.push((key.to_string(), value));
        }
    }

    /// Set a string key and return the builder, replacing an existing key in place.
    pub fn str(mut self, key: &str, value: impl Into<String>) -> Self {
        self.set(key, Value::Str(value.into()));
        self
    }

    /// Set a signed 64-bit integer key and return the builder.
    pub fn int(mut self, key: &str, value: i64) -> Self {
        self.set(key, Value::Int(value));
        self
    }

    /// Set a boolean key and return the builder.
    pub fn bool(mut self, key: &str, value: bool) -> Self {
        self.set(key, Value::Bool(value));
        self
    }

    /// Set a JSON null key and return the builder.
    pub fn null(mut self, key: &str) -> Self {
        self.set(key, Value::Null);
        self
    }

    /// Set an array key from the given values and return the builder.
    pub fn array(mut self, key: &str, items: Vec<Value>) -> Self {
        self.set(key, Value::Array(items));
        self
    }

    /// Nest another builder as an object value and return the builder.
    pub fn object(mut self, key: &str, nested: Jbuilder) -> Self {
        self.set(key, nested.build());
        self
    }

    /// Convert the builder into its JSON object value.
    pub fn build(self) -> Value {
        Value::Object(self.pairs)
    }

    /// Render the current object as compact JSON, keeping key insertion order.
    ///
    /// The builder is borrowed and can be rendered more than once. No clone
    /// of the stored values is made.
    pub fn render(&self) -> String {
        let mut out = String::new();
        write_object(&self.pairs, &mut out);
        out
    }
}
