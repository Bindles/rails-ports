#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! HTML sanitizing with allowlists for tags, attributes and protocols, shaped
//! like Python's `bleach` package.
//!
//! [`Cleaner`] keeps only the tags, attributes and URL protocols you allow.
//! Text is escaped so raw `<`, `>` and bare `&` cannot become markup; existing
//! entities are preserved, comments are dropped, and disallowed markup is
//! either escaped as visible text (`strip(false)`, the default) or removed
//! (`strip(true)`). Raw-content elements (`script`, `style`, `iframe`,
//! `object`, `embed`) never pass through unless you explicitly add them to the
//! allowed tags.
//!
//! ```
//! use bleach::{clean, Cleaner};
//!
//! assert_eq!(clean("<b>Hello</b>"), "<b>Hello</b>");
//! assert_eq!(
//!     clean("<script>alert(1)</script>"),
//!     "&lt;script&gt;alert(1)&lt;/script&gt;"
//! );
//! assert_eq!(clean("<a href=\"javascript:alert(1)\">x</a>"), "<a>x</a>");
//!
//! let cleaner = Cleaner::new()
//!     .strip(true)
//!     .add_tags(&["p"])
//!     .attributes("a", &["href", "rel"]);
//! assert_eq!(
//!     cleaner.clean(
//!         "<p>Hi <a href=\"https://example.com\" rel=\"nofollow\" \
//!          onclick=\"x\">there</a></p>"
//!     ),
//!     "<p>Hi <a href=\"https://example.com\" rel=\"nofollow\">there</a></p>"
//! );
//! ```
//!
//! # Behaviour
//!
//! - Defaults: allowed tags `a, abbr, acronym, b, blockquote, code, em, i,
//!   li, ol, strong, ul`; allowed attributes `a: [href, title]`; protocols
//!   `http, https, mailto`; `strip = false`; `strip_comments = true`.
//! - Tag names and attribute names are matched in lower case and emitted in
//!   lower case. Allowed tags keep only their allowed attributes, emitted in
//!   input order and always double-quoted. Duplicate attributes keep the
//!   first one.
//! - Attribute values are entity-decoded before checks and escaped again on
//!   output (`&`, `"`, `<`, `>`). Numeric references decode all digits
//!   (leading zeros included); out-of-range code points become `U+FFFD`.
//!   Text preserves recognized references, including numeric references of any
//!   digit length with a semicolon.
//! - URL attributes (`href`, `src`, `action`, `cite`, `poster`,
//!   `formaction`, `background`, `longdesc`, `usemap`, `data`, `xlink:href`)
//!   are kept only when the decoded value, after removing ASCII whitespace and
//!   control characters, has no scheme or a scheme in the protocol list. A
//!   value with a disallowed scheme drops the attribute, not the tag.
//! - Disallowed tags with `strip(false)` are escaped as text, keeping their
//!   attributes visible; with `strip(true)` only the tag markers are removed
//!   and their text content stays. Disallowed raw-content tags drop or escape
//!   their raw content up to the matching closing tag.
//! - Comments, doctypes, processing instructions and CDATA sections are
//!   dropped (or escaped as text when `strip_comments(false)` for comments or
//!   `strip(false)` for declarations).
//! - Allowed tags are balanced: an unclosed allowed tag is closed at the end
//!   of the input, a closing tag closes any inner open allowed tags first,
//!   and a stray allowed closing tag is dropped. Allowed void tags (`br`,
//!   `hr`, `img`, `input`, `meta`, `link`) never take a closing tag; a
//!   self-closing non-void allowed tag such as `<div/>` is emitted as
//!   `<div></div>`.
//!
//! # Limits
//!
//! - This is a token-level sanitizer, not a full HTML5 tree builder: there is
//!   no implied tag insertion (for example missing `<tbody>` or auto-closed
//!   `<li>`), and no table or list repair.
//! - Only common HTML named entities are recognized (see the test suite and
//!   README); other `&name;` sequences in text are escaped as `&amp;name;`.
//!   Numeric decimal and hexadecimal references with a semicolon are preserved
//!   in text.
//! - There is no CSS sanitizer: `style` and `on*` attributes are removed by
//!   default, and if you explicitly allow one it is passed through unchanged.
//! - There is no linkifier, no `BleachSanitizerFilter` tree filter and no
//!   pluggable parser.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const DEFAULT_TAGS: [&str; 12] = [
    "a",
    "abbr",
    "acronym",
    "b",
    "blockquote",
    "code",
    "em",
    "i",
    "li",
    "ol",
    "strong",
    "ul",
];
const DEFAULT_PROTOCOLS: [&str; 3] = ["http", "https", "mailto"];
const VOID_TAGS: [&str; 6] = ["br", "hr", "img", "input", "meta", "link"];
const RAW_CONTENT_TAGS: [&str; 5] = ["script", "style", "iframe", "object", "embed"];
const URL_ATTRIBUTES: [&str; 11] = [
    "href",
    "src",
    "action",
    "cite",
    "poster",
    "formaction",
    "background",
    "longdesc",
    "usemap",
    "data",
    "xlink:href",
];

