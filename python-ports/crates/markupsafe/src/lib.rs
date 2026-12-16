#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! HTML-safe strings shaped like Python's [MarkupSafe](https://pypi.org/project/MarkupSafe/).
//!
//! [`Markup`] holds trusted HTML: it is never escaped again when displayed,
//! appended with [`Markup::push_markup`], or joined. Untrusted text goes
//! through [`escape`] (or [`Markup::escape`]) which replaces `&`, `<`, `>`,
//! `"` and `'` with HTML entities. [`Markup::push_str`] escapes before it
//! appends, so building a `Markup` from mixed trusted and untrusted parts is
//! explicit.
//!
//! ```
//! use markupsafe::{escape, Markup};
//!
//! let title = escape("Tom & Jerry's <b>\"show\"</b>");
//! assert_eq!(
//!     title.as_str(),
//!     "Tom &amp; Jerry&#39;s &lt;b&gt;&#34;show&#34;&lt;/b&gt;"
//! );
//!
//! let mut page = Markup::new("<p>");
//! page.push_str("a < b & c > d");
//! page.push_markup(&Markup::new("</p>"));
//! assert_eq!(page.as_str(), "<p>a &lt; b &amp; c &gt; d</p>");
//! ```
//!
//! # Behaviour
//!
//! - [`escape`] replaces `&` with `&amp;`, `<` with `&lt;`, `>` with `&gt;`,
//!   `"` with `&#34;` and `'` with `&#39;`. It escapes every character in one
//!   pass, so the output is never double-escaped.
//! - Escaping already-escaped text escapes it again (`&amp;` becomes
//!   `&amp;amp;`). Keep trusted HTML in [`Markup`] to avoid this.
//! - [`Markup::escape_silent`] maps `None` to empty `Markup`, which is handy
//!   for optional template values.
//! - [`Markup::join`] joins items with a trusted separator `Markup`.
//!
//! # Limits and divergences from MarkupSafe
//!
//! - `Markup` is an immutable-by-convention wrapper around `String`; mutation
//!   happens through `push_str` and `push_markup` (the MarkupSafe `+=` and
//!   `%`/`.format()` operators are not ported).
//! - [`Markup::len`] returns the byte length of the content, not the number of
//!   Unicode code points.
//! - MarkupSafe's `soft_str`, `Markup.unescape`, `url_quote` and rich
//!   comparison helpers are not ported.

use std::fmt;

/// A string of trusted HTML.
///
/// Values built with [`Markup::new`] are inserted verbatim; use [`Markup::escape`]
/// or the free [`escape`] function for untrusted text.
///
/// ```
/// use markupsafe::Markup;
///
/// let raw = Markup::new("<b>bold</b>");
/// assert_eq!(raw.as_str(), "<b>bold</b>");
/// assert_eq!(Markup::escape("<b>").as_str(), "&lt;b&gt;");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default, Hash, PartialOrd, Ord)]
pub struct Markup(String);

impl Markup {
    /// Wraps a string as trusted HTML without escaping it.
    ///
    /// Only pass text that is already safe HTML.
    pub fn new(trusted: &str) -> Markup {
        Markup(trusted.to_owned())
    }

    /// Escapes untrusted text and wraps the result as [`Markup`].
    pub fn escape(value: &str) -> Markup {
        Markup(escape_to_string(value))
    }

    /// Escapes `Some(value)`; maps `None` to empty [`Markup`].
    pub fn escape_silent(value: Option<&str>) -> Markup {
        match value {
            Some(text) => Markup::escape(text),
            None => Markup(String::new()),
        }
    }

    /// Returns the trusted HTML as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Escapes `value` and appends it directly to this `Markup` buffer.
    pub fn push_str(&mut self, value: &str) {
        push_escaped(value, &mut self.0);
    }

    /// Appends another `Markup` value verbatim (trusted HTML).
    pub fn push_markup(&mut self, value: &Markup) {
        self.0.push_str(&value.0);
    }

    /// Joins `items` with `sep`, inserting all content verbatim.
    ///
    /// ```
    /// use markupsafe::Markup;
    ///
    /// let items = [Markup::escape("a&b"), Markup::new("<i>c</i>")];
    /// let sep = Markup::new(", ");
    /// assert_eq!(Markup::join(&items, &sep).as_str(), "a&amp;b, <i>c</i>");
    /// ```
    pub fn join(items: &[Markup], sep: &Markup) -> Markup {
        let total = items.iter().map(|item| item.0.len()).sum::<usize>()
            + sep.0.len() * items.len().saturating_sub(1);
        let mut out = String::with_capacity(total);
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                out.push_str(&sep.0);
            }
            out.push_str(&item.0);
        }
        Markup(out)
    }

    /// Returns the byte length of the HTML content.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` when the content is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Consumes the value and returns the underlying HTML string.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl AsRef<str> for Markup {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Markup {
    /// Writes the trusted HTML verbatim.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Escapes untrusted text and returns it as [`Markup`].
///
/// Equivalent to [`Markup::escape`].
///
/// ```
/// assert_eq!(markupsafe::escape("a < b & c").as_str(), "a &lt; b &amp; c");
/// ```
pub fn escape(value: &str) -> Markup {
    Markup::escape(value)
}

fn escape_to_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    push_escaped(value, &mut out);
    out
}

/// Escape HTML special characters directly into `out` without a temporary
/// allocation.
fn push_escaped(value: &str, out: &mut String) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}
