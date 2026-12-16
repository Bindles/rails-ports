#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! JSON Schema validation for a practical draft 7 / 2020-12 keyword subset,
//! shaped like the Python `jsonschema` package.
//!
//! Schemas are compiled once into a resolved arena ([`Schema::compile`]) and
//! then validated against many instances ([`Schema::validate`]). Local
//! references (`#/$defs/...` and `#/definitions/...`) are resolved at compile
//! time, including recursive references. [`validate`] is a one-call helper.
//!
//! ```
//! use jsonschema::{validate, Schema};
//! use serde_json::json;
//!
//! let schema = json!({
//!     "type": "object",
//!     "required": ["name"],
//!     "properties": {
//!         "name": {"type": "string", "minLength": 1},
//!         "age": {"type": "integer", "minimum": 0}
//!     }
//! });
//!
//! let compiled = Schema::compile(&schema).expect("the schema is valid");
//! assert!(compiled.validate(&json!({"name": "Ada", "age": 36})).is_ok());
//!
//! let failure = compiled.validate(&json!({"name": 7})).unwrap_err();
//! assert_eq!(failure.path, "$.name");
//! assert_eq!(failure.message, "is not of type \"string\"");
//! assert_eq!(failure.to_string(), "$.name: is not of type \"string\"");
//!
//! assert_eq!(validate(&schema, &json!({"age": 1})).unwrap_err().to_string(), "$: missing required property 'name'");
//! ```
//!
//! # Supported keywords
//!
//! - Any instance: `type` (all seven JSON types; `integer` accepts whole
//!   numbers such as `1.0`), `enum`, `const`, `$ref`, `allOf`, `anyOf`,
//!   `oneOf`, `not`, `if`/`then`/`else`.
//! - Objects: `required`, `properties`, `patternProperties`,
//!   `additionalProperties`, `propertyNames`, `minProperties`, `maxProperties`.
//! - Arrays: `items` (schema or draft 7 tuple), `prefixItems`,
//!   `additionalItems` (applies only to a draft 7 tuple `items`; ignored
//!   otherwise, though its shape is still validated), `minItems`, `maxItems`,
//!   `uniqueItems`, `contains`.
//! - Strings: `minLength`, `maxLength` (Unicode scalar values), `pattern`.
//! - Numbers: `multipleOf` (tolerance `1e-9` on the quotient), `minimum`,
//!   `maximum`, `exclusiveMinimum`, `exclusiveMaximum` (numeric form only).
//! - Boolean schemas `true` and `false`.
//! - Local `$ref` values `#`, `#/...` JSON Pointers into the root schema
//!   (with `~0` / `~1` unescaping). Sibling keywords of `$ref` are ignored, as
//!   in draft 7. `$defs` and `definitions` entries are compiled eagerly.
//! - `format` and annotation keywords (`title`, `description`, `default`,
//!   `$schema`, `$id`, `$comment`, unknown keywords) are ignored.
//!
//! # Order of checks and messages
//!
//! The first failure wins. For every node the order is:
//! `type`, `const`, `enum`, then `$ref` / `allOf` / `anyOf` / `oneOf` / `not` /
//! `if`-`then`-`else`; then type-specific checks:
//!
//! - object: `required`, `propertyNames`, per-key property checks (keys in
//!   sorted order; `properties`, then every matching `patternProperties` in
//!   sorted pattern order, then `additionalProperties`), `minProperties`,
//!   `maxProperties`;
//! - array: `minItems`, `maxItems`, `uniqueItems`, `prefixItems` / `items` /
//!   `additionalItems`, `contains`;
//! - string: `minLength`, `maxLength`, `pattern`;
//! - number: `multipleOf`, `minimum`, `maximum`, `exclusiveMinimum`,
//!   `exclusiveMaximum`.
//!
//! A failed `type` check stops all further checks for that node. Keywords that
//! do not apply to the instance type are ignored. Failure paths start at `$`;
//! object members append `.key` when the key matches `[A-Za-z_][A-Za-z0-9_]*`
//! (otherwise `['key']` with `'` escaped as `\'`), array elements append
//! `[N]`. [`ValidationFailure`] displays as `<path>: <message>`.
//!
//! # Limits
//!
//! - Remote references, `$id`-based base URI resolution, `$anchor` and
//!   percent-encoded pointer tokens are not supported: only `#` and `#/...`
//!   pointers into the root schema resolve. Anything else is
//!   [`SchemaError::UnknownRef`].
//! - `pattern` and `patternProperties` use the `regex` crate syntax (no
//!   look-around or backreferences).
//! - Numbers are compared as IEEE-754 doubles; integers beyond 2^53 can lose
//!   precision in bounds checks.
//! - `multipleOf` treats a value as a multiple when
//!   `|value / multiple - round(value / multiple)| <= 1e-9`.
//! - `minContains`, `maxContains`, `dependentRequired`, `dependentSchemas`,
//!   `unevaluatedProperties`, `unevaluatedItems` and `content*` keywords are
//!   ignored.
//! - Schema nesting deeper than 128 inline levels fails compilation with
//!   [`SchemaError::RecursionLimit`]. Validation allows at most 64 nested
//!   `$ref` expansions; the 65th fails with the message
//!   `recursion limit exceeded`.
//! - [`validate`] returns [`ValidationFailure`] only; a schema that fails to
//!   compile is reported as a failure at path `$` with a message starting
//!   `invalid schema:`.

