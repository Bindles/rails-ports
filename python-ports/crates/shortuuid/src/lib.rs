#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Short, ambiguity-free UUID encodings shaped like the Python `shortuuid` package.
//!
//! A UUID is a 128-bit number. `shortuuid` prints it as a base-N number using
//! the 57-character default alphabet (digits and letters that are hard to mix
//! up: no `0`, `O`, `I` or `l`), which fits a UUID in up to 22 characters
//! instead of 36. Decoding is the exact inverse and always returns a lowercase hyphenated
//! UUID.
//!
//! ```
//! use shortuuid::ShortUuid;
//!
//! let su = ShortUuid::new();
//! let uuid = "12345678-1234-5678-1234-567812345678";
//! let short = su.encode(uuid).unwrap();
//! assert_eq!(short, "5FdNqEYASQvT6ZhBtUuVoV");
//! assert_eq!(su.decode(&short).unwrap(), uuid);
//! ```
//!
//! Limits and divergences from the Python package:
//!
//! - The alphabet holds 1 to 57 unique characters. The Python class accepts
//!   longer alphabets only for some operations and raises `ValueError` at
//!   random-id time; here every alphabet longer than 57 characters is rejected
//!   by [`ShortUuid::with_alphabet`].
//! - [`ShortUuid::decode`] returns the canonical lowercase hyphenated UUID and
//!   rejects values that do not fit in 128 bits with
//!   [`ShortUuidError::InvalidUuid`]. The empty string is rejected too.
//! - The Python module keeps a process-global alphabet that
//!   `shortuuid.set_alphabet` mutates. This port has no global state: each
//!   [`ShortUuid`] owns its alphabet.
//! - Random ids are UUID version 4 values only. An OS RNG failure in
//!   [`ShortUuid::uuid`] is reported as `InvalidUuid`; this does not happen on
//!   a healthy system.
//! - Legacy word-based ids (`ShortUUID.random(length)`) are not ported; the
//!   package deprecated them in favour of UUIDs.

use std::collections::HashMap;
use thiserror::Error;

/// The default 57-character alphabet: digits `2-9` and letters without the
/// ambiguous characters `0`, `O`, `I` and `l`.
pub const DEFAULT_ALPHABET: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// The maximum number of characters in a [`ShortUuid`] alphabet.
const MAX_ALPHABET_LEN: usize = 57;

/// Errors returned by [`ShortUuid`] operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ShortUuidError {
    /// The alphabet is empty, too long, or contains a duplicate character.
    #[error("invalid alphabet: {0}")]
    InvalidAlphabet(String),
    /// The input is not a 128-bit UUID or short UUID value.
    #[error("invalid UUID value")]
    InvalidUuid,
    /// A character in a short UUID is not part of the alphabet.
    #[error("invalid character {0:?} in short UUID")]
    InvalidCharacter(char),
}

/// A base-N encoder and decoder for 128-bit UUIDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortUuid {
    alphabet: String,
    chars: Vec<char>,
    index: HashMap<char, usize>,
}

impl Default for ShortUuid {
    fn default() -> Self {
        Self::new()
    }
}

impl ShortUuid {
    /// Creates an encoder with [`DEFAULT_ALPHABET`].
    pub fn new() -> ShortUuid {
        let chars: Vec<char> = DEFAULT_ALPHABET.chars().collect();
        let index = chars
            .iter()
            .enumerate()
            .map(|(position, ch)| (*ch, position))
            .collect();
        ShortUuid {
            alphabet: DEFAULT_ALPHABET.to_owned(),
            chars,
            index,
        }
    }

    /// Creates an encoder with a custom alphabet.
    ///
    /// The alphabet must contain between 1 and 57 unique characters.
    ///
    /// # Errors
    ///
    /// Returns [`ShortUuidError::InvalidAlphabet`] with a short reason when the
    /// alphabet is empty, longer than 57 characters, or contains duplicates.
    pub fn with_alphabet(alphabet: &str) -> Result<ShortUuid, ShortUuidError> {
        let chars: Vec<char> = alphabet.chars().collect();
        if chars.is_empty() {
            return Err(ShortUuidError::InvalidAlphabet(
                "alphabet must not be empty".to_owned(),
            ));
        }
        if chars.len() > MAX_ALPHABET_LEN {
            return Err(ShortUuidError::InvalidAlphabet(format!(
                "alphabet must contain at most {MAX_ALPHABET_LEN} characters, got {}",
                chars.len()
            )));
        }
        let mut index = HashMap::with_capacity(chars.len());
        for (position, &ch) in chars.iter().enumerate() {
            if index.insert(ch, position).is_some() {
                return Err(ShortUuidError::InvalidAlphabet(format!(
                    "alphabet contains duplicate character {ch:?}"
                )));
            }
        }
        Ok(ShortUuid {
            alphabet: alphabet.to_owned(),
            chars,
            index,
        })
    }

