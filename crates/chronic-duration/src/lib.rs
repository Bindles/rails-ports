//! Human duration parsing and formatting in Rust, shaped like the
//! `chronic_duration` gem.
//!
//! Parse strings like `"1h30m"`, `"1 hour and 30 minutes"`, `"1.5h"` or
//! `"1:30:00"` into seconds, and format seconds as short (`"1h 30m"`), long
//! (`"1 hour, 30 minutes"`) or clock (`"1:30:00"`) output.
//!
//! ```
//! use chronic_duration::{format_clock, format_long, format_short, parse};
//!
//! assert_eq!(parse("1 hour and 30 minutes").unwrap(), 5400.0);
//! assert_eq!(parse("1:30:00").unwrap(), 5400.0);
//! assert_eq!(format_short(5400.0), "1h 30m");
//! assert_eq!(format_long(5400.0), "1 hour, 30 minutes");
//! assert_eq!(format_clock(5400), "1:30:00");
//! assert_eq!(parse(&format_long(90_061.0)).unwrap(), 90_061.0);
//! ```
//!
//! # Grammar
//!
//! - Optional leading `+` or `-` applies to the whole value.
//! - Terms are `<number>` (integer or decimal) followed by an optional space
//!   and a unit. Terms may be compact (`1h30m`) or separated by whitespace,
//!   commas and the word `and`.
//! - Units (case-insensitive): `s/sec/secs/second/seconds`,
//!   `m/min/mins/minute/minutes`, `h/hr/hrs/hour/hours`, `d/day/days`,
//!   `w/wk/wks/week/weeks`, `mo/month/months` (30 days), `y/yr/yrs/year/years`
//!   (365 days). Repeated units sum.
//! - Clock form: `H:MM:SS` (minutes and seconds 0..=59) or `MM:SS`
//!   (seconds 0..=59; minutes unbounded). `"1:30"` is 1 minute 30 seconds.
//! - Bare numbers without a unit are rejected.
//!
//! # Formatting
//!
//! `format_short` prints days/hours/minutes/seconds (`1d 1h 1m 1s`), omitting
//! zero components, with seconds shown up to millisecond precision.
//! `format_long` pluralizes units and joins with `", "`. `format_clock` prints
//! `hours:MM:SS` with hours unbounded. Values are rounded to the nearest
//! millisecond for `format_short`/`format_long`.
//!
//! # Limits
//!
//! - No months/years in formatted output (days absorb them).
//! - No weeks in formatted output.
//! - Negative fractions smaller than half a millisecond format as `0s`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use thiserror::Error;

const MS_PER_SECOND: u128 = 1_000;
const MS_PER_MINUTE: u128 = 60 * MS_PER_SECOND;
const MS_PER_HOUR: u128 = 60 * MS_PER_MINUTE;
const MS_PER_DAY: u128 = 24 * MS_PER_HOUR;

/// Errors returned by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DurationError {
    /// The input was empty or only whitespace.
    #[error("empty duration")]
    Empty,
    /// A number was malformed (for example `1.2.3h` or a numeric overflow).
    #[error("invalid number: {0}")]
    InvalidNumber(String),
    /// A unit word was not one of the known duration units.
    #[error("unknown unit: {0}")]
    UnknownUnit(String),
    /// The input did not match the duration grammar (bare number, trailing
    /// `and`, bad clock form, garbage, ...).
    #[error("invalid duration format: {0}")]
    InvalidFormat(String),
}

/// Parse a human duration into seconds.
///
/// See the crate docs for the grammar. A leading `-` negates the whole value;
/// a leading `+` is accepted and ignored.
pub fn parse(input: &str) -> Result<f64, DurationError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(DurationError::Empty);
    }
    let (negative, body) = if let Some(rest) = trimmed.strip_prefix('-') {
        (true, rest.trim_start())
    } else if let Some(rest) = trimmed.strip_prefix('+') {
        (false, rest.trim_start())
    } else {
        (false, trimmed)
    };
    if body.is_empty() {
        return Err(DurationError::InvalidFormat(input.to_string()));
    }
    let value = if body.contains(':') {
        parse_clock(body, input)?
    } else {
        parse_terms(body, input)?
    };
    if !value.is_finite() {
        return Err(DurationError::InvalidNumber(input.to_string()));
    }
    let signed = if negative { -value } else { value };
    Ok(if signed == 0.0 { 0.0 } else { signed })
}

