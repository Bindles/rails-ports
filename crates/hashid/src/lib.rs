//! Hashids for Rust: reversible, obfuscated ids from one or more integers.
//!
//! Ports the Hashids algorithm (<https://hashids.org>) used by the Ruby
//! `hashids` gem and `hashid-rails`. The output is the same as the reference
//! implementations for the same salt, minimum length and alphabet, so hashes
//! created by a Rails app can be decoded by a Rust service and the other way
//! around.
//!
//! ```
//! use hashid::Hashids;
//!
//! let hashids = Hashids::new("this is my salt", 0, "")?;
//! let id = hashids.encode_one(12345)?;
//! assert_eq!(id, "NkK9");
//! assert_eq!(hashids.decode_one("NkK9")?, 12345);
//! # Ok::<(), hashid::HashidsError>(())
//! ```
//!
//! # Behaviour notes
//!
//! - Numbers are `u64`; the reference implementations also accept BigInts, so
//!   values above `2^53` round-trip with the same output as hashids.js BigInt.
//! - The alphabet works on Unicode scalar values, like the reference
//!   implementations that iterate code points. Whitespace in the alphabet is
//!   removed before validation. The alphabet must contain at least 16 unique
//!   characters and must not repeat a character.
//! - Separators (`cfhistuCFHISTU`) that appear in the alphabet are moved to the
//!   separator set, exactly as the reference algorithm does.
//! - Invalid or tampered hashes return [`HashidsError::InvalidHash`]. The Ruby
//!   gem returns an empty array instead; Rust callers get an explicit error.
//!   Empty input is still `Ok(vec![])` for `decode` and `Ok("")` for `encode`.
//! - No external dependencies, no `unsafe`, no panics on user input.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::HashSet;
use std::fmt;

const DEFAULT_ALPHABET: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890";
const DEFAULT_SEPARATORS: &str = "cfhistuCFHISTU";
const MIN_ALPHABET_LENGTH: usize = 16;
const SEPARATOR_DIV: f64 = 3.5;
const GUARD_DIV: f64 = 12.0;

/// Errors returned when building a codec or decoding a hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HashidsError {
    /// The alphabet given to [`Hashids::new`] is not valid. The message names
    /// the reason (too short, duplicate characters).
    InvalidAlphabet(String),
    /// The string is not a hash produced by this codec with its salt, minimum
    /// length and alphabet. This also covers characters outside the alphabet
    /// and malformed or tampered hashes.
    InvalidHash,
}

impl fmt::Display for HashidsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HashidsError::InvalidAlphabet(message) => {
                write!(f, "invalid hashids alphabet: {message}")
            }
            HashidsError::InvalidHash => f.write_str("invalid or tampered hashid"),
        }
    }
}

impl std::error::Error for HashidsError {}

/// A Hashids codec configured with a salt, minimum length and alphabet.
///
/// Clones are independent configurations with the same settings.
#[derive(Debug, Clone)]
pub struct Hashids {
    salt: Vec<char>,
    min_length: usize,
    alphabet: Vec<char>,
    seps: Vec<char>,
    guards: Vec<char>,
    allowed: HashSet<char>,
    sep_set: HashSet<char>,
    guard_set: HashSet<char>,
}