use std::collections::HashMap;
use std::fmt;

use regex::Regex;
use serde_json::{Map, Value};
use thiserror::Error;

/// Maximum nesting depth of inline schemas accepted at compile time.
const MAX_COMPILE_DEPTH: usize = 128;
/// Maximum number of nested `$ref` expansions allowed during validation.
const MAX_REF_DEPTH: usize = 64;

/// Errors returned by [`Schema::compile`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchemaError {
    /// The value is not a usable schema: wrong shape, unknown type name,
    /// invalid regex, invalid keyword value, or a `$ref` target that is not a
    /// schema.
    #[error("invalid schema: {0}")]
    InvalidSchema(String),
    /// A `$ref` is remote, uses an unsupported form, or points to a location
    /// that does not exist in the root schema.
    #[error("unknown $ref: {0}")]
    UnknownRef(String),
    /// Inline schema nesting is deeper than 128 levels.
    #[error("schema nesting exceeds the compile depth limit of 128 levels")]
    RecursionLimit,
}

/// The first validation failure found for an instance.
///
/// Displays as `<path>: <message>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationFailure {
    /// Location of the failing value: `$`, `.key` / `['key']`, `[N]`.
    pub path: String,
    /// Short human-readable description of the failure.
    pub message: String,
}

impl fmt::Display for ValidationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

impl std::error::Error for ValidationFailure {}

/// A compiled schema ready for validation.
#[derive(Debug)]
pub struct Schema {
    nodes: Vec<Node>,
}

impl Schema {
    /// Compile `schema`, validating keyword shapes and resolving local `$ref`s.
    ///
    /// # Errors
    ///
    /// Returns [`SchemaError::InvalidSchema`] for malformed keyword values or
    /// non-schema values in schema positions, [`SchemaError::UnknownRef`] for
    /// references that cannot be resolved in the root schema, and
    /// [`SchemaError::RecursionLimit`] for inline nesting deeper than 128.
    pub fn compile(schema: &Value) -> Result<Schema, SchemaError> {
        let mut compiler = Compiler::new(schema);
        compiler.pointers.insert("#".to_string(), 0);
        compiler.nodes.push(None);
        let root = compiler.compile_node(schema, "#", 0)?;
        Ok(compiler.finish(root))
    }

    /// Validate `instance` against this schema.
    ///
    /// Returns `Ok(())` when the instance matches, otherwise the first
    /// [`ValidationFailure`] in the documented keyword order.
    pub fn validate(&self, instance: &Value) -> Result<(), ValidationFailure> {
        self.validate_node(0, instance, "$", 0)
    }

    fn validate_node(
        &self,
        index: usize,
        instance: &Value,
        path: &str,
        ref_depth: usize,
    ) -> Result<(), ValidationFailure> {
        match &self.nodes[index] {
            Node::Boolean(true) => Ok(()),
            Node::Boolean(false) => Err(failure(path, "schema is false")),
            Node::Ref(target) => {
                if ref_depth >= MAX_REF_DEPTH {
                    return Err(failure(path, "recursion limit exceeded"));
                }
                self.validate_node(*target, instance, path, ref_depth + 1)
            }
            Node::Schema(node) => self.validate_schema(node, instance, path, ref_depth),
        }
    }

