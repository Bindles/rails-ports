#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Compact, URL-safe random identifiers shaped like the Python `nanoid` package.
//!
//! The default alphabet has 64 URL-safe characters and the default id length is
//! 21 characters, so each id carries 126 bits of randomness. Random bytes are
//! mapped to alphabet indices with a bit mask; indices that fall outside the
//! alphabet are skipped, so the distribution of characters stays uniform for
//! alphabets whose size is not a power of two.
//!
//! ```
//! use nanoid::{format_custom, nanoid, nanoid_with_size, DEFAULT_ALPHABET, DEFAULT_SIZE};
//!
//! let id = nanoid();
//! assert_eq!(id.chars().count(), DEFAULT_SIZE);
//! assert!(id.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
//!
//! let short = nanoid_with_size(8);
//! assert_eq!(short.len(), 8);
//!
//! // Deterministic sampling for tests and reproducible ids:
//! assert_eq!(format_custom("abc", 4, &[0, 1, 2, 3, 0]).unwrap(), "abca");
//! ```
//!
//! Limits and divergences from the Python package:
//!
//! - `format_custom` is the deterministic core: it takes the random bytes from
//!   the caller and returns [`NanoidError::NotEnoughRandomBytes`] when they run
//!   out before `size` characters are produced. The Python function raises
//!   `ValueError` for an empty alphabet and returns fewer characters when the
//!   byte supply is short; here both cases are explicit errors.
//! - Alphabets are indexed by Unicode scalar value, so non-ASCII alphabets
//!   work. Because one random byte is used per character, indices 256 and above
//!   are never reachable with a single byte.
//! - `nanoid_custom` draws from the operating system RNG in a loop until the
//!   requested number of characters is ready. It never reports
//!   `NotEnoughRandomBytes` while the OS RNG works; an OS RNG failure is mapped
//!   to that error.
//! - `nanoid` and `nanoid_with_size` return a `String` directly. They only
//!   panic if the operating system RNG fails, which does not happen on a
//!   healthy system.

use thiserror::Error;

/// The default 64-character URL-safe alphabet (`A-Z`, `a-z`, `0-9`, `_`, `-`).
pub const DEFAULT_ALPHABET: &str =
    "_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The default id length in characters.
pub const DEFAULT_SIZE: usize = 21;

/// Errors returned by the fallible nanoid functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NanoidError {
    /// The alphabet was empty, so no character can be produced.
    #[error("alphabet must not be empty")]
    EmptyAlphabet,
    /// The random byte source was exhausted or unavailable before `size`
    /// characters could be produced.
    #[error("not enough random bytes to produce the requested id")]
    NotEnoughRandomBytes,
}

/// Returns one less than the next power of two greater than or equal to
/// `alphabet_len`. `alphabet_len` must be at least 1.
fn sampling_mask(alphabet_len: usize) -> usize {
    (1usize << (usize::BITS - (alphabet_len - 1).leading_zeros())) - 1
}

/// Generates an id deterministically from `random_bytes`.
///
/// ```
/// use nanoid::format_custom;
///
/// // Alphabet of 3 characters: the mask is 3, so byte value 3 is rejected.
/// assert_eq!(format_custom("abc", 4, &[0, 1, 2, 3, 0]).unwrap(), "abca");
/// assert!(format_custom("abc", 3, &[0, 1]).is_err());
/// ```
///
/// # Errors
///
/// Returns [`NanoidError::EmptyAlphabet`] when `alphabet` is empty and
/// [`NanoidError::NotEnoughRandomBytes`] when `random_bytes` does not contain
/// enough accepted indices to reach `size` characters.
pub fn format_custom(
    alphabet: &str,
    size: usize,
    random_bytes: &[u8],
) -> Result<String, NanoidError> {
    let chars: Vec<char> = alphabet.chars().collect();
    let len = chars.len();
    if len == 0 {
        return Err(NanoidError::EmptyAlphabet);
    }
    if size == 0 {
        return Ok(String::new());
    }

    let mask = sampling_mask(len);
    let mut out = String::with_capacity(size);
    let mut produced = 0usize;

    for &byte in random_bytes {
        if produced == size {
            break;
        }
        let index = usize::from(byte) & mask;
        if index < len {
            out.push(chars[index]);
            produced += 1;
        }
    }

    if produced == size {
        Ok(out)
    } else {
        Err(NanoidError::NotEnoughRandomBytes)
    }
}

/// Generates a random id of `size` characters from a custom `alphabet`.
///
/// # Errors
///
/// Returns [`NanoidError::EmptyAlphabet`] when `alphabet` is empty. Returns
/// [`NanoidError::NotEnoughRandomBytes`] only if the operating system RNG
/// fails; the function draws fresh bytes until the id is complete.
pub fn nanoid_custom(alphabet: &str, size: usize) -> Result<String, NanoidError> {
    let chars: Vec<char> = alphabet.chars().collect();
    let len = chars.len();
    if len == 0 {
        return Err(NanoidError::EmptyAlphabet);
    }
    if size == 0 {
        return Ok(String::new());
    }

    let mask = sampling_mask(len);
    let mut out = String::with_capacity(size);
    let mut produced = 0usize;
    let mut buffer = [0u8; 32];

    while produced < size {
        getrandom::getrandom(&mut buffer).map_err(|_| NanoidError::NotEnoughRandomBytes)?;
        for &byte in &buffer {
            let index = usize::from(byte) & mask;
            if index < len {
                out.push(chars[index]);
                produced += 1;
                if produced == size {
                    break;
                }
            }
        }
    }

    Ok(out)
}

/// Generates a random id of `size` characters from [`DEFAULT_ALPHABET`].
///
/// Only panics if the operating system RNG fails.
pub fn nanoid_with_size(size: usize) -> String {
    nanoid_custom(DEFAULT_ALPHABET, size).expect("operating system random number generator failed")
}

/// Generates a random 21-character id from [`DEFAULT_ALPHABET`].
///
/// Only panics if the operating system RNG fails.
pub fn nanoid() -> String {
    nanoid_with_size(DEFAULT_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_is_one_less_than_next_power_of_two() {
        assert_eq!(sampling_mask(1), 0);
        assert_eq!(sampling_mask(2), 1);
        assert_eq!(sampling_mask(3), 3);
        assert_eq!(sampling_mask(4), 3);
        assert_eq!(sampling_mask(5), 7);
        assert_eq!(sampling_mask(10), 15);
        assert_eq!(sampling_mask(16), 15);
        assert_eq!(sampling_mask(33), 63);
        assert_eq!(sampling_mask(57), 63);
        assert_eq!(sampling_mask(64), 63);
    }
}