/// An allow-list HTML sanitizer shaped like `bleach.Cleaner`.
///
/// Build one with [`Cleaner::new`] and the chainable setters; [`Default`]
/// gives the same configuration as `new()`.
///
/// ```
/// use bleach::Cleaner;
///
/// let cleaner = Cleaner::new().strip(true).tags(&["b"]);
/// assert_eq!(cleaner.clean("<b>a</b><script>x</script><i>b</i>"), "<b>a</b>b");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleaner {
    tags: BTreeSet<String>,
    attributes: BTreeMap<String, BTreeSet<String>>,
    protocols: BTreeSet<String>,
    strip: bool,
    strip_comments: bool,
}

impl Default for Cleaner {
    fn default() -> Self {
        Self::new()
    }
}

impl Cleaner {
    /// Create a cleaner with the default allow-lists.
    ///
    /// Tags: `a, abbr, acronym, b, blockquote, code, em, i, li, ol, strong,
    /// ul`. Attributes: `a` may keep `href` and `title`. Protocols: `http`,
    /// `https`, `mailto`. Disallowed tags are escaped (`strip = false`) and
    /// comments are removed (`strip_comments = true`).
    pub fn new() -> Cleaner {
        let mut attributes = BTreeMap::new();
        attributes.insert(
            "a".to_owned(),
            BTreeSet::from(["href".to_owned(), "title".to_owned()]),
        );
        Cleaner {
            tags: normalize_set(&DEFAULT_TAGS),
            attributes,
            protocols: normalize_set(&DEFAULT_PROTOCOLS),
            strip: false,
            strip_comments: true,
        }
    }

    /// Replace the allowed tag set. Names are lowercased, trimmed and
    /// deduplicated. Attributes registered for other tags are kept but have
    /// no effect until those tags are allowed again.
    pub fn tags(mut self, tags: &[&str]) -> Cleaner {
        self.tags = normalize_set(tags);
        self
    }

    /// Add tags to the allowed tag set (no duplicates).
    pub fn add_tags(mut self, tags: &[&str]) -> Cleaner {
        self.tags.extend(normalize_set(tags));
        self
    }

    /// Replace the allowed attributes for one tag. An empty list removes all
    /// attributes from that tag. Tag and attribute names are lowercased.
    pub fn attributes(mut self, tag: &str, attrs: &[&str]) -> Cleaner {
        self.attributes
            .insert(tag.trim().to_ascii_lowercase(), normalize_set(attrs));
        self
    }

    /// Add attributes to one tag's allow-list (no duplicates).
    pub fn add_attributes(mut self, tag: &str, attrs: &[&str]) -> Cleaner {
        self.attributes
            .entry(tag.trim().to_ascii_lowercase())
            .or_default()
            .extend(normalize_set(attrs));
        self
    }

