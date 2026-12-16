//! Server-side [Turbo](https://turbo.hotwired.dev) helpers for Rust, shaped
//! like the server-side parts of the `turbo-rails` gem.
//!
//! The crate builds the HTML Turbo expects from a server:
//!
//! - **Turbo Streams** — `<turbo-stream>` elements for `append`, `prepend`,
//!   `replace`, `update`, `remove`, `before`, `after`, `morph` and `refresh`,
//!   with either a `target` id or a `targets` CSS selector. Use the free
//!   functions in [`turbo_stream`] for one stream, or the [`TurboStream`]
//!   builder to render several in one response.
//! - **Turbo Frames** — `<turbo-frame>` tags via [`turbo_frame`].
//! - **Request detection** — [`detect`] reads the `Turbo-Frame` and `Accept`
//!   headers so a handler can answer with a frame, a stream or a full page.
//! - **Axum responses** (feature `axum`) — [`stream_response`],
//!   [`frame_response`] and [`redirect_to`] return ready-made
//!   [`axum::response::Response`] values.
//!
//! ```
//! use turbo_rails::{turbo_frame, turbo_stream};
//!
//! let html = turbo_stream::append("posts", "<article>New post</article>");
//! assert_eq!(
//!     html,
//!     "<turbo-stream action=\"append\" target=\"posts\">\
//!      <template><article>New post</article></template></turbo-stream>"
//! );
//!
//! let frame = turbo_frame::frame("post_1", "<p>Hello</p>");
//! assert_eq!(frame, "<turbo-frame id=\"post_1\"><p>Hello</p></turbo-frame>");
//!
//! let many = turbo_rails::TurboStream::new()
//!     .append("posts", "<article>One</article>")
//!     .remove("post_9")
//!     .refresh()
//!     .render();
//! assert_eq!(many.lines().count(), 3);
//! ```
//!
//! # Port notes
//!
//! Ports the server-side helpers of `turbo-rails`: `Turbo::Streams::TagBuilder`
//! actions and `turbo_frame_tag`. Template bodies are raw HTML and are never
//! escaped, so sanitize untrusted content before passing it here; attribute
//! values (`target`, `targets`, `id`, `src`) are HTML escaped.
//!
//! # Limits
//!
//! - No template rendering: pass rendered HTML strings to these helpers.
//! - No `turbo_stream_from` / Action Cable signed stream names, and no
//!   `<turbo-frame>` `loading="lazy"`/`target` convenience builders beyond
//!   [`turbo_frame::frame`] and [`turbo_frame::frame_with_src`].
//! - [`detect`] looks only at the `Accept` and `Turbo-Frame` headers; it does
//!   not manage `Vary` headers or cookies.
//! - `turbo_stream::refresh` renders the plain refresh stream; the optional
//!   `request_id`/`scroll` attributes of Turbo 8 are not exposed.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use http::HeaderMap;

/// The `Content-Type` of a Turbo Streams response.
pub const STREAM_CONTENT_TYPE: &str = "text/vnd.turbo-stream.html; charset=utf-8";

/// The media type used to detect a Turbo Streams request.
const STREAM_MEDIA_TYPE: &str = "text/vnd.turbo-stream.html";

/// What kind of Turbo request the headers describe.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TurboRequest {
    /// The id from the `Turbo-Frame` header, when present and non-empty.
    pub frame: Option<String>,
    /// True when an `Accept` header contains `text/vnd.turbo-stream.html`.
    pub stream: bool,
}

/// Read Turbo request headers.
///
/// `frame` comes from the `Turbo-Frame` header (trimmed; empty or non-UTF-8
/// counts as absent). `stream` is true when any `Accept` header value contains
/// the substring `text/vnd.turbo-stream.html`, case-insensitively and with
/// parameters allowed. Because the match is a substring, a token such as
/// `text/vnd.turbo-stream.htmlx` also counts as a stream request.
///
/// ```
/// let headers = http::HeaderMap::new();
/// let request = turbo_rails::detect(&headers);
/// assert!(request.frame.is_none());
/// assert!(!request.stream);
/// ```
pub fn detect(headers: &HeaderMap) -> TurboRequest {
    let frame = headers
        .get("turbo-frame")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    let stream = headers
        .get_all("accept")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .any(|value| contains_ignore_ascii_case(value, STREAM_MEDIA_TYPE));

    TurboRequest { frame, stream }
}

/// Escape a value for a double-quoted HTML attribute.
fn escape_attribute(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}

/// Render one stream element whose raw `content` goes inside `<template>`.
fn stream_element(action: &str, attribute: &str, value: &str, content: &str) -> String {
    format!(
        "<turbo-stream action=\"{action}\" {attribute}=\"{}\"><template>{content}</template></turbo-stream>",
        escape_attribute(value)
    )
}