impl Hashids {
    /// Build a codec.
    ///
    /// - `salt` is mixed into the alphabet shuffle. Use the same salt to decode.
    /// - `min_length` pads short hashes to at least this many characters.
    /// - `alphabet` is the character set for hashes. Pass `""` for the default
    ///   alphabet (`a-z`, `A-Z`, `0-9`). Whitespace is removed; the remaining
    ///   alphabet must have at least 16 unique characters and no duplicates.
    ///
    /// # Errors
    ///
    /// Returns [`HashidsError::InvalidAlphabet`] when the alphabet is too
    /// short, contains a duplicate character, or (after removing whitespace)
    /// is empty when a non-empty alphabet was supplied.
    pub fn new(salt: &str, min_length: usize, alphabet: &str) -> Result<Hashids, HashidsError> {
        let salt_chars: Vec<char> = salt.chars().collect();

        let raw_alphabet: Vec<char> = if alphabet.is_empty() {
            DEFAULT_ALPHABET.chars().collect()
        } else {
            alphabet
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect()
        };

        let mut unique = HashSet::with_capacity(raw_alphabet.len());
        for &character in &raw_alphabet {
            if !unique.insert(character) {
                return Err(HashidsError::InvalidAlphabet(format!(
                    "alphabet contains duplicate character {character:?}"
                )));
            }
        }
        if unique.len() < MIN_ALPHABET_LENGTH {
            return Err(HashidsError::InvalidAlphabet(format!(
                "alphabet must contain at least {MIN_ALPHABET_LENGTH} unique characters, got {}",
                unique.len()
            )));
        }

        let separator_seed: Vec<char> = DEFAULT_SEPARATORS.chars().collect();

        // Separators present in the alphabet are moved to the separator set.
        let mut alphabet_chars: Vec<char> = raw_alphabet
            .iter()
            .copied()
            .filter(|character| !separator_seed.contains(character))
            .collect();
        let mut seps: Vec<char> = separator_seed
            .iter()
            .copied()
            .filter(|character| unique.contains(character))
            .collect();

        seps = shuffle(&seps, &salt_chars);

        if seps.is_empty() || (alphabet_chars.len() as f64 / seps.len() as f64) > SEPARATOR_DIV {
            let seps_length = (alphabet_chars.len() as f64 / SEPARATOR_DIV).ceil() as usize;
            if seps_length > seps.len() {
                let diff = (seps_length - seps.len()).min(alphabet_chars.len());
                seps.extend(alphabet_chars[..diff].iter().copied());
                alphabet_chars.drain(..diff);
            }
        }

        let alphabet_chars = shuffle(&alphabet_chars, &salt_chars);
        let guard_count = (alphabet_chars.len() as f64 / GUARD_DIV).ceil() as usize;

        let (guards, alphabet_chars, seps) = if alphabet_chars.len() < 3 {
            let take = guard_count.min(seps.len());
            let guards = seps[..take].to_vec();
            let remaining_seps = seps[take..].to_vec();
            (guards, alphabet_chars, remaining_seps)
        } else {
            let take = guard_count.min(alphabet_chars.len());
            let guards = alphabet_chars[..take].to_vec();
            let remaining_alphabet = alphabet_chars[take..].to_vec();
            (guards, remaining_alphabet, seps)
        };

        let allowed: HashSet<char> = alphabet_chars
            .iter()
            .chain(guards.iter())
            .chain(seps.iter())
            .copied()
            .collect();

        let sep_set: HashSet<char> = seps.iter().copied().collect();
        let guard_set: HashSet<char> = guards.iter().copied().collect();

        Ok(Hashids {
            salt: salt_chars,
            min_length,
            alphabet: alphabet_chars,
            seps,
            guards,
            allowed,
            sep_set,
            guard_set,
        })
    }

    /// The default codec: no salt, minimum length 0, default alphabet.
    ///
    /// Same as `Hashids::new("", 0, "")` and `Hashids::default()`.
    #[allow(clippy::should_implement_trait)]
    pub fn default() -> Hashids {
        Hashids::new("", 0, "").expect("the built-in default alphabet is always valid")
    }

    /// Encode one or more non-negative integers.
    ///
    /// An empty slice encodes to an empty string (`Ok("")`), matching the
    /// reference implementations.
    ///
    /// # Errors
    ///
    /// This implementation accepts every `u64`, so encoding never fails; the
    /// `Result` keeps the signature ready for future limits and matches the
    /// other fallible operations on this type.
    pub fn encode(&self, numbers: &[u64]) -> Result<String, HashidsError> {
        if numbers.is_empty() {
            return Ok(String::new());
        }
        Ok(self.encode_chars(numbers))
    }