    /// Replace the allowed URL protocols. Names are trimmed, lowercased and
    /// deduplicated; give names without a trailing colon (for example
    /// `"https"`).
    pub fn protocols(mut self, protocols: &[&str]) -> Cleaner {
        self.protocols = normalize_set(protocols);
        self
    }

    /// Choose whether disallowed tags are removed (`true`) or escaped as text
    /// (`false`, the default).
    pub fn strip(mut self, strip: bool) -> Cleaner {
        self.strip = strip;
        self
    }

    /// Choose whether comments are removed (`true`, the default) or escaped as
    /// text (`false`).
    pub fn strip_comments(mut self, strip: bool) -> Cleaner {
        self.strip_comments = strip;
        self
    }

    /// Sanitize `html` and return the cleaned HTML.
    pub fn clean(&self, html: &str) -> String {
        let bytes = html.as_bytes();
        let len = bytes.len();
        let mut out = String::with_capacity(len);
        let mut open: Vec<String> = Vec::new();
        let mut i = 0usize;

        while i < len {
            match bytes[i] {
                b'<' => {
                    let Some((construct, next)) = parse_construct(html, i) else {
                        out.push_str("&lt;");
                        i += 1;
                        continue;
                    };
                    match construct {
                        Construct::Comment(raw) => {
                            if !self.strip_comments {
                                escape_text_into(&mut out, raw);
                            }
                            i = next;
                        }
                        Construct::Declaration(raw) => {
                            if !self.strip {
                                escape_text_into(&mut out, raw);
                            }
                            i = next;
                        }
                        Construct::End(tag) => {
                            if self.tag_allowed(&tag.name) {
                                if !is_void_tag(&tag.name) {
                                    close_open_tags_to(&tag.name, &mut open, &mut out);
                                }
                            } else if !self.strip {
                                escape_text_into(&mut out, tag.raw);
                            }
                            i = next;
                        }
                        Construct::Start(tag) => {
                            i = self.handle_start_tag(html, next, &tag, &mut open, &mut out);
                        }
                    }
                }
                b'&' => {
                    if let Some(entity_len) = entity_len_at(html, i) {
                        out.push_str(&html[i..i + entity_len]);
                        i += entity_len;
                    } else {
                        out.push_str("&amp;");
                        i += 1;
                    }
                }
                b'>' => {
                    out.push_str("&gt;");
                    i += 1;
                }
                _ => {
                    let start = i;
                    let mut end = i + 1;
                    while end < len && !matches!(bytes[end], b'<' | b'&' | b'>') {
                        end += 1;
                    }
                    out.push_str(&html[start..end]);
                    i = end;
                }
            }
        }

        while let Some(name) = open.pop() {
            out.push_str("</");
            out.push_str(&name);
            out.push('>');
        }
        out
    }

    fn tag_allowed(&self, name: &str) -> bool {
        self.tags.contains(name)
    }

    fn handle_start_tag(
        &self,
        html: &str,
        next: usize,
        tag: &StartTag<'_>,
        open: &mut Vec<String>,
        out: &mut String,
    ) -> usize {
        let name = tag.name.as_str();

        if !self.tag_allowed(name) {
            if is_raw_content_tag(name) {
                let close = find_raw_close(html, next, name);
                if name == "embed" && close.is_none() {
                    if !self.strip {
                        escape_text_into(out, tag.raw);
                    }
                    return next;
                }
                if self.strip {
                    return match close {
                        Some((_, close_end)) => close_end,
                        None => html.len(),
                    };
                }
                escape_text_into(out, tag.raw);
                return match close {
                    Some((close_start, close_end)) => {
                        escape_text_into(out, &html[next..close_start]);
                        escape_text_into(out, &html[close_start..close_end]);
                        close_end
                    }
                    None => {
                        escape_text_into(out, &html[next..]);
                        html.len()
                    }
                };
            }
            if !self.strip {
                escape_text_into(out, tag.raw);
            }
            return next;
        }

        out.push('<');
        out.push_str(name);
        out.push_str(&self.render_attributes(name, &tag.attrs));
        out.push('>');
        if !is_void_tag(name) {
            if tag.self_closing {
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            } else {
                open.push(tag.name.clone());
            }
        }
        next
    }

