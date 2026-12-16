//! Password strength policy with common-password, repeat and sequence checks,
//! shaped like the Ruby [`strong_password`](https://github.com/bdmac/strong_password)
//! gem.
//!
//! A [`PasswordPolicy`] describes the minimum rules. [`PasswordPolicy::validate`]
//! collects every failure in a fixed order and, when the password passes,
//! returns a [`PasswordScore`] from 0 to 4.
//!
//! ```
//! use strong_password::{PasswordError, PasswordPolicy};
//!
//! let policy = PasswordPolicy::new();
//! let score = policy.validate("Correct-Horse-9-Battery").expect("valid password");
//! assert_eq!(score.value(), 4);
//!
//! let errors = policy.validate("password").unwrap_err();
//! assert!(errors.contains(&PasswordError::TooShort { min: 12, actual: 8 }));
//! assert!(errors.contains(&PasswordError::CommonPassword));
//! ```
//!
//! # Limits
//!
//! - Only ASCII letters and digits count as the lowercase, uppercase and number
//!   classes. Any other character, including a non-ASCII letter, counts as a
//!   symbol.
//! - Common-password matching is an exact comparison against the built-in list
//!   in [`COMMON_PASSWORDS`] after Unicode lowercasing; it does not check
//!   substrings, dictionary transforms or data breaches.
//! - The sequential-run check only finds runs of four or more ASCII letters
//!   (case-insensitive) or ASCII digits in ascending or descending order.
//! - Scoring is a small deterministic function of length and class count; it is
//!   not an entropy estimator.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

pub use common::COMMON_PASSWORDS;

use std::collections::HashSet;
use std::fmt;

/// Policy for password length, character classes and weak-pattern checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordPolicy {
    /// Minimum accepted length in Unicode scalar values. Default: 12.
    pub min_length: usize,
    /// Maximum accepted length in Unicode scalar values. Default: 128.
    pub max_length: usize,
    /// Require at least one ASCII lowercase letter. Default: `true`.
    pub require_lowercase: bool,
    /// Require at least one ASCII uppercase letter. Default: `true`.
    pub require_uppercase: bool,
    /// Require at least one ASCII digit. Default: `true`.
    pub require_number: bool,
    /// Require at least one symbol (a character outside ASCII letters/digits).
    /// Default: `false`.
    pub require_symbol: bool,
    /// Reject exact common passwords after lowercasing. Default: `true`.
    pub reject_common: bool,
    /// Maximum allowed run of the same character. Default: 3; `0` disables.
    pub max_consecutive_repeats: usize,
    /// Reject runs of four or more sequential letters or digits. Default: `true`.
    pub reject_sequences: bool,
    /// Minimum number of distinct characters. Default: 6; `0` disables.
    pub min_unique_chars: usize,
}

impl Default for PasswordPolicy {
    fn default() -> Self {
        Self {
            min_length: 12,
            max_length: 128,
            require_lowercase: true,
            require_uppercase: true,
            require_number: true,
            require_symbol: false,
            reject_common: true,
            max_consecutive_repeats: 3,
            reject_sequences: true,
            min_unique_chars: 6,
        }
    }
}

impl PasswordPolicy {
    /// Create a policy with the default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the minimum accepted length.
    pub fn min_length(mut self, n: usize) -> Self {
        self.min_length = n;
        self
    }

    /// Set the maximum accepted length.
    pub fn max_length(mut self, n: usize) -> Self {
        self.max_length = n;
        self
    }

    /// Require or allow lowercase letters.
    pub fn require_lowercase(mut self, yes: bool) -> Self {
        self.require_lowercase = yes;
        self
    }

    /// Require or allow uppercase letters.
    pub fn require_uppercase(mut self, yes: bool) -> Self {
        self.require_uppercase = yes;
        self
    }

    /// Require or allow digits.
    pub fn require_number(mut self, yes: bool) -> Self {
        self.require_number = yes;
        self
    }