    /// Encode a single number. Shorthand for `encode(&[number])`.
    pub fn encode_one(&self, number: u64) -> Result<String, HashidsError> {
        self.encode(&[number])
    }

    /// Decode a hash into its numbers.
    ///
    /// An empty hash decodes to an empty vector (`Ok(vec![])`).
    ///
    /// # Errors
    ///
    /// Returns [`HashidsError::InvalidHash`] when the hash contains a
    /// character outside this codec's alphabet, is malformed, overflows
    /// `u64`, or does not re-encode to the same string (which catches a wrong
    /// salt, wrong minimum length or wrong alphabet).
    pub fn decode(&self, hash: &str) -> Result<Vec<u64>, HashidsError> {
        if hash.is_empty() {
            return Ok(Vec::new());
        }

        let chars: Vec<char> = hash.chars().collect();
        if chars
            .iter()
            .any(|character| !self.allowed.contains(character))
        {
            return Err(HashidsError::InvalidHash);
        }

        let guard_parts: Vec<&[char]> = chars
            .split(|character| self.guard_set.contains(character))
            .collect();
        let split_index = if guard_parts.len() == 3 || guard_parts.len() == 2 {
            1
        } else {
            0
        };
        let breakdown = guard_parts
            .get(split_index)
            .copied()
            .ok_or(HashidsError::InvalidHash)?;
        let lottery = *breakdown.first().ok_or(HashidsError::InvalidHash)?;
        let rest = &breakdown[1..];

        let sub_ids: Vec<&[char]> = rest
            .split(|character| self.sep_set.contains(character))
            .collect();

        let mut last_alphabet = self.alphabet.clone();
        let mut result: Vec<u64> = Vec::with_capacity(sub_ids.len());

        for sub_id in sub_ids {
            let mut buffer: Vec<char> =
                Vec::with_capacity(1 + self.salt.len() + last_alphabet.len());
            buffer.push(lottery);
            buffer.extend_from_slice(&self.salt);
            buffer.extend_from_slice(&last_alphabet);
            let salt_len = last_alphabet.len();
            let salt_slice: &[char] = &buffer[..buffer.len().min(salt_len)];

            let next_alphabet = shuffle(&last_alphabet, salt_slice);
            let value = from_alphabet(sub_id, &next_alphabet)?;
            result.push(value);
            last_alphabet = next_alphabet;
        }

        // Any tampering (or a mismatched codec) breaks the re-encode check.
        if self.encode_chars(&result) != hash {
            return Err(HashidsError::InvalidHash);
        }

        Ok(result)
    }

    /// Decode a hash that must contain exactly one number.
    ///
    /// # Errors
    ///
    /// Returns [`HashidsError::InvalidHash`] when the hash is invalid or
    /// decodes to zero or more than one number.
    pub fn decode_one(&self, hash: &str) -> Result<u64, HashidsError> {
        let mut numbers = self.decode(hash)?;
        if numbers.len() == 1 {
            Ok(numbers.remove(0))
        } else {
            Err(HashidsError::InvalidHash)
        }
    }

