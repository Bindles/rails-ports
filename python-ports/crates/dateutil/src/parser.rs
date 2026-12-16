//! Flexible date and time parsing shaped like `dateutil.parser.parse`.
//!
//! Supported inputs:
//!
//! - ISO 8601 dates and date-times: `2024-01-31`, `2024-01-31T09:30:00`,
//!   `2024-01-31 09:30:00`, optional fractional seconds, and `Z`, `+02:00`,
//!   `-0500` or `+02` offsets.
//! - Slash dates `YYYY/MM/DD` (optionally with a time and offset).
//! - RFC 2822-style dates: `Wed, 15 Dec 2026 09:30:00 +0000` (optional
//!   weekday, optional time; zone names other than `UTC` and `GMT` are
//!   rejected).
//! - Month-name forms: `15 Dec 2026`, `Dec 15, 2026`,
//!   `15 December 2026 21:15`, `December 15, 2026 9:30 PM`.
//!
//! Time tokens in every accepted form may include fractional seconds with a
//! dot or comma (for example `09:30:00.25`).
//!
//! Missing time zones default to UTC. Missing times default to midnight.

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
use thiserror::Error;

/// Errors returned by [`parse`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DateutilError {
    /// The input was empty or only whitespace.
    #[error("empty date string")]
    Empty,
    /// The input could not be parsed as a supported date or date-time.
    #[error("invalid date: {0}")]
    Invalid(String),
}

/// Parses a date or date-time string into a [`DateTime<FixedOffset>`].
///
/// See the [module documentation](self) for the accepted forms. Input without
/// an explicit offset is treated as UTC (`+00:00`).
///
/// ```
/// use dateutil::parse;
///
/// let dt = parse("2024-02-29T09:30:00+02:00").unwrap();
/// assert_eq!(dt.to_rfc3339(), "2024-02-29T09:30:00+02:00");
/// assert_eq!(parse("15 Dec 2026 9:30 PM").unwrap().to_rfc3339(), "2026-12-15T21:30:00+00:00");
/// ```
pub fn parse(input: &str) -> Result<DateTime<FixedOffset>, DateutilError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(DateutilError::Empty);
    }
    let bytes = s.as_bytes();
    if bytes.len() >= 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && (bytes[4] == b'-' || bytes[4] == b'/')
        && bytes[5].is_ascii_digit()
        && bytes[6].is_ascii_digit()
        && bytes[7] == bytes[4]
        && bytes[8].is_ascii_digit()
        && bytes[9].is_ascii_digit()
    {
        return parse_numeric(s);
    }
    parse_named(s)
}

fn invalid(input: &str) -> DateutilError {
    DateutilError::Invalid(format!("{input:?}"))
}

fn finish(
    date: NaiveDate,
    time: NaiveTime,
    offset_secs: i32,
    original: &str,
) -> Result<DateTime<FixedOffset>, DateutilError> {
    let offset = FixedOffset::east_opt(offset_secs).ok_or_else(|| invalid(original))?;
    let naive = NaiveDateTime::new(date, time);
    naive
        .and_local_timezone(offset)
        .single()
        .ok_or_else(|| invalid(original))
}

/// Parses `YYYY-MM-DD` or `YYYY/MM/DD` with an optional time and offset.
fn parse_numeric(s: &str) -> Result<DateTime<FixedOffset>, DateutilError> {
    let year: i32 = s[0..4].parse().map_err(|_| invalid(s))?;
    let month: u32 = s[5..7].parse().map_err(|_| invalid(s))?;
    let day: u32 = s[8..10].parse().map_err(|_| invalid(s))?;
    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| invalid(s))?;

    let rest = &s[10..];
    if rest.is_empty() {
        return finish(date, NaiveTime::MIN, 0, s);
    }
    let first = rest.as_bytes()[0];
    if first != b'T' && first != b't' && first != b' ' {
        return Err(invalid(s));
    }
    let time_part = rest[1..].trim();
    if time_part.is_empty() {
        return Err(invalid(s));
    }
    let (time, offset_secs) = parse_iso_time_and_offset(time_part).ok_or_else(|| invalid(s))?;
    finish(date, time, offset_secs, s)
}

