#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! RSS 2.0 and Atom 1.0 feed parsing shaped like Python's `feedparser` package.
//!
//! [`parse`] takes a complete XML document and returns a [`Feed`] with its
//! entries, text fields, authors, categories, enclosures and dates.
//!
//! ```
//! use feedparser::{parse, FeedType};
//!
//! let xml = r#"<?xml version="1.0"?>
//! <rss version="2.0"><channel>
//!   <title>Rust News</title>
//!   <link>https://example.com/</link>
//!   <description>News about Rust</description>
//!   <item>
//!     <title>Release day</title>
//!     <link>https://example.com/release</link>
//!     <guid>post-1</guid>
//!     <pubDate>Tue, 10 Jun 2003 04:00:00 GMT</pubDate>
//!   </item>
//! </channel></rss>"#;
//!
//! let feed = parse(xml).unwrap();
//! assert_eq!(feed.feed_type, FeedType::Rss2);
//! assert_eq!(feed.title.as_deref(), Some("Rust News"));
//! assert_eq!(feed.entries.len(), 1);
//! assert_eq!(feed.entries[0].id.as_deref(), Some("post-1"));
//! assert_eq!(
//!     feed.entries[0].published.unwrap().to_rfc3339(),
//!     "2003-06-10T04:00:00+00:00"
//! );
//! ```
//!
//! # Behaviour
//!
//! - [`FeedType::Rss2`] documents have an `<rss>` root with a `<channel>`
//!   child holding the feed fields and `<item>` entries.
//! - [`FeedType::Atom10`] documents have a `<feed>` root with feed fields and
//!   `<entry>` elements. Atom links use the `href` and `rel` attributes;
//!   `rel="enclosure"` links become enclosures.
//! - Element and attribute names are matched by their local name after the
//!   namespace prefix is removed (`content:encoded`, `dc:creator`,
//!   `atom:link`, `xml:lang`, `xlink:href`). Matching is case-sensitive.
//! - Text is entity-decoded (the five XML entities and numeric character
//!   references), trimmed of ASCII whitespace, and empty text becomes `None`.
//!   CDATA sections and escaped markup stay as text, so HTML descriptions are
//!   returned unchanged as strings.
//! - RSS dates use RFC 2822 (optional weekday, named zones `GMT`, `UT`, `EST`,
//!   `EDT`, `CST`, `CDT`, `MST`, `MDT`, `PST`, `PDT`, or numeric `±HHMM`).
//!   The year must be two or four ASCII digits with no sign. Atom dates use
//!   RFC 3339 with a required offset or `Z`. Unparseable dates become `None`
//!   and never fail the parse.
//!
//! # Limits
//!
//! - No DTD or entity expansion. A `<!DOCTYPE ...>` declaration is skipped and
//!   entity declarations inside it are ignored. Unknown named entities and a
//!   bare `&` are kept literally; malformed numeric references are errors.
//! - Elements that contain child elements are flattened to their descendant
//!   text; there is no XHTML serialization. Use CDATA or escaped HTML for
//!   markup in titles, summaries and content.
//! - No relative URL resolution, no sanitization, no HTTP fetching, no
//!   content-type or detail maps, no JSON Feed or RSS 1.0 support (`<rdf:RDF>`
//!   roots return [`FeedError::Unsupported`]).
//! - An `<rss>` root without a `<channel>` returns [`FeedError::NotAFeed`].
//!   An Atom `<feed>` is always reported as [`FeedType::Atom10`] regardless of
//!   its `version` attribute.
//! - Atom `<published>` is never derived from `<updated>`. RSS item dates set
//!   both `published` and `updated`.

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use thiserror::Error;

/// The feed format of a parsed document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeedType {
    /// RSS 2.0 (`<rss><channel>...</channel></rss>`).
    Rss2,
    /// Atom 1.0 (`<feed>...</feed>`).
    Atom10,
}

