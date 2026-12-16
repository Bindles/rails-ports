#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Typed coercions and constraints shaped like the dry-types gem.
//!
//! ```
//! use dry_types::{min_length, to_bool, to_integer, TypeError};
//!
//! assert_eq!(to_integer(" 42 "), Ok(42));
//! assert_eq!(to_bool("yes"), Ok(true));
//! assert_eq!(min_length("hi", 3), Err(TypeError::TooShort(3)));
//! ```

/// Errors returned by coercions and constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    /// The trimmed input is empty.
    Blank,
    /// The input is not a valid signed 64-bit integer.
    NotAnInteger,
    /// The input cannot be parsed as a floating-point number.
    NotAFloat,
    /// The input is not one of the accepted boolean words or digits.
    NotABoolean,
    /// The parsed float is `NaN`, positive infinity, or negative infinity.
    NotFinite,
    /// The string has fewer characters than the required minimum.
    TooShort(usize),
    /// The string has more characters than the allowed maximum.
    TooLong(usize),
    /// The integer is smaller than the required minimum.
    TooSmall(i64),
    /// The integer is larger than the allowed maximum.
    TooLarge(i64),
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blank => f.write_str("value is blank"),
            Self::NotAnInteger => f.write_str("value is not an integer"),
            Self::NotAFloat => f.write_str("value is not a float"),
            Self::NotABoolean => f.write_str("value is not a boolean"),
            Self::NotFinite => f.write_str("float is not finite"),
            Self::TooShort(min) => write!(f, "value is shorter than {min}"),
            Self::TooLong(max) => write!(f, "value is longer than {max}"),
            Self::TooSmall(min) => write!(f, "value is smaller than {min}"),
            Self::TooLarge(max) => write!(f, "value is larger than {max}"),
        }
    }
}

impl std::error::Error for TypeError {}

/// Reject an empty or whitespace-only string. Returns the original string.
pub fn filled(input: &str) -> Result<&str, TypeError> {
    if input.trim().is_empty() {
        Err(TypeError::Blank)
    } else {
        Ok(input)
    }
}

/// Coerce a trimmed string into an `i64`.
pub fn to_integer(input: &str) -> Result<i64, TypeError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(TypeError::Blank);
    }
    trimmed.parse::<i64>().map_err(|_| TypeError::NotAnInteger)
}

/// Coerce a trimmed string into a finite `f64`.
pub fn to_float(input: &str) -> Result<f64, TypeError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(TypeError::Blank);
    }
    let value = trimmed.parse::<f64>().map_err(|_| TypeError::NotAFloat)?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(TypeError::NotFinite)
    }
}

/// Coerce common boolean words and digits (`true/false`, `1/0`, `yes/no`, `on/off`, `t/f`).
pub fn to_bool(input: &str) -> Result<bool, TypeError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(TypeError::Blank);
    }
    let words = |values: &[&str]| values.iter().any(|word| trimmed.eq_ignore_ascii_case(word));
    if words(&["true", "1", "yes", "on", "t"]) {
        Ok(true)
    } else if words(&["false", "0", "no", "off", "f"]) {
        Ok(false)
    } else {
        Err(TypeError::NotABoolean)
    }
}

/// Require at least `min` characters (Unicode scalar values).
pub fn min_length(value: &str, min: usize) -> Result<&str, TypeError> {
    if value.chars().count() < min {
        Err(TypeError::TooShort(min))
    } else {
        Ok(value)
    }
}

/// Require at most `max` characters (Unicode scalar values).
pub fn max_length(value: &str, max: usize) -> Result<&str, TypeError> {
    if value.chars().count() > max {
        Err(TypeError::TooLong(max))
    } else {
        Ok(value)
    }
}

/// Require `value >= min`.
pub fn min_integer(value: i64, min: i64) -> Result<i64, TypeError> {
    if value < min {
        Err(TypeError::TooSmall(min))
    } else {
        Ok(value)
    }
}

/// Require `value <= max`.
pub fn max_integer(value: i64, max: i64) -> Result<i64, TypeError> {
    if value > max {
        Err(TypeError::TooLarge(max))
    } else {
        Ok(value)
    }
}
