//! Public Suffix List domain parsing for Rust, shaped like the Ruby
//! [`public_suffix`](https://github.com/weppos/publicsuffix-ruby) gem.
//!
//! It splits a host name into the parts the gem exposes — public suffix
//! (`tld`), registrable label (`sld`), leading labels (`trd` / `subdomain`)
//! and the registrable [`domain`](Domain::domain) — using the real
//! [Public Suffix List](https://publicsuffix.org) (ICANN and PRIVATE
//! sections), including wildcard rules such as `*.ck` and exception rules
//! such as `!www.ck`.
//!
//! The list is vendored in the crate
//! (`data/public_suffix_list.dat`, snapshot 2026-12-13) and parsed once on
//! first use, so parsing never touches the network.
//!
//! ```
//! use public_suffix::Domain;
//!
//! let domain = Domain::parse("www.example.co.uk").unwrap();
//! assert_eq!(domain.name(), "www.example.co.uk");
//! assert_eq!(domain.tld(), "co.uk");
//! assert_eq!(domain.sld(), "example");
//! assert_eq!(domain.trd(), "www");
//! assert_eq!(domain.subdomain(), "www");
//! assert_eq!(domain.domain(), Some("example.co.uk"));
//! assert!(!domain.is_public_suffix());
//!
//! // A host that is itself a public suffix has no registrable domain.
//! let suffix = Domain::parse("co.uk").unwrap();
//! assert_eq!(suffix.tld(), "co.uk");
//! assert_eq!(suffix.sld(), "");
//! assert_eq!(suffix.domain(), None);
//! assert!(suffix.is_public_suffix());
//! ```
//!
//! # Normalization and validation
//!
//! Input is trimmed, one trailing dot is stripped, ASCII is lowercased and
//! Unicode host names are converted to ASCII (punycode) with
//! [`idna`](https://docs.rs/idna) (UTS #46). Labels must be 1–63 bytes,
//! contain only `a-z`, `0-9` and `-`, and must not start or end with `-`.
//! The normalized name is at most 253 bytes. Everything stored is ASCII, so
//! all accessors return `&str` slices of the normalized name.
//!
//! # Differences from the Ruby gem
//!
//! - [`Domain::domain`] returns `Option<&str>` instead of raising an error
//!   when the host is itself a public suffix (`tld`), and [`Domain::parse`]
//!   accepts such hosts (for example `"com"` or `"co.uk"`).
//! - The list is a fixed snapshot compiled into the crate; there is no
//!   runtime list update API. See the README for the snapshot version.
//! - The ICANN and PRIVATE sections are both loaded into one rule set, as in
//!   the gem's default list.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashSet;
use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

/// The vendored Public Suffix List snapshot, parsed once on first use.
static RULES: LazyLock<RuleSet> =
    LazyLock::new(|| RuleSet::parse(include_str!("../data/public_suffix_list.dat")));

/// Errors returned when a host cannot be parsed as a domain name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PublicSuffixError {
    /// The input was empty (or only dots/whitespace).
    #[error("domain is empty")]
    Empty,
    /// A label was empty, started/ended with a hyphen, or was otherwise invalid.
    #[error("invalid domain label: {0:?}")]
    InvalidLabel(String),
    /// A label is longer than 63 bytes.
    #[error("domain label is longer than 63 bytes")]
    LabelTooLong,
    /// The normalized name is longer than 253 bytes.
    #[error("domain is longer than 253 bytes")]
    DomainTooLong,
    /// The input contains whitespace, control characters, or characters that
    /// are not valid in a host name.
    #[error("invalid character in domain")]
    InvalidCharacters,
    /// Internationalized domain name conversion failed.
    #[error("invalid internationalized domain name: {0}")]
    Idna(String),
}

/// The three rule shapes stored in the Public Suffix List.
#[derive(Debug, Default)]
struct RuleSet {
    /// Plain rules, e.g. `co.uk`, `com`, `blogspot.com`.
    exact: HashSet<String>,
    /// Wildcard rules with the leading `*.` removed, e.g. `ck` for `*.ck`.
    wildcard: HashSet<String>,
    /// Exception rules with the leading `!` removed, e.g. `www.ck`.
    exception: HashSet<String>,
}

