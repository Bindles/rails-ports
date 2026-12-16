#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! PBKDF2 password hashing and verification shaped like passlib's
//! `pbkdf2_sha256` and `pbkdf2_sha512` handlers.
//!
//! Hashes use the passlib format:
//!
//! ```text
//! $pbkdf2-sha256$<rounds>$<salt_ab64>$<checksum_ab64>
//! $pbkdf2-sha512$<rounds>$<salt_ab64>$<checksum_ab64>
//! ```
//!
//! `rounds` is a decimal iteration count, and salt and checksum use passlib's
//! "adapted base64" (`ab64`): the standard base64 alphabet with `+` replaced
//! by `.` and no `=` padding. The checksum is 32 bytes for SHA-256 and 64
//! bytes for SHA-512. Passwords are encoded as UTF-8 bytes without Unicode
//! normalization. Verification compares checksums without early exit.
//!
//! ```
//! use passlib::pbkdf2_sha256::{hash_password, hash_password_with_salt, verify_password};
//!
//! // Deterministic hash for a fixed salt (4+ bytes) and round count.
//! let hash = hash_password_with_salt("password", 1000, b"salt").unwrap();
//! assert_eq!(
//!     hash,
//!     "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM"
//! );
//! assert!(verify_password("password", &hash).unwrap());
//! assert!(!verify_password("wrong", &hash).unwrap());
//!
//! // Default hashing uses 29,000 rounds and a fresh 16-byte random salt.
//! let fresh = hash_password("hunter2").unwrap();
//! assert!(fresh.starts_with("$pbkdf2-sha256$29000$"));
//! assert!(verify_password("hunter2", &fresh).unwrap());
//! ```
//!
//! # Rules
//!
//! - Rounds must be in `1000..=99_999_999`; anything else is
//!   [`PasslibError::InvalidRounds`] when it parses as a number, or
//!   [`PasslibError::MalformedHash`] when it is not decimal digits. A decimal
//!   value too large for `u32` is reported as `InvalidRounds(u32::MAX)`.
//! - Salt lengths are `4..=64` bytes. Random salts are 16 bytes from the OS
//!   RNG (`getrandom`).
//! - [`identify`] looks only at the algorithm prefix. [`needs_update`] parses
//!   the full hash and reports whether its rounds are below [`DEFAULT_ROUNDS`].
//! - `verify_and_update` rehashes a valid password at [`DEFAULT_ROUNDS`] with a
//!   fresh salt when the stored rounds are below the default. A wrong password
//!   never triggers a rehash.
//!
//! # Limits
//!
//! - Only the two PBKDF2 handlers are ported: no bcrypt, argon2, scrypt,
//!   sha256_crypt/sha512_crypt, policy objects, `CryptContext` migration or
//!   pepper handling.
//! - Password bytes are used as-is (UTF-8); Python passlib applies SASLprep
//!   normalization by default, this port does not.
//! - No maximum password length limit beyond memory.
//! - Hash parsing accepts the passlib-adapted `.` for `+` and also plain `+`;
//!   `/` is valid base64. Padding `=` and URL-safe `-`/`_` are rejected.
//! - The upper round bound is validated but not exercised in tests (it would
//!   take a very long time to compute).

use base64::engine::general_purpose::STANDARD_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use sha2::{Sha256, Sha512};
use thiserror::Error;

/// Default PBKDF2 round count used by `hash_password` and `verify_and_update`.
pub const DEFAULT_ROUNDS: u32 = 29_000;

const MIN_ROUNDS: u32 = 1_000;
const MAX_ROUNDS: u32 = 99_999_999;
const MIN_SALT_LEN: usize = 4;
const MAX_SALT_LEN: usize = 64;
const RANDOM_SALT_LEN: usize = 16;
const SHA256_CHECKSUM_LEN: usize = 32;
const SHA512_CHECKSUM_LEN: usize = 64;