    fn validate_schema(
        &self,
        node: &SchemaNode,
        instance: &Value,
        path: &str,
        ref_depth: usize,
    ) -> Result<(), ValidationFailure> {
        if let Some(types) = &node.types {
            if !types.iter().any(|name| matches_type(name, instance)) {
                return Err(failure(path, &type_message(types)));
            }
        }

        if let Some(expected) = &node.const_value {
            if instance != expected {
                return Err(failure(
                    path,
                    &format!("value does not equal const {expected}"),
                ));
            }
        }

        if let Some(values) = &node.enum_values {
            if !values.contains(instance) {
                return Err(failure(path, "value is not one of the enum values"));
            }
        }

        if let Some(subschemas) = &node.all_of {
            for &subschema in subschemas {
                self.validate_node(subschema, instance, path, ref_depth)?;
            }
        }

        if let Some(subschemas) = &node.any_of {
            let matched = subschemas.iter().any(|&subschema| {
                self.validate_node(subschema, instance, path, ref_depth)
                    .is_ok()
            });
            if !matched {
                return Err(failure(path, "value does not match any schema in anyOf"));
            }
        }

        if let Some(subschemas) = &node.one_of {
            let matches = subschemas
                .iter()
                .filter(|&&subschema| {
                    self.validate_node(subschema, instance, path, ref_depth)
                        .is_ok()
                })
                .count();
            match matches {
                1 => {}
                0 => {
                    return Err(failure(path, "value does not match any schema in oneOf"));
                }
                count => {
                    return Err(failure(
                        path,
                        &format!("value matches more than one schema in oneOf ({count} matches)"),
                    ));
                }
            }
        }

        if let Some(subschema) = node.not {
            if self
                .validate_node(subschema, instance, path, ref_depth)
                .is_ok()
            {
                return Err(failure(path, "value must not match the schema in not"));
            }
        }

        if let Some(if_schema) = node.if_schema {
            if self
                .validate_node(if_schema, instance, path, ref_depth)
                .is_ok()
            {
                if let Some(then_schema) = node.then_schema {
                    self.validate_node(then_schema, instance, path, ref_depth)?;
                }
            } else if let Some(else_schema) = node.else_schema {
                self.validate_node(else_schema, instance, path, ref_depth)?;
            }
        }

        match instance {
            Value::Object(map) => self.validate_object(node, map, path, ref_depth),
            Value::Array(items) => self.validate_array(node, items, path, ref_depth),
            Value::String(text) => validate_string(node, text, path),
            Value::Number(number) => {
                validate_number(node, number.as_f64().unwrap_or(f64::NAN), path)
            }
            Value::Bool(_) | Value::Null => Ok(()),
        }
    }

    fn validate_object(
        &self,
        node: &SchemaNode,
        map: &Map<String, Value>,
        path: &str,
        ref_depth: usize,
    ) -> Result<(), ValidationFailure> {
        for name in &node.required {
            if !map.contains_key(name) {
                return Err(failure(
                    path,
                    &format!("missing required property '{name}'"),
                ));
            }
        }

        let mut keys: Vec<&str> = map.keys().map(String::as_str).collect();
        keys.sort_unstable();

        if let Some(subschema) = node.property_names {
            for key in &keys {
                let name = Value::String((*key).to_string());
                if let Err(inner) = self.validate_node(subschema, &name, path, ref_depth) {
                    return Err(failure(
                        &child_path(path, key),
                        &format!("property name is invalid: {}", inner.message),
                    ));
                }
            }
        }

        for key in &keys {
            let Some(value) = map.get(*key) else {
                continue;
            };
            let child = child_path(path, key);
            let mut matched = false;

            if let Some((_, subschema)) = node
                .properties
                .iter()
                .find(|(name, _)| name.as_str() == *key)
            {
                matched = true;
                self.validate_node(*subschema, value, &child, ref_depth)?;
            }

            for (pattern, subschema) in &node.pattern_properties {
                if pattern.is_match(key) {
                    matched = true;
                    self.validate_node(*subschema, value, &child, ref_depth)?;
                }
            }

            if !matched {
                if let Some(subschema) = node.additional_properties {
                    self.validate_node(subschema, value, &child, ref_depth)?;
                }
            }
        }

        let count = map.len();
        if let Some(minimum) = node.min_properties {
            if count < minimum {
                return Err(failure(
                    path,
                    &format!("object has {count} properties, fewer than the minimum of {minimum}"),
                ));
            }
        }
        if let Some(maximum) = node.max_properties {
            if count > maximum {
                return Err(failure(
                    path,
                    &format!("object has {count} properties, more than the maximum of {maximum}"),
                ));
            }
        }
        Ok(())
    }

