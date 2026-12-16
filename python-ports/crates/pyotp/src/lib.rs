#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! # pyotp
//!
//! Rust port of [PyOTP](https://pypi.org/project/pyotp/): HOTP (RFC 4226) and
//! TOTP (RFC 6238) one-time passwords, `otpauth://` provisioning URIs and
//! random base32 secrets.
//!
//! ```
//! use pyotp::{Algorithm, Hotp, Totp};
//!
//! // RFC 6238 test secret: ASCII "12345678901234567890".
//! let totp = Totp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
//! assert_eq!(totp.at(59), "287082");
//! assert!(totp.verify("287082", 59));
//!
//! let totp8 = Totp::builder("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
//!     .digits(8)
//!     .build()
//!     .unwrap();
//! assert_eq!(totp8.at(59), "94287082");
//! assert_eq!(
//!     totp8.provisioning_uri("alice@example.com", Some("Acme")),
//!     "otpauth://totp/Acme%3Aalice%40example.com?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Acme&digits=8"
//! );
//!
//! let hotp = Hotp::builder("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
//!     .digits(6)
//!     .algorithm(Algorithm::Sha1)
//!     .build()
//!     .unwrap();
//! assert_eq!(hotp.at(0), "755224");
//! ```
//!
//! ## What is covered
//!
//! - Base32 secret normalization (whitespace and `=` padding removed,
//!   uppercased) and RFC 4648 decoding.
//! - HMAC-SHA1, HMAC-SHA256 and HMAC-SHA512 dynamic truncation for 6 to 10
//!   digits.
//! - `Totp` with configurable digits, time step (`interval`) and algorithm.
//! - `Hotp` with configurable digits and algorithm.
//! - Provisioning URIs with percent-encoded labels and pinned parameter order.
//! - Cryptographically random base32 secrets via `getrandom`.
//!
//! ## Limits and differences from PyOTP
//!
//! - Time is always supplied by the caller (`unix_seconds`); there is no
//!   `now()` helper and `verify` checks one exact time step (no drift window).
//!   Callers implement drift windows by checking neighbouring time steps.
//! - `Totp::verify` and `Hotp::verify` trim surrounding whitespace and require
//!   exactly `digits` ASCII digits; they use a constant-time comparison.
//! - Base32 decoding accepts secrets whose length leaves 1 to 4 trailing bits
//!   (those bits are ignored), and rejects truncated groups (length modulo 8
//!   of 1, 3 or 6) and any character outside `A-Z2-7`. A secret that decodes
//!   to zero bytes is rejected.
//! - Provisioning URIs always use the `totp` type (PyOTP's `TOTP`); HOTP has
//!   no provisioning helper here.
//! - `random_base32(length)` returns `length` characters from `A-Z2-7` for
//!   `1 <= length <= 1024`. A one-character secret decodes to zero bytes and
//!   cannot be used to build a `Totp` or `Hotp`.

use std::fmt::Write as _;

use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use thiserror::Error;

/// Base32 alphabet from RFC 4648 (`A-Z`, `2-7`).
const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
/// Smallest supported code length.
const MIN_DIGITS: u32 = 6;
/// Largest supported code length.
const MAX_DIGITS: u32 = 10;
/// Largest length accepted by [`random_base32`].
const MAX_RANDOM_LENGTH: usize = 1024;
/// Default code length.
const DEFAULT_DIGITS: u32 = 6;
/// Default TOTP time step in seconds.
const DEFAULT_INTERVAL: u64 = 30;

/// Hash algorithm used by HMAC to compute a one-time password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    /// HMAC-SHA-1. This is the RFC 4226 / RFC 6238 default.
    Sha1,
    /// HMAC-SHA-256.
    Sha256,
    /// HMAC-SHA-512.
    Sha512,
}

impl Algorithm {
    /// Returns the standard name used in `otpauth://` URIs (`SHA1`, `SHA256`
    /// or `SHA512`).
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Sha1 => "SHA1",
            Algorithm::Sha256 => "SHA256",
            Algorithm::Sha512 => "SHA512",
        }
    }
}

/// Errors returned by this crate.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PyotpError {
    /// The secret is not valid unpadded base32, is empty, or decodes to zero
    /// bytes.
    #[error("invalid base32 secret: {0}")]
    InvalidBase32(String),
    /// The code length is outside `6..=10`.
    #[error("invalid number of digits: {0} (must be 6 to 10)")]
    InvalidDigits(u32),
    /// The time step is zero.
    #[error("invalid time period: {0} (must be at least 1 second)")]
    InvalidPeriod(u64),
    /// The length passed to [`random_base32`] is zero or greater than 1024.
    #[error("invalid length for random_base32 (must be 1 to 1024)")]
    InvalidLength,
    /// The operating system random number generator failed.
    #[error("random number generator failed: {0}")]
    Random(String),
}

