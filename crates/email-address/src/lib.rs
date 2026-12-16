//! Strict email address parsing and normalization shaped like the Ruby
//! [`email_address`](https://github.com/Shopify/email_address) gem.
//!
//! `EmailAddress::parse` validates an address without regexes, splits it into
//! local part, mailbox, tag, domain, SLD and TLD, and derives the Gmail-aware
//! canonical form, a redacted form and the email provider.
//!
//! ```
//! use email_address::{EmailAddress, Provider};
//!
//! let email = EmailAddress::parse("Jane.Doe+news@Gmail.com").unwrap();
//! assert_eq!(email.original(), "Jane.Doe+news@gmail.com");
//! assert_eq!(email.local(), "Jane.Doe+news");
//! assert_eq!(email.mailbox(), "Jane.Doe");
//! assert_eq!(email.tag(), Some("news"));
//! assert_eq!(email.domain(), "gmail.com");
//! assert_eq!(email.sld(), "gmail");
//! assert_eq!(email.tld(), "com");
//! assert_eq!(email.provider(), Provider::Gmail);
//! assert_eq!(email.canonical(), "janedoe@gmail.com");
//! assert_eq!(email.redact(), "J***@gmail.com");
//!
//! assert!(EmailAddress::parse("not-an-email").is_err());
//! ```
//!
//! # Validation rules
//!
//! - Outer whitespace is trimmed. Inner whitespace, control characters, angle
//!   brackets and parentheses (display names and comments) are rejected with
//!   [`EmailAddressError::InvalidFormat`].
//! - Exactly one `@` is required ([`EmailAddressError::MissingAt`] /
//!   [`EmailAddressError::MultipleAt`]).
//! - The local part is 1..=64 bytes: ASCII letters, digits, `.` and
//!   `` !#$%&'*+-/=?^_`{|}~ ``; non-ASCII UTF-8 characters are allowed as long
//!   as they are not whitespace or control characters. Dots may not lead,
//!   trail or repeat. Quoted local parts are not supported.
//! - The first `+` splits the mailbox from the tag; the mailbox must not be
//!   empty. An empty tag (`user+@example.com`) is allowed.
//! - The domain is ASCII only ([`EmailAddressError::NonAsciiDomain`]),
//!   lowercased, 1..=253 bytes, at least two labels, each 1..=63 characters of
//!   `[a-z0-9-]` with no leading or trailing hyphen. The TLD is 2..=63 ASCII
//!   letters.
//! - The total address is at most 254 bytes.
//!
//! # Canonical form and providers
//!
//! [`EmailAddress::canonical`] lowercases the mailbox and the domain and drops
//! the tag. For Gmail addresses (`gmail.com`, `googlemail.com`) it also removes
//! every dot from the mailbox. Provider detection covers Gmail, Outlook
//! (`outlook.com`, `hotmail.com`, `live.com`, `msn.com`), Yahoo (`yahoo.*`),
//! iCloud (`icloud.com`, `me.com`, `mac.com`), Proton Mail (`protonmail.com`,
//! `proton.me`), AOL, HEY and Fastmail; everything else is
//! [`Provider::Unknown`].
//!
//! # Limits
//!
//! - No display names (`Name <a@b.com>`), angle-bracket wrappers, comments,
//!   groups, quoted local parts or internationalized (non-ASCII) domains.
//! - This is the gem's practical strict shape, not a full RFC 5322 parser.
//! - Provider detection is informational; only Gmail changes the canonical
//!   mailbox.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::str::FromStr;

/// The email provider inferred from the domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Provider {
    /// Gmail (`gmail.com`, `googlemail.com`).
    Gmail,
    /// Microsoft Outlook (`outlook.com`, `hotmail.com`, `live.com`, `msn.com`).
    Outlook,
    /// Yahoo (`yahoo.*`).
    Yahoo,
    /// Apple iCloud (`icloud.com`, `me.com`, `mac.com`).
    ICloud,
    /// Proton Mail (`protonmail.com`, `proton.me`).
    Protonmail,
    /// AOL (`aol.com`).
    Aol,
    /// HEY (`hey.com`).
    Hey,
    /// Fastmail (`fastmail.com`, `fastmail.fm`).
    Fastmail,
    /// Any other domain.
    Unknown,
}