    fn validate_array(
        &self,
        node: &SchemaNode,
        items: &[Value],
        path: &str,
        ref_depth: usize,
    ) -> Result<(), ValidationFailure> {
        let count = items.len();
        if let Some(minimum) = node.min_items {
            if count < minimum {
                return Err(failure(
                    path,
                    &format!("array has {count} items, fewer than the minimum of {minimum}"),
                ));
            }
        }
        if let Some(maximum) = node.max_items {
            if count > maximum {
                return Err(failure(
                    path,
                    &format!("array has {count} items, more than the maximum of {maximum}"),
                ));
            }
        }
        if node.unique_items {
            for first in 0..count {
                for second in (first + 1)..count {
                    if items[first] == items[second] {
                        return Err(failure(
                            path,
                            &format!(
                                "array items must be unique (items at index {first} and {second} are equal)"
                            ),
                        ));
                    }
                }
            }
        }

        let prefix_count = node.prefix_items.len();
        for (index, item) in items.iter().enumerate() {
            let child = format!("{path}[{index}]");
            if index < prefix_count {
                self.validate_node(node.prefix_items[index], item, &child, ref_depth)?;
                continue;
            }
            match &node.items {
                Some(ItemsSchema::Single(subschema)) => {
                    self.validate_node(*subschema, item, &child, ref_depth)?;
                }
                Some(ItemsSchema::Tuple(subschemas)) => {
                    if index < subschemas.len() {
                        self.validate_node(subschemas[index], item, &child, ref_depth)?;
                    } else if let Some(subschema) = node.additional_items {
                        self.validate_node(subschema, item, &child, ref_depth)?;
                    }
                }
                None => {}
            }
        }

        if let Some(subschema) = node.contains {
            let matched = items
                .iter()
                .any(|item| self.validate_node(subschema, item, path, ref_depth).is_ok());
            if !matched {
                return Err(failure(path, "array does not contain any matching items"));
            }
        }
        Ok(())
    }
}

/// Validate `instance` against `schema` in one call.
///
/// This compiles `schema` and validates `instance`. If the schema itself does
/// not compile, the error is reported as a [`ValidationFailure`] at path `$`
/// with a message starting `invalid schema:` (use [`Schema::compile`] when you
/// need the typed [`SchemaError`]).
pub fn validate(schema: &Value, instance: &Value) -> Result<(), ValidationFailure> {
    match Schema::compile(schema) {
        Ok(compiled) => compiled.validate(instance),
        Err(error) => Err(ValidationFailure {
            path: "$".to_string(),
            message: format!("invalid schema: {error}"),
        }),
    }
}

#[derive(Debug)]
enum Node {
    Boolean(bool),
    Ref(usize),
    Schema(Box<SchemaNode>),
}

#[derive(Debug, Default)]
struct SchemaNode {
    types: Option<Vec<&'static str>>,
    const_value: Option<Value>,
    enum_values: Option<Vec<Value>>,
    all_of: Option<Vec<usize>>,
    any_of: Option<Vec<usize>>,
    one_of: Option<Vec<usize>>,
    not: Option<usize>,
    if_schema: Option<usize>,
    then_schema: Option<usize>,
    else_schema: Option<usize>,
    required: Vec<String>,
    properties: Vec<(String, usize)>,
    pattern_properties: Vec<(Regex, usize)>,
    additional_properties: Option<usize>,
    property_names: Option<usize>,
    min_properties: Option<usize>,
    max_properties: Option<usize>,
    items: Option<ItemsSchema>,
    prefix_items: Vec<usize>,
    additional_items: Option<usize>,
    min_items: Option<usize>,
    max_items: Option<usize>,
    unique_items: bool,
    contains: Option<usize>,
    min_length: Option<usize>,
    max_length: Option<usize>,
    pattern: Option<Regex>,
    multiple_of: Option<f64>,
    minimum: Option<f64>,
    maximum: Option<f64>,
    exclusive_minimum: Option<f64>,
    exclusive_maximum: Option<f64>,
}

#[derive(Debug)]
enum ItemsSchema {
    Single(usize),
    Tuple(Vec<usize>),
}

struct Compiler<'a> {
    root: &'a Value,
    nodes: Vec<Option<Node>>,
    pointers: HashMap<String, usize>,
}