/// Parses a 24-hour `HH:MM[:SS[.frac]]` followed by an optional offset.
fn parse_iso_time_and_offset(input: &str) -> Option<(NaiveTime, i32)> {
    let bytes = input.as_bytes();
    let mut split = input.len();
    for (index, byte) in bytes.iter().enumerate() {
        if matches!(byte, b'+' | b'-' | b'Z' | b'z') {
            split = index;
            break;
        }
    }
    let (time_str, offset_str) = input.split_at(split);
    let clock = parse_clock(time_str)?;
    if clock.hour > 23 {
        return None;
    }
    let time = NaiveTime::from_hms_nano_opt(clock.hour, clock.minute, clock.second, clock.nano)?;
    let offset = parse_offset(offset_str)?;
    Some((time, offset))
}

/// Parsed clock components before 12/24-hour conversion.
struct Clock {
    hour: u32,
    minute: u32,
    second: u32,
    nano: u32,
}

/// Parses `HH:MM`, `HH:MM:SS` or `HH:MM:SS.frac` (dot or comma fraction).
fn parse_clock(input: &str) -> Option<Clock> {
    let (main, fraction) = match input.find(['.', ',']) {
        Some(index) => (&input[..index], Some(&input[index + 1..])),
        None => (input, None),
    };
    let parts: Vec<&str> = main.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return None;
    }
    let hour = parse_ascii_digits(parts[0], 1, 2)?;
    let minute = parse_ascii_digits(parts[1], 2, 2)?;
    let second = if parts.len() == 3 {
        parse_ascii_digits(parts[2], 2, 2)?
    } else {
        if fraction.is_some() {
            return None;
        }
        0
    };
    if minute > 59 || second > 59 {
        return None;
    }
    let nano = match fraction {
        None => 0,
        Some(digits) => {
            if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let value: u32 = digits.parse().ok()?;
            value.checked_mul(10u32.pow(9 - digits.len() as u32))?
        }
    };
    Some(Clock {
        hour,
        minute,
        second,
        nano,
    })
}

/// Parses a fixed-width run of ASCII digits, e.g. `min_len = 2, max_len = 2`.
fn parse_ascii_digits(input: &str, min_len: usize, max_len: usize) -> Option<u32> {
    if input.len() < min_len || input.len() > max_len || !input.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    input.parse().ok()
}

/// Parses `Z`, `UTC`, `GMT`, `+HH:MM`, `-HHMM`, `+HH` and empty (UTC).
/// Returns the offset in seconds east of UTC.
fn parse_offset(input: &str) -> Option<i32> {
    if input.is_empty() {
        return Some(0);
    }
    if input.eq_ignore_ascii_case("z")
        || input.eq_ignore_ascii_case("utc")
        || input.eq_ignore_ascii_case("gmt")
    {
        return Some(0);
    }
    let bytes = input.as_bytes();
    let sign = match bytes.first()? {
        b'+' => 1i32,
        b'-' => -1i32,
        _ => return None,
    };
    let rest = &input[1..];
    let (hours, minutes) = if rest.len() == 2 {
        (parse_ascii_digits(rest, 2, 2)?, 0)
    } else if rest.len() == 4 {
        (
            parse_ascii_digits(&rest[0..2], 2, 2)?,
            parse_ascii_digits(&rest[2..4], 2, 2)?,
        )
    } else if rest.len() == 5 && rest.as_bytes()[2] == b':' {
        (
            parse_ascii_digits(&rest[0..2], 2, 2)?,
            parse_ascii_digits(&rest[3..5], 2, 2)?,
        )
    } else {
        return None;
    };
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign * (hours as i32 * 3600 + minutes as i32 * 60))
}