/// Errors returned by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FeedError {
    /// The input is not well-formed XML.
    #[error("malformed XML: {0}")]
    MalformedXml(String),
    /// The XML root element is neither `<rss>` nor `<feed>` (or `<rss>` has
    /// no `<channel>`).
    #[error("document is not an RSS or Atom feed")]
    NotAFeed,
    /// The document is a known but unsupported feed format.
    #[error("unsupported feed format: {0}")]
    Unsupported(String),
}

/// A media enclosure attached to an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enclosure {
    /// Enclosure URL (`url` for RSS, `href` for Atom).
    pub url: String,
    /// MIME type from `type`, when present and non-empty.
    pub mime_type: Option<String>,
    /// Size in bytes from `length`, when it parses as a `u64`.
    pub length: Option<u64>,
}

/// One feed entry: an RSS `<item>` or an Atom `<entry>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    /// Entry title.
    pub title: Option<String>,
    /// Primary link (RSS `<link>` text or the Atom alternate/first link).
    pub link: Option<String>,
    /// RSS `<description>` or Atom `<summary>`.
    pub summary: Option<String>,
    /// RSS `<content:encoded>` or Atom `<content>`.
    pub content: Option<String>,
    /// RSS `<guid>` or Atom `<id>`.
    pub id: Option<String>,
    /// Publication date in UTC.
    pub published: Option<DateTime<Utc>>,
    /// Update date in UTC (for RSS both dates come from `<pubDate>`).
    pub updated: Option<DateTime<Utc>>,
    /// Author names or addresses in document order.
    pub authors: Vec<String>,
    /// Category labels in document order.
    pub categories: Vec<String>,
    /// Enclosures in document order.
    pub enclosures: Vec<Enclosure>,
}

/// A parsed RSS 2.0 or Atom 1.0 feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    /// Detected feed format.
    pub feed_type: FeedType,
    /// Feed title.
    pub title: Option<String>,
    /// Feed site link (RSS `<link>` text or the Atom alternate/first link).
    pub link: Option<String>,
    /// Feed description: RSS `<description>` or Atom `<subtitle>`/`<tagline>`.
    pub description: Option<String>,
    /// RSS `<language>` or the Atom `<feed xml:lang="...">` attribute.
    pub language: Option<String>,
    /// Last update date in UTC (RSS `<lastBuildDate>`, Atom `<updated>`).
    pub updated: Option<DateTime<Utc>>,
    /// Publication date in UTC (RSS `<pubDate>` / `<channel><pubDate>`, Atom
    /// `<published>` when present).
    pub published: Option<DateTime<Utc>>,
    /// Feed-level authors in document order.
    pub authors: Vec<String>,
    /// Feed-level categories in document order.
    pub categories: Vec<String>,
    /// Entries in document order.
    pub entries: Vec<Entry>,
}

/// Parses an RSS 2.0 or Atom 1.0 XML document.
///
/// # Errors
///
/// - [`FeedError::MalformedXml`] when the input is not well-formed XML.
/// - [`FeedError::NotAFeed`] when the root element is neither `<rss>` nor
///   `<feed>`, or an `<rss>` element has no `<channel>` child.
/// - [`FeedError::Unsupported`] for supported-looking but unimplemented feed
///   formats such as RSS 1.0 (`<rdf:RDF>`).
///
/// ```
/// use feedparser::{parse, FeedType};
///
/// let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom">
///   <title>Example</title>
///   <link rel="alternate" href="https://example.com/"/>
///   <entry><title>First</title><id>tag:1</id></entry>
/// </feed>"#;
/// let feed = parse(atom).unwrap();
/// assert_eq!(feed.feed_type, FeedType::Atom10);
/// assert_eq!(feed.link.as_deref(), Some("https://example.com/"));
/// assert_eq!(feed.entries[0].id.as_deref(), Some("tag:1"));
/// ```
pub fn parse(xml: &str) -> Result<Feed, FeedError> {
    let root = parse_document(xml)?;
    match root.local.as_str() {
        "rss" => {
            let channel = root
                .child_elements()
                .find(|element| element.local == "channel")
                .ok_or(FeedError::NotAFeed)?;
            Ok(parse_rss(channel))
        }
        "feed" => Ok(parse_atom(&root)),
        "RDF" => Err(FeedError::Unsupported(
            "RDF (RSS 1.0) feeds are not supported".to_owned(),
        )),
        _ => Err(FeedError::NotAFeed),
    }
}