impl<'a> Compiler<'a> {
    fn new(root: &'a Value) -> Compiler<'a> {
        Compiler {
            root,
            nodes: Vec::new(),
            pointers: HashMap::new(),
        }
    }

    fn finish(mut self, root_node: Node) -> Schema {
        self.nodes[0] = Some(root_node);
        let nodes = self
            .nodes
            .into_iter()
            .map(|node| node.expect("every reserved schema node is compiled"))
            .collect();
        Schema { nodes }
    }

    fn compile_at(
        &mut self,
        value: &'a Value,
        pointer: &str,
        depth: usize,
    ) -> Result<usize, SchemaError> {
        if depth > MAX_COMPILE_DEPTH {
            return Err(SchemaError::RecursionLimit);
        }
        if let Some(&index) = self.pointers.get(pointer) {
            return Ok(index);
        }
        let index = self.nodes.len();
        self.nodes.push(None);
        self.pointers.insert(pointer.to_string(), index);
        let node = self.compile_node(value, pointer, depth)?;
        self.nodes[index] = Some(node);
        Ok(index)
    }

    fn compile_node(
        &mut self,
        value: &'a Value,
        pointer: &str,
        depth: usize,
    ) -> Result<Node, SchemaError> {
        if depth > MAX_COMPILE_DEPTH {
            return Err(SchemaError::RecursionLimit);
        }
        match value {
            Value::Bool(accept) => Ok(Node::Boolean(*accept)),
            Value::Object(map) => self.compile_object(map, pointer, depth),
            _ => Err(invalid(format!(
                "schema at {pointer} must be an object or boolean"
            ))),
        }
    }

    fn compile_schema_array(
        &mut self,
        map: &'a Map<String, Value>,
        keyword: &str,
        pointer: &str,
        depth: usize,
    ) -> Result<Option<Vec<usize>>, SchemaError> {
        let Some(value) = map.get(keyword) else {
            return Ok(None);
        };
        let subschemas = value
            .as_array()
            .ok_or_else(|| invalid(format!("`{keyword}` must be an array of schemas")))?;
        let mut indices = Vec::with_capacity(subschemas.len());
        for (index, subschema) in subschemas.iter().enumerate() {
            let child_pointer = format!("{pointer}/{keyword}/{index}");
            indices.push(self.compile_at(subschema, &child_pointer, depth + 1)?);
        }
        Ok(Some(indices))
    }

    fn compile_single_schema(
        &mut self,
        map: &'a Map<String, Value>,
        keyword: &str,
        pointer: &str,
        depth: usize,
    ) -> Result<Option<usize>, SchemaError> {
        let Some(value) = map.get(keyword) else {
            return Ok(None);
        };
        let child_pointer = format!("{pointer}/{keyword}");
        Ok(Some(self.compile_at(value, &child_pointer, depth + 1)?))
    }

    fn compile_object(
        &mut self,
        map: &'a Map<String, Value>,
        pointer: &str,
        depth: usize,
    ) -> Result<Node, SchemaError> {
        if let Some(reference_value) = map.get("$ref") {
            let reference = reference_value
                .as_str()
                .ok_or_else(|| invalid("`$ref` must be a string"))?;
            let target = self.resolve_ref(reference, depth)?;
            return Ok(Node::Ref(target));
        }

        // Boxed so deep schema nesting uses little stack per compile level.
        let mut node = Box::new(SchemaNode::default());

        if let Some(value) = map.get("type") {
            node.types = Some(parse_types(value)?);
        }
        if let Some(value) = map.get("const") {
            node.const_value = Some(value.clone());
        }
        if let Some(value) = map.get("enum") {
            let values = value
                .as_array()
                .ok_or_else(|| invalid("`enum` must be an array"))?;
            node.enum_values = Some(values.clone());
        }

        node.all_of = self.compile_schema_array(map, "allOf", pointer, depth)?;
        node.any_of = self.compile_schema_array(map, "anyOf", pointer, depth)?;
        node.one_of = self.compile_schema_array(map, "oneOf", pointer, depth)?;
        node.not = self.compile_single_schema(map, "not", pointer, depth)?;
        node.if_schema = self.compile_single_schema(map, "if", pointer, depth)?;
        node.then_schema = self.compile_single_schema(map, "then", pointer, depth)?;
        node.else_schema = self.compile_single_schema(map, "else", pointer, depth)?;

        if let Some(value) = map.get("required") {
            let names = value
                .as_array()
                .ok_or_else(|| invalid("`required` must be an array of strings"))?;
            for name in names {
                let name = name
                    .as_str()
                    .ok_or_else(|| invalid("`required` must be an array of strings"))?;
                node.required.push(name.to_string());
            }
        }

        if let Some(value) = map.get("properties") {
            let properties = value
                .as_object()
                .ok_or_else(|| invalid("`properties` must be an object"))?;
            let mut entries: Vec<(&String, &Value)> = properties.iter().collect();
            entries.sort_by(|left, right| left.0.cmp(right.0));
            for (name, subschema) in entries {
                let child_pointer = format!("{pointer}/properties/{}", escape_pointer_token(name));
                let index = self.compile_at(subschema, &child_pointer, depth + 1)?;
                node.properties.push((name.clone(), index));
            }
        }

        if let Some(value) = map.get("patternProperties") {
            let patterns = value
                .as_object()
                .ok_or_else(|| invalid("`patternProperties` must be an object"))?;
            let mut entries: Vec<(&String, &Value)> = patterns.iter().collect();
            entries.sort_by(|left, right| left.0.cmp(right.0));
            for (pattern, subschema) in entries {
                let regex = Regex::new(pattern).map_err(|error| {
                    invalid(format!(
                        "invalid regex in `patternProperties` {pattern:?}: {error}"
                    ))
                })?;
                let child_pointer = format!(
                    "{pointer}/patternProperties/{}",
                    escape_pointer_token(pattern)
                );
                let index = self.compile_at(subschema, &child_pointer, depth + 1)?;
                node.pattern_properties.push((regex, index));
            }
        }

        node.additional_properties =
            self.compile_single_schema(map, "additionalProperties", pointer, depth)?;
        node.property_names = self.compile_single_schema(map, "propertyNames", pointer, depth)?;
        if let Some(value) = map.get("minProperties") {
            node.min_properties = Some(non_negative_usize(value, "minProperties")?);
        }
        if let Some(value) = map.get("maxProperties") {
            node.max_properties = Some(non_negative_usize(value, "maxProperties")?);
        }

        if let Some(value) = map.get("items") {
            if let Some(subschemas) = value.as_array() {
                if map.contains_key("prefixItems") {
                    return Err(invalid(
                        "`items` must be a schema when `prefixItems` is present",
                    ));
                }
                let mut indices = Vec::with_capacity(subschemas.len());
                for (index, subschema) in subschemas.iter().enumerate() {
                    let child_pointer = format!("{pointer}/items/{index}");
                    indices.push(self.compile_at(subschema, &child_pointer, depth + 1)?);
                }
                node.items = Some(ItemsSchema::Tuple(indices));
            } else {
                let child_pointer = format!("{pointer}/items");
                let index = self.compile_at(value, &child_pointer, depth + 1)?;
                node.items = Some(ItemsSchema::Single(index));
            }
        }
        if let Some(indices) = self.compile_schema_array(map, "prefixItems", pointer, depth)? {
            node.prefix_items = indices;
        }
        if let Some(index) = self.compile_single_schema(map, "additionalItems", pointer, depth)? {
            if matches!(node.items, Some(ItemsSchema::Tuple(_))) {
                node.additional_items = Some(index);
            }
        }
        if let Some(value) = map.get("minItems") {
            node.min_items = Some(non_negative_usize(value, "minItems")?);
        }
        if let Some(value) = map.get("maxItems") {
            node.max_items = Some(non_negative_usize(value, "maxItems")?);
        }
        if let Some(value) = map.get("uniqueItems") {
            node.unique_items = value
                .as_bool()
                .ok_or_else(|| invalid("`uniqueItems` must be a boolean"))?;
        }
        node.contains = self.compile_single_schema(map, "contains", pointer, depth)?;

        if let Some(value) = map.get("minLength") {
            node.min_length = Some(non_negative_usize(value, "minLength")?);
        }
        if let Some(value) = map.get("maxLength") {
            node.max_length = Some(non_negative_usize(value, "maxLength")?);
        }
        if let Some(value) = map.get("pattern") {
            let pattern = value
                .as_str()
                .ok_or_else(|| invalid("`pattern` must be a string"))?;
            let regex = Regex::new(pattern).map_err(|error| {
                invalid(format!("invalid regex in `pattern` {pattern:?}: {error}"))
            })?;
            node.pattern = Some(regex);
        }

        if let Some(value) = map.get("multipleOf") {
            let multiple = finite_number(value, "multipleOf")?;
            if multiple <= 0.0 {
                return Err(invalid("`multipleOf` must be greater than 0"));
            }
            node.multiple_of = Some(multiple);
        }
        if let Some(value) = map.get("minimum") {
            node.minimum = Some(finite_number(value, "minimum")?);
        }
        if let Some(value) = map.get("maximum") {
            node.maximum = Some(finite_number(value, "maximum")?);
        }
        if let Some(value) = map.get("exclusiveMinimum") {
            node.exclusive_minimum = Some(finite_number(value, "exclusiveMinimum")?);
        }
        if let Some(value) = map.get("exclusiveMaximum") {
            node.exclusive_maximum = Some(finite_number(value, "exclusiveMaximum")?);
        }

        for keyword in ["$defs", "definitions"] {
            if let Some(value) = map.get(keyword) {
                let definitions = value
                    .as_object()
                    .ok_or_else(|| invalid(format!("`{keyword}` must be an object")))?;
                let mut entries: Vec<(&String, &Value)> = definitions.iter().collect();
                entries.sort_by(|left, right| left.0.cmp(right.0));
                for (name, subschema) in entries {
                    let child_pointer =
                        format!("{pointer}/{keyword}/{}", escape_pointer_token(name));
                    self.compile_at(subschema, &child_pointer, depth + 1)?;
                }
            }
        }

        Ok(Node::Schema(node))
    }

    fn resolve_ref(&mut self, reference: &str, depth: usize) -> Result<usize, SchemaError> {
        let Some(fragment) = reference.strip_prefix('#') else {
            return Err(SchemaError::UnknownRef(reference.to_string()));
        };
        if !fragment.is_empty() && !fragment.starts_with('/') {
            return Err(SchemaError::UnknownRef(reference.to_string()));
        }
        if let Some(&index) = self.pointers.get(reference) {
            return Ok(index);
        }
        let root: &'a Value = self.root;
        let target = resolve_pointer(root, fragment)
            .ok_or_else(|| SchemaError::UnknownRef(reference.to_string()))?;
        self.compile_at(target, reference, depth + 1)
    }
}

fn invalid(message: impl Into<String>) -> SchemaError {
    SchemaError::InvalidSchema(message.into())
}

fn failure(path: &str, message: &str) -> ValidationFailure {
    ValidationFailure {
        path: path.to_string(),
        message: message.to_string(),
    }
}

fn parse_types(value: &Value) -> Result<Vec<&'static str>, SchemaError> {
    fn known(name: &str) -> Option<&'static str> {
        Some(match name {
            "null" => "null",
            "boolean" => "boolean",
            "object" => "object",
            "array" => "array",
            "number" => "number",
            "string" => "string",
            "integer" => "integer",
            _ => return None,
        })
    }

    match value {
        Value::String(name) => {
            let name = known(name).ok_or_else(|| invalid(format!("unknown type `{name}`")))?;
            Ok(vec![name])
        }
        Value::Array(items) => {
            if items.is_empty() {
                return Err(invalid("`type` array must not be empty"));
            }
            let mut types = Vec::with_capacity(items.len());
            for item in items {
                let name = item
                    .as_str()
                    .ok_or_else(|| invalid("`type` entries must be strings"))?;
                let name = known(name).ok_or_else(|| invalid(format!("unknown type `{name}`")))?;
                if types.contains(&name) {
                    return Err(invalid(format!("duplicate type `{name}`")));
                }
                types.push(name);
            }
            Ok(types)
        }
        _ => Err(invalid("`type` must be a string or an array of strings")),
    }
}