    fn render_attributes(&self, tag: &str, attrs: &[(String, String)]) -> String {
        let Some(allowed) = self.attributes.get(tag) else {
            return String::new();
        };
        let mut seen: Vec<&str> = Vec::with_capacity(attrs.len());
        let mut out = String::with_capacity(attrs.len() * 16);
        for (name, value) in attrs {
            if seen.contains(&name.as_str()) {
                continue;
            }
            seen.push(name.as_str());
            if !allowed.contains(name) {
                continue;
            }
            let decoded = decode_entities(value);
            if is_url_attribute(name) && !self.protocol_allowed_decoded(&decoded) {
                continue;
            }
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            push_escaped_attr(&mut out, &decoded);
            out.push('"');
        }
        out
    }

    fn protocol_allowed_decoded(&self, decoded: &str) -> bool {
        let mut prefix = String::new();
        let mut found_colon = false;
        for ch in decoded.chars() {
            if is_scheme_ignorable(ch) {
                continue;
            }
            if ch == ':' {
                found_colon = true;
                break;
            }
            prefix.push(ch);
        }
        if !found_colon || !is_scheme(&prefix) {
            return true;
        }
        self.protocols
            .iter()
            .any(|protocol| protocol.eq_ignore_ascii_case(&prefix))
    }
}

impl fmt::Display for Cleaner {
    /// Shows the active allow-lists in a compact form.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Cleaner {{ tags: {}, attributes: {}, protocols: {}, strip: {}, strip_comments: {} }}",
            self.tags.len(),
            self.attributes.len(),
            self.protocols.len(),
            self.strip,
            self.strip_comments
        )
    }
}

/// Sanitize `html` with the default [`Cleaner`] settings.
///
/// Equivalent to `Cleaner::new().clean(html)`.
///
/// ```
/// assert_eq!(bleach::clean("<b>a</b><script>x</script>"), "<b>a</b>&lt;script&gt;x&lt;/script&gt;");
/// assert_eq!(bleach::clean("1 < 2 & 3 > 2"), "1 &lt; 2 &amp; 3 &gt; 2");
/// ```
pub fn clean(html: &str) -> String {
    Cleaner::new().clean(html)
}

fn normalize_set(items: &[&str]) -> BTreeSet<String> {
    items
        .iter()
        .map(|item| item.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .collect()
}

fn close_open_tags_to(name: &str, open: &mut Vec<String>, out: &mut String) {
    let Some(position) = open.iter().rposition(|open_name| open_name == name) else {
        return;
    };
    while open.len() > position {
        if let Some(closed) = open.pop() {
            out.push_str("</");
            out.push_str(&closed);
            out.push('>');
        }
    }
}

fn is_void_tag(name: &str) -> bool {
    VOID_TAGS.contains(&name)
}

fn is_raw_content_tag(name: &str) -> bool {
    RAW_CONTENT_TAGS.contains(&name)
}

fn is_url_attribute(name: &str) -> bool {
    URL_ATTRIBUTES.contains(&name)
}

fn is_scheme_ignorable(ch: char) -> bool {
    (ch as u32) <= 0x20 || ch == '\u{7f}'
}

fn is_scheme(prefix: &str) -> bool {
    let mut chars = prefix.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic()
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
}

fn is_html_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

fn escape_text_into(out: &mut String, text: &str) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'&' => {
                if let Some(entity_len) = entity_len_at(text, i) {
                    out.push_str(&text[i..i + entity_len]);
                    i += entity_len;
                } else {
                    out.push_str("&amp;");
                    i += 1;
                }
            }
            b'<' => {
                out.push_str("&lt;");
                i += 1;
            }
            b'>' => {
                out.push_str("&gt;");
                i += 1;
            }
            _ => {
                let start = i;
                let mut end = i + 1;
                while end < bytes.len() && !matches!(bytes[end], b'&' | b'<' | b'>') {
                    end += 1;
                }
                out.push_str(&text[start..end]);
                i = end;
            }
        }
    }
}

