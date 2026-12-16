#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Semantic Versioning 2.0.0 parsing, display and precedence comparison shaped
//! like Python's [`semver`](https://github.com/python-semver/python-semver)
//! package.
//!
//! [`Version`] stores the major, minor and patch numbers, prerelease
//! identifiers and build metadata. Parsing is strict SemVer 2.0.0: three
//! numeric core parts, optional `-prerelease` and optional `+build` metadata.
//! Ordering and equality follow SemVer precedence, so build metadata is
//! carried but ignored when versions are compared. Use
//! [`Version::exact_eq`] when build metadata must also match.
//!
//! ```
//! use semver_lite::Version;
//!
//! let alpha: Version = "1.2.3-alpha.1+build.5".parse().unwrap();
//! let release: Version = "1.2.3".parse().unwrap();
//! assert!(alpha < release);
//! assert_eq!(alpha.to_string(), "1.2.3-alpha.1+build.5");
//! assert_eq!(release.bump_minor().to_string(), "1.3.0");
//! ```
//!
//! # Limits
//!
//! - SemVer 2.0.0 only. Python-semver's optional leading `v`, `VersionInfo`
//!   tuples, wildcard matching and `match`/`compare` helper functions are not
//!   ported.
//! - Numeric core parts and numeric prerelease identifiers must fit in `u64`;
//!   larger values are rejected.
//! - Build metadata is stored as raw identifier strings and is ignored by
//!   `PartialEq`, `Eq` and `Ord`. Use [`Version::exact_eq`] or compare
//!   [`Version::build`] directly when metadata matters.
//! - Whitespace around the version is rejected rather than trimmed.
//! - `bump_*` methods saturate at `u64::MAX` instead of overflowing or
//!   returning an error.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// A SemVer 2.0.0 prerelease identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identifier {
    /// An identifier made only of digits. Leading zeros are rejected at parse
    /// time except for the single digit `0`.
    Numeric(u64),
    /// An identifier with at least one ASCII letter or hyphen.
    Alpha(String),
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numeric(value) => write!(f, "{value}"),
            Self::Alpha(value) => f.write_str(value),
        }
    }
}

/// A parsed Semantic Versioning 2.0.0 version.
#[derive(Debug, Clone)]
pub struct Version {
    /// Major version number.
    pub major: u64,
    /// Minor version number.
    pub minor: u64,
    /// Patch version number.
    pub patch: u64,
    /// Dot-separated prerelease identifiers, in order.
    pub pre: Vec<Identifier>,
    /// Dot-separated build metadata identifiers, in order.
    pub build: Vec<String>,
}

/// Errors returned when parsing a version string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemverError {
    /// The input was empty or whitespace-only.
    Empty,
    /// The input has surrounding whitespace.
    Whitespace,
    /// The core version has fewer or more than three numeric parts.
    CoreParts,
    /// A core part is empty or is not ASCII digits.
    InvalidNumber(String),
    /// A numeric part or prerelease number has a leading zero.
    LeadingZero(String),
    /// A core number or prerelease number does not fit in `u64`.
    NumericOverflow(String),
    /// The prerelease or build suffix was present but empty.
    EmptySuffix,
    /// An empty dot-separated identifier was found.
    EmptyIdentifier,
    /// An identifier contains a character outside `[0-9A-Za-z-]`.
    InvalidIdentifier(String),
}

impl fmt::Display for SemverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "version must not be empty"),
            Self::Whitespace => write!(f, "version must not have surrounding whitespace"),
            Self::CoreParts => write!(f, "version must have exactly three numeric parts"),
            Self::InvalidNumber(part) => write!(f, "invalid numeric part `{part}`"),
            Self::LeadingZero(part) => write!(f, "numeric part `{part}` has a leading zero"),
            Self::NumericOverflow(part) => write!(f, "numeric part `{part}` overflows u64"),
            Self::EmptySuffix => write!(f, "prerelease and build suffixes must not be empty"),
            Self::EmptyIdentifier => write!(f, "dot-separated identifiers must not be empty"),
            Self::InvalidIdentifier(part) => write!(f, "invalid identifier `{part}`"),
        }
    }
}

impl std::error::Error for SemverError {}