// ---------------------------------------------------------------------------
// XML tokenizer and tree
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Attr {
    local: String,
    value: String,
}

#[derive(Debug, Clone)]
struct Element {
    /// Raw qualified name, used to match opening and closing tags.
    name: String,
    /// Name after the namespace prefix (if any).
    local: String,
    attrs: Vec<Attr>,
    children: Vec<Node>,
}

#[derive(Debug, Clone)]
enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    fn attr(&self, local: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|attr| attr.local == local)
            .map(|attr| attr.value.as_str())
    }

    fn child_elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    fn text(&self) -> String {
        let mut out = String::new();
        self.collect_text(&mut out);
        out
    }

    fn collect_text(&self, out: &mut String) {
        for child in &self.children {
            match child {
                Node::Text(text) => out.push_str(text),
                Node::Element(element) => element.collect_text(out),
            }
        }
    }
}

fn local_name(name: &str) -> String {
    name.rsplit_once(':')
        .map(|(_, local)| local)
        .unwrap_or(name)
        .to_owned()
}

fn parse_document(input: &str) -> Result<Element, FeedError> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let bytes = input.as_bytes();
    let mut pos = 0usize;
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    while pos < bytes.len() {
        if bytes[pos] == b'<' {
            if input[pos..].starts_with("<!--") {
                let rest = &input[pos + 4..];
                let end = rest
                    .find("-->")
                    .ok_or_else(|| FeedError::MalformedXml("unterminated comment".to_owned()))?;
                pos = pos + 4 + end + 3;
            } else if input[pos..].starts_with("<![CDATA[") {
                let rest = &input[pos + 9..];
                let end = rest.find("]]>").ok_or_else(|| {
                    FeedError::MalformedXml("unterminated CDATA section".to_owned())
                })?;
                let content = &rest[..end];
                match stack.last_mut() {
                    Some(parent) => push_text_child(parent, content.to_owned()),
                    None => {
                        return Err(FeedError::MalformedXml(
                            "CDATA section outside the root element".to_owned(),
                        ))
                    }
                }
                pos = pos + 9 + end + 3;
            } else if input[pos..].starts_with("<?") {
                let rest = &input[pos + 2..];
                let end = rest.find("?>").ok_or_else(|| {
                    FeedError::MalformedXml("unterminated processing instruction".to_owned())
                })?;
                pos = pos + 2 + end + 2;
            } else if input[pos..].starts_with("<!") {
                pos = skip_declaration(input, pos)?;
            } else if input[pos..].starts_with("</") {
                let (name, next) = parse_end_tag(input, pos)?;
                let element = stack.pop().ok_or_else(|| {
                    FeedError::MalformedXml(format!("unexpected closing tag </{name}>"))
                })?;
                if element.name != name {
                    return Err(FeedError::MalformedXml(format!(
                        "mismatched closing tag: expected </{}>, found </{}>",
                        element.name, name
                    )));
                }
                attach(&mut stack, &mut root, element)?;
                pos = next;
            } else {
                let (element, self_closing, next) = parse_start_tag(input, pos)?;
                pos = next;
                if self_closing {
                    attach(&mut stack, &mut root, element)?;
                } else {
                    if stack.is_empty() && root.is_some() {
                        return Err(FeedError::MalformedXml("multiple root elements".to_owned()));
                    }
                    stack.push(element);
                }
            }
        } else {
            let next = bytes[pos..]
                .iter()
                .position(|&byte| byte == b'<')
                .map(|offset| pos + offset)
                .unwrap_or(bytes.len());
            let text = &input[pos..next];
            if let Some(parent) = stack.last_mut() {
                let decoded = decode_entities(text)?;
                push_text_child(parent, decoded);
            } else if !text
                .trim_matches(|c: char| c.is_ascii_whitespace())
                .is_empty()
            {
                return Err(FeedError::MalformedXml(
                    "text outside the root element".to_owned(),
                ));
            }
            pos = next;
        }
    }

    if let Some(open) = stack.last() {
        return Err(FeedError::MalformedXml(format!(
            "unclosed element <{}>",
            open.name
        )));
    }
    root.ok_or_else(|| FeedError::MalformedXml("document has no root element".to_owned()))
}