    /// Require or allow symbols.
    pub fn require_symbol(mut self, yes: bool) -> Self {
        self.require_symbol = yes;
        self
    }

    /// Enable or disable the common-password list.
    pub fn reject_common(mut self, yes: bool) -> Self {
        self.reject_common = yes;
        self
    }

    /// Set the maximum run of equal characters; `0` disables the check.
    pub fn max_consecutive_repeats(mut self, n: usize) -> Self {
        self.max_consecutive_repeats = n;
        self
    }

    /// Enable or disable the sequential-run check.
    pub fn reject_sequences(mut self, yes: bool) -> Self {
        self.reject_sequences = yes;
        self
    }

    /// Set the minimum number of distinct characters; `0` disables the check.
    pub fn min_unique_chars(mut self, n: usize) -> Self {
        self.min_unique_chars = n;
        self
    }

    /// Validate `password` against this policy.
    ///
    /// All failures are collected in this order: length (`TooShort` then
    /// `TooLong`), missing classes (lowercase, uppercase, number, symbol),
    /// common password, too few unique characters, consecutive repeat, and
    /// sequential run. Returns the score only when no check fails.
    pub fn validate(&self, password: &str) -> Result<PasswordScore, PasswordErrors> {
        let chars: Vec<char> = password.chars().collect();
        let length = chars.len();
        let mut errors = Vec::new();

        if length < self.min_length {
            errors.push(PasswordError::TooShort {
                min: self.min_length,
                actual: length,
            });
        }
        if length > self.max_length {
            errors.push(PasswordError::TooLong {
                max: self.max_length,
                actual: length,
            });
        }

        let has_lowercase = chars.iter().any(char::is_ascii_lowercase);
        let has_uppercase = chars.iter().any(char::is_ascii_uppercase);
        let has_number = chars.iter().any(char::is_ascii_digit);
        let has_symbol = chars.iter().any(|ch| !ch.is_ascii_alphanumeric());

        if self.require_lowercase && !has_lowercase {
            errors.push(PasswordError::MissingLowercase);
        }
        if self.require_uppercase && !has_uppercase {
            errors.push(PasswordError::MissingUppercase);
        }
        if self.require_number && !has_number {
            errors.push(PasswordError::MissingNumber);
        }
        if self.require_symbol && !has_symbol {
            errors.push(PasswordError::MissingSymbol);
        }

        if self.reject_common {
            let lowered = password.to_lowercase();
            if COMMON_PASSWORDS.iter().any(|common| *common == lowered) {
                errors.push(PasswordError::CommonPassword);
            }
        }

        if self.min_unique_chars > 0 {
            let unique = chars.iter().copied().collect::<HashSet<_>>().len();
            if unique < self.min_unique_chars {
                errors.push(PasswordError::TooFewUniqueChars {
                    min: self.min_unique_chars,
                    actual: unique,
                });
            }
        }

        if self.max_consecutive_repeats > 0 && has_long_repeat(&chars, self.max_consecutive_repeats)
        {
            errors.push(PasswordError::ConsecutiveRepeat {
                max: self.max_consecutive_repeats,
            });
        }

        if self.reject_sequences && has_sequence_run(&chars) {
            errors.push(PasswordError::SequentialRun);
        }

        if errors.is_empty() {
            let classes = [has_lowercase, has_uppercase, has_number, has_symbol]
                .into_iter()
                .filter(|present| *present)
                .count();
            let score = if length >= 16 && classes >= 3 {
                4
            } else if length >= 12 && classes >= 3 {
                3
            } else if length >= 10 {
                2
            } else if length >= 8 {
                1
            } else {
                0
            };
            Ok(PasswordScore(score))
        } else {
            Err(PasswordErrors { errors })
        }
    }
}

/// Score returned for a password that passes the policy, from 0 to 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PasswordScore(u8);