fn parse_clock(body: &str, input: &str) -> Result<f64, DurationError> {
    let parts: Vec<&str> = body.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return Err(DurationError::InvalidFormat(input.to_string()));
    }
    let mut nums = [0u64; 3];
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(DurationError::InvalidFormat(input.to_string()));
        }
        nums[index] = part
            .parse::<u64>()
            .map_err(|_| DurationError::InvalidNumber((*part).to_string()))?;
    }
    if parts.len() == 2 {
        if nums[1] > 59 {
            return Err(DurationError::InvalidFormat(format!(
                "seconds out of range in `{input}`"
            )));
        }
        Ok(nums[0] as f64 * 60.0 + nums[1] as f64)
    } else {
        if nums[1] > 59 || nums[2] > 59 {
            return Err(DurationError::InvalidFormat(format!(
                "minutes or seconds out of range in `{input}`"
            )));
        }
        Ok(nums[0] as f64 * 3_600.0 + nums[1] as f64 * 60.0 + nums[2] as f64)
    }
}

struct Cursor<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Cursor<'a> {
        Cursor { text, pos: 0 }
    }

    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn at_end(&self) -> bool {
        self.pos >= self.text.len()
    }

    fn skip_spaces(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    /// True when the cursor is at the word `and` bounded by a delimiter
    /// (whitespace, comma or end of input).
    fn starts_with_and_word(&self) -> bool {
        let rest = &self.text[self.pos..];
        rest.len() >= 3
            && rest.as_bytes()[..3].eq_ignore_ascii_case(b"and")
            && rest[3..]
                .chars()
                .next()
                .is_none_or(|ch| ch.is_whitespace() || ch == ',')
    }

    /// Skip whitespace, commas and the connecting word `and`.
    /// Returns true when an `and` was consumed.
    fn skip_separators(&mut self) -> bool {
        let mut saw_and = false;
        loop {
            while let Some(ch) = self.peek() {
                if ch.is_whitespace() || ch == ',' {
                    self.pos += ch.len_utf8();
                } else {
                    break;
                }
            }
            if self.starts_with_and_word() {
                self.pos += 3;
                saw_and = true;
                continue;
            }
            break;
        }
        saw_and
    }

    fn take_bad_number(&mut self, start: usize) -> String {
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() || ch == '.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.text[start..self.pos].to_string()
    }

    fn parse_number(&mut self) -> Result<f64, DurationError> {
        let start = self.pos;
        let mut seen_digit = false;
        let mut seen_dot = false;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                seen_digit = true;
                self.pos += 1;
            } else if ch == '.' {
                if seen_dot {
                    return Err(DurationError::InvalidNumber(self.take_bad_number(start)));
                }
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if !seen_digit {
            return Err(DurationError::InvalidFormat(format!(
                "expected a number at position {} in `{}`",
                start, self.text
            )));
        }
        let slice = &self.text[start..self.pos];
        slice
            .parse::<f64>()
            .map_err(|_| DurationError::InvalidNumber(slice.to_string()))
    }

    fn parse_unit(&mut self) -> Result<String, DurationError> {
        let start = self.pos;
        if self.starts_with_and_word() {
            return Err(DurationError::InvalidFormat(format!(
                "missing unit at position {start} in `{}`",
                self.text
            )));
        }
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphabetic() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(DurationError::InvalidFormat(format!(
                "missing unit at position {} in `{}`",
                self.pos, self.text
            )));
        }
        Ok(self.text[start..self.pos].to_ascii_lowercase())
    }
}

fn unit_multiplier(unit: &str) -> Option<f64> {
    Some(match unit {
        "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
        "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
        "h" | "hr" | "hrs" | "hour" | "hours" => 3_600.0,
        "d" | "day" | "days" => 86_400.0,
        "w" | "wk" | "wks" | "week" | "weeks" => 604_800.0,
        "mo" | "month" | "months" => 2_592_000.0,
        "y" | "yr" | "yrs" | "year" | "years" => 31_536_000.0,
        _ => return None,
    })
}

fn parse_terms(body: &str, input: &str) -> Result<f64, DurationError> {
    let mut cursor = Cursor::new(body);
    let mut total = 0.0f64;
    let mut parsed_any = false;
    loop {
        let saw_and = cursor.skip_separators();
        if cursor.at_end() {
            if saw_and {
                return Err(DurationError::InvalidFormat(format!(
                    "trailing `and` in `{input}`"
                )));
            }
            break;
        }
        if !parsed_any && saw_and {
            return Err(DurationError::InvalidFormat(format!(
                "unexpected `and` in `{input}`"
            )));
        }
        let value = cursor.parse_number()?;
        cursor.skip_spaces();
        let unit = cursor.parse_unit()?;
        let multiplier =
            unit_multiplier(&unit).ok_or_else(|| DurationError::UnknownUnit(unit.clone()))?;
        total += value * multiplier;
        parsed_any = true;
    }
    if !parsed_any {
        return Err(DurationError::InvalidFormat(format!(
            "no duration terms in `{input}`"
        )));
    }
    Ok(total)
}