fn push_text_child(parent: &mut Element, text: String) {
    if text.is_empty() {
        return;
    }
    if let Some(Node::Text(existing)) = parent.children.last_mut() {
        existing.push_str(&text);
        return;
    }
    parent.children.push(Node::Text(text));
}

fn attach(
    stack: &mut [Element],
    root: &mut Option<Element>,
    element: Element,
) -> Result<(), FeedError> {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(Node::Element(element));
        Ok(())
    } else if root.is_none() {
        *root = Some(element);
        Ok(())
    } else {
        Err(FeedError::MalformedXml("multiple root elements".to_owned()))
    }
}

fn skip_declaration(input: &str, pos: usize) -> Result<usize, FeedError> {
    let bytes = input.as_bytes();
    let rest = &input[pos + 2..];
    let is_doctype = rest
        .as_bytes()
        .get(..7)
        .map(|prefix| prefix.eq_ignore_ascii_case(b"DOCTYPE"))
        .unwrap_or(false);
    if !is_doctype {
        return Err(FeedError::MalformedXml(
            "unsupported markup declaration".to_owned(),
        ));
    }
    let mut i = pos + 2;
    let mut bracket_depth = 0usize;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let byte = bytes[i];
        if let Some(open) = quote {
            if byte == open {
                quote = None;
            }
        } else {
            match byte {
                b'"' | b'\'' => quote = Some(byte),
                b'[' => bracket_depth += 1,
                b']' => bracket_depth = bracket_depth.saturating_sub(1),
                b'>' if bracket_depth == 0 => return Ok(i + 1),
                _ => {}
            }
        }
        i += 1;
    }
    Err(FeedError::MalformedXml(
        "unterminated declaration".to_owned(),
    ))
}

fn skip_whitespace(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n') {
        i += 1;
    }
    i
}

fn is_name_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_' || byte == b':' || byte >= 0x80
}

fn is_name_char(byte: u8) -> bool {
    is_name_start(byte) || byte.is_ascii_digit() || byte == b'-' || byte == b'.'
}

fn read_name(input: &str, start: usize) -> (String, usize) {
    let bytes = input.as_bytes();
    let mut i = start;
    if i < bytes.len() && is_name_start(bytes[i]) {
        i += 1;
        while i < bytes.len() && is_name_char(bytes[i]) {
            i += 1;
        }
    }
    if i == start {
        (String::new(), start)
    } else {
        (input[start..i].to_owned(), i)
    }
}

