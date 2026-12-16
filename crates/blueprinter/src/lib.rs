//! JSON presenters for Rust, shaped like the Ruby [`blueprinter`] gem.
//!
//! A [`Blueprint`] is a small, cloneable description of how to turn a record
//! into a JSON object: an optional identifier, named fields, associations
//! (other blueprints), and named views that include or exclude field names.
//! Extractors are plain closures, so a blueprint needs no derive macro and no
//! reflection.
//!
//! ```
//! use blueprinter::Blueprint;
//! use serde_json::json;
//!
//! struct User {
//!     id: u64,
//!     name: String,
//!     email: String,
//! }
//!
//! let blueprint = Blueprint::<User>::new()
//!     .identifier("id", |user| json!(user.id))
//!     .field("name", |user| json!(user.name))
//!     .field("email", |user| json!(user.email))
//!     .view("public", |view| view.include(&["name"]));
//!
//! let user = User {
//!     id: 7,
//!     name: "Ada".into(),
//!     email: "ada@example.com".into(),
//! };
//!
//! assert_eq!(
//!     blueprint.render(&user),
//!     json!({"id": 7, "name": "Ada", "email": "ada@example.com"})
//! );
//! assert_eq!(
//!     blueprint.render_view(&user, "public").unwrap(),
//!     json!({"id": 7, "name": "Ada"})
//! );
//! assert_eq!(
//!     blueprint.render_with_root(&user, "user"),
//!     json!({"user": {"id": 7, "name": "Ada", "email": "ada@example.com"}})
//! );
//! ```
//!
//! # View semantics
//!
//! The base render contains the identifier (if any), every field and every
//! association. A named view has optional `include` and `exclude` lists:
//!
//! 1. If `include` is non-empty, only the identifier plus the listed
//!    field/association names are kept.
//! 2. Then `exclude` removes its listed names.
//!
//! The identifier is always rendered and cannot be excluded. Every name in
//! `include` or `exclude` must be a declared identifier, field or association;
//! otherwise rendering returns [`BlueprintError::UnknownField`]. An unknown
//! view name returns [`BlueprintError::UnknownView`]. Views are validated even
//! when rendering an empty slice with [`Blueprint::render_many_view`].
//!
//! # Associations
//!
//! [`Blueprint::has_one`] renders `null` when the extractor returns `None` and
//! otherwise renders the child record with the child blueprint's base view.
//! [`Blueprint::has_many`] renders an array in extractor order (empty when
//! there are no children). Nested blueprints always use their base view; views
//! are not propagated into children.
//!
//! # Divergences and limits
//!
//! - Fields are closures over `&T`; there is no derive macro or class-method
//!   DSL. Build blueprints with the builder methods.
//! - Duplicate declarations: a later field or association with the same name
//!   replaces the earlier one, a later identifier replaces the earlier
//!   identifier, and a later view with the same name replaces the earlier view
//!   config.
//! - Identifiers cannot be excluded. A field with the identifier's name is
//!   still overwritten by the identifier in the rendered object.
//! - The result is a [`serde_json::Value`]. With serde_json's default features
//!   object keys are sorted; use `serde_json::to_string` yourself if you need a
//!   string.
//! - No `meta`, `reflection`, proc-macro/`Blueprinter::Base` class syntax, or
//!   root inference. The root is always explicit.
//! - This crate is an independent port; it is not affiliated with the
//!   blueprinter gem.
//!
//! [`blueprinter`]: https://github.com/procore-oss/blueprinter

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::sync::Arc;

use serde_json::{Map, Value};

/// A rendering failure: an unknown view name or an undeclared view field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BlueprintError {
    /// A view with this name was never declared on the blueprint.
    #[error("unknown view: {0}")]
    UnknownView(String),
    /// A view included or excluded a name that is not a declared identifier,
    /// field or association.
    #[error("unknown field: {0}")]
    UnknownField(String),
}

/// Configuration of one named view: which names to keep and which to drop.
///
/// Build it with [`ViewConfig::default()`] (or [`ViewConfig::new`]) and chain
/// [`ViewConfig::include`] / [`ViewConfig::exclude`]. Repeated calls append
/// names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewConfig {
    include: Vec<String>,
    exclude: Vec<String>,
}