impl RuleSet {
    /// Parse the full list text. Comments (`// ...`) and blank lines are
    /// skipped; both ICANN and PRIVATE sections are loaded.
    fn parse(list: &str) -> RuleSet {
        let mut rules = RuleSet::default();
        for raw in list.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            let Some(token) = line.split_whitespace().next() else {
                continue;
            };
            if let Some(rest) = token.strip_prefix('!') {
                if let Some(rule) = normalize_rule(rest) {
                    rules.exception.insert(rule);
                }
            } else if let Some(rest) = token.strip_prefix("*.") {
                if let Some(rule) = normalize_rule(rest) {
                    rules.wildcard.insert(rule);
                }
            } else if let Some(rule) = normalize_rule(token) {
                rules.exact.insert(rule);
            }
        }
        rules
    }
}

/// Convert one rule label sequence to the same normalized ASCII form used for
/// host names. Unicode rules in the list (for example `公司.cn`) go through
/// the same IDNA mapping as hosts, so both sides compare consistently.
fn normalize_rule(rule: &str) -> Option<String> {
    let lowered = rule.to_ascii_lowercase();
    let ascii = if lowered.is_ascii() {
        lowered
    } else {
        idna::domain_to_ascii(&lowered).ok()?
    };
    let trimmed = ascii.trim_end_matches('.');
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_ascii_lowercase())
    }
}

/// Byte offset of each dot-separated label in an ASCII host name.
fn label_starts(name: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, byte) in name.bytes().enumerate() {
        if byte == b'.' {
            starts.push(i + 1);
        }
    }
    starts
}

/// A parsed host name with its public-suffix split resolved.
///
/// Every accessor returns a slice of the normalized (lowercase ASCII/punycode)
/// host name, so `name == [trd "."] sld "." tld` whenever both `trd` and `sld`
/// are non-empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Domain {
    /// Normalized host: lowercase ASCII/punycode, no trailing dot.
    name: String,
    /// Byte offset where the public suffix starts inside `name`.
    tld_start: usize,
    /// Byte offset where the registrable label starts, or `None` when the
    /// host is itself a public suffix.
    sld_start: Option<usize>,
}

impl Domain {
    /// Parse and normalize a host name, resolving its public suffix.
    ///
    /// ```
    /// use public_suffix::Domain;
    ///
    /// let d = Domain::parse("WWW.Example.COM.").unwrap();
    /// assert_eq!(d.name(), "www.example.com");
    /// assert_eq!(d.tld(), "com");
    /// assert_eq!(d.domain(), Some("example.com"));
    ///
    /// assert!(Domain::parse("a..b").is_err());
    /// assert!(Domain::parse("").is_err());
    /// ```
    pub fn parse(input: &str) -> Result<Domain, PublicSuffixError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(PublicSuffixError::Empty);
        }
        if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(PublicSuffixError::InvalidCharacters);
        }
        let without_dot = trimmed.strip_suffix('.').unwrap_or(trimmed);
        if without_dot.is_empty() {
            return Err(PublicSuffixError::Empty);
        }

        let ascii = if without_dot.is_ascii() {
            without_dot.to_ascii_lowercase()
        } else {
            idna::domain_to_ascii(without_dot)
                .map_err(|err| PublicSuffixError::Idna(err.to_string()))?
        };
        let name = ascii.to_ascii_lowercase();
        validate_host(&name)?;
        let (tld_start, sld_start) = resolve(&name, &RULES);
        Ok(Domain {
            name,
            tld_start,
            sld_start,
        })
    }

    /// The normalized host name: lowercase ASCII/punycode, no trailing dot.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The public suffix, e.g. `"com"`, `"co.uk"`, `"github.io"`, `"www.ck"`.
    pub fn tld(&self) -> &str {
        &self.name[self.tld_start..]
    }

    /// The registrable label right before the public suffix (`"example"` in
    /// `www.example.co.uk`), or `""` when the host is itself a public suffix.
    pub fn sld(&self) -> &str {
        match self.sld_start {
            Some(start) => &self.name[start..self.tld_start - 1],
            None => "",
        }
    }

    /// All labels before `sld.tld` joined by `.`, or `""` when there are none
    /// (including when the host is itself a public suffix).
    pub fn trd(&self) -> &str {
        match self.sld_start {
            Some(start) if start > 0 => &self.name[..start - 1],
            Some(_) => "",
            None if self.tld_start > 0 => &self.name[..self.tld_start - 1],
            None => "",
        }
    }

    /// The registrable domain (`sld.tld`, e.g. `"example.co.uk"`), or `None`
    /// when the host is itself a public suffix.
    pub fn domain(&self) -> Option<&str> {
        self.sld_start.map(|start| &self.name[start..])
    }

    /// Alias of [`Domain::trd`], kept for parity with the Ruby gem.
    pub fn subdomain(&self) -> &str {
        self.trd()
    }

    /// True when the host is itself a public suffix (no registrable domain).
    pub fn is_public_suffix(&self) -> bool {
        self.sld_start.is_none()
    }
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl FromStr for Domain {
    type Err = PublicSuffixError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Domain::parse(input)
    }
}