fn parse_start_tag(input: &str, pos: usize) -> Result<(Element, bool, usize), FeedError> {
    let bytes = input.as_bytes();
    let mut i = pos + 1;
    let (name, next) = read_name(input, i);
    if name.is_empty() {
        return Err(FeedError::MalformedXml("invalid element name".to_owned()));
    }
    i = next;
    let mut attrs: Vec<Attr> = Vec::new();
    let self_closing;
    loop {
        i = skip_whitespace(bytes, i);
        if i >= bytes.len() {
            return Err(FeedError::MalformedXml(format!(
                "unterminated start tag <{name}>"
            )));
        }
        if bytes[i] == b'>' {
            self_closing = false;
            i += 1;
            break;
        }
        if bytes[i] == b'/' {
            if bytes.get(i + 1) == Some(&b'>') {
                self_closing = true;
                i += 2;
                break;
            }
            return Err(FeedError::MalformedXml(format!(
                "invalid '/' in start tag <{name}>"
            )));
        }
        let (attr_name, after_name) = read_name(input, i);
        if attr_name.is_empty() {
            return Err(FeedError::MalformedXml(format!(
                "invalid attribute in <{name}>"
            )));
        }
        i = skip_whitespace(bytes, after_name);
        if bytes.get(i) != Some(&b'=') {
            return Err(FeedError::MalformedXml(format!(
                "missing '=' after attribute {attr_name} in <{name}>"
            )));
        }
        i = skip_whitespace(bytes, i + 1);
        let quote = match bytes.get(i) {
            Some(&quote) if quote == b'"' || quote == b'\'' => quote,
            _ => {
                return Err(FeedError::MalformedXml(format!(
                    "unquoted attribute {attr_name} in <{name}>"
                )))
            }
        };
        i += 1;
        let value_start = i;
        let value_end = match bytes[i..].iter().position(|&byte| byte == quote) {
            Some(offset) => i + offset,
            None => {
                return Err(FeedError::MalformedXml(format!(
                    "unterminated attribute value for {attr_name} in <{name}>"
                )))
            }
        };
        let raw_value = &input[value_start..value_end];
        if raw_value.contains('<') {
            return Err(FeedError::MalformedXml(format!(
                "'<' is not allowed in attribute values (<{name}>)"
            )));
        }
        let value = decode_entities(raw_value)?;
        let local = local_name(&attr_name);
        if attrs.iter().any(|attr| attr.local == local) {
            return Err(FeedError::MalformedXml(format!(
                "duplicate attribute {attr_name} in <{name}>"
            )));
        }
        attrs.push(Attr { local, value });
        i = value_end + 1;
    }
    let local = local_name(&name);
    Ok((
        Element {
            name,
            local,
            attrs,
            children: Vec::new(),
        },
        self_closing,
        i,
    ))
}

fn parse_end_tag(input: &str, pos: usize) -> Result<(String, usize), FeedError> {
    let bytes = input.as_bytes();
    let (name, after_name) = read_name(input, pos + 2);
    if name.is_empty() {
        return Err(FeedError::MalformedXml("invalid closing tag".to_owned()));
    }
    let mut i = skip_whitespace(bytes, after_name);
    if bytes.get(i) != Some(&b'>') {
        return Err(FeedError::MalformedXml(format!(
            "unterminated closing tag </{name}>"
        )));
    }
    i += 1;
    Ok((name, i))
}

fn decode_entities(text: &str) -> Result<String, FeedError> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let decoded = match after.find(';') {
            Some(semi) => decode_reference(&after[..semi])?,
            None => None,
        };
        if let Some(value) = decoded {
            out.push_str(&value);
            rest = &after[after.find(';').map(|semi| semi + 1).unwrap_or(after.len())..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Decodes one entity body (the text between `&` and `;`).
///
/// Returns `Ok(None)` for names that are not one of the five XML entities and
/// not numeric references; those are kept literally by the caller.
fn decode_reference(entity: &str) -> Result<Option<String>, FeedError> {
    match entity {
        "amp" => return Ok(Some("&".to_owned())),
        "lt" => return Ok(Some("<".to_owned())),
        "gt" => return Ok(Some(">".to_owned())),
        "quot" => return Ok(Some("\"".to_owned())),
        "apos" => return Ok(Some("'".to_owned())),
        _ => {}
    }
    if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        if hex.is_empty() || hex.len() > 8 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid_reference(entity));
        }
        let code = u32::from_str_radix(hex, 16).map_err(|_| invalid_reference(entity))?;
        return code_point(code, entity).map(Some);
    }
    if let Some(decimal) = entity.strip_prefix('#') {
        if decimal.is_empty()
            || decimal.len() > 10
            || !decimal.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(invalid_reference(entity));
        }
        let code = decimal
            .parse::<u32>()
            .map_err(|_| invalid_reference(entity))?;
        return code_point(code, entity).map(Some);
    }
    Ok(None)
}