/// Parses RFC 2822-like and month-name forms.
fn parse_named(s: &str) -> Result<DateTime<FixedOffset>, DateutilError> {
    let mut tokens: Vec<&str> = Vec::new();
    for token in s.split_whitespace() {
        // Keep a comma fraction attached to a time token (for example
        // `9:30:00,5`), but still treat other commas as separators.
        let comma_fraction = token.contains(':')
            && token.split_once(',').is_some_and(|(_, fraction)| {
                !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
            });
        if comma_fraction {
            tokens.push(token);
        } else {
            tokens.extend(token.split(',').filter(|part| !part.is_empty()));
        }
    }
    let mut index = 0usize;

    // Optional leading weekday (RFC 2822 style, e.g. "Wed," or "Wednesday").
    if index < tokens.len() && parse_weekday_name(tokens[index]).is_some() {
        index += 1;
    }

    if index + 2 >= tokens.len() {
        return Err(invalid(s));
    }

    // Either "day Month year" or "Month day year".
    let (day, month, year_index) = if let Some(month) = parse_month_name(tokens[index]) {
        let day = parse_ascii_digits(tokens[index + 1], 1, 2).ok_or_else(|| invalid(s))?;
        (day, month, index + 2)
    } else if let Some(month) = parse_month_name(tokens[index + 1]) {
        let day = parse_ascii_digits(tokens[index], 1, 2).ok_or_else(|| invalid(s))?;
        (day, month, index + 2)
    } else {
        return Err(invalid(s));
    };
    if day == 0 || day > 31 {
        return Err(invalid(s));
    }

    // Year: four ASCII digits.
    let year_token = tokens[year_index];
    if year_token.len() != 4 || !year_token.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid(s));
    }
    let year: i32 = year_token.parse().map_err(|_| invalid(s))?;
    index = year_index + 1;

    let mut time = NaiveTime::MIN;
    let mut offset_secs = 0i32;

    // Optional time, optionally followed by AM/PM.
    if index < tokens.len() && tokens[index].contains(':') {
        let clock = parse_clock(tokens[index]).ok_or_else(|| invalid(s))?;
        index += 1;
        let meridiem = if index < tokens.len() {
            match parse_meridiem(tokens[index]) {
                Some(m) => {
                    index += 1;
                    Some(m)
                }
                None => None,
            }
        } else {
            None
        };
        let hour = match meridiem {
            Some(true) => {
                // PM
                if clock.hour == 0 || clock.hour > 12 {
                    return Err(invalid(s));
                }
                if clock.hour == 12 {
                    12
                } else {
                    clock.hour + 12
                }
            }
            Some(false) => {
                // AM
                if clock.hour == 0 || clock.hour > 12 {
                    return Err(invalid(s));
                }
                if clock.hour == 12 {
                    0
                } else {
                    clock.hour
                }
            }
            None => clock.hour,
        };
        if hour > 23 {
            return Err(invalid(s));
        }
        time = NaiveTime::from_hms_nano_opt(hour, clock.minute, clock.second, clock.nano)
            .ok_or_else(|| invalid(s))?;
    }

    // Optional trailing offset or UTC/GMT zone name.
    if index < tokens.len() {
        if index + 1 != tokens.len() {
            return Err(invalid(s));
        }
        offset_secs = parse_offset(tokens[index]).ok_or_else(|| invalid(s))?;
        index += 1;
    }
    if index != tokens.len() {
        return Err(invalid(s));
    }

    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| invalid(s))?;
    finish(date, time, offset_secs, s)
}

/// Returns `Some(true)` for PM and `Some(false)` for AM.
fn parse_meridiem(token: &str) -> Option<bool> {
    if token.eq_ignore_ascii_case("pm") {
        Some(true)
    } else if token.eq_ignore_ascii_case("am") {
        Some(false)
    } else {
        None
    }
}

fn parse_month_name(token: &str) -> Option<u32> {
    let lower = token.to_ascii_lowercase();
    let month = match lower.as_str() {
        "jan" | "january" => 1,
        "feb" | "february" => 2,
        "mar" | "march" => 3,
        "apr" | "april" => 4,
        "may" => 5,
        "jun" | "june" => 6,
        "jul" | "july" => 7,
        "aug" | "august" => 8,
        "sep" | "sept" | "september" => 9,
        "oct" | "october" => 10,
        "nov" | "november" => 11,
        "dec" | "december" => 12,
        _ => return None,
    };
    Some(month)
}

fn parse_weekday_name(token: &str) -> Option<u32> {
    let lower = token.to_ascii_lowercase();
    let day = match lower.as_str() {
        "mon" | "monday" => 0,
        "tue" | "tues" | "tuesday" => 1,
        "wed" | "wednesday" => 2,
        "thu" | "thur" | "thurs" | "thursday" => 3,
        "fri" | "friday" => 4,
        "sat" | "saturday" => 5,
        "sun" | "sunday" => 6,
        _ => return None,
    };
    Some(day)
}