/// Errors returned by the PBKDF2 handlers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PasslibError {
    /// The hash string is not a valid passlib PBKDF2 hash (wrong number of
    /// fields, wrong algorithm prefix, bad base64, wrong lengths).
    #[error("malformed hash: {0}")]
    MalformedHash(String),
    /// The round count is outside `1000..=99_999_999`. Values above
    /// `u32::MAX` are reported as `u32::MAX`.
    #[error("invalid rounds {0}: must be between {MIN_ROUNDS} and {MAX_ROUNDS}")]
    InvalidRounds(u32),
    /// A supplied salt is shorter than 4 bytes or longer than 64 bytes.
    #[error("invalid salt: must be between {MIN_SALT_LEN} and {MAX_SALT_LEN} bytes")]
    InvalidSalt,
    /// The operating system random number generator failed.
    #[error("random number generator failed: {0}")]
    Random(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    Sha256,
    Sha512,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::Sha256 => "pbkdf2-sha256",
            Variant::Sha512 => "pbkdf2-sha512",
        }
    }

    fn checksum_len(self) -> usize {
        match self {
            Variant::Sha256 => SHA256_CHECKSUM_LEN,
            Variant::Sha512 => SHA512_CHECKSUM_LEN,
        }
    }

    fn hmac(self, key: &[u8], data: &[u8]) -> Vec<u8> {
        match self {
            Variant::Sha256 => {
                // HMAC accepts keys of any length, so this cannot fail.
                let mut mac = Hmac::<Sha256>::new_from_slice(key)
                    .expect("HMAC-SHA256 accepts keys of any length");
                mac.update(data);
                mac.finalize().into_bytes().to_vec()
            }
            Variant::Sha512 => {
                let mut mac = Hmac::<Sha512>::new_from_slice(key)
                    .expect("HMAC-SHA512 accepts keys of any length");
                mac.update(data);
                mac.finalize().into_bytes().to_vec()
            }
        }
    }
}

struct ParsedHash {
    rounds: u32,
    salt: Vec<u8>,
    checksum: Vec<u8>,
}

fn malformed(message: impl Into<String>) -> PasslibError {
    PasslibError::MalformedHash(message.into())
}

fn validate_rounds(rounds: u32) -> Result<(), PasslibError> {
    if (MIN_ROUNDS..=MAX_ROUNDS).contains(&rounds) {
        Ok(())
    } else {
        Err(PasslibError::InvalidRounds(rounds))
    }
}

fn validate_salt(salt: &[u8]) -> Result<(), PasslibError> {
    if (MIN_SALT_LEN..=MAX_SALT_LEN).contains(&salt.len()) {
        Ok(())
    } else {
        Err(PasslibError::InvalidSalt)
    }
}

fn encode_ab64(bytes: &[u8]) -> String {
    STANDARD_NO_PAD.encode(bytes).replace('+', ".")
}

fn decode_ab64(part: &str, what: &str) -> Result<Vec<u8>, PasslibError> {
    if part.is_empty() {
        return Err(malformed(format!("{what} is empty")));
    }
    if let Some(bad) = part
        .chars()
        .find(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '.')))
    {
        return Err(malformed(format!(
            "{what} contains invalid character {bad:?}"
        )));
    }
    let translated = part.replace('.', "+");
    STANDARD_NO_PAD
        .decode(translated.as_bytes())
        .map_err(|error| malformed(format!("{what} is not valid adapted base64: {error}")))
}

fn parse_rounds(part: &str) -> Result<u32, PasslibError> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(malformed(format!(
            "rounds {part:?} is not a decimal integer"
        )));
    }
    match part.parse::<u32>() {
        Ok(rounds) => {
            validate_rounds(rounds)?;
            Ok(rounds)
        }
        Err(_) => Err(PasslibError::InvalidRounds(u32::MAX)),
    }
}