fn push_escaped_attr(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

/// Returns the length of a recognizable entity reference starting at the `&`
/// at byte index `amp` in `text`. Numeric references need a semicolon here;
/// named references must be in [`lookup_named`].
fn entity_len_at(text: &str, amp: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = amp + 1;
    if i >= len {
        return None;
    }
    if bytes[i] == b'#' {
        i += 1;
        let hex = i < len && (bytes[i] == b'x' || bytes[i] == b'X');
        if hex {
            i += 1;
        }
        let digits_start = i;
        while i < len {
            let is_digit = if hex {
                bytes[i].is_ascii_hexdigit()
            } else {
                bytes[i].is_ascii_digit()
            };
            if !is_digit {
                break;
            }
            i += 1;
        }
        if i == digits_start || i >= len || bytes[i] != b';' {
            return None;
        }
        return Some(i + 1 - amp);
    }
    if !bytes[i].is_ascii_alphabetic() {
        return None;
    }
    let name_start = i;
    while i < len && bytes[i].is_ascii_alphanumeric() && i - name_start < 32 {
        i += 1;
    }
    if i >= len || bytes[i] != b';' {
        return None;
    }
    lookup_named(&text[name_start..i])?;
    Some(i + 1 - amp)
}

/// Decodes character references in an attribute value. Numeric references
/// (decimal or hexadecimal) work with or without a trailing semicolon; named
/// references must be in [`lookup_named`]. Legacy named references without a
/// semicolon are also decoded.
fn decode_entities(input: &str) -> String {
    if !input.as_bytes().contains(&b'&') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut plain_start = 0usize;
    let mut i = 0usize;
    while let Some(offset) = input[i..].find('&') {
        let amp = i + offset;
        if let Some((decoded, consumed)) = decode_entity_at(input, amp) {
            out.push_str(&input[plain_start..amp]);
            out.push_str(&decoded);
            i = amp + consumed;
            plain_start = i;
        } else {
            i = amp + 1;
        }
    }
    out.push_str(&input[plain_start..]);
    out
}

fn decode_entity_at(input: &str, amp: usize) -> Option<(String, usize)> {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = amp + 1;
    if i >= len {
        return None;
    }
    if bytes[i] == b'#' {
        i += 1;
        let hex = i < len && (bytes[i] == b'x' || bytes[i] == b'X');
        if hex {
            i += 1;
        }
        let digits_start = i;
        let radix = if hex { 16 } else { 10 };
        let mut value: u32 = 0;
        while i < len {
            let Some(digit) = (bytes[i] as char).to_digit(radix) else {
                break;
            };
            value = value.saturating_mul(radix).saturating_add(digit);
            i += 1;
        }
        if i == digits_start {
            return None;
        }
        if i < len && bytes[i] == b';' {
            i += 1;
        }
        let ch = if value == 0 {
            '\u{fffd}'
        } else {
            char::from_u32(value).unwrap_or('\u{fffd}')
        };
        return Some((ch.to_string(), i - amp));
    }
    if !bytes[i].is_ascii_alphabetic() {
        return None;
    }
    let name_start = i;
    while i < len && bytes[i].is_ascii_alphanumeric() && i - name_start < 32 {
        i += 1;
    }
    let name = &input[name_start..i];
    let replacement = lookup_named(name)?;
    let had_semicolon = i < len && bytes[i] == b';';
    if !had_semicolon && !is_legacy_no_semicolon_entity(name) {
        return None;
    }
    if had_semicolon {
        i += 1;
    }
    Some((replacement.to_owned(), i - amp))
}

fn is_legacy_no_semicolon_entity(name: &str) -> bool {
    matches!(
        name,
        "amp" | "AMP" | "lt" | "LT" | "gt" | "GT" | "quot" | "QUOT" | "nbsp" | "copy" | "reg"
    )
}

/// Common named character references understood by this crate. Names are
/// case-sensitive except for the HTML5 aliases `AMP`, `LT`, `GT` and `QUOT`.
fn lookup_named(name: &str) -> Option<&'static str> {
    Some(match name {
        "amp" | "AMP" => "&",
        "lt" | "LT" => "<",
        "gt" | "GT" => ">",
        "quot" | "QUOT" => "\"",
        "apos" => "'",
        "nbsp" => "\u{00a0}",
        "colon" => ":",
        "semi" => ";",
        "sol" => "/",
        "bsol" => "\\",
        "Tab" => "\t",
        "NewLine" => "\n",
        "lpar" => "(",
        "rpar" => ")",
        "lsqb" => "[",
        "rsqb" => "]",
        "lcub" => "{",
        "rcub" => "}",
        "period" => ".",
        "comma" => ",",
        "excl" => "!",
        "quest" => "?",
        "num" => "#",
        "dollar" => "$",
        "percnt" => "%",
        "plus" => "+",
        "equals" => "=",
        "commat" => "@",
        "lowbar" => "_",
        "hyphen" | "dash" => "-",
        "ast" => "*",
        "tilde" => "~",
        "grave" => "`",
        "verbar" => "|",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "hellip" => "…",
        "mdash" => "—",
        "ndash" => "–",
        "lsquo" => "‘",
        "rsquo" => "’",
        "ldquo" => "“",
        "rdquo" => "”",
        "laquo" => "«",
        "raquo" => "»",
        "times" => "×",
        "divide" => "÷",
        "middot" => "·",
        "bull" => "•",
        "deg" => "°",
        "plusmn" => "±",
        "euro" => "€",
        "pound" => "£",
        "yen" => "¥",
        "cent" => "¢",
        "sect" => "§",
        "para" => "¶",
        "frac12" => "½",
        "frac14" => "¼",
        "frac34" => "¾",
        "sup2" => "²",
        "sup3" => "³",
        "micro" => "µ",
        _ => return None,
    })
}