fn matches_type(name: &str, instance: &Value) -> bool {
    match name {
        "null" => instance.is_null(),
        "boolean" => instance.is_boolean(),
        "object" => instance.is_object(),
        "array" => instance.is_array(),
        "string" => instance.is_string(),
        "number" => instance.is_number(),
        "integer" => match instance {
            Value::Number(number) => {
                number.is_i64()
                    || number.is_u64()
                    || number
                        .as_f64()
                        .map(|float| float.is_finite() && float.fract() == 0.0)
                        .unwrap_or(false)
            }
            _ => false,
        },
        _ => false,
    }
}

fn type_message(types: &[&str]) -> String {
    if types.len() == 1 {
        format!("is not of type \"{}\"", types[0])
    } else {
        let names: Vec<String> = types.iter().map(|name| format!("\"{name}\"")).collect();
        format!("is not of types {}", names.join(", "))
    }
}

fn validate_string(node: &SchemaNode, text: &str, path: &str) -> Result<(), ValidationFailure> {
    let length = text.chars().count();
    if let Some(minimum) = node.min_length {
        if length < minimum {
            return Err(failure(
                path,
                &format!("string is shorter than the minimum length of {minimum}"),
            ));
        }
    }
    if let Some(maximum) = node.max_length {
        if length > maximum {
            return Err(failure(
                path,
                &format!("string is longer than the maximum length of {maximum}"),
            ));
        }
    }
    if let Some(pattern) = &node.pattern {
        if !pattern.is_match(text) {
            return Err(failure(
                path,
                &format!("string does not match pattern \"{}\"", pattern.as_str()),
            ));
        }
    }
    Ok(())
}