fn code_point(code: u32, entity: &str) -> Result<String, FeedError> {
    if code == 0 {
        return Err(invalid_reference(entity));
    }
    char::from_u32(code)
        .map(|ch| ch.to_string())
        .ok_or_else(|| invalid_reference(entity))
}

fn invalid_reference(entity: &str) -> FeedError {
    FeedError::MalformedXml(format!("invalid character reference &{entity};"))
}

// ---------------------------------------------------------------------------
// Text and attribute helpers
// ---------------------------------------------------------------------------

fn clean_str(text: &str) -> Option<String> {
    let trimmed = text.trim_matches(|c: char| c.is_ascii_whitespace());
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn text_of(element: &Element) -> Option<String> {
    clean_str(&element.text())
}

fn attr_clean(element: &Element, local: &str) -> Option<String> {
    element.attr(local).and_then(clean_str)
}

fn set_once(slot: &mut Option<String>, value: Option<String>) {
    if slot.is_none() {
        if let Some(value) = value {
            *slot = Some(value);
        }
    }
}

fn push_nonempty(list: &mut Vec<String>, value: Option<String>) {
    if let Some(value) = value {
        list.push(value);
    }
}

fn parse_enclosure_attrs(
    url: Option<String>,
    mime_type: Option<String>,
    length: Option<&str>,
) -> Option<Enclosure> {
    let url = url?;
    let length = length.and_then(|value| value.trim().parse::<u64>().ok());
    Some(Enclosure {
        url,
        mime_type,
        length,
    })
}

// ---------------------------------------------------------------------------
// RSS 2.0
// ---------------------------------------------------------------------------

fn parse_rss(channel: &Element) -> Feed {
    let mut feed = Feed {
        feed_type: FeedType::Rss2,
        title: None,
        link: None,
        description: None,
        language: None,
        updated: None,
        published: None,
        authors: Vec::new(),
        categories: Vec::new(),
        entries: Vec::new(),
    };

    for child in channel.child_elements() {
        match child.local.as_str() {
            "title" => set_once(&mut feed.title, text_of(child)),
            "link" => set_once(&mut feed.link, text_of(child)),
            "description" => set_once(&mut feed.description, text_of(child)),
            "language" => set_once(&mut feed.language, text_of(child)),
            "pubDate" => {
                if feed.published.is_none() {
                    feed.published = text_of(child).and_then(|text| parse_rfc2822(&text));
                }
            }
            "lastBuildDate" => {
                if feed.updated.is_none() {
                    feed.updated = text_of(child).and_then(|text| parse_rfc2822(&text));
                }
            }
            "managingEditor" => push_nonempty(&mut feed.authors, text_of(child)),
            "category" => push_nonempty(&mut feed.categories, text_of(child)),
            "item" => feed.entries.push(parse_rss_item(child)),
            _ => {}
        }
    }

    feed
}

fn parse_rss_item(item: &Element) -> Entry {
    let mut entry = Entry::default();

    for child in item.child_elements() {
        match child.local.as_str() {
            "title" => set_once(&mut entry.title, text_of(child)),
            "link" => set_once(&mut entry.link, text_of(child)),
            "description" => set_once(&mut entry.summary, text_of(child)),
            "encoded" => set_once(&mut entry.content, text_of(child)),
            "guid" => set_once(&mut entry.id, text_of(child)),
            "pubDate" => {
                if let Some(date) = text_of(child).and_then(|text| parse_rfc2822(&text)) {
                    if entry.published.is_none() {
                        entry.published = Some(date);
                    }
                    if entry.updated.is_none() {
                        entry.updated = Some(date);
                    }
                }
            }
            "creator" | "author" => push_nonempty(&mut entry.authors, text_of(child)),
            "category" => push_nonempty(&mut entry.categories, text_of(child)),
            "enclosure" => {
                if let Some(enclosure) = parse_enclosure_attrs(
                    attr_clean(child, "url"),
                    attr_clean(child, "type"),
                    child.attr("length"),
                ) {
                    entry.enclosures.push(enclosure);
                }
            }
            _ => {}
        }
    }

    entry
}

// ---------------------------------------------------------------------------
// Atom 1.0
// ---------------------------------------------------------------------------

fn parse_atom(root: &Element) -> Feed {
    let mut feed = Feed {
        feed_type: FeedType::Atom10,
        title: None,
        link: None,
        description: None,
        language: attr_clean(root, "lang"),
        updated: None,
        published: None,
        authors: Vec::new(),
        categories: Vec::new(),
        entries: Vec::new(),
    };
    let mut subtitle: Option<String> = None;
    let mut tagline: Option<String> = None;

    for child in root.child_elements() {
        match child.local.as_str() {
            "title" => set_once(&mut feed.title, text_of(child)),
            "subtitle" => set_once(&mut subtitle, text_of(child)),
            "tagline" => set_once(&mut tagline, text_of(child)),
            "updated" => {
                if feed.updated.is_none() {
                    feed.updated = text_of(child).and_then(|text| parse_rfc3339(&text));
                }
            }
            "published" => {
                if feed.published.is_none() {
                    feed.published = text_of(child).and_then(|text| parse_rfc3339(&text));
                }
            }
            "author" => push_nonempty(&mut feed.authors, atom_author(child)),
            "category" => push_nonempty(&mut feed.categories, attr_clean(child, "term")),
            "entry" => feed.entries.push(parse_atom_entry(child)),
            _ => {}
        }
    }

    feed.description = subtitle.or(tagline);
    feed.link = atom_link(root);
    feed
}

fn parse_atom_entry(entry_element: &Element) -> Entry {
    let mut entry = Entry::default();

    for child in entry_element.child_elements() {
        match child.local.as_str() {
            "title" => set_once(&mut entry.title, text_of(child)),
            "summary" => set_once(&mut entry.summary, text_of(child)),
            "content" => set_once(&mut entry.content, text_of(child)),
            "id" => set_once(&mut entry.id, text_of(child)),
            "published" => {
                if entry.published.is_none() {
                    entry.published = text_of(child).and_then(|text| parse_rfc3339(&text));
                }
            }
            "updated" => {
                if entry.updated.is_none() {
                    entry.updated = text_of(child).and_then(|text| parse_rfc3339(&text));
                }
            }
            "author" => push_nonempty(&mut entry.authors, atom_author(child)),
            "category" => push_nonempty(&mut entry.categories, attr_clean(child, "term")),
            "link" => {
                if let Some(enclosure) = atom_enclosure(child) {
                    entry.enclosures.push(enclosure);
                }
            }
            _ => {}
        }
    }

    entry.link = atom_link(entry_element);
    entry
}

fn rel_tokens(rel: Option<&str>) -> Vec<String> {
    rel.map(|value| {
        value
            .split_ascii_whitespace()
            .map(str::to_ascii_lowercase)
            .collect()
    })
    .unwrap_or_default()
}

fn atom_author(author: &Element) -> Option<String> {
    if let Some(name) = author.child_elements().find(|child| child.local == "name") {
        if let Some(text) = text_of(name) {
            return Some(text);
        }
    }
    text_of(author)
}

/// Picks the primary link of an Atom feed or entry.
///
/// The first link whose `rel` is absent or contains `alternate` wins. If none
/// exists, the first link that is neither `self` nor `enclosure` is used.
fn atom_link(element: &Element) -> Option<String> {
    let mut fallback: Option<String> = None;
    for link in element
        .child_elements()
        .filter(|child| child.local == "link")
    {
        let Some(href) = attr_clean(link, "href") else {
            continue;
        };
        let tokens = rel_tokens(link.attr("rel"));
        let is_alternate = tokens.is_empty() || tokens.iter().any(|token| token == "alternate");
        if is_alternate {
            return Some(href);
        }
        let is_self = tokens.iter().any(|token| token == "self");
        let is_enclosure = tokens.iter().any(|token| token == "enclosure");
        if !is_self && !is_enclosure && fallback.is_none() {
            fallback = Some(href);
        }
    }
    fallback
}

fn atom_enclosure(link: &Element) -> Option<Enclosure> {
    let tokens = rel_tokens(link.attr("rel"));
    if !tokens.iter().any(|token| token == "enclosure") {
        return None;
    }
    parse_enclosure_attrs(
        attr_clean(link, "href"),
        attr_clean(link, "type"),
        link.attr("length"),
    )
}

// ---------------------------------------------------------------------------
// Dates
// ---------------------------------------------------------------------------

fn parse_rfc3339(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text.trim())
        .ok()
        .map(|datetime| datetime.with_timezone(&Utc))
}