/// Normalizes a base32 secret and decodes it to key bytes.
///
/// Trims surrounding whitespace, removes all ASCII whitespace and `=`
/// characters, uppercases ASCII letters, rejects characters outside `A-Z2-7`,
/// rejects truncated trailing groups and rejects an empty result.
fn normalize_and_decode_base32(secret: &str) -> Result<(String, Vec<u8>), PyotpError> {
    let normalized: String = secret
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if normalized.is_empty() {
        return Err(PyotpError::InvalidBase32(
            "secret is empty after normalization".to_string(),
        ));
    }

    let mut bytes = Vec::with_capacity(normalized.len() * 5 / 8);
    let mut accumulator: u32 = 0;
    let mut bits: u32 = 0;
    for c in normalized.chars() {
        let value = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            '2'..='7' => c as u32 - '2' as u32 + 26,
            other => {
                return Err(PyotpError::InvalidBase32(format!(
                    "invalid character '{other}'"
                )))
            }
        };
        accumulator = (accumulator << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push(((accumulator >> bits) & 0xff) as u8);
            accumulator &= (1u32 << bits) - 1;
        }
    }
    // A leftover of 5 bits or more means a partial group was cut short
    // (input length modulo 8 is 1, 3 or 6).
    if bits >= 5 {
        return Err(PyotpError::InvalidBase32(
            "truncated base32 group".to_string(),
        ));
    }
    if bytes.is_empty() {
        return Err(PyotpError::InvalidBase32(
            "secret decodes to zero bytes".to_string(),
        ));
    }
    Ok((normalized, bytes))
}

/// Computes HMAC over `message` with `key` for the selected algorithm.
fn hmac_bytes(algorithm: Algorithm, key: &[u8], message: &[u8]) -> Vec<u8> {
    // HMAC accepts keys of every length, so `new_from_slice` cannot fail.
    match algorithm {
        Algorithm::Sha1 => {
            let mut mac =
                Hmac::<Sha1>::new_from_slice(key).expect("HMAC-SHA1 accepts keys of any length");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
        Algorithm::Sha256 => {
            let mut mac = Hmac::<Sha256>::new_from_slice(key)
                .expect("HMAC-SHA256 accepts keys of any length");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
        Algorithm::Sha512 => {
            let mut mac = Hmac::<Sha512>::new_from_slice(key)
                .expect("HMAC-SHA512 accepts keys of any length");
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }
    }
}

/// Computes an HOTP value for `counter` by RFC 4226 dynamic truncation.
///
/// `digits` must already be validated to `6..=10`.
fn hotp_code(key: &[u8], counter: u64, digits: u32, algorithm: Algorithm) -> String {
    let hash = hmac_bytes(algorithm, key, &counter.to_be_bytes());
    let offset = (hash[hash.len() - 1] & 0x0f) as usize;
    let binary = ((u64::from(hash[offset]) & 0x7f) << 24)
        | (u64::from(hash[offset + 1]) << 16)
        | (u64::from(hash[offset + 2]) << 8)
        | u64::from(hash[offset + 3]);
    let modulus = 10u64.pow(digits);
    let code = binary % modulus;
    format!("{:0width$}", code, width = digits as usize)
}

/// Validates the requested code length.
fn validate_digits(digits: u32) -> Result<(), PyotpError> {
    if (MIN_DIGITS..=MAX_DIGITS).contains(&digits) {
        Ok(())
    } else {
        Err(PyotpError::InvalidDigits(digits))
    }
}

/// Compares two byte strings without short-circuiting on content.
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        difference |= a ^ b;
    }
    difference == 0
}

/// Checks the shape of a user-supplied code and compares it in constant time.
fn verify_code(expected: &str, candidate: &str) -> bool {
    let candidate = candidate.trim();
    if candidate.len() != expected.len() || !candidate.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    constant_time_eq(candidate.as_bytes(), expected.as_bytes())
}

/// Percent-encodes everything outside the RFC 3986 unreserved set
/// (`A-Za-z0-9-_.~`) using uppercase hex escapes of the UTF-8 bytes.
fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for &byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Builder for [`Totp`], created by [`Totp::builder`].
///
/// Defaults: 6 digits, 30 second time step, SHA-1.
#[derive(Debug, Clone)]
pub struct TotpBuilder {
    secret: String,
    digits: u32,
    interval: u64,
    algorithm: Algorithm,
}