fn parse_hash(variant: Variant, hash: &str) -> Result<ParsedHash, PasslibError> {
    let mut parts = hash.split('$');
    let leading = parts.next();
    let algorithm = parts.next();
    let rounds_part = parts.next();
    let salt_part = parts.next();
    let checksum_part = parts.next();
    let trailing = parts.next();

    if leading != Some("") || trailing.is_some() {
        return Err(malformed(
            "expected $pbkdf2-sha256$rounds$salt$checksum or $pbkdf2-sha512$...",
        ));
    }
    let (Some(algorithm), Some(rounds_part), Some(salt_part), Some(checksum_part)) =
        (algorithm, rounds_part, salt_part, checksum_part)
    else {
        return Err(malformed("hash is missing one or more fields"));
    };
    if algorithm != variant.name() {
        return Err(malformed(format!(
            "expected algorithm {}, found {algorithm:?}",
            variant.name()
        )));
    }
    let rounds = parse_rounds(rounds_part)?;

    let salt = decode_ab64(salt_part, "salt")?;
    if !(MIN_SALT_LEN..=MAX_SALT_LEN).contains(&salt.len()) {
        return Err(malformed(format!(
            "salt must be {MIN_SALT_LEN}..={MAX_SALT_LEN} bytes, got {}",
            salt.len()
        )));
    }
    let checksum = decode_ab64(checksum_part, "checksum")?;
    let expected = variant.checksum_len();
    if checksum.len() != expected {
        return Err(malformed(format!(
            "checksum must be {expected} bytes, got {}",
            checksum.len()
        )));
    }
    Ok(ParsedHash {
        rounds,
        salt,
        checksum,
    })
}

/// PBKDF2-HMAC (RFC 8018) with the variant's digest, producing `dk_len` bytes.
fn pbkdf2(variant: Variant, password: &[u8], salt: &[u8], rounds: u32, dk_len: usize) -> Vec<u8> {
    let h_len = variant.checksum_len();
    let blocks = dk_len.div_ceil(h_len);
    let mut output = Vec::with_capacity(blocks * h_len);
    for block_index in 1..=blocks as u32 {
        let mut first_input = Vec::with_capacity(salt.len() + 4);
        first_input.extend_from_slice(salt);
        first_input.extend_from_slice(&block_index.to_be_bytes());

        let mut u = variant.hmac(password, &first_input);
        let mut t = u.clone();
        for _ in 1..rounds {
            u = variant.hmac(password, &u);
            for (accumulator, byte) in t.iter_mut().zip(u.iter()) {
                *accumulator ^= *byte;
            }
        }
        output.extend_from_slice(&t);
    }
    output.truncate(dk_len);
    output
}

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

fn random_salt() -> Result<[u8; RANDOM_SALT_LEN], PasslibError> {
    let mut salt = [0u8; RANDOM_SALT_LEN];
    getrandom::getrandom(&mut salt).map_err(|error| PasslibError::Random(error.to_string()))?;
    Ok(salt)
}

fn hash_with_salt(
    variant: Variant,
    password: &str,
    rounds: u32,
    salt: &[u8],
) -> Result<String, PasslibError> {
    validate_rounds(rounds)?;
    validate_salt(salt)?;
    let checksum = pbkdf2(
        variant,
        password.as_bytes(),
        salt,
        rounds,
        variant.checksum_len(),
    );
    Ok(format!(
        "${}${}${}${}",
        variant.name(),
        rounds,
        encode_ab64(salt),
        encode_ab64(&checksum)
    ))
}

fn hash_with_random_salt(
    variant: Variant,
    password: &str,
    rounds: u32,
) -> Result<String, PasslibError> {
    validate_rounds(rounds)?;
    let salt = random_salt()?;
    hash_with_salt(variant, password, rounds, &salt)
}

fn verify(variant: Variant, password: &str, hash: &str) -> Result<bool, PasslibError> {
    let parsed = parse_hash(variant, hash)?;
    let computed = pbkdf2(
        variant,
        password.as_bytes(),
        &parsed.salt,
        parsed.rounds,
        variant.checksum_len(),
    );
    Ok(constant_time_eq(&computed, &parsed.checksum))
}

fn verify_and_update(
    variant: Variant,
    password: &str,
    hash: &str,
) -> Result<(bool, Option<String>), PasslibError> {
    let parsed = parse_hash(variant, hash)?;
    let computed = pbkdf2(
        variant,
        password.as_bytes(),
        &parsed.salt,
        parsed.rounds,
        variant.checksum_len(),
    );
    if !constant_time_eq(&computed, &parsed.checksum) {
        return Ok((false, None));
    }
    if parsed.rounds < DEFAULT_ROUNDS {
        let new_hash = hash_with_random_salt(variant, password, DEFAULT_ROUNDS)?;
        Ok((true, Some(new_hash)))
    } else {
        Ok((true, None))
    }
}