/// Render the refresh stream (no target and no template).
fn refresh_element() -> String {
    "<turbo-stream action=\"refresh\"></turbo-stream>".to_string()
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    !needle.is_empty()
        && haystack.len() >= needle.len()
        && haystack
            .windows(needle.len())
            .any(|window| window.eq_ignore_ascii_case(needle))
}

/// Free functions that each render one `<turbo-stream>` element.
///
/// `append`, `prepend`, `replace`, `update`, `before`, `after` and `morph`
/// take a `target` DOM id; the matching `*_targets` functions take a CSS
/// selector and emit `targets="..."`. `remove` has an empty `<template>` and
/// `refresh` has no target or template.
pub mod turbo_stream {
    use super::{refresh_element, stream_element};

    /// `<turbo-stream action="append" target="...">` (appends inside target).
    pub fn append(target: &str, content: &str) -> String {
        stream_element("append", "target", target, content)
    }

    /// `<turbo-stream action="append" targets="...">` (CSS selector).
    pub fn append_targets(selector: &str, content: &str) -> String {
        stream_element("append", "targets", selector, content)
    }

    /// `<turbo-stream action="prepend" target="...">` (prepends inside target).
    pub fn prepend(target: &str, content: &str) -> String {
        stream_element("prepend", "target", target, content)
    }

    /// `<turbo-stream action="prepend" targets="...">` (CSS selector).
    pub fn prepend_targets(selector: &str, content: &str) -> String {
        stream_element("prepend", "targets", selector, content)
    }

    /// `<turbo-stream action="replace" target="...">` (replaces target).
    pub fn replace(target: &str, content: &str) -> String {
        stream_element("replace", "target", target, content)
    }

    /// `<turbo-stream action="replace" targets="...">` (CSS selector).
    pub fn replace_targets(selector: &str, content: &str) -> String {
        stream_element("replace", "targets", selector, content)
    }

    /// `<turbo-stream action="update" target="...">` (replaces target's content).
    pub fn update(target: &str, content: &str) -> String {
        stream_element("update", "target", target, content)
    }

    /// `<turbo-stream action="update" targets="...">` (CSS selector).
    pub fn update_targets(selector: &str, content: &str) -> String {
        stream_element("update", "targets", selector, content)
    }

    /// `<turbo-stream action="remove" target="...">` (removes target).
    pub fn remove(target: &str) -> String {
        stream_element("remove", "target", target, "")
    }

    /// `<turbo-stream action="before" target="...">` (inserts before target).
    pub fn before(target: &str, content: &str) -> String {
        stream_element("before", "target", target, content)
    }

    /// `<turbo-stream action="before" targets="...">` (CSS selector).
    pub fn before_targets(selector: &str, content: &str) -> String {
        stream_element("before", "targets", selector, content)
    }

    /// `<turbo-stream action="after" target="...">` (inserts after target).
    pub fn after(target: &str, content: &str) -> String {
        stream_element("after", "target", target, content)
    }

    /// `<turbo-stream action="after" targets="...">` (CSS selector).
    pub fn after_targets(selector: &str, content: &str) -> String {
        stream_element("after", "targets", selector, content)
    }

    /// `<turbo-stream action="morph" target="...">` (morphs target in place).
    pub fn morph(target: &str, content: &str) -> String {
        stream_element("morph", "target", target, content)
    }

    /// `<turbo-stream action="morph" targets="...">` (CSS selector).
    pub fn morph_targets(selector: &str, content: &str) -> String {
        stream_element("morph", "targets", selector, content)
    }

    /// `<turbo-stream action="refresh"></turbo-stream>` (asks Turbo to reload).
    pub fn refresh() -> String {
        refresh_element()
    }
}

/// Builder that collects several stream elements and renders them in order.
///
/// Elements are joined with a single `\n` by [`TurboStream::render`].
#[derive(Default, Clone, Debug)]
pub struct TurboStream {
    streams: Vec<String>,
}