impl TotpBuilder {
    /// Sets the number of digits in the generated code. Must be `6..=10`.
    pub fn digits(mut self, digits: u32) -> Self {
        self.digits = digits;
        self
    }

    /// Sets the time step in seconds. Must be at least 1.
    pub fn interval(mut self, interval: u64) -> Self {
        self.interval = interval;
        self
    }

    /// Sets the HMAC algorithm.
    pub fn algorithm(mut self, algorithm: Algorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    /// Validates the settings and builds the [`Totp`].
    ///
    /// Validation order: digits, interval, then the base32 secret.
    pub fn build(self) -> Result<Totp, PyotpError> {
        validate_digits(self.digits)?;
        if self.interval == 0 {
            return Err(PyotpError::InvalidPeriod(self.interval));
        }
        let (secret, key) = normalize_and_decode_base32(&self.secret)?;
        Ok(Totp {
            secret,
            key,
            digits: self.digits,
            interval: self.interval,
            algorithm: self.algorithm,
        })
    }
}

/// Time-based one-time password generator (RFC 6238), shaped like PyOTP's
/// `TOTP`.
///
/// ```
/// use pyotp::Totp;
///
/// let totp = Totp::new("JBSWY3DPEE").unwrap();
/// assert_eq!(totp.digits(), 6);
/// assert_eq!(totp.interval(), 30);
/// assert_eq!(totp.secret(), "JBSWY3DPEE");
/// assert_eq!(totp.at(0), "914136");
/// assert!(totp.verify("914136", 0));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totp {
    secret: String,
    key: Vec<u8>,
    digits: u32,
    interval: u64,
    algorithm: Algorithm,
}

impl Totp {
    /// Creates a TOTP generator with the defaults: 6 digits, 30 second time
    /// step and HMAC-SHA-1.
    pub fn new(secret_base32: &str) -> Result<Totp, PyotpError> {
        Self::builder(secret_base32).build()
    }

    /// Starts a builder for a TOTP generator with a custom code length, time
    /// step or algorithm.
    pub fn builder(secret_base32: &str) -> TotpBuilder {
        TotpBuilder {
            secret: secret_base32.to_string(),
            digits: DEFAULT_DIGITS,
            interval: DEFAULT_INTERVAL,
            algorithm: Algorithm::Sha1,
        }
    }

    /// Number of digits in each code.
    pub fn digits(&self) -> u32 {
        self.digits
    }

    /// Time step in seconds.
    pub fn interval(&self) -> u64 {
        self.interval
    }

    /// HMAC algorithm used for the codes.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Normalized base32 secret: uppercase, without whitespace or padding.
    pub fn secret(&self) -> &str {
        &self.secret
    }

    /// Returns the code for the time step that contains `unix_seconds`.
    pub fn at(&self, unix_seconds: u64) -> String {
        let counter = unix_seconds / self.interval;
        hotp_code(&self.key, counter, self.digits, self.algorithm)
    }

    /// Checks `code` against the time step that contains `unix_seconds`.
    ///
    /// Surrounding whitespace is trimmed; the code must consist of exactly
    /// `digits` ASCII digits. The comparison is constant time. There is no
    /// drift window: call [`Totp::at`] for neighbouring steps to allow drift.
    pub fn verify(&self, code: &str, unix_seconds: u64) -> bool {
        verify_code(&self.at(unix_seconds), code)
    }

    /// Builds the `otpauth://totp/...` provisioning URI for this generator.
    ///
    /// The label is `"{issuer}:{name}"` when `issuer` is `Some` and non-empty,
    /// otherwise `name`. Label and issuer are percent-encoded with the
    /// unreserved set `A-Za-z0-9-_.~`. Query parameters appear in this order:
    /// `secret`, `issuer` (when given and non-empty), `algorithm` (omitted for
    /// SHA-1), `digits` (omitted for 6) and `period` (omitted for 30).
    ///
    /// ```
    /// use pyotp::Totp;
    ///
    /// let totp = Totp::new("JBSWY3DPEE").unwrap();
    /// assert_eq!(
    ///     totp.provisioning_uri("alice@example.com", None),
    ///     "otpauth://totp/alice%40example.com?secret=JBSWY3DPEE"
    /// );
    /// ```
    pub fn provisioning_uri(&self, name: &str, issuer: Option<&str>) -> String {
        let issuer = issuer.filter(|value| !value.is_empty());
        let label = match issuer {
            Some(issuer) => format!("{issuer}:{name}"),
            None => name.to_string(),
        };
        let mut uri = format!(
            "otpauth://totp/{}?secret={}",
            percent_encode(&label),
            self.secret
        );
        if let Some(issuer) = issuer {
            uri.push_str("&issuer=");
            uri.push_str(&percent_encode(issuer));
        }
        if self.algorithm != Algorithm::Sha1 {
            uri.push_str("&algorithm=");
            uri.push_str(self.algorithm.name());
        }
        if self.digits != DEFAULT_DIGITS {
            let _ = write!(uri, "&digits={}", self.digits);
        }
        if self.interval != DEFAULT_INTERVAL {
            let _ = write!(uri, "&period={}", self.interval);
        }
        uri
    }
}

