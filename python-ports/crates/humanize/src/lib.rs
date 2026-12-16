#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Human-readable formatting for numbers, byte sizes and time deltas.
//!
//! This crate ports the formatting helpers of the Python
//! [`humanize`](https://pypi.org/project/humanize/) package. Rules and
//! thresholds are pinned by the workspace contract, so the output is
//! deterministic and locale-independent: English words, `,` thousands
//! separator and `.` decimal point.
//!
//! ```
//! use humanize::{
//!     apnumber, intcomma, intword, naturaldelta, naturalsize, naturaltime, ordinal,
//! };
//!
//! assert_eq!(intcomma(1_234_567), "1,234,567");
//! assert_eq!(intword(1_234_567), "1.2 million");
//! assert_eq!(ordinal(21), "21st");
//! assert_eq!(apnumber(7), "seven");
//! assert_eq!(naturalsize(1500.0, false), "1.5 kB");
//! assert_eq!(naturalsize(1500.0, true), "1.5 KiB");
//! assert_eq!(naturaldelta(3600.0), "an hour");
//! assert_eq!(naturaltime(-7200.0), "2 hours ago");
//! ```
//!
//! # Limits
//!
//! - English only. There are no locales, custom separators or custom units.
//! - [`naturaldelta`] and [`naturaltime`] work on a plain number of seconds.
//!   They have no reference date, so months are always 30 days and years are
//!   always 365 days (no calendar or leap-year logic).
//! - Non-finite floating point inputs never panic: [`naturalsize`] returns
//!   `"NaN Bytes"`, `"inf Bytes"` or `"-inf Bytes"`, [`naturaldelta`] returns
//!   `"0 seconds"` and [`naturaltime`] returns `"now"`.
//! - [`intword`] stops at quintillion (10^18). Every `i64` value fits in that
//!   range.

/// Scale names and values used by [`intword`], smallest first.
const SCALES: [(&str, u128); 6] = [
    ("thousand", 1_000),
    ("million", 1_000_000),
    ("billion", 1_000_000_000),
    ("trillion", 1_000_000_000_000),
    ("quadrillion", 1_000_000_000_000_000),
    ("quintillion", 1_000_000_000_000_000_000),
];

/// Decimal byte units (`base = 1000`).
const DECIMAL_UNITS: [&str; 9] = ["B", "kB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];

/// Binary byte units (`base = 1024`).
const BINARY_UNITS: [&str; 9] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB", "ZiB", "YiB"];

/// Formats an integer with `,` thousands separators.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::intcomma(1_234_567), "1,234,567");
/// assert_eq!(humanize::intcomma(-1234), "-1,234");
/// assert_eq!(humanize::intcomma(0), "0");
/// ```
#[must_use]
pub fn intcomma(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let grouped = group_thousands(&digits);
    if value < 0 {
        let mut out = String::with_capacity(grouped.len() + 1);
        out.push('-');
        out.push_str(&grouped);
        out
    } else {
        grouped
    }
}

/// Inserts a comma every three digits of an ASCII digit string.
fn group_thousands(digits: &str) -> String {
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Rounds `abs * 10 / scale` half away from zero using integer arithmetic.
///
/// `abs` is at most `i64::MAX` (about 9.2e18), so `abs * 10` fits in `u128`
/// and every scale is even, which makes the halfway case exact.
fn rounded_tenths(abs: u128, scale: u128) -> u128 {
    (abs * 10 + scale / 2) / scale
}

/// Formats a number in words with a one-decimal scale (`1.2 million`).
///
/// Values with an absolute value below 1000 are formatted with [`intcomma`].
/// Larger values use the largest scale not exceeding the value and one
/// decimal place, rounded half away from zero. If rounding reaches `1000.0`
/// of a scale, the next scale is used (`999_999` becomes `"1.0 million"`).
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::intword(100), "100");
/// assert_eq!(humanize::intword(1000), "1.0 thousand");
/// assert_eq!(humanize::intword(1_234_567), "1.2 million");
/// assert_eq!(humanize::intword(-2_500_000), "-2.5 million");
/// assert_eq!(humanize::intword(1_250_000), "1.3 million");
/// ```
#[must_use]
pub fn intword(value: i64) -> String {
    let abs = u128::from(value.unsigned_abs());
    if abs < 1000 {
        return intcomma(value);
    }

    let mut idx = 0usize;
    while idx + 1 < SCALES.len() && abs >= SCALES[idx + 1].1 {
        idx += 1;
    }
    let mut tenths = rounded_tenths(abs, SCALES[idx].1);
    while tenths >= 10_000 && idx + 1 < SCALES.len() {
        idx += 1;
        tenths = rounded_tenths(abs, SCALES[idx].1);
    }

    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}{}.{} {}", tenths / 10, tenths % 10, SCALES[idx].0)
}

