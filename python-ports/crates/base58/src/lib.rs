#![forbid(unsafe_code)]
//! Base58 encoding and decoding shaped like Python's
//! [`base58`](https://github.com/keis/base58) package.
//!
//! The default alphabet is the Bitcoin alphabet. Leading zero bytes become
//! leading `1` characters, and leading `1` characters decode back to zero
//! bytes. Custom printable ASCII alphabets are supported through
//! [`encode_with_alphabet`] and [`decode_with_alphabet`].
//!
//! ```
//! use base58::{decode, encode};
//!
//! assert_eq!(encode(b"hello world"), "StV1DL6CwTryKyV");
//! assert_eq!(decode("StV1DL6CwTryKyV").unwrap(), b"hello world");
//! assert_eq!(encode(&[0, 0, 1]), "112");
//! assert_eq!(decode("112").unwrap(), vec![0, 0, 1]);
//! ```
//!
//! # Limits
//!
//! - Alphabets must contain 58 to 94 unique printable ASCII characters with no
//!   whitespace. Multi-byte and control characters are rejected.
//! - Encoding and decoding are eager and allocate a `String` or `Vec<u8>`.
//!   There are no streaming adapters.
//! - Decoding is unchecked (as in the Python package): there is no checksum
//!   or error detection layer. Use a checksum format separately if you need
//!   one.
//! - Big inputs are handled with big-integer style base conversion; the cost
//!   is quadratic in the input length.

use std::fmt;

/// The Bitcoin base58 alphabet.
pub const BITCOIN_ALPHABET: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// Errors returned by alphabet validation and decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base58Error {
    /// The custom alphabet is invalid; the string explains why.
    InvalidAlphabet(String),
    /// An input character is not part of the alphabet.
    InvalidCharacter {
        /// The character that could not be decoded.
        character: char,
        /// Zero-based character position in the input.
        index: usize,
    },
}

impl fmt::Display for Base58Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAlphabet(reason) => write!(f, "invalid base58 alphabet: {reason}"),
            Self::InvalidCharacter { character, index } => {
                write!(
                    f,
                    "invalid base58 character `{character}` at position {index}"
                )
            }
        }
    }
}

impl std::error::Error for Base58Error {}

/// Encode bytes with the Bitcoin base58 alphabet.
///
/// ```
/// assert_eq!(base58::encode(b""), "");
/// assert_eq!(base58::encode(&[0]), "1");
/// ```
pub fn encode(input: &[u8]) -> String {
    let alphabet: Vec<char> = BITCOIN_ALPHABET.chars().collect();
    encode_valid(input, &alphabet)
}

/// Decode a Bitcoin base58 string.
///
/// ```
/// assert_eq!(base58::decode("1").unwrap(), vec![0]);
/// assert!(base58::decode("0OIl").is_err());
/// ```
pub fn decode(input: &str) -> Result<Vec<u8>, Base58Error> {
    decode_with_alphabet(input, BITCOIN_ALPHABET)
}

/// Encode bytes with a custom alphabet.
///
/// The first character stands for zero; leading zero bytes become repeats of
/// that character. The alphabet must contain 58 to 94 unique printable ASCII
/// characters.
///
/// ```
/// let ripple = "rpshnaf39wBUDNEGHJKLM4PQRST7VWXYZ2bcdeCg65jkm8oFqi1tuvAxyz";
/// let encoded = base58::encode_with_alphabet(b"hello", ripple).unwrap();
/// assert_eq!(base58::decode_with_alphabet(&encoded, ripple).unwrap(), b"hello");
/// ```
pub fn encode_with_alphabet(input: &[u8], alphabet: &str) -> Result<String, Base58Error> {
    let chars = validate_alphabet(alphabet)?;
    Ok(encode_valid(input, &chars))
}

/// Decode a base58 string with a custom alphabet.
///
/// Leading occurrences of the alphabet's first character decode to zero
/// bytes.
///
/// ```
/// let alphabet = "123456789abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ";
/// let encoded = base58::encode_with_alphabet(&[1, 2, 3], alphabet).unwrap();
/// assert_eq!(base58::decode_with_alphabet(&encoded, alphabet).unwrap(), vec![1, 2, 3]);
/// assert!(base58::decode_with_alphabet(&encoded, "aa").is_err());
/// ```
pub fn decode_with_alphabet(input: &str, alphabet: &str) -> Result<Vec<u8>, Base58Error> {
    let chars = validate_alphabet(alphabet)?;
    decode_valid(input, &chars)
}

/// Return `true` when `input` decodes with the Bitcoin alphabet.
pub fn is_valid(input: &str) -> bool {
    decode(input).is_ok()
}

fn validate_alphabet(alphabet: &str) -> Result<Vec<char>, Base58Error> {
    let chars: Vec<char> = alphabet.chars().collect();
    if chars.len() < 58 {
        return Err(Base58Error::InvalidAlphabet(
            "alphabet must contain at least 58 characters".to_string(),
        ));
    }
    if chars.iter().any(|ch| !ch.is_ascii_graphic()) {
        return Err(Base58Error::InvalidAlphabet(
            "alphabet characters must be printable ASCII".to_string(),
        ));
    }
    for (index, ch) in chars.iter().enumerate() {
        if chars[..index].contains(ch) {
            return Err(Base58Error::InvalidAlphabet(format!(
                "duplicate character `{ch}`"
            )));
        }
    }
    Ok(chars)
}

fn encode_valid(input: &[u8], alphabet: &[char]) -> String {
    if input.is_empty() {
        return String::new();
    }
    let zeros = input.iter().take_while(|byte| **byte == 0).count();
    let mut out = String::new();
    for _ in 0..zeros {
        out.push(alphabet[0]);
    }
    if zeros == input.len() {
        return out;
    }

    let mut digits: Vec<u32> = vec![0];
    for &byte in &input[zeros..] {
        let mut carry = u32::from(byte);
        for digit in &mut digits {
            let value = (*digit << 8) + carry;
            *digit = value % 58;
            carry = value / 58;
        }
        while carry > 0 {
            digits.push(carry % 58);
            carry /= 58;
        }
    }
    while digits.len() > 1 && digits.last() == Some(&0) {
        digits.pop();
    }
    for &digit in digits.iter().rev() {
        out.push(alphabet[digit as usize]);
    }
    out
}

fn decode_valid(input: &str, alphabet: &[char]) -> Result<Vec<u8>, Base58Error> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let leading = input.chars().take_while(|ch| *ch == alphabet[0]).count();
    let rest: Vec<(usize, char)> = input.chars().enumerate().skip(leading).collect();
    if rest.is_empty() {
        return Ok(vec![0; leading]);
    }

    let mut bytes: Vec<u8> = vec![0];
    for (index, ch) in &rest {
        let digit = alphabet
            .iter()
            .position(|candidate| candidate == ch)
            .ok_or(Base58Error::InvalidCharacter {
                character: *ch,
                index: *index,
            })?;
        let mut carry = digit as u32;
        for byte in &mut bytes {
            let value = u32::from(*byte) * 58 + carry;
            *byte = (value & 0xFF) as u8;
            carry = value >> 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xFF) as u8);
            carry >>= 8;
        }
    }
    while bytes.len() > 1 && bytes.last() == Some(&0) {
        bytes.pop();
    }
    let mut out = vec![0u8; leading];
    out.extend(bytes.iter().rev());
    Ok(out)
}