struct StartTag<'a> {
    name: String,
    attrs: Vec<(String, String)>,
    self_closing: bool,
    raw: &'a str,
}

struct EndTag<'a> {
    name: String,
    raw: &'a str,
}

enum Construct<'a> {
    Start(StartTag<'a>),
    End(EndTag<'a>),
    Comment(&'a str),
    Declaration(&'a str),
}

fn scan_tag_name(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.') {
            i += 1;
        } else {
            break;
        }
    }
    i
}

/// Parses one construct starting at the `<` at byte index `start`. Returns
/// `None` when the construct is unterminated or malformed; the caller then
/// escapes the `<` as text.
fn parse_construct<'a>(html: &'a str, start: usize) -> Option<(Construct<'a>, usize)> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    if start + 1 >= len || bytes[start] != b'<' {
        return None;
    }
    let first = bytes[start + 1];

    if first == b'!' {
        if html[start..].starts_with("<!--") {
            let content_start = start + 4;
            let close_rel = html.get(content_start..)?.find("-->")?;
            let end = content_start + close_rel + 3;
            return Some((Construct::Comment(&html[start..end]), end));
        }
        if html[start..].starts_with("<![CDATA[") {
            let content_start = start + 9;
            let close_rel = html.get(content_start..)?.find("]]>")?;
            let end = content_start + close_rel + 3;
            return Some((Construct::Declaration(&html[start..end]), end));
        }
        let close_rel = html.get(start + 2..)?.find('>')?;
        let end = start + 2 + close_rel + 1;
        return Some((Construct::Declaration(&html[start..end]), end));
    }

    if first == b'?' {
        let rest = html.get(start + 2..)?;
        let end = if let Some(position) = rest.find("?>") {
            start + 2 + position + 2
        } else {
            let position = rest.find('>')?;
            start + 2 + position + 1
        };
        return Some((Construct::Declaration(&html[start..end]), end));
    }

    if first == b'/' {
        if start + 2 >= len || !bytes[start + 2].is_ascii_alphabetic() {
            return None;
        }
        let name_end = scan_tag_name(bytes, start + 2);
        let name = html[start + 2..name_end].to_ascii_lowercase();
        let close_rel = html.get(name_end..)?.find('>')?;
        let end = name_end + close_rel + 1;
        return Some((
            Construct::End(EndTag {
                name,
                raw: &html[start..end],
            }),
            end,
        ));
    }

    if !first.is_ascii_alphabetic() {
        return None;
    }

    let name_end = scan_tag_name(bytes, start + 1);
    let name = html[start + 1..name_end].to_ascii_lowercase();
    let mut pos = name_end;
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut self_closing = false;

    loop {
        while pos < len && is_html_space(bytes[pos]) {
            pos += 1;
        }
        if pos >= len {
            return None;
        }
        match bytes[pos] {
            b'>' => {
                pos += 1;
                break;
            }
            b'/' => {
                if pos + 1 < len && bytes[pos + 1] == b'>' {
                    self_closing = true;
                    pos += 2;
                    break;
                }
                pos += 1;
                continue;
            }
            b'<' => return None,
            _ => {}
        }

        let attr_start = pos;
        while pos < len {
            let byte = bytes[pos];
            if is_html_space(byte) || matches!(byte, b'=' | b'>' | b'/' | b'<' | b'"' | b'\'') {
                break;
            }
            pos += 1;
        }
        if pos == attr_start {
            // Skip a stray character (for example a quote) to guarantee progress.
            let ch = html[pos..].chars().next()?;
            pos += ch.len_utf8();
            continue;
        }
        let attr_name = html[attr_start..pos].to_ascii_lowercase();
        while pos < len && is_html_space(bytes[pos]) {
            pos += 1;
        }
        let mut value = String::new();
        if pos < len && bytes[pos] == b'=' {
            pos += 1;
            while pos < len && is_html_space(bytes[pos]) {
                pos += 1;
            }
            if pos >= len {
                return None;
            }
            let quote = bytes[pos];
            if quote == b'"' || quote == b'\'' {
                let value_start = pos + 1;
                let close_rel = bytes[value_start..]
                    .iter()
                    .position(|&byte| byte == quote)?;
                let value_end = value_start + close_rel;
                value = html[value_start..value_end].to_owned();
                pos = value_end + 1;
            } else if quote != b'>' {
                let value_start = pos;
                while pos < len && !is_html_space(bytes[pos]) && bytes[pos] != b'>' {
                    pos += 1;
                }
                value = html[value_start..pos].to_owned();
            }
        }
        attrs.push((attr_name, value));
    }

    Some((
        Construct::Start(StartTag {
            name,
            attrs,
            self_closing,
            raw: &html[start..pos],
        }),
        pos,
    ))
}

/// Finds the first closing tag `</name ...>` at or after byte index `from`,
/// matching `name` ASCII case-insensitively. Returns the byte range of the
/// closing tag (start of `</` through the closing `>`).
fn find_raw_close(html: &str, from: usize, name: &str) -> Option<(usize, usize)> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let name_bytes = name.as_bytes();
    let mut pos = from;
    while pos + 2 + name_bytes.len() <= len {
        if bytes[pos] == b'<' && bytes[pos + 1] == b'/' {
            let mut matched = true;
            for (offset, expected) in name_bytes.iter().enumerate() {
                if !bytes[pos + 2 + offset].eq_ignore_ascii_case(expected) {
                    matched = false;
                    break;
                }
            }
            if matched {
                let after = pos + 2 + name_bytes.len();
                let boundary = after >= len
                    || is_html_space(bytes[after])
                    || bytes[after] == b'>'
                    || bytes[after] == b'/';
                if boundary {
                    let close_rel = html.get(after..)?.find('>')?;
                    let end = after + close_rel + 1;
                    return Some((pos, end));
                }
            }
        }
        pos += 1;
    }
    None
}