impl ViewConfig {
    /// An empty view config: no include restriction and no exclusions.
    pub fn new() -> ViewConfig {
        ViewConfig::default()
    }

    /// Restrict the view to the listed field/association names (plus the
    /// identifier). Calling this again appends names.
    pub fn include(mut self, names: &[&str]) -> ViewConfig {
        self.include
            .extend(names.iter().map(|name| (*name).to_string()));
        self
    }

    /// Remove the listed field/association names from the view. Calling this
    /// again appends names. Excluding the identifier name is allowed and
    /// ignored at render time.
    pub fn exclude(mut self, names: &[&str]) -> ViewConfig {
        self.exclude
            .extend(names.iter().map(|name| (*name).to_string()));
        self
    }

    /// Names added with [`ViewConfig::include`], in order.
    pub fn includes(&self) -> &[String] {
        &self.include
    }

    /// Names added with [`ViewConfig::exclude`], in order.
    pub fn excludes(&self) -> &[String] {
        &self.exclude
    }
}

type RenderFn<T> = Arc<dyn Fn(&T) -> Value + Send + Sync>;

#[derive(Clone)]
struct Entry<T> {
    name: String,
    render: RenderFn<T>,
}

/// A cloneable blueprint that renders records of type `T` to JSON objects.
///
/// Clones share their extractor closures through `Arc`, so a child blueprint
/// can be reused by several parents. Cloning is cheap.
#[derive(Clone)]
pub struct Blueprint<T> {
    identifier: Option<(String, RenderFn<T>)>,
    entries: Vec<Entry<T>>,
    views: Vec<(String, ViewConfig)>,
}

impl<T> Default for Blueprint<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Blueprint<T> {
    /// Create an empty blueprint with no identifier, fields or views.
    pub fn new() -> Blueprint<T> {
        Blueprint {
            identifier: None,
            entries: Vec::new(),
            views: Vec::new(),
        }
    }

    /// Add a named field whose value comes from `extractor`.
    ///
    /// If a field or association with the same name already exists, it is
    /// replaced (last declaration wins).
    pub fn field<F>(mut self, name: &str, extractor: F) -> Blueprint<T>
    where
        F: Fn(&T) -> Value + Send + Sync + 'static,
    {
        self.upsert_entry(name, Arc::new(extractor));
        self
    }

    /// Set the identifier field. The identifier is rendered first-class in
    /// every view and cannot be excluded.
    ///
    /// If an identifier was set before, it is replaced.
    pub fn identifier<F>(mut self, name: &str, extractor: F) -> Blueprint<T>
    where
        F: Fn(&T) -> Value + Send + Sync + 'static,
    {
        self.identifier = Some((name.to_string(), Arc::new(extractor)));
        self
    }

    /// Declare a named view. `configure` receives a fresh [`ViewConfig`].
    ///
    /// If a view with the same name already exists, its config is replaced.
    pub fn view(
        mut self,
        name: &str,
        configure: impl FnOnce(ViewConfig) -> ViewConfig,
    ) -> Blueprint<T> {
        let config = configure(ViewConfig::new());
        if let Some((_, existing)) = self.views.iter_mut().find(|(n, _)| n == name) {
            *existing = config;
        } else {
            self.views.push((name.to_string(), config));
        }
        self
    }