fn month_from_name(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

fn parse_hms(token: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = token.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return None;
    }
    if parts
        .iter()
        .any(|part| part.is_empty() || part.len() > 2 || !part.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let hour: u32 = parts[0].parse().ok()?;
    let minute: u32 = parts[1].parse().ok()?;
    let second: u32 = if parts.len() == 3 {
        parts[2].parse().ok()?
    } else {
        0
    };
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some((hour, minute, second))
}

fn parse_rfc2822_zone(token: &str) -> Option<i32> {
    if token.len() == 5 {
        let bytes = token.as_bytes();
        let sign = match bytes[0] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if !bytes[1..].iter().all(u8::is_ascii_digit) {
            return None;
        }
        let hours: i32 = token[1..3].parse().ok()?;
        let minutes: i32 = token[3..5].parse().ok()?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        return Some(sign * (hours * 3600 + minutes * 60));
    }
    let offset_hours: i32 = match token.to_ascii_uppercase().as_str() {
        "GMT" | "UT" | "UTC" => 0,
        "EST" => -5,
        "EDT" => -4,
        "CST" => -6,
        "CDT" => -5,
        "MST" => -7,
        "MDT" => -6,
        "PST" => -8,
        "PDT" => -7,
        _ => return None,
    };
    Some(offset_hours * 3600)
}

/// Parses an RFC 2822 date (the RSS `pubDate` format).
///
/// Weekday is optional (any text before a comma is ignored), named zones
/// `GMT`, `UT`, `UTC`, `EST`, `EDT`, `CST`, `CDT`, `MST`, `MDT`, `PST` and
/// `PDT` are accepted, and numeric offsets use `±HHMM`. Seconds are optional.
/// The year must be exactly two or four ASCII digits (no sign). Dates without
/// a recognised zone, with comments, or with invalid calendar values return
/// `None`.
fn parse_rfc2822(text: &str) -> Option<DateTime<Utc>> {
    let mut body = text.trim();
    if let Some((_, after_comma)) = body.split_once(',') {
        body = after_comma.trim();
    }
    let tokens: Vec<&str> = body.split_ascii_whitespace().collect();
    if tokens.len() != 5 {
        return None;
    }
    if tokens[0].is_empty()
        || tokens[0].len() > 2
        || !tokens[0].bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let day: u32 = tokens[0].parse().ok()?;
    let month = month_from_name(tokens[1])?;
    let year_token = tokens[2];
    if !matches!(year_token.len(), 2 | 4) || !year_token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let year_raw: i32 = year_token.parse().ok()?;
    let year = if year_token.len() == 2 {
        if year_raw < 50 {
            2000 + year_raw
        } else {
            1900 + year_raw
        }
    } else {
        year_raw
    };
    let (hour, minute, second) = parse_hms(tokens[3])?;
    let offset_seconds = parse_rfc2822_zone(tokens[4])?;
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    let time = NaiveTime::from_hms_opt(hour, minute, second)?;
    let naive = NaiveDateTime::new(date, time);
    let offset = FixedOffset::east_opt(offset_seconds)?;
    offset
        .from_local_datetime(&naive)
        .single()
        .map(|datetime| datetime.with_timezone(&Utc))
}