/// Returns the English ordinal suffix (`st`, `nd`, `rd`, `th`) for a value.
fn ordinal_suffix(value: i64) -> &'static str {
    let last_two = value.unsigned_abs() % 100;
    if (11..=13).contains(&last_two) {
        return "th";
    }
    match last_two % 10 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    }
}

/// Converts an integer to its ordinal (`1st`, `2nd`, `3rd`, `11th`, `-1st`).
///
/// The suffix depends on the last two digits of the absolute value, so `11`,
/// `12` and `13` take `th`. No thousands separators are inserted.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::ordinal(1), "1st");
/// assert_eq!(humanize::ordinal(2), "2nd");
/// assert_eq!(humanize::ordinal(3), "3rd");
/// assert_eq!(humanize::ordinal(11), "11th");
/// assert_eq!(humanize::ordinal(21), "21st");
/// assert_eq!(humanize::ordinal(-1), "-1st");
/// ```
#[must_use]
pub fn ordinal(value: i64) -> String {
    format!("{value}{}", ordinal_suffix(value))
}

/// Spells out the numbers 0 to 9 as words and leaves all other values as
/// decimal digits.
///
/// This is the Associated Press style helper from python-humanize.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::apnumber(0), "zero");
/// assert_eq!(humanize::apnumber(4), "four");
/// assert_eq!(humanize::apnumber(9), "nine");
/// assert_eq!(humanize::apnumber(10), "10");
/// assert_eq!(humanize::apnumber(-1), "-1");
/// ```
#[must_use]
pub fn apnumber(value: i64) -> String {
    const WORDS: [&str; 10] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    match value {
        0..=9 => WORDS[value as usize].to_string(),
        _ => value.to_string(),
    }
}

/// Formats a byte count with decimal (1000-based) or binary (1024-based)
/// units.
///
/// With `binary = false` the units are `B`, `kB`, `MB`, `GB`, `TB`, `PB`,
/// `EB`, `ZB`, `YB` and the base is 1000. With `binary = true` the units are
/// `B`, `KiB`, `MiB`, `GiB`, `TiB`, `PiB`, `EiB`, `ZiB`, `YiB` and the base is
/// 1024.
///
/// Values below the base (in absolute value) are rounded to a whole number of
/// bytes with no decimals: `"1 Byte"` for one byte, `"N Bytes"` otherwise.
/// Larger values are printed with one decimal place. Negative values keep a
/// leading `-`, except values that round to zero bytes (`-0.4` gives
/// `"0 Bytes"`). Values above the largest unit (`YB` or `YiB`) keep that unit
/// and grow numerically, for example `1e30` decimal gives `"1000000.0 YB"`.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::naturalsize(0.0, false), "0 Bytes");
/// assert_eq!(humanize::naturalsize(1.0, false), "1 Byte");
/// assert_eq!(humanize::naturalsize(1500.0, false), "1.5 kB");
/// assert_eq!(humanize::naturalsize(1024.0, false), "1.0 kB");
/// assert_eq!(humanize::naturalsize(1024.0, true), "1.0 KiB");
/// assert_eq!(humanize::naturalsize(1500.0, true), "1.5 KiB");
/// assert_eq!(humanize::naturalsize(-1500.0, false), "-1.5 kB");
/// ```
#[must_use]
pub fn naturalsize(value: f64, binary: bool) -> String {
    let (base, units) = if binary {
        (1024.0_f64, &BINARY_UNITS)
    } else {
        (1000.0_f64, &DECIMAL_UNITS)
    };

    if value.is_nan() {
        return "NaN Bytes".to_string();
    }
    if value.is_infinite() {
        return if value < 0.0 {
            "-inf Bytes".to_string()
        } else {
            "inf Bytes".to_string()
        };
    }

    let negative = value < 0.0;
    let mut size = value.abs();

    if size < base {
        let rounded = size.round();
        // Do not print a negative sign for values that round to zero bytes.
        let sign = if negative && rounded != 0.0 { "-" } else { "" };
        let unit = if rounded == 1.0 { "Byte" } else { "Bytes" };
        return format!("{sign}{rounded:.0} {unit}");
    }

    let mut idx = 0usize;
    while size >= base && idx + 1 < units.len() {
        size /= base;
        idx += 1;
    }
    let sign = if negative { "-" } else { "" };
    format!("{sign}{size:.1} {}", units[idx])
}

/// Rounds a non-negative count down to a whole number, half away from zero.
///
/// The input is a quotient of non-negative finite floats, so this delegates
/// to `f64::round` (which rounds half-way cases away from zero).
fn round_count(value: f64) -> u64 {
    value.round() as u64
}