fn validate_number(node: &SchemaNode, number: f64, path: &str) -> Result<(), ValidationFailure> {
    if let Some(multiple) = node.multiple_of {
        let quotient = number / multiple;
        let delta = (quotient - quotient.round()).abs();
        if !delta.is_finite() || delta > 1e-9 {
            return Err(failure(
                path,
                &format!("number is not a multiple of {multiple}"),
            ));
        }
    }
    if let Some(minimum) = node.minimum {
        if number < minimum {
            return Err(failure(
                path,
                &format!("number is less than the minimum of {minimum}"),
            ));
        }
    }
    if let Some(maximum) = node.maximum {
        if number > maximum {
            return Err(failure(
                path,
                &format!("number is greater than the maximum of {maximum}"),
            ));
        }
    }
    if let Some(minimum) = node.exclusive_minimum {
        if number <= minimum {
            return Err(failure(
                path,
                &format!("number is less than or equal to the exclusive minimum of {minimum}"),
            ));
        }
    }
    if let Some(maximum) = node.exclusive_maximum {
        if number >= maximum {
            return Err(failure(
                path,
                &format!("number is greater than or equal to the exclusive maximum of {maximum}"),
            ));
        }
    }
    Ok(())
}

fn non_negative_usize(value: &Value, keyword: &str) -> Result<usize, SchemaError> {
    let Some(number) = value.as_number() else {
        return Err(invalid(format!(
            "`{keyword}` must be a non-negative integer"
        )));
    };
    if let Some(unsigned) = number.as_u64() {
        return usize::try_from(unsigned).map_err(|_| invalid(format!("`{keyword}` is too large")));
    }
    if let Some(signed) = number.as_i64() {
        if signed < 0 {
            return Err(invalid(format!(
                "`{keyword}` must be a non-negative integer"
            )));
        }
        return usize::try_from(signed).map_err(|_| invalid(format!("`{keyword}` is too large")));
    }
    if let Some(float) = number.as_f64() {
        if float.is_finite() && float >= 0.0 && float.fract() == 0.0 && float <= usize::MAX as f64 {
            return Ok(float as usize);
        }
    }
    Err(invalid(format!(
        "`{keyword}` must be a non-negative integer"
    )))
}

fn finite_number(value: &Value, keyword: &str) -> Result<f64, SchemaError> {
    match value.as_f64() {
        Some(number) if number.is_finite() => Ok(number),
        _ => Err(invalid(format!("`{keyword}` must be a number"))),
    }
}

fn escape_pointer_token(token: &str) -> String {
    token.replace('~', "~0").replace('/', "~1")
}

fn resolve_pointer<'a>(root: &'a Value, fragment: &str) -> Option<&'a Value> {
    if fragment.is_empty() {
        return Some(root);
    }
    let rest = fragment.strip_prefix('/')?;
    let mut current = root;
    for raw in rest.split('/') {
        let token = raw.replace("~1", "/").replace("~0", "~");
        current = match current {
            Value::Object(map) => map.get(&token)?,
            Value::Array(items) => {
                if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
                    return None;
                }
                if token.len() > 1 && token.starts_with('0') {
                    return None;
                }
                let index: usize = token.parse().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }
    Some(current)
}

fn is_identifier(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn child_path(parent: &str, key: &str) -> String {
    if is_identifier(key) {
        format!("{parent}.{key}")
    } else {
        let escaped = key.replace('\'', "\\'");
        format!("{parent}['{escaped}']")
    }
}