/// Identifies a passlib PBKDF2 hash by its algorithm prefix.
///
/// Returns `Some("pbkdf2_sha256")` for hashes starting with
/// `$pbkdf2-sha256$`, `Some("pbkdf2_sha512")` for `$pbkdf2-sha512$`, and
/// `None` for anything else. Only the prefix is inspected.
///
/// ```
/// assert_eq!(passlib::identify("$pbkdf2-sha256$1000$..."), Some("pbkdf2_sha256"));
/// assert_eq!(passlib::identify("$argon2id$..."), None);
/// ```
pub fn identify(hash: &str) -> Option<&'static str> {
    if hash.starts_with("$pbkdf2-sha256$") {
        Some("pbkdf2_sha256")
    } else if hash.starts_with("$pbkdf2-sha512$") {
        Some("pbkdf2_sha512")
    } else {
        None
    }
}

/// Parses a hash for either supported algorithm and reports whether it should
/// be rehashed because its round count is below [`DEFAULT_ROUNDS`].
///
/// # Errors
///
/// Returns [`PasslibError::MalformedHash`] for an unknown algorithm prefix or
/// a malformed hash, and [`PasslibError::InvalidRounds`] when the stored
/// round count is outside `1000..=99_999_999`.
///
/// ```
/// let old = "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM";
/// assert_eq!(passlib::needs_update(old), Ok(true));
/// ```
pub fn needs_update(hash: &str) -> Result<bool, PasslibError> {
    let variant = if hash.starts_with("$pbkdf2-sha256$") {
        Variant::Sha256
    } else if hash.starts_with("$pbkdf2-sha512$") {
        Variant::Sha512
    } else {
        return Err(malformed("unknown or missing algorithm prefix"));
    };
    let parsed = parse_hash(variant, hash)?;
    Ok(parsed.rounds < DEFAULT_ROUNDS)
}

/// PBKDF2-HMAC-SHA256 hashing and verification (`$pbkdf2-sha256$...`).
pub mod pbkdf2_sha256 {
    use super::Variant;
    use super::{
        hash_with_random_salt as hash_random, hash_with_salt as hash_salted, verify as verify_impl,
        verify_and_update as verify_and_update_impl, PasslibError,
    };

    const VARIANT: Variant = Variant::Sha256;

    /// Hashes `password` at [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS) with a
    /// fresh 16-byte random salt.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::Random`] if the OS random generator fails.
    pub fn hash_password(password: &str) -> Result<String, PasslibError> {
        hash_random(VARIANT, password, super::DEFAULT_ROUNDS)
    }

    /// Hashes `password` at the given `rounds` with a fresh 16-byte random
    /// salt.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::InvalidRounds`] when `rounds` is outside
    /// `1000..=99_999_999`, or [`PasslibError::Random`] on RNG failure.
    pub fn hash_password_with_rounds(password: &str, rounds: u32) -> Result<String, PasslibError> {
        hash_random(VARIANT, password, rounds)
    }

    /// Hashes `password` with an explicit salt (4 to 64 bytes) and round
    /// count. Deterministic for equal inputs.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::InvalidRounds`] for an out-of-range round
    /// count and [`PasslibError::InvalidSalt`] for a salt shorter than 4 or
    /// longer than 64 bytes.
    ///
    /// ```
    /// let hash = passlib::pbkdf2_sha256::hash_password_with_salt("password", 1000, b"salt").unwrap();
    /// assert_eq!(hash, "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM");
    /// ```
    pub fn hash_password_with_salt(
        password: &str,
        rounds: u32,
        salt: &[u8],
    ) -> Result<String, PasslibError> {
        hash_salted(VARIANT, password, rounds, salt)
    }

