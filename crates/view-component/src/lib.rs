#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Server-side component builder shaped like view_component.
//!
//! ```
//! use view_component::Component;
//!
//! let card = Component::new("<article{{attributes}}><h2>{{slot:title}}</h2><p>{{content}}</p></article>")
//!     .attribute("id", "post-1")
//!     .slot("title", "Hello")
//!     .content("Body <b>text</b>");
//! assert_eq!(
//!     card.render(),
//!     "<article id=\"post-1\"><h2>Hello</h2><p>Body &lt;b&gt;text&lt;/b&gt;</p></article>"
//! );
//! ```
use std::collections::HashMap;

/// Escape text for HTML element content and quoted attribute values.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            other => out.push(other),
        }
    }
    out
}

/// Ordered HTML attributes with escaped values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attributes {
    pairs: Vec<(String, String)>,
}

impl Attributes {
    /// Create an empty ordered attribute set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set an attribute value, replacing an existing value in place and keeping its position.
    pub fn set(&mut self, name: &str, value: &str) {
        if let Some(pair) = self.pairs.iter_mut().find(|(key, _)| key == name) {
            pair.1 = value.to_string();
        } else {
            self.pairs.push((name.to_string(), value.to_string()));
        }
    }

    /// Set an attribute value and return the set for chaining.
    pub fn attribute(mut self, name: &str, value: &str) -> Self {
        self.set(name, value);
        self
    }

    /// Return the raw, unescaped value stored for an attribute name.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Render as ` name="value"` pairs, including the leading spaces.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (name, value) in &self.pairs {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&escape_html(value));
            out.push('"');
        }
        out
    }
}

/// One component render with a template, attributes, content and named slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    template: String,
    attributes: Attributes,
    content: String,
    slots: HashMap<String, String>,
}

impl Component {
    /// Create a component from a trusted template string.
    pub fn new(template: impl Into<String>) -> Self {
        Self {
            template: template.into(),
            attributes: Attributes::new(),
            content: String::new(),
            slots: HashMap::new(),
        }
    }

    /// Set an HTML attribute and return the component for chaining.
    pub fn attribute(mut self, name: &str, value: &str) -> Self {
        self.attributes.set(name, value);
        self
    }

    /// Set the main content substituted for `{{content}}` and return the component.
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    /// Set a named slot substituted for `{{slot:name}}` and return the component.
    pub fn slot(mut self, name: &str, content: impl Into<String>) -> Self {
        self.slots.insert(name.to_string(), content.into());
        self
    }

    /// Return the trusted template string supplied at construction.
    pub fn template(&self) -> &str {
        &self.template
    }

    /// Replace `{{attributes}}`, `{{content}}` and `{{slot:name}}`.
    ///
    /// Substitution is single-pass: placeholder text inside an attribute value,
    /// the main content or a slot value is emitted literally and is not expanded
    /// again. Unknown placeholders stay in the output unchanged. Templates are
    /// trusted markup; attribute names are emitted verbatim, while attribute
    /// values, slot values and content are HTML escaped.
    pub fn render(&self) -> String {
        let mut out = String::with_capacity(self.template.len());
        let template = self.template.as_str();
        let mut index = 0;
        while index < template.len() {
            let Some(rest) = template.get(index..) else {
                break;
            };
            let Some(open) = rest.find("{{") else {
                out.push_str(rest);
                break;
            };
            out.push_str(&rest[..open]);
            let token_start = index + open + 2;
            let Some(token_rest) = template.get(token_start..) else {
                out.push_str("{{");
                index = token_start;
                continue;
            };
            let Some(close) = token_rest.find("}}") else {
                out.push_str("{{");
                index = token_start;
                continue;
            };
            let token = &token_rest[..close];
            let after = token_start + close + 2;
            match token {
                "attributes" => {
                    out.push_str(&self.attributes.render());
                    index = after;
                }
                "content" => {
                    out.push_str(&escape_html(&self.content));
                    index = after;
                }
                _ => {
                    if let Some(name) = token.strip_prefix("slot:") {
                        if let Some(value) = self.slots.get(name) {
                            out.push_str(&escape_html(value));
                            index = after;
                        } else {
                            out.push_str("{{");
                            index = token_start;
                        }
                    } else {
                        out.push_str("{{");
                        index = token_start;
                    }
                }
            }
        }
        out
    }
}

/// Render one component per item and join the HTML fragments.
pub fn render_collection<T, F>(items: &[T], mut renderer: F) -> String
where
    F: FnMut(&T) -> Component,
{
    items.iter().map(|item| renderer(item).render()).collect()
}