    /// Returns the alphabet used by this encoder.
    pub fn alphabet(&self) -> &str {
        &self.alphabet
    }

    /// Encodes a UUID as a short string.
    ///
    /// The input may be a canonical hyphenated UUID (`8-4-4-4-12`) or 32 hex
    /// digits without hyphens. Hex digits are case-insensitive.
    ///
    /// # Errors
    ///
    /// Returns [`ShortUuidError::InvalidUuid`] when the input is not a valid
    /// UUID.
    pub fn encode(&self, uuid: &str) -> Result<String, ShortUuidError> {
        let value = parse_uuid(uuid)?;
        Ok(self.encode_value(value))
    }

    /// Decodes a short string back to a lowercase hyphenated UUID.
    ///
    /// Leading occurrences of the first alphabet character (value zero) are
    /// accepted as padding.
    ///
    /// # Errors
    ///
    /// Returns [`ShortUuidError::InvalidCharacter`] when a character is not in
    /// the alphabet, and [`ShortUuidError::InvalidUuid`] when the string is
    /// empty or its value does not fit in 128 bits.
    pub fn decode(&self, short: &str) -> Result<String, ShortUuidError> {
        if short.is_empty() {
            return Err(ShortUuidError::InvalidUuid);
        }

        let base = self.chars.len() as u128;
        let mut value: u128 = 0;
        for ch in short.chars() {
            let digit = match self.index.get(&ch) {
                Some(index) => *index as u128,
                None => return Err(ShortUuidError::InvalidCharacter(ch)),
            };
            value = value.checked_mul(base).ok_or(ShortUuidError::InvalidUuid)?;
            value = value
                .checked_add(digit)
                .ok_or(ShortUuidError::InvalidUuid)?;
        }
        Ok(format_uuid(value))
    }

    /// Generates a random version 4 UUID and returns it as a short string.
    ///
    /// # Errors
    ///
    /// Returns [`ShortUuidError::InvalidUuid`] only if the operating system RNG
    /// fails.
    pub fn uuid(&self) -> Result<String, ShortUuidError> {
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes).map_err(|_| ShortUuidError::InvalidUuid)?;
        // Version 4 and RFC 4122 variant bits.
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Ok(self.encode_value(u128::from_be_bytes(bytes)))
    }

    fn encode_value(&self, value: u128) -> String {
        let base = self.chars.len() as u128;
        // A one-character alphabet can only represent the value zero; its
        // single digit is the canonical form for every value.
        if self.chars.len() == 1 || value == 0 {
            return self.chars[0].to_string();
        }

        let mut remaining = value;
        let mut digits = Vec::new();
        while remaining > 0 {
            let index = (remaining % base) as usize;
            digits.push(self.chars[index]);
            remaining /= base;
        }
        digits.reverse();
        digits.into_iter().collect()
    }
}

/// Parses a hyphenated (`8-4-4-4-12`) or plain 32-hex-digit UUID.
fn parse_uuid(uuid: &str) -> Result<u128, ShortUuidError> {
    let bytes = uuid.as_bytes();
    let hyphenated = bytes.len() == 36;
    if !hyphenated && bytes.len() != 32 {
        return Err(ShortUuidError::InvalidUuid);
    }
    let mut value = 0u128;
    let mut digits = 0usize;
    for (position, &byte) in bytes.iter().enumerate() {
        if hyphenated && matches!(position, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Err(ShortUuidError::InvalidUuid);
            }
            continue;
        }
        let digit = match byte {
            b'0'..=b'9' => u128::from(byte - b'0'),
            b'a'..=b'f' => u128::from(byte - b'a' + 10),
            b'A'..=b'F' => u128::from(byte - b'A' + 10),
            _ => return Err(ShortUuidError::InvalidUuid),
        };
        if digits == 32 {
            return Err(ShortUuidError::InvalidUuid);
        }
        value = (value << 4) | digit;
        digits += 1;
    }
    if digits != 32 {
        return Err(ShortUuidError::InvalidUuid);
    }
    Ok(value)
}

/// Formats a 128-bit value as a lowercase hyphenated UUID.
fn format_uuid(value: u128) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(36);
    for (position, &byte) in value.to_be_bytes().iter().enumerate() {
        if matches!(position, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        let _ = write!(out, "{byte:02x}");
    }
    out
}