    /// Verifies `password` against a `$pbkdf2-sha256$...` hash in constant
    /// time. A wrong password returns `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::MalformedHash`] when `hash` is invalid for
    /// this algorithm and [`PasslibError::InvalidRounds`] when its stored
    /// round count is out of range.
    pub fn verify_password(password: &str, hash: &str) -> Result<bool, PasslibError> {
        verify_impl(VARIANT, password, hash)
    }

    /// Verifies `password` and asks for a rehash when the stored rounds are
    /// below [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS).
    ///
    /// Returns `(true, Some(new_hash))` for a valid password whose hash uses
    /// fewer than [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS) rounds (the new
    /// hash uses the default rounds and a fresh salt), `(true, None)` for a
    /// valid password with current rounds, and `(false, None)` for a wrong
    /// password.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`verify_password`].
    pub fn verify_and_update(
        password: &str,
        hash: &str,
    ) -> Result<(bool, Option<String>), PasslibError> {
        verify_and_update_impl(VARIANT, password, hash)
    }
}

/// PBKDF2-HMAC-SHA512 hashing and verification (`$pbkdf2-sha512$...`).
pub mod pbkdf2_sha512 {
    use super::Variant;
    use super::{
        hash_with_random_salt as hash_random, hash_with_salt as hash_salted, verify as verify_impl,
        verify_and_update as verify_and_update_impl, PasslibError,
    };

    const VARIANT: Variant = Variant::Sha512;

    /// Hashes `password` at [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS) with a
    /// fresh 16-byte random salt.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::Random`] if the OS random generator fails.
    pub fn hash_password(password: &str) -> Result<String, PasslibError> {
        hash_random(VARIANT, password, super::DEFAULT_ROUNDS)
    }

    /// Hashes `password` at the given `rounds` with a fresh 16-byte random
    /// salt.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::InvalidRounds`] when `rounds` is outside
    /// `1000..=99_999_999`, or [`PasslibError::Random`] on RNG failure.
    pub fn hash_password_with_rounds(password: &str, rounds: u32) -> Result<String, PasslibError> {
        hash_random(VARIANT, password, rounds)
    }

    /// Hashes `password` with an explicit salt (4 to 64 bytes) and round
    /// count. Deterministic for equal inputs.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::InvalidRounds`] for an out-of-range round
    /// count and [`PasslibError::InvalidSalt`] for a salt shorter than 4 or
    /// longer than 64 bytes.
    ///
    /// ```
    /// let hash = passlib::pbkdf2_sha512::hash_password_with_salt("password", 1000, b"salt").unwrap();
    /// assert_eq!(hash, "$pbkdf2-sha512$1000$c2FsdA$r.bFUweFtsxrHGRTOEcxvV7kMu5Un9QvtmlXea2KHFv1neacSPd078QAfVKY.QM8AkHVq2kwXntk7O642DTP7A");
    /// ```
    pub fn hash_password_with_salt(
        password: &str,
        rounds: u32,
        salt: &[u8],
    ) -> Result<String, PasslibError> {
        hash_salted(VARIANT, password, rounds, salt)
    }

    /// Verifies `password` against a `$pbkdf2-sha512$...` hash in constant
    /// time. A wrong password returns `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns [`PasslibError::MalformedHash`] when `hash` is invalid for
    /// this algorithm and [`PasslibError::InvalidRounds`] when its stored
    /// round count is out of range.
    pub fn verify_password(password: &str, hash: &str) -> Result<bool, PasslibError> {
        verify_impl(VARIANT, password, hash)
    }

    /// Verifies `password` and asks for a rehash when the stored rounds are
    /// below [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS).
    ///
    /// Returns `(true, Some(new_hash))` for a valid password whose hash uses
    /// fewer than [`DEFAULT_ROUNDS`](super::DEFAULT_ROUNDS) rounds (the new
    /// hash uses the default rounds and a fresh salt), `(true, None)` for a
    /// valid password with current rounds, and `(false, None)` for a wrong
    /// password.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`verify_password`].
    pub fn verify_and_update(
        password: &str,
        hash: &str,
    ) -> Result<(bool, Option<String>), PasslibError> {
        verify_and_update_impl(VARIANT, password, hash)
    }
}