/// Formats a duration in whole seconds as a human-readable phrase.
///
/// The sign is ignored. The absolute value is rounded to whole seconds first
/// (half away from zero), then these thresholds apply:
///
/// | Rounded seconds | Result |
/// |---|---|
/// | `< 1` | `"0 seconds"` |
/// | `1` | `"a second"` |
/// | `2..=59` | `"N seconds"` |
/// | `< 120` | `"a minute"` |
/// | `< 3600` | rounded minutes, `"a minute"` when the count is 1 |
/// | `< 7200` | `"an hour"` |
/// | `< 86_400` | rounded hours, `"an hour"` when the count is 1 |
/// | `< 172_800` | `"a day"` |
/// | `< 2_592_000` (30 days) | rounded days, `"a day"` when the count is 1 |
/// | `< 5_184_000` (60 days) | `"a month"` |
/// | `< 31_536_000` (365 days) | rounded 30-day months, `"a month"` when the count is 1 |
/// | `< 63_072_000` (730 days) | `"a year"` |
/// | otherwise | rounded 365-day years, `"a year"` when the count is 1 |
///
/// Minutes, hours, days, months and years are rounded half away from zero at
/// their division. Because the thresholds are fixed, `3599` seconds gives
/// `"60 minutes"` and `86_399` seconds gives `"24 hours"`. Very large finite
/// inputs above the `u64` range print their rounded floating-point year count
/// without saturating at `u64::MAX`.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::naturaldelta(0.0), "0 seconds");
/// assert_eq!(humanize::naturaldelta(1.0), "a second");
/// assert_eq!(humanize::naturaldelta(45.0), "45 seconds");
/// assert_eq!(humanize::naturaldelta(60.0), "a minute");
/// assert_eq!(humanize::naturaldelta(-120.0), "2 minutes");
/// assert_eq!(humanize::naturaldelta(3600.0), "an hour");
/// assert_eq!(humanize::naturaldelta(7200.0), "2 hours");
/// assert_eq!(humanize::naturaldelta(86_400.0), "a day");
/// assert_eq!(humanize::naturaldelta(2_592_000.0), "a month");
/// assert_eq!(humanize::naturaldelta(31_536_000.0), "a year");
/// ```
#[must_use]
pub fn naturaldelta(seconds: f64) -> String {
    if !seconds.is_finite() {
        return "0 seconds".to_string();
    }

    // Whole seconds, half away from zero.
    let secs = seconds.abs().round();

    if secs < 1.0 {
        return "0 seconds".to_string();
    }
    if secs < 60.0 {
        return if secs == 1.0 {
            "a second".to_string()
        } else {
            format!("{} seconds", secs as u64)
        };
    }
    if secs < 120.0 {
        return "a minute".to_string();
    }
    if secs < 3600.0 {
        let minutes = round_count(secs / 60.0);
        return if minutes == 1 {
            "a minute".to_string()
        } else {
            format!("{minutes} minutes")
        };
    }
    if secs < 7200.0 {
        return "an hour".to_string();
    }
    if secs < 86_400.0 {
        let hours = round_count(secs / 3600.0);
        return if hours == 1 {
            "an hour".to_string()
        } else {
            format!("{hours} hours")
        };
    }
    if secs < 172_800.0 {
        return "a day".to_string();
    }
    if secs < 2_592_000.0 {
        let days = round_count(secs / 86_400.0);
        return if days == 1 {
            "a day".to_string()
        } else {
            format!("{days} days")
        };
    }
    if secs < 5_184_000.0 {
        return "a month".to_string();
    }
    if secs < 31_536_000.0 {
        let months = round_count(secs / 2_592_000.0);
        return if months == 1 {
            "a month".to_string()
        } else {
            format!("{months} months")
        };
    }
    if secs < 63_072_000.0 {
        return "a year".to_string();
    }

    let years = (secs / 31_536_000.0).round();
    if years == 1.0 {
        "a year".to_string()
    } else {
        format!("{years:.0} years")
    }
}

/// Formats a signed offset in seconds as a relative time phrase.
///
/// An absolute value below 1 second is `"now"`. Future offsets are prefixed
/// with `"in "` and past offsets are suffixed with `" ago"`, using
/// [`naturaldelta`] for the phrase in between.
///
/// # Examples
///
/// ```
/// assert_eq!(humanize::naturaltime(0.4), "now");
/// assert_eq!(humanize::naturaltime(60.0), "in a minute");
/// assert_eq!(humanize::naturaltime(3600.0), "in an hour");
/// assert_eq!(humanize::naturaltime(-120.0), "2 minutes ago");
/// assert_eq!(humanize::naturaltime(-7200.0), "2 hours ago");
/// ```
#[must_use]
pub fn naturaltime(seconds: f64) -> String {
    if !seconds.is_finite() {
        return "now".to_string();
    }
    if seconds.abs() < 1.0 {
        return "now".to_string();
    }
    if seconds > 0.0 {
        format!("in {}", naturaldelta(seconds))
    } else {
        format!("{} ago", naturaldelta(seconds))
    }
}