impl PasswordScore {
    /// Numeric score in `0..=4`.
    pub fn value(self) -> u8 {
        self.0
    }
}

impl fmt::Display for PasswordScore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// One failed password-policy check.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PasswordError {
    /// Password is shorter than the minimum.
    #[error("password is too short: minimum {min}, got {actual}")]
    TooShort {
        /// Minimum allowed length.
        min: usize,
        /// Actual length.
        actual: usize,
    },
    /// Password is longer than the maximum.
    #[error("password is too long: maximum {max}, got {actual}")]
    TooLong {
        /// Maximum allowed length.
        max: usize,
        /// Actual length.
        actual: usize,
    },
    /// No lowercase letter was found.
    #[error("password must contain a lowercase letter")]
    MissingLowercase,
    /// No uppercase letter was found.
    #[error("password must contain an uppercase letter")]
    MissingUppercase,
    /// No digit was found.
    #[error("password must contain a number")]
    MissingNumber,
    /// No symbol was found.
    #[error("password must contain a symbol")]
    MissingSymbol,
    /// The password is in the common-password list.
    #[error("password is too common")]
    CommonPassword,
    /// Too few distinct characters.
    #[error("password needs at least {min} unique characters, got {actual}")]
    TooFewUniqueChars {
        /// Minimum distinct characters.
        min: usize,
        /// Actual distinct characters.
        actual: usize,
    },
    /// A character repeats too many times in a row.
    #[error("password repeats a character more than {max} times in a row")]
    ConsecutiveRepeat {
        /// Maximum allowed run.
        max: usize,
    },
    /// A sequential run of four or more letters or digits was found.
    #[error("password contains a sequential run")]
    SequentialRun,
}

/// All failed checks for one password, in validation order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordErrors {
    errors: Vec<PasswordError>,
}

impl PasswordErrors {
    /// Failed checks in validation order.
    pub fn errors(&self) -> &[PasswordError] {
        &self.errors
    }

    /// Number of failed checks.
    pub fn len(&self) -> usize {
        self.errors.len()
    }

    /// Whether there are no failed checks.
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    /// Whether this result contains an equal error.
    pub fn contains(&self, error: &PasswordError) -> bool {
        self.errors.contains(error)
    }
}

impl fmt::Display for PasswordErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let messages = self
            .errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        write!(f, "{}", messages.join("; "))
    }
}

impl std::error::Error for PasswordErrors {}

fn has_long_repeat(chars: &[char], max: usize) -> bool {
    let mut run = 0usize;
    let mut previous: Option<char> = None;
    for &ch in chars {
        if previous == Some(ch) {
            run += 1;
        } else {
            previous = Some(ch);
            run = 1;
        }
        if run > max {
            return true;
        }
    }
    false
}

fn class_and_value(ch: char) -> Option<(u8, i16)> {
    if ch.is_ascii_lowercase() {
        Some((0, i16::from(ch as u8 - b'a')))
    } else if ch.is_ascii_uppercase() {
        Some((0, i16::from(ch as u8 - b'A')))
    } else if ch.is_ascii_digit() {
        Some((1, i16::from(ch as u8 - b'0')))
    } else {
        None
    }
}

fn has_sequence_run(chars: &[char]) -> bool {
    if chars.len() < 4 {
        return false;
    }
    let mapped: Vec<Option<(u8, i16)>> = chars.iter().map(|&ch| class_and_value(ch)).collect();
    mapped.windows(4).any(|window| {
        let (Some(first), Some(second), Some(third), Some(fourth)) =
            (window[0], window[1], window[2], window[3])
        else {
            return false;
        };
        if first.0 != second.0 || first.0 != third.0 || first.0 != fourth.0 {
            return false;
        }
        let step1 = second.1 - first.1;
        let step2 = third.1 - second.1;
        let step3 = fourth.1 - third.1;
        step1 == step2 && step2 == step3 && (step1 == 1 || step1 == -1)
    })
}