impl TurboStream {
    /// Create an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an `append` stream for a DOM id.
    #[must_use]
    pub fn append(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::append(target, content));
        self
    }

    /// Append an `append` stream for a CSS selector.
    #[must_use]
    pub fn append_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::append_targets(selector, content));
        self
    }

    /// Append a `prepend` stream for a DOM id.
    #[must_use]
    pub fn prepend(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::prepend(target, content));
        self
    }

    /// Append a `prepend` stream for a CSS selector.
    #[must_use]
    pub fn prepend_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::prepend_targets(selector, content));
        self
    }

    /// Append a `replace` stream for a DOM id.
    #[must_use]
    pub fn replace(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::replace(target, content));
        self
    }

    /// Append a `replace` stream for a CSS selector.
    #[must_use]
    pub fn replace_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::replace_targets(selector, content));
        self
    }

    /// Append an `update` stream for a DOM id.
    #[must_use]
    pub fn update(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::update(target, content));
        self
    }

    /// Append an `update` stream for a CSS selector.
    #[must_use]
    pub fn update_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::update_targets(selector, content));
        self
    }

    /// Append a `remove` stream for a DOM id.
    #[must_use]
    pub fn remove(mut self, target: &str) -> Self {
        self.streams.push(turbo_stream::remove(target));
        self
    }

    /// Append a `before` stream for a DOM id.
    #[must_use]
    pub fn before(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::before(target, content));
        self
    }

    /// Append a `before` stream for a CSS selector.
    #[must_use]
    pub fn before_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::before_targets(selector, content));
        self
    }

    /// Append an `after` stream for a DOM id.
    #[must_use]
    pub fn after(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::after(target, content));
        self
    }

    /// Append an `after` stream for a CSS selector.
    #[must_use]
    pub fn after_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::after_targets(selector, content));
        self
    }

    /// Append a `morph` stream for a DOM id.
    #[must_use]
    pub fn morph(mut self, target: &str, content: &str) -> Self {
        self.streams.push(turbo_stream::morph(target, content));
        self
    }

    /// Append a `morph` stream for a CSS selector.
    #[must_use]
    pub fn morph_targets(mut self, selector: &str, content: &str) -> Self {
        self.streams
            .push(turbo_stream::morph_targets(selector, content));
        self
    }

    /// Append a `refresh` stream.
    #[must_use]
    pub fn refresh(mut self) -> Self {
        self.streams.push(turbo_stream::refresh());
        self
    }

    /// Number of stream elements collected so far.
    pub fn len(&self) -> usize {
        self.streams.len()
    }

    /// True when no stream element has been added.
    pub fn is_empty(&self) -> bool {
        self.streams.is_empty()
    }

    /// Render the collected elements joined by `\n` (empty string when none).
    pub fn render(&self) -> String {
        self.streams.join("\n")
    }
}

/// `<turbo-frame>` tag helpers.
pub mod turbo_frame {
    use super::escape_attribute;

    /// Render `<turbo-frame id="...">content</turbo-frame>`.
    ///
    /// `content` is raw HTML; `id` is attribute-escaped.
    pub fn frame(id: &str, content: &str) -> String {
        format!(
            "<turbo-frame id=\"{}\">{content}</turbo-frame>",
            escape_attribute(id)
        )
    }

    /// Render `<turbo-frame id="..." src="..."></turbo-frame>` for lazy loading.
    ///
    /// Both `id` and `src` are attribute-escaped.
    pub fn frame_with_src(id: &str, src: &str) -> String {
        format!(
            "<turbo-frame id=\"{}\" src=\"{}\"></turbo-frame>",
            escape_attribute(id),
            escape_attribute(src)
        )
    }
}

#[cfg(feature = "axum")]
mod axum_support {
    use axum::body::Body;
    use axum::http::{header, HeaderValue, StatusCode};
    use axum::response::{IntoResponse, Response};

    use super::STREAM_CONTENT_TYPE;

    /// The `Content-Type` of a full HTML frame/page response.
    const HTML_CONTENT_TYPE: &str = "text/html; charset=utf-8";

    /// 200 response carrying a Turbo Streams body.
    pub fn stream_response(body: impl Into<String>) -> Response {
        let mut response = body.into().into_response();
        *response.status_mut() = StatusCode::OK;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static(STREAM_CONTENT_TYPE),
        );
        response
    }

    /// 200 response carrying an HTML body (for example a Turbo Frame).
    pub fn frame_response(body: impl Into<String>) -> Response {
        let mut response = body.into().into_response();
        *response.status_mut() = StatusCode::OK;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static(HTML_CONTENT_TYPE),
        );
        response
    }

    /// 303 See Other response with a `Location` header (Turbo follows it after
    /// a non-GET form submission).
    ///
    /// The location is sanitized into a valid header value: spaces and
    /// non-ASCII bytes are percent-encoded, and control characters (including
    /// CR/LF) cannot reach the header.
    pub fn redirect_to(location: &str) -> Response {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::SEE_OTHER;
        response
            .headers_mut()
            .insert(header::LOCATION, sanitize_location(location));
        response
    }

    fn sanitize_location(location: &str) -> HeaderValue {
        let mut out = String::with_capacity(location.len());
        for &byte in location.as_bytes() {
            match byte {
                b'!'..=b'~' => out.push(byte as char),
                b' ' => out.push_str("%20"),
                other => {
                    const HEX: &[u8; 16] = b"0123456789ABCDEF";
                    out.push('%');
                    out.push(HEX[(other >> 4) as usize] as char);
                    out.push(HEX[(other & 0x0f) as usize] as char);
                }
            }
        }
        HeaderValue::from_str(&out).unwrap_or_else(|_| HeaderValue::from_static("/"))
    }
}

#[cfg(feature = "axum")]
pub use axum_support::{frame_response, redirect_to, stream_response};