/// Return the public suffix of `host` as an owned `String`.
///
/// ```
/// use public_suffix::public_suffix_of;
///
/// assert_eq!(public_suffix_of("www.example.co.uk").unwrap(), "co.uk");
/// assert_eq!(public_suffix_of("a.b.unknown").unwrap(), "unknown");
/// assert!(public_suffix_of("a..b").is_err());
/// ```
pub fn public_suffix_of(host: &str) -> Result<String, PublicSuffixError> {
    Domain::parse(host).map(|domain| domain.tld().to_string())
}

/// Validate the normalized ASCII host name (non-empty labels of at most 63
/// bytes, `[a-z0-9-]` only, no leading/trailing hyphen, total at most 253).
fn validate_host(name: &str) -> Result<(), PublicSuffixError> {
    if name.is_empty() {
        return Err(PublicSuffixError::Empty);
    }
    if name.len() > 253 {
        return Err(PublicSuffixError::DomainTooLong);
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Err(PublicSuffixError::InvalidLabel(String::new()));
    }
    for label in name.split('.') {
        if label.is_empty() {
            return Err(PublicSuffixError::InvalidLabel(String::new()));
        }
        if label.len() > 63 {
            return Err(PublicSuffixError::LabelTooLong);
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(PublicSuffixError::InvalidLabel(label.to_string()));
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(PublicSuffixError::InvalidCharacters);
        }
    }
    Ok(())
}

/// Apply the Public Suffix List algorithm to a validated, normalized ASCII
/// host and return `(tld_start, sld_start)` byte offsets.
///
/// Prevailing rule: a matching exception rule wins; otherwise the matching
/// rule with the most labels; otherwise the implicit `*` rule (the last
/// label). A host that equals the public suffix has no `sld`.
fn resolve(name: &str, rules: &RuleSet) -> (usize, Option<usize>) {
    let starts = label_starts(name);
    let count = starts.len();

    // 1. Exception rules win. The first match is the most specific (smallest
    //    label index = longest rule). Removing the rule's leftmost label
    //    leaves the public suffix starting one label further right.
    let mut exception_tld_index: Option<usize> = None;
    for (k, &start) in starts.iter().enumerate() {
        let suffix = &name[start..];
        if rules.exception.contains(suffix) {
            if count - k >= 2 {
                exception_tld_index = Some(k + 1);
            }
            break;
        }
    }

    let tld_index = if let Some(index) = exception_tld_index {
        index
    } else {
        // 2. Exact and wildcard rules: keep the rule with the most labels.
        //    No match falls back to the implicit `*` rule: the last label.
        let mut best_rule_labels = 0usize;
        let mut best_tld_index = count - 1;
        for (k, &start) in starts.iter().enumerate() {
            let suffix = &name[start..];
            let label_count = count - k;
            if rules.exact.contains(suffix) && label_count > best_rule_labels {
                best_rule_labels = label_count;
                best_tld_index = k;
            }
            // A wildcard rule `*.<suffix>` needs at least one label to the
            // left of `suffix`; its match consumes that label too.
            if k >= 1 && rules.wildcard.contains(suffix) && label_count + 1 > best_rule_labels {
                best_rule_labels = label_count + 1;
                best_tld_index = k - 1;
            }
        }
        best_tld_index
    };

    let tld_start = starts[tld_index];
    let sld_start = if tld_index > 0 {
        Some(starts[tld_index - 1])
    } else {
        None
    };
    (tld_start, sld_start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_are_loaded_from_both_sections() {
        assert!(RULES.exact.contains("com"));
        assert!(RULES.exact.contains("co.uk"));
        assert!(RULES.exact.contains("blogspot.com")); // PRIVATE section
        assert!(RULES.wildcard.contains("ck"));
        assert!(RULES.exception.contains("www.ck"));
        assert!(RULES.exact.contains("xn--55qx5d.cn")); // 公司.cn
    }

    #[test]
    fn unicode_rules_normalize_to_punycode() {
        let rule = normalize_rule("公司.cn").unwrap();
        assert_eq!(rule, "xn--55qx5d.cn");
        assert_eq!(idna::domain_to_ascii("公司.cn").unwrap(), "xn--55qx5d.cn");
    }
}