impl Provider {
    /// Lowercase provider name, matching the gem's provider keys.
    pub fn name(self) -> &'static str {
        match self {
            Provider::Gmail => "gmail",
            Provider::Outlook => "outlook",
            Provider::Yahoo => "yahoo",
            Provider::ICloud => "icloud",
            Provider::Protonmail => "protonmail",
            Provider::Aol => "aol",
            Provider::Hey => "hey",
            Provider::Fastmail => "fastmail",
            Provider::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Errors returned when an email address fails validation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EmailAddressError {
    /// The input was empty or only whitespace.
    #[error("email address is empty")]
    Empty,
    /// The input has no `@` separator.
    #[error("email address is missing '@'")]
    MissingAt,
    /// The input has more than one `@` separator.
    #[error("email address contains more than one '@'")]
    MultipleAt,
    /// The input contains whitespace, control characters, angle brackets or
    /// parentheses (display names, comments or other wrappers).
    #[error("invalid email address format")]
    InvalidFormat,
    /// The local part before `@` is empty.
    #[error("local part is empty")]
    EmptyLocal,
    /// The local part is longer than 64 bytes.
    #[error("local part is too long: {length} bytes (max 64)")]
    LocalTooLong {
        /// Actual length in bytes.
        length: usize,
    },
    /// The local part contains a disallowed character, a disallowed dot
    /// sequence, or an empty mailbox before `+`.
    #[error("local part is invalid")]
    InvalidLocal,
    /// The domain after `@` is empty.
    #[error("domain is empty")]
    EmptyDomain,
    /// The domain contains non-ASCII characters.
    #[error("domain must be ASCII")]
    NonAsciiDomain,
    /// The domain is longer than 253 bytes.
    #[error("domain is too long: {length} bytes (max 253)")]
    DomainTooLong {
        /// Actual length in bytes.
        length: usize,
    },
    /// The domain is not made of valid labels, or has fewer than two labels.
    #[error("domain is invalid: {0}")]
    InvalidDomain(String),
    /// The last domain label is not a valid TLD (2..=63 ASCII letters).
    #[error("top-level domain is invalid: {0}")]
    InvalidTld(String),
    /// The whole address is longer than 254 bytes.
    #[error("email address is too long: {length} bytes (max 254)")]
    AddressTooLong {
        /// Actual length in bytes.
        length: usize,
    },
}

/// A parsed and validated email address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailAddress {
    original: String,
    local: String,
    mailbox: String,
    tag: Option<String>,
    domain: String,
    sld: String,
    tld: String,
}

impl EmailAddress {
    /// Parse and strictly validate an email address.
    ///
    /// Outer whitespace is trimmed. The returned address keeps the local part
    /// case and lowercases the domain.
    pub fn parse(input: &str) -> Result<EmailAddress, EmailAddressError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(EmailAddressError::Empty);
        }
        if trimmed
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '(' | ')'))
        {
            return Err(EmailAddressError::InvalidFormat);
        }

        match trimmed.matches('@').count() {
            0 => return Err(EmailAddressError::MissingAt),
            1 => {}
            _ => return Err(EmailAddressError::MultipleAt),
        }
        let (local, raw_domain) = trimmed
            .split_once('@')
            .ok_or(EmailAddressError::MissingAt)?;
        if local.is_empty() {
            return Err(EmailAddressError::EmptyLocal);
        }
        if raw_domain.is_empty() {
            return Err(EmailAddressError::EmptyDomain);
        }

        validate_local(local)?;
        let domain = validate_domain(raw_domain)?;

        let total = local.len() + 1 + domain.len();
        if total > 254 {
            return Err(EmailAddressError::AddressTooLong { length: total });
        }

        let (mailbox, tag) = match local.split_once('+') {
            Some((mailbox, tag)) => (mailbox.to_owned(), Some(tag.to_owned())),
            None => (local.to_owned(), None),
        };

        let mut labels = domain.rsplit('.');
        // `validate_domain` guarantees at least two non-empty labels.
        let tld = labels.next().unwrap_or_default().to_owned();
        let sld = labels.next().unwrap_or_default().to_owned();

        let original = format!("{local}@{domain}");
        Ok(EmailAddress {
            original,
            local: local.to_owned(),
            mailbox,
            tag,
            domain,
            sld,
            tld,
        })
    }

    /// Trimmed input with the local part preserved and the domain lowercased.
    pub fn original(&self) -> &str {
        &self.original
    }

    /// The local part including its tag, with the original case preserved.
    pub fn local(&self) -> &str {
        &self.local
    }

    /// The local part before the first `+`.
    pub fn mailbox(&self) -> &str {
        &self.mailbox
    }

    /// The text after the first `+`, if present. Can be an empty string.
    pub fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    /// The lowercased domain.
    pub fn domain(&self) -> &str {
        &self.domain
    }

    /// The last label of the domain.
    pub fn tld(&self) -> &str {
        &self.tld
    }

    /// The label directly before the TLD.
    pub fn sld(&self) -> &str {
        &self.sld
    }

    /// Lowercase mailbox and domain with the tag removed. Gmail addresses also
    /// lose every dot in the mailbox.
    pub fn canonical(&self) -> String {
        let mailbox = self.mailbox.to_lowercase();
        let mailbox = if self.provider() == Provider::Gmail {
            mailbox.replace('.', "")
        } else {
            mailbox
        };
        format!("{mailbox}@{}", self.domain)
    }

    /// Redact the mailbox: first character of the mailbox, `***`, and the
    /// domain.
    pub fn redact(&self) -> String {
        let first = self.mailbox.chars().next().unwrap_or('*');
        format!("{first}***@{}", self.domain)
    }

    /// The provider inferred from the domain.
    pub fn provider(&self) -> Provider {
        provider_for(&self.domain)
    }
}