impl Version {
    /// Build a version with no prerelease or build metadata.
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: Vec::new(),
            build: Vec::new(),
        }
    }

    /// Parse a strict SemVer 2.0.0 string.
    ///
    /// ```
    /// use semver_lite::{Identifier, Version};
    ///
    /// let version = Version::parse("2.4.1-rc.2+linux").unwrap();
    /// assert_eq!(version.major, 2);
    /// assert_eq!(version.pre, vec![Identifier::Alpha("rc".into()), Identifier::Numeric(2)]);
    /// assert_eq!(version.build, vec!["linux"]);
    /// assert!(Version::parse("v2.4.1").is_err());
    /// ```
    pub fn parse(input: &str) -> Result<Self, SemverError> {
        if input.is_empty() {
            return Err(SemverError::Empty);
        }
        if input.trim() != input {
            return Err(SemverError::Whitespace);
        }

        let (without_build, build) = match input.split_once('+') {
            Some((left, right)) => (left, parse_build(right)?),
            None => (input, Vec::new()),
        };
        let (core, pre) = match without_build.split_once('-') {
            Some((left, right)) => (left, parse_prerelease(right)?),
            None => (without_build, Vec::new()),
        };
        let mut parts = core.split('.');
        let major_part = parts.next().ok_or(SemverError::CoreParts)?;
        let minor_part = parts.next().ok_or(SemverError::CoreParts)?;
        let patch_part = parts.next().ok_or(SemverError::CoreParts)?;
        if parts.next().is_some() {
            return Err(SemverError::CoreParts);
        }
        let major = parse_core_number(major_part)?;
        let minor = parse_core_number(minor_part)?;
        let patch = parse_core_number(patch_part)?;
        Ok(Self {
            major,
            minor,
            patch,
            pre,
            build,
        })
    }

    /// True when the version has at least one prerelease identifier.
    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }

    /// Compare two versions by SemVer precedence, ignoring build metadata.
    pub fn precedence_cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch))
            .then_with(|| cmp_prerelease(&self.pre, &other.pre))
    }

    /// True when major, minor, patch, prerelease identifiers and build
    /// metadata all match exactly.
    pub fn exact_eq(&self, other: &Self) -> bool {
        self.major == other.major
            && self.minor == other.minor
            && self.patch == other.patch
            && self.pre == other.pre
            && self.build == other.build
    }

    /// Return the next major version, resetting minor, patch and suffixes.
    pub fn bump_major(&self) -> Self {
        Self::new(self.major.saturating_add(1), 0, 0)
    }

    /// Return the next minor version, resetting patch and suffixes.
    pub fn bump_minor(&self) -> Self {
        Self::new(self.major, self.minor.saturating_add(1), 0)
    }

    /// Return the next patch version, resetting suffixes.
    pub fn bump_patch(&self) -> Self {
        Self::new(self.major, self.minor, self.patch.saturating_add(1))
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.precedence_cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.precedence_cmp(other)
    }
}

impl FromStr for Version {
    type Err = SemverError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            f.write_str("-")?;
            for (index, identifier) in self.pre.iter().enumerate() {
                if index > 0 {
                    f.write_str(".")?;
                }
                write!(f, "{identifier}")?;
            }
        }
        if !self.build.is_empty() {
            f.write_str("+")?;
            for (index, identifier) in self.build.iter().enumerate() {
                if index > 0 {
                    f.write_str(".")?;
                }
                f.write_str(identifier)?;
            }
        }
        Ok(())
    }
}

fn parse_core_number(part: &str) -> Result<u64, SemverError> {
    if part.is_empty() {
        return Err(SemverError::InvalidNumber(part.to_string()));
    }
    let mut value = Some(0u64);
    for byte in part.bytes() {
        if !byte.is_ascii_digit() {
            return Err(SemverError::InvalidNumber(part.to_string()));
        }
        let digit = u64::from(byte - b'0');
        if let Some(current) = value {
            value = current
                .checked_mul(10)
                .and_then(|current| current.checked_add(digit));
        }
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(SemverError::LeadingZero(part.to_string()));
    }
    value.ok_or_else(|| SemverError::NumericOverflow(part.to_string()))
}

fn validate_identifier(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn parse_prerelease(raw: &str) -> Result<Vec<Identifier>, SemverError> {
    if raw.is_empty() {
        return Err(SemverError::EmptySuffix);
    }
    let capacity = 1 + raw.bytes().filter(|&byte| byte == b'.').count();
    let mut identifiers = Vec::with_capacity(capacity);
    for part in raw.split('.') {
        if part.is_empty() {
            return Err(SemverError::EmptyIdentifier);
        }
        let mut all_digits = true;
        let mut value = Some(0u64);
        for byte in part.bytes() {
            if !(byte.is_ascii_alphanumeric() || byte == b'-') {
                return Err(SemverError::InvalidIdentifier(part.to_string()));
            }
            if byte.is_ascii_digit() {
                if all_digits {
                    let digit = u64::from(byte - b'0');
                    if let Some(current) = value {
                        value = current
                            .checked_mul(10)
                            .and_then(|current| current.checked_add(digit));
                    }
                }
            } else {
                all_digits = false;
            }
        }
        if all_digits {
            if part.len() > 1 && part.starts_with('0') {
                return Err(SemverError::LeadingZero(part.to_string()));
            }
            let Some(value) = value else {
                return Err(SemverError::NumericOverflow(part.to_string()));
            };
            identifiers.push(Identifier::Numeric(value));
        } else {
            identifiers.push(Identifier::Alpha(part.to_string()));
        }
    }
    Ok(identifiers)
}

fn parse_build(raw: &str) -> Result<Vec<String>, SemverError> {
    if raw.is_empty() {
        return Err(SemverError::EmptySuffix);
    }
    let capacity = 1 + raw.bytes().filter(|&byte| byte == b'.').count();
    let mut identifiers = Vec::with_capacity(capacity);
    for part in raw.split('.') {
        if part.is_empty() {
            return Err(SemverError::EmptyIdentifier);
        }
        if !validate_identifier(part) {
            return Err(SemverError::InvalidIdentifier(part.to_string()));
        }
        identifiers.push(part.to_string());
    }
    Ok(identifiers)
}

fn cmp_prerelease(left: &[Identifier], right: &[Identifier]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (a, b) in left.iter().zip(right.iter()) {
                let ordering = match (a, b) {
                    (Identifier::Numeric(x), Identifier::Numeric(y)) => x.cmp(y),
                    (Identifier::Numeric(_), Identifier::Alpha(_)) => Ordering::Less,
                    (Identifier::Alpha(_), Identifier::Numeric(_)) => Ordering::Greater,
                    (Identifier::Alpha(x), Identifier::Alpha(y)) => x.cmp(y),
                };
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            left.len().cmp(&right.len())
        }
    }
}