    /// Add a `has_one` association rendered with `blueprint`'s base view.
    ///
    /// The rendered value is `null` when `extractor` returns `None`, otherwise
    /// the child object. Replaces an earlier field or association with the same
    /// name.
    pub fn has_one<U: 'static, F>(
        mut self,
        name: &str,
        extractor: F,
        blueprint: Blueprint<U>,
    ) -> Blueprint<T>
    where
        F: Fn(&T) -> Option<U> + Send + Sync + 'static,
    {
        let render: RenderFn<T> = Arc::new(move |record: &T| match extractor(record) {
            Some(child) => blueprint.render(&child),
            None => Value::Null,
        });
        self.upsert_entry(name, render);
        self
    }

    /// Add a `has_many` association rendered as an array of `blueprint`'s base
    /// view, in extractor order. Replaces an earlier field or association with
    /// the same name.
    pub fn has_many<U: 'static, F>(
        mut self,
        name: &str,
        extractor: F,
        blueprint: Blueprint<U>,
    ) -> Blueprint<T>
    where
        F: Fn(&T) -> Vec<U> + Send + Sync + 'static,
    {
        let render: RenderFn<T> = Arc::new(move |record: &T| {
            Value::Array(
                extractor(record)
                    .iter()
                    .map(|child| blueprint.render(child))
                    .collect(),
            )
        });
        self.upsert_entry(name, render);
        self
    }

    /// Render a record with the base view: identifier, all fields and all
    /// associations, with no root wrapper.
    pub fn render(&self, record: &T) -> Value {
        self.render_with_config(record, None)
    }

    /// Render a record with a named view, or return an error when the view is
    /// unknown or names an undeclared field/association.
    pub fn render_view(&self, record: &T, view: &str) -> Result<Value, BlueprintError> {
        let config = self.resolve_view(view)?;
        Ok(self.render_with_config(record, Some(config)))
    }

    /// Render a record and wrap the object in `{"<root>": {...}}`.
    pub fn render_with_root(&self, record: &T, root: &str) -> Value {
        let mut map = Map::new();
        map.insert(root.to_string(), self.render(record));
        Value::Object(map)
    }

    /// Render a record with a named view and wrap it in `{"<root>": {...}}`.
    /// Returns the same view errors as [`Blueprint::render_view`].
    pub fn render_view_with_root(
        &self,
        record: &T,
        view: &str,
        root: &str,
    ) -> Result<Value, BlueprintError> {
        let rendered = self.render_view(record, view)?;
        let mut map = Map::new();
        map.insert(root.to_string(), rendered);
        Ok(Value::Object(map))
    }

    /// Render every record with the base view, in order.
    pub fn render_many(&self, records: &[T]) -> Vec<Value> {
        records.iter().map(|record| self.render(record)).collect()
    }

    /// Render every record with a named view, in order.
    ///
    /// The view is validated against the declarations even when `records` is
    /// empty, so an unknown view or field still returns an error.
    pub fn render_many_view(
        &self,
        records: &[T],
        view: &str,
    ) -> Result<Vec<Value>, BlueprintError> {
        let config = self.resolve_view(view)?;
        Ok(records
            .iter()
            .map(|record| self.render_with_config(record, Some(config)))
            .collect())
    }

    /// Render every record with the base view and wrap the array in
    /// `{"<root>": [...]}`.
    pub fn render_many_with_root(&self, records: &[T], root: &str) -> Value {
        let mut map = Map::new();
        map.insert(root.to_string(), Value::Array(self.render_many(records)));
        Value::Object(map)
    }

    fn upsert_entry(&mut self, name: &str, render: RenderFn<T>) {
        if let Some(existing) = self.entries.iter_mut().find(|entry| entry.name == name) {
            existing.render = render;
        } else {
            self.entries.push(Entry {
                name: name.to_string(),
                render,
            });
        }
    }

    fn is_declared(&self, name: &str) -> bool {
        self.identifier
            .as_ref()
            .is_some_and(|(identifier_name, _)| identifier_name == name)
            || self.entries.iter().any(|entry| entry.name == name)
    }

    fn resolve_view(&self, view: &str) -> Result<&ViewConfig, BlueprintError> {
        let (_, config) = self
            .views
            .iter()
            .find(|(name, _)| name == view)
            .ok_or_else(|| BlueprintError::UnknownView(view.to_string()))?;

        for name in config.include.iter().chain(config.exclude.iter()) {
            if !self.is_declared(name) {
                return Err(BlueprintError::UnknownField(name.clone()));
            }
        }
        Ok(config)
    }

    fn render_with_config(&self, record: &T, view: Option<&ViewConfig>) -> Value {
        let include = view
            .map(|config| &config.include)
            .filter(|include| !include.is_empty());
        let exclude = view.map(|config| &config.exclude);

        let mut map = Map::new();
        for entry in &self.entries {
            if let Some(include) = include {
                if !include.iter().any(|name| name == &entry.name) {
                    continue;
                }
            }
            if let Some(exclude) = exclude {
                if exclude.iter().any(|name| name == &entry.name) {
                    continue;
                }
            }
            map.insert(entry.name.clone(), (entry.render)(record));
        }
        // Insert the identifier last so it is always present, even if a field
        // with the same name exists.
        if let Some((name, extractor)) = &self.identifier {
            map.insert(name.clone(), extractor(record));
        }
        Value::Object(map)
    }
}