/// Builder for [`Hotp`], created by [`Hotp::builder`].
///
/// Defaults: 6 digits, SHA-1.
#[derive(Debug, Clone)]
pub struct HotpBuilder {
    secret: String,
    digits: u32,
    algorithm: Algorithm,
}

impl HotpBuilder {
    /// Sets the number of digits in the generated code. Must be `6..=10`.
    pub fn digits(mut self, digits: u32) -> Self {
        self.digits = digits;
        self
    }

    /// Sets the HMAC algorithm.
    pub fn algorithm(mut self, algorithm: Algorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    /// Validates the settings and builds the [`Hotp`].
    ///
    /// Validation order: digits, then the base32 secret.
    pub fn build(self) -> Result<Hotp, PyotpError> {
        validate_digits(self.digits)?;
        let (secret, key) = normalize_and_decode_base32(&self.secret)?;
        Ok(Hotp {
            secret,
            key,
            digits: self.digits,
            algorithm: self.algorithm,
        })
    }
}

/// Counter-based one-time password generator (RFC 4226), shaped like PyOTP's
/// `HOTP`.
///
/// ```
/// use pyotp::Hotp;
///
/// let hotp = Hotp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
/// assert_eq!(hotp.at(0), "755224");
/// assert!(hotp.verify("287082", 1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotp {
    secret: String,
    key: Vec<u8>,
    digits: u32,
    algorithm: Algorithm,
}

impl Hotp {
    /// Creates an HOTP generator with the defaults: 6 digits and HMAC-SHA-1.
    pub fn new(secret_base32: &str) -> Result<Hotp, PyotpError> {
        Self::builder(secret_base32).build()
    }

    /// Starts a builder for an HOTP generator with a custom code length or
    /// algorithm.
    pub fn builder(secret_base32: &str) -> HotpBuilder {
        HotpBuilder {
            secret: secret_base32.to_string(),
            digits: DEFAULT_DIGITS,
            algorithm: Algorithm::Sha1,
        }
    }

    /// Number of digits in each code.
    pub fn digits(&self) -> u32 {
        self.digits
    }

    /// HMAC algorithm used for the codes.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Normalized base32 secret: uppercase, without whitespace or padding.
    pub fn secret(&self) -> &str {
        &self.secret
    }

    /// Returns the code for `counter`.
    pub fn at(&self, counter: u64) -> String {
        hotp_code(&self.key, counter, self.digits, self.algorithm)
    }

    /// Checks `code` against `counter`.
    ///
    /// Surrounding whitespace is trimmed; the code must consist of exactly
    /// `digits` ASCII digits. The comparison is constant time.
    pub fn verify(&self, code: &str, counter: u64) -> bool {
        verify_code(&self.at(counter), code)
    }
}

/// Generates a random base32 secret of `length` characters from `A-Z2-7`.
///
/// `length` must be `1..=1024`; otherwise [`PyotpError::InvalidLength`] is
/// returned. Bytes come from the operating system through `getrandom`.
///
/// Note: a one-character secret decodes to zero bytes, and lengths with
/// `length % 8` of 1, 3 or 6 leave a truncated trailing base32 group. Use
/// lengths that decode cleanly (for example 16 or 32 characters) for secrets
/// passed to [`Totp`] or [`Hotp`].
///
/// ```
/// let secret = pyotp::random_base32(32).unwrap();
/// assert_eq!(secret.len(), 32);
/// assert!(pyotp::Totp::new(&secret).is_ok());
/// ```
pub fn random_base32(length: usize) -> Result<String, PyotpError> {
    if length == 0 || length > MAX_RANDOM_LENGTH {
        return Err(PyotpError::InvalidLength);
    }
    let mut out = String::with_capacity(length);
    let mut buffer = [0u8; 64];
    while out.len() < length {
        let remaining = length - out.len();
        let take = remaining.min(buffer.len());
        let chunk = &mut buffer[..take];
        getrandom::getrandom(chunk).map_err(|error| PyotpError::Random(error.to_string()))?;
        for &byte in chunk.iter() {
            // Five bits select one of the 32 base32 characters uniformly.
            out.push(char::from(BASE32_ALPHABET[usize::from(byte & 0x1f)]));
        }
    }
    Ok(out)
}