impl fmt::Display for EmailAddress {
    /// Prints `local@domain`: tag preserved, local case preserved, domain
    /// lowercased.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.local, self.domain)
    }
}

impl FromStr for EmailAddress {
    type Err = EmailAddressError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

fn validate_local(local: &str) -> Result<(), EmailAddressError> {
    if local.len() > 64 {
        return Err(EmailAddressError::LocalTooLong {
            length: local.len(),
        });
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err(EmailAddressError::InvalidLocal);
    }
    for c in local.chars() {
        if c == '.' {
            continue;
        }
        if c.is_ascii() {
            let allowed = c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    '!' | '#'
                        | '$'
                        | '%'
                        | '&'
                        | '\''
                        | '*'
                        | '+'
                        | '-'
                        | '/'
                        | '='
                        | '?'
                        | '^'
                        | '_'
                        | '`'
                        | '{'
                        | '|'
                        | '}'
                        | '~'
                );
            if !allowed {
                return Err(EmailAddressError::InvalidLocal);
            }
        } else if c.is_whitespace() || c.is_control() {
            return Err(EmailAddressError::InvalidLocal);
        }
    }
    let mailbox = local.split('+').next().unwrap_or_default();
    if mailbox.is_empty() {
        return Err(EmailAddressError::InvalidLocal);
    }
    Ok(())
}

fn validate_domain(raw: &str) -> Result<String, EmailAddressError> {
    if !raw.is_ascii() {
        return Err(EmailAddressError::NonAsciiDomain);
    }
    let domain = raw.to_ascii_lowercase();
    if domain.len() > 253 {
        return Err(EmailAddressError::DomainTooLong {
            length: domain.len(),
        });
    }
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return Err(EmailAddressError::InvalidDomain(
            "domain must have at least two labels".to_owned(),
        ));
    }
    for label in &labels {
        if label.is_empty() {
            return Err(EmailAddressError::InvalidDomain(
                "domain contains an empty label".to_owned(),
            ));
        }
        if label.len() > 63 {
            return Err(EmailAddressError::InvalidDomain(format!(
                "label '{label}' exceeds 63 characters"
            )));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(EmailAddressError::InvalidDomain(format!(
                "label '{label}' must not start or end with a hyphen"
            )));
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(EmailAddressError::InvalidDomain(format!(
                "label '{label}' contains invalid characters"
            )));
        }
    }
    let tld = labels[labels.len() - 1];
    if tld.len() < 2 || !tld.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(EmailAddressError::InvalidTld(tld.to_owned()));
    }
    Ok(domain)
}

fn provider_for(domain: &str) -> Provider {
    match domain {
        "gmail.com" | "googlemail.com" => Provider::Gmail,
        "outlook.com" | "hotmail.com" | "live.com" | "msn.com" => Provider::Outlook,
        "icloud.com" | "me.com" | "mac.com" => Provider::ICloud,
        "protonmail.com" | "proton.me" => Provider::Protonmail,
        "aol.com" => Provider::Aol,
        "hey.com" => Provider::Hey,
        "fastmail.com" | "fastmail.fm" => Provider::Fastmail,
        d if d.starts_with("yahoo.") => Provider::Yahoo,
        _ => Provider::Unknown,
    }
}
