//! RFC 5322 and MIME email parsing shaped like the core of Ruby's `mail` gem.
//!
//! `mail` parses a raw message into headers, addresses, a subject, a date and
//! a flat list of leaf [`Part`]s. It handles folded headers, RFC 2047 encoded
//! words, nested multipart bodies, base64 and quoted-printable transfer
//! encodings, the common charsets and attachment metadata.
//!
//! ```
//! use mail::Message;
//!
//! let raw = b"From: Alice <alice@example.com>\r\n\
//!             To: bob@example.com\r\n\
//!             Subject: Hello\r\n\
//!             \r\n\
//!             Hi Bob!\r\n";
//! let message = Message::parse(raw).unwrap();
//! assert_eq!(message.subject().as_deref(), Some("Hello"));
//! assert_eq!(message.from()[0].address, "alice@example.com");
//! assert_eq!(message.text_body().as_deref(), Some("Hi Bob!\r\n"));
//! ```
//!
//! Limits (documented in the README): this is a parser for one message at a
//! time, groups are parsed best-effort, RFC 2231 parameter continuations are
//! not decoded, display-name comments are stripped rather than used as names,
//! and unknown charsets fall back to lossy UTF-8.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod address;
mod encoding;
mod headers;
mod mime;

use chrono::{DateTime, Utc};

pub use address::{parse_addresses, Address};
pub use encoding::decode_encoded_words;
pub use headers::Headers;
pub use mime::Part;

/// Errors produced while parsing or decoding a message.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MailError {
    /// A header line was not a valid `Name: value` line.
    #[error("malformed header: {0}")]
    MalformedHeader(String),
    /// The message structure could not be parsed.
    #[error("malformed message: {0}")]
    MalformedMessage(String),
    /// A multipart part had no `boundary` parameter.
    #[error("multipart part has no boundary parameter")]
    MissingBoundary,
    /// A multipart body was structurally invalid.
    #[error("invalid multipart body: {0}")]
    InvalidMultipart(String),
    /// A base64 body could not be decoded.
    #[error("invalid base64 body: {0}")]
    InvalidBase64(String),
}

/// A parsed email message.
#[derive(Debug, Clone)]
pub struct Message {
    headers: Headers,
    from: Vec<Address>,
    to: Vec<Address>,
    cc: Vec<Address>,
    bcc: Vec<Address>,
    reply_to: Vec<Address>,
    subject: Option<String>,
    date: Option<DateTime<Utc>>,
    message_id: Option<String>,
    parts: Vec<Part>,
}

impl Message {
    /// Parse a raw RFC 5322 / MIME message. Both CRLF and bare LF line endings
    /// are accepted.
    pub fn parse(raw: &[u8]) -> Result<Message, MailError> {
        let (header_block, body) = mime::split_headers_body(raw);
        let header_text = String::from_utf8_lossy(header_block);
        let headers = Headers::parse_block(&header_text)?;

        let subject = headers.decoded("Subject");
        let parse_list = |name: &str| -> Vec<Address> {
            headers.get(name).map(parse_addresses).unwrap_or_default()
        };
        let from = parse_list("From");
        let to = parse_list("To");
        let cc = parse_list("Cc");
        let bcc = parse_list("Bcc");
        let reply_to = parse_list("Reply-To");
        let date = headers.get("Date").and_then(parse_date);
        let message_id = headers.get("Message-ID").map(str::to_string);
        let parts = mime::parse_part(headers.clone(), body.to_vec())?;

        Ok(Message {
            headers,
            from,
            to,
            cc,
            bcc,
            reply_to,
            subject,
            date,
            message_id,
            parts,
        })
    }

    /// All top-level headers.
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The decoded `Subject` header, if present.
    pub fn subject(&self) -> Option<String> {
        self.subject.clone()
    }

    /// `From` mailboxes.
    pub fn from(&self) -> Vec<&Address> {
        self.from.iter().collect()
    }

    /// `To` mailboxes.
    pub fn to(&self) -> Vec<&Address> {
        self.to.iter().collect()
    }

    /// `Cc` mailboxes.
    pub fn cc(&self) -> Vec<&Address> {
        self.cc.iter().collect()
    }

    /// `Bcc` mailboxes.
    pub fn bcc(&self) -> Vec<&Address> {
        self.bcc.iter().collect()
    }

    /// `Reply-To` mailboxes.
    pub fn reply_to(&self) -> Vec<&Address> {
        self.reply_to.iter().collect()
    }

    /// The `Date` header as UTC, when it parses as RFC 2822.
    pub fn date(&self) -> Option<DateTime<Utc>> {
        self.date
    }

    /// The raw `Message-ID` header value (angle brackets kept).
    pub fn message_id(&self) -> Option<&str> {
        self.message_id.as_deref()
    }

    /// The first non-attachment `text/plain` leaf, decoded.
    pub fn text_body(&self) -> Option<String> {
        self.body_of_type("text/plain")
    }

    /// The first non-attachment `text/html` leaf, decoded.
    pub fn html_body(&self) -> Option<String> {
        self.body_of_type("text/html")
    }

    /// Leaf parts that are attachments: disposition `attachment` or any
    /// filename, in document order.
    pub fn attachments(&self) -> Vec<&Part> {
        self.parts
            .iter()
            .filter(|part| is_attachment(part))
            .collect()
    }

    /// All leaf parts in document order.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn body_of_type(&self, content_type: &str) -> Option<String> {
        self.parts
            .iter()
            .find(|part| !is_attachment(part) && part.content_type == content_type)
            .and_then(Part::text)
    }
}

/// A leaf is an attachment when its disposition is `attachment` or it has a
/// filename.
pub(crate) fn is_attachment(part: &Part) -> bool {
    part.content_disposition.as_deref() == Some("attachment") || part.filename.is_some()
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parse an RFC 2822 date. Trailing parenthesised comments (for example
/// `(UTC)`) and repeated whitespace are tolerated; anything else returns
/// `None` rather than failing the whole message.
fn parse_date(value: &str) -> Option<DateTime<Utc>> {
    let mut candidate = value.trim().to_string();
    for _ in 0..4 {
        if candidate.is_empty() {
            return None;
        }
        if let Ok(parsed) = DateTime::parse_from_rfc2822(&candidate) {
            return Some(parsed.with_timezone(&Utc));
        }
        let collapsed = collapse_whitespace(&candidate);
        if collapsed != candidate {
            if let Ok(parsed) = DateTime::parse_from_rfc2822(&collapsed) {
                return Some(parsed.with_timezone(&Utc));
            }
        }
        let trimmed = candidate.trim_end();
        if trimmed.ends_with(')') {
            if let Some(open) = trimmed.rfind('(') {
                candidate = trimmed[..open].trim_end().to_string();
                continue;
            }
        }
        break;
    }
    None
}