fn format_second_value(whole_seconds: u128, millis: u128) -> String {
    if millis == 0 {
        return whole_seconds.to_string();
    }
    let fraction = format!("{millis:03}");
    let fraction = fraction.trim_end_matches('0');
    format!("{whole_seconds}.{fraction}")
}

fn millis_or_raw(seconds: f64) -> Option<u128> {
    if !seconds.is_finite() {
        return None;
    }
    Some((seconds.abs() * 1000.0).round() as u128)
}

/// Decompose a non-negative millisecond total into days, hours, minutes and
/// remaining milliseconds (seconds + millis).
fn decompose(total_ms: u128) -> (u128, u128, u128, u128, u128) {
    let days = total_ms / MS_PER_DAY;
    let mut rem = total_ms % MS_PER_DAY;
    let hours = rem / MS_PER_HOUR;
    rem %= MS_PER_HOUR;
    let minutes = rem / MS_PER_MINUTE;
    rem %= MS_PER_MINUTE;
    let whole_seconds = rem / MS_PER_SECOND;
    let millis = rem % MS_PER_SECOND;
    (days, hours, minutes, whole_seconds, millis)
}

/// Format seconds as compact units: `"1h 30m"`, `"1d 1h 1m 1s"`, `"0s"`.
///
/// Zero components are omitted, seconds are shown up to 3 decimal places
/// without trailing zeros, and a negative value gets a leading `-`.
pub fn format_short(seconds: f64) -> String {
    let Some(total_ms) = millis_or_raw(seconds) else {
        return seconds.to_string();
    };
    if total_ms == 0 {
        return "0s".to_string();
    }
    let negative = seconds < 0.0;
    let (days, hours, minutes, whole_seconds, millis) = decompose(total_ms);
    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes}m"));
    }
    if whole_seconds > 0 || millis > 0 {
        parts.push(format!("{}s", format_second_value(whole_seconds, millis)));
    }
    let body = parts.join(" ");
    if negative {
        format!("-{body}")
    } else {
        body
    }
}

fn unit_name(count: u128, singular: &'static str, plural: &'static str) -> &'static str {
    if count == 1 {
        singular
    } else {
        plural
    }
}

/// Format seconds as pluralized words joined by commas:
/// `"1 hour, 30 minutes"`, `"0 seconds"`, `"-1 hour, 1 minute"`.
pub fn format_long(seconds: f64) -> String {
    let Some(total_ms) = millis_or_raw(seconds) else {
        return seconds.to_string();
    };
    if total_ms == 0 {
        return "0 seconds".to_string();
    }
    let negative = seconds < 0.0;
    let (days, hours, minutes, whole_seconds, millis) = decompose(total_ms);
    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        parts.push(format!("{days} {}", unit_name(days, "day", "days")));
    }
    if hours > 0 {
        parts.push(format!("{hours} {}", unit_name(hours, "hour", "hours")));
    }
    if minutes > 0 {
        parts.push(format!(
            "{minutes} {}",
            unit_name(minutes, "minute", "minutes")
        ));
    }
    if whole_seconds > 0 || millis > 0 {
        if millis == 0 && whole_seconds == 1 {
            parts.push("1 second".to_string());
        } else {
            parts.push(format!(
                "{} seconds",
                format_second_value(whole_seconds, millis)
            ));
        }
    }
    let body = parts.join(", ");
    if negative {
        format!("-{body}")
    } else {
        body
    }
}

/// Format whole seconds as `hours:MM:SS` (hours are unbounded).
///
/// Zero is `"0:00:00"`; negative values get a leading `-`.
pub fn format_clock(seconds: i64) -> String {
    let negative = seconds < 0;
    let abs = seconds.unsigned_abs();
    let hours = abs / 3_600;
    let minutes = (abs % 3_600) / 60;
    let secs = abs % 60;
    let sign = if negative { "-" } else { "" };
    format!("{sign}{hours}:{minutes:02}:{secs:02}")
}