    fn encode_chars(&self, numbers: &[u64]) -> String {
        let mut alphabet = self.alphabet.clone();
        let seps = &self.seps;
        let guards = &self.guards;

        let mut numbers_id_int: u64 = 0;
        for (index, &number) in numbers.iter().enumerate() {
            let divisor = 100u64.wrapping_add(index as u64);
            numbers_id_int = numbers_id_int.wrapping_add(number % divisor);
        }

        let lottery_index = (numbers_id_int % alphabet.len() as u64) as usize;
        let lottery = alphabet[lottery_index];
        let mut ret: Vec<char> = vec![lottery];

        for (index, &number) in numbers.iter().enumerate() {
            let mut buffer: Vec<char> = Vec::with_capacity(1 + self.salt.len() + alphabet.len());
            buffer.push(lottery);
            buffer.extend_from_slice(&self.salt);
            buffer.extend_from_slice(&alphabet);

            alphabet = shuffle(&alphabet, &buffer);
            let last = to_alphabet(number, &alphabet);
            let first_code = last[0] as u32 as u64;
            ret.extend_from_slice(&last);

            if index + 1 < numbers.len() {
                let char_code = first_code.wrapping_add(index as u64).max(1);
                let extra_number = number % char_code;
                let sep_index = (extra_number % seps.len() as u64) as usize;
                ret.push(seps[sep_index]);
            }
        }

        if ret.len() < self.min_length {
            let prefix_index =
                (numbers_id_int.wrapping_add(ret[0] as u32 as u64)) % guards.len() as u64;
            ret.insert(0, guards[prefix_index as usize]);

            if ret.len() < self.min_length {
                let suffix_index =
                    (numbers_id_int.wrapping_add(ret[2] as u32 as u64)) % guards.len() as u64;
                ret.push(guards[suffix_index as usize]);
            }
        }

        let half_length = alphabet.len() / 2;
        while ret.len() < self.min_length {
            alphabet = shuffle(&alphabet, &alphabet);

            let mut padded: Vec<char> = Vec::with_capacity(ret.len() + alphabet.len());
            padded.extend_from_slice(&alphabet[half_length..]);
            padded.extend_from_slice(&ret);
            padded.extend_from_slice(&alphabet[..half_length]);
            ret = padded;

            if ret.len() > self.min_length {
                let excess = ret.len() - self.min_length;
                let half_of_excess = excess / 2;
                ret = ret[half_of_excess..half_of_excess + self.min_length].to_vec();
            }
        }

        ret.into_iter().collect()
    }
}

impl Default for Hashids {
    fn default() -> Self {
        Hashids::default()
    }
}

/// Consistent shuffle with a salt, exactly as in the reference Hashids
/// implementations.
fn shuffle(alphabet: &[char], salt: &[char]) -> Vec<char> {
    let mut transformed = alphabet.to_vec();
    if salt.is_empty() {
        return transformed;
    }

    let salt_len = salt.len();
    let mut p: u64 = 0;
    let mut v: usize = 0;
    let mut i = transformed.len().saturating_sub(1);

    while i > 0 {
        v %= salt_len;
        let integer = salt[v] as u32 as u64;
        p = p.wrapping_add(integer);
        let j = (integer.wrapping_add(v as u64).wrapping_add(p) % i as u64) as usize;
        transformed.swap(i, j);
        i -= 1;
        v = v.wrapping_add(1);
    }

    transformed
}

/// Convert a number to its alphabet digits, most significant digit first.
/// Zero encodes as the single character `alphabet[0]`.
fn to_alphabet(mut value: u64, alphabet: &[char]) -> Vec<char> {
    let mut id = Vec::new();
    let base = alphabet.len() as u64;
    loop {
        id.push(alphabet[(value % base) as usize]);
        value /= base;
        if value == 0 {
            break;
        }
    }
    id.reverse();
    id
}

/// Decode alphabet digits back into a number, returning `InvalidHash` when a
/// character is not in the alphabet or the value does not fit in `u64`.
fn from_alphabet(input: &[char], alphabet: &[char]) -> Result<u64, HashidsError> {
    let base = alphabet.len() as u64;
    let mut carry: u64 = 0;
    for &character in input {
        let index = alphabet
            .iter()
            .position(|&candidate| candidate == character)
            .ok_or(HashidsError::InvalidHash)? as u64;
        carry = carry
            .checked_mul(base)
            .and_then(|value| value.checked_add(index))
            .ok_or(HashidsError::InvalidHash)?;
    }
    Ok(carry)
}
