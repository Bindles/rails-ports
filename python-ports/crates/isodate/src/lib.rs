#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! ISO 8601 date, time, datetime, duration and interval parsing and formatting,
//! shaped like the Python `isodate` package.
//!
//! The crate works on `chrono` types: [`chrono::NaiveDate`],
//! [`chrono::NaiveTime`], [`chrono::DateTime<chrono::FixedOffset>`] and its own
//! [`IsoDuration`] / [`Interval`] values. Parsing is strict ISO 8601 (the
//! formats listed below); formatting produces canonical strings.
//!
//! ```
//! use isodate::{
//!     date_isoformat, datetime_isoformat, duration_isoformat, interval_isoformat, parse_date,
//!     parse_datetime, parse_duration, parse_interval, parse_time, time_isoformat,
//! };
//!
//! let date = parse_date("20240131").unwrap();
//! assert_eq!(date_isoformat(&date), "2024-01-31");
//!
//! let time = parse_time("09:30:15.5").unwrap();
//! assert_eq!(time_isoformat(&time), "09:30:15.5");
//!
//! let stamp = parse_datetime("2024-01-31T09:30:15Z").unwrap();
//! assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:15+00:00");
//!
//! let duration = parse_duration("P1Y2M3DT4H5M6.5S").unwrap();
//! assert_eq!(duration_isoformat(&duration), "P1Y2M3DT4H5M6.5S");
//!
//! let interval = parse_interval("2024-01-31T00:00:00Z/P1M").unwrap();
//! assert_eq!(
//!     datetime_isoformat(&interval.end.unwrap()),
//!     "2024-02-29T00:00:00+00:00"
//! );
//! assert_eq!(
//!     interval_isoformat(&interval),
//!     "2024-01-31T00:00:00+00:00/P1M"
//! );
//! ```
//!
//! # Accepted formats
//!
//! - **Date:** `YYYY-MM-DD` or basic `YYYYMMDD`.
//! - **Time:** `HH`, `HH:MM`, `HH:MM:SS`, `HHMMSS`; fractional seconds
//!   (1 to 9 digits after `.`) are allowed on the forms that have seconds.
//!   `24:00` and leap seconds are rejected.
//! - **Datetime:** date, `T`, time, then optional `Z`, `z`, `±HH:MM` or `±HHMM`.
//!   A value without an offset is treated as UTC. Basic and extended date/time
//!   forms may be mixed.
//! - **Duration:** optional `-`, `P`, then `nY nW nD` (and `nM` months) in that
//!   order, optionally followed by `T` and `nH nM nS` in that order. Each
//!   component appears at most once, integers only, except seconds which may
//!   have a fractional part written with `.` or `,`. At least one component is
//!   required.
//! - **Interval:** `start/end`, `start/duration` or `duration/end`, where an
//!   endpoint is a datetime or a date (midnight UTC). Open intervals (a leading
//!   or trailing `/`) and two durations are rejected. When one side is a
//!   duration, the missing side is computed with calendar-aware arithmetic.
//!
//! # Errors
//!
//! [`IsodateError::ParserError`] means the input does not match the accepted
//! syntax (wrong shape, bad separator, unknown or out-of-order duration
//! designator, a fraction on a non-seconds duration component, missing `T`,
//! malformed offset, more than 9 fractional digits).
//! [`IsodateError::ISO8601Error`] means the syntax matched but a value is out of
//! range (invalid calendar date, time or offset out of range, numeric overflow,
//! non-finite seconds) or that interval arithmetic overflowed.
//!
//! # Divergences from Python `isodate` and limits
//!
//! - ISO week dates, ordinal dates, expanded/negative years, fractional hours
//!   or minutes and reduced-precision dates such as `2024-01` are not parsed.
//! - Datetimes require an uppercase `T`; a space separator is rejected.
//! - `datetime_isoformat` always writes a numeric offset (`+00:00` for UTC,
//!   never `Z`) and minute-granularity offsets; offsets with a non-zero seconds
//!   part are not produced by parsing and lose their seconds when formatted.
//! - `parse_interval` accepts date-only endpoints as midnight UTC (an
//!   extension over the strict datetime type) and keeps inverted `start/end`
//!   intervals as given. It never returns open intervals.
//! - Years outside `0000..=9999` format with their full year number and do not
//!   round-trip through the parsers; leap seconds are rejected by the parsers.
//! - Duration components are signed fields; parsed durations are always
//!   non-negative with the sign in [`IsoDuration::negative`]. Arithmetic treats
//!   fields as signed values and then applies `negative`; canonical formatting
//!   prints component magnitudes with the sign taken from `negative`.

use chrono::{
    DateTime, Datelike, Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, TimeZone,
    Timelike,
};
use thiserror::Error;

/// Errors returned by parsing functions and by interval calendar arithmetic.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IsodateError {
    /// The input does not match the accepted ISO 8601 syntax.
    #[error("parser error: {0}")]
    ParserError(String),
    /// The input matched the syntax but a value is out of range, or interval
    /// arithmetic overflowed.
    #[allow(clippy::upper_case_acronyms)]
    #[error("ISO 8601 error: {0}")]
    ISO8601Error(String),
}

fn parser_error(message: impl Into<String>) -> IsodateError {
    IsodateError::ParserError(message.into())
}

fn iso_error(message: impl Into<String>) -> IsodateError {
    IsodateError::ISO8601Error(message.into())
}

/// An ISO 8601 duration: a sign plus year, month, week, day, hour, minute and
/// second components.
///
/// Parsed durations keep all components non-negative and put the optional
/// leading `-` in [`IsoDuration::negative`]. The integer fields are `i64` and
/// the seconds field is `f64` so fractional seconds survive parsing and
/// formatting.
///
/// ```
/// use isodate::{parse_duration, IsoDuration};
///
/// let duration = parse_duration("-P1Y2M3DT4H5M6.5S").unwrap();
/// assert!(duration.negative);
/// assert_eq!(duration.years, 1);
/// assert_eq!(duration.months, 2);
/// assert_eq!(duration.weeks, 0);
/// assert_eq!(duration.days, 3);
/// assert_eq!(duration.hours, 4);
/// assert_eq!(duration.minutes, 5);
/// assert_eq!(duration.seconds, 6.5);
/// assert_eq!(IsoDuration::new().is_zero(), true);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IsoDuration {
    /// Whether the whole duration is negated.
    pub negative: bool,
    /// Years component (`Y`); one year is 365 days in
    /// [`IsoDuration::to_chrono_duration`].
    pub years: i64,
    /// Months component (`M` before `T`); one month is 30 days in
    /// [`IsoDuration::to_chrono_duration`].
    pub months: i64,
    /// Weeks component (`W`).
    pub weeks: i64,
    /// Days component (`D`).
    pub days: i64,
    /// Hours component (`H`).
    pub hours: i64,
    /// Minutes component (`M` after `T`).
    pub minutes: i64,
    /// Seconds component (`S`), possibly fractional.
    pub seconds: f64,
}

impl IsoDuration {
    /// Creates a zero duration with `negative = false`.
    pub fn new() -> IsoDuration {
        IsoDuration::default()
    }

    /// Returns `true` when every component is zero (the sign is ignored and
    /// `-0.0` counts as zero).
    pub fn is_zero(&self) -> bool {
        self.years == 0
            && self.months == 0
            && self.weeks == 0
            && self.days == 0
            && self.hours == 0
            && self.minutes == 0
            && self.seconds == 0.0
    }

    /// Converts the duration to a `chrono::Duration` using fixed factors:
    /// a year is 365 days and a month is 30 days.
    ///
    /// Fields are treated as signed values, summed, and then negated when
    /// [`IsoDuration::negative`] is set. Seconds are rounded to nanoseconds.
    /// Returns `None` when seconds are not finite or the result does not fit
    /// in `chrono::Duration`.
    ///
    /// ```
    /// use isodate::{parse_duration, IsoDuration};
    ///
    /// let year = parse_duration("P1Y").unwrap();
    /// assert_eq!(year.to_chrono_duration().unwrap().num_days(), 365);
    ///
    /// let month = parse_duration("P1M").unwrap();
    /// assert_eq!(month.to_chrono_duration().unwrap().num_days(), 30);
    ///
    /// let negative = IsoDuration { days: 1, ..IsoDuration::new() };
    /// assert_eq!(negative.to_chrono_duration().unwrap().num_seconds(), 86_400);
    /// ```
    pub fn to_chrono_duration(&self) -> Option<Duration> {
        if !self.seconds.is_finite() {
            return None;
        }
        let mut whole_seconds: i128 = 0;
        let components: [(i64, i64); 6] = [
            (self.years, 365 * 86_400),
            (self.months, 30 * 86_400),
            (self.weeks, 7 * 86_400),
            (self.days, 86_400),
            (self.hours, 3_600),
            (self.minutes, 60),
        ];
        for (value, factor) in components {
            let term = i128::from(value).checked_mul(i128::from(factor))?;
            whole_seconds = whole_seconds.checked_add(term)?;
        }
        // Anything beyond this cannot fit in chrono::Duration, whose range is
        // about 9.2e15 seconds. The cap also keeps the f64 -> i128 cast exact
        // enough for the whole-second part.
        if self.seconds.abs() >= 1e18 {
            return None;
        }
        let whole_from_seconds = self.seconds.trunc() as i128;
        let fractional_nanos = (self.seconds.fract() * 1e9).round() as i128;
        let total_seconds = whole_seconds.checked_add(whole_from_seconds)?;
        let mut total_nanos = total_seconds
            .checked_mul(1_000_000_000)?
            .checked_add(fractional_nanos)?;
        if self.negative {
            total_nanos = total_nanos.checked_neg()?;
        }
        let seconds_part = total_nanos.div_euclid(1_000_000_000);
        let nanos_part = total_nanos.rem_euclid(1_000_000_000);
        let seconds_i64 = i64::try_from(seconds_part).ok()?;
        let base = Duration::try_seconds(seconds_i64)?;
        base.checked_add(&Duration::nanoseconds(nanos_part as i64))
    }
}

/// An ISO 8601 interval: a start, an end, and optionally the duration that was
/// used to compute one side.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Interval {
    /// Start of the interval, if known.
    pub start: Option<DateTime<FixedOffset>>,
    /// End of the interval, if known.
    pub end: Option<DateTime<FixedOffset>>,
    /// Duration of the interval, when one endpoint was given as a duration.
    pub duration: Option<IsoDuration>,
}

/// Parses an ISO 8601 calendar date: `YYYY-MM-DD` or basic `YYYYMMDD`.
///
/// # Errors
///
/// Returns [`IsodateError::ParserError`] for a bad shape or non-digit
/// characters, and [`IsodateError::ISO8601Error`] for a month or day that does
/// not exist in the calendar (for example `2023-02-29`).
///
/// ```
/// use isodate::parse_date;
///
/// let date = parse_date("2024-02-29").unwrap();
/// assert_eq!(parse_date("20240229").unwrap(), date);
/// assert!(parse_date("2023-02-29").is_err());
/// ```
pub fn parse_date(s: &str) -> Result<NaiveDate, IsodateError> {
    if !s.is_ascii() {
        return Err(parser_error("date contains non-ASCII characters"));
    }
    let bytes = s.as_bytes();
    let (year_text, month_text, day_text) =
        if bytes.len() == 10 && bytes[4] == b'-' && bytes[7] == b'-' {
            (&s[0..4], &s[5..7], &s[8..10])
        } else if bytes.len() == 8 {
            (&s[0..4], &s[4..6], &s[6..8])
        } else {
            return Err(parser_error(format!(
                "invalid date {s:?}: expected YYYY-MM-DD or YYYYMMDD"
            )));
        };
    let year = parse_digits_u32(year_text, "year")?;
    let month = parse_digits_u32(month_text, "month")?;
    let day = parse_digits_u32(day_text, "day")?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(iso_error(format!("invalid calendar date {s:?}")));
    }
    NaiveDate::from_ymd_opt(year as i32, month, day)
        .ok_or_else(|| iso_error(format!("invalid calendar date {s:?}")))
}

/// Formats a date as `YYYY-MM-DD`.
///
/// Years `0..=9999` are zero-padded to four digits (`0042-03-05`). Other years
/// (possible with `chrono::NaiveDate`) use their full signed year number with
/// no extra zero padding (`-1-12-31`, `10000-01-01`).
///
/// ```
/// use isodate::{date_isoformat, parse_date};
///
/// let date = parse_date("2024-02-29").unwrap();
/// assert_eq!(date_isoformat(&date), "2024-02-29");
/// ```
pub fn date_isoformat(date: &NaiveDate) -> String {
    let year = date.year();
    if (0..=9999).contains(&year) {
        format!("{year:04}-{:02}-{:02}", date.month(), date.day())
    } else {
        format!("{year}-{:02}-{:02}", date.month(), date.day())
    }
}

/// Parses an ISO 8601 time of day.
///
/// Accepted forms are `HH`, `HH:MM`, `HH:MM:SS`, basic `HHMMSS`, and
/// `HH:MM:SS` / `HHMMSS` with a fractional second part (1 to 9 digits after
/// `.`). Hours are `00..=23`, minutes and seconds `00..=59`; `24:00` and leap
/// seconds are rejected.
///
/// # Errors
///
/// Returns [`IsodateError::ParserError`] for a bad shape, and
/// [`IsodateError::ISO8601Error`] for out-of-range fields.
///
/// ```
/// use isodate::{parse_time, time_isoformat};
///
/// let time = parse_time("09:30").unwrap();
/// assert_eq!(time_isoformat(&time), "09:30:00");
/// assert_eq!(time_isoformat(&parse_time("093015.25").unwrap()), "09:30:15.25");
/// assert!(parse_time("24:00").is_err());
/// ```
pub fn parse_time(s: &str) -> Result<NaiveTime, IsodateError> {
    if !s.is_ascii() {
        return Err(parser_error("time contains non-ASCII characters"));
    }
    let (main, fraction) = match s.find('.') {
        Some(index) => (&s[..index], Some(&s[index + 1..])),
        None => (s, None),
    };
    let nanos = match fraction {
        Some(digits) => parse_fraction_nanos(digits)?,
        None => 0,
    };
    let bytes = main.as_bytes();
    let (hours, minutes, seconds, has_seconds) =
        if bytes.len() == 8 && bytes[2] == b':' && bytes[5] == b':' {
            (
                parse_2_digits(&main[0..2], "hours")?,
                parse_2_digits(&main[3..5], "minutes")?,
                parse_2_digits(&main[6..8], "seconds")?,
                true,
            )
        } else if bytes.len() == 5 && bytes[2] == b':' {
            (
                parse_2_digits(&main[0..2], "hours")?,
                parse_2_digits(&main[3..5], "minutes")?,
                0,
                false,
            )
        } else if bytes.len() == 2 {
            (parse_2_digits(main, "hours")?, 0, 0, false)
        } else if bytes.len() == 6 {
            (
                parse_2_digits(&main[0..2], "hours")?,
                parse_2_digits(&main[2..4], "minutes")?,
                parse_2_digits(&main[4..6], "seconds")?,
                true,
            )
        } else {
            return Err(parser_error(format!(
                "invalid time {s:?}: expected HH, HH:MM, HH:MM:SS[.f], or HHMMSS[.f]"
            )));
        };
    if fraction.is_some() && !has_seconds {
        return Err(parser_error(format!(
            "invalid time {s:?}: fractional seconds require a seconds field"
        )));
    }
    if hours > 23 || minutes > 59 || seconds > 59 {
        return Err(iso_error(format!("time out of range: {s:?}")));
    }
    NaiveTime::from_hms_nano_opt(hours, minutes, seconds, nanos)
        .ok_or_else(|| iso_error(format!("time out of range: {s:?}")))
}

/// Formats a time of day as `HH:MM:SS`, adding `.` and the fractional seconds
/// when the nanosecond part is non-zero.
///
/// Fractional digits are the shortest exact run: trailing zeros are removed
/// (`09:30:15.500` becomes `09:30:15.5`). A `chrono::NaiveTime` holding a leap
/// second formats as `:60` plus its fractional part.
///
/// ```
/// use isodate::{parse_time, time_isoformat};
///
/// let time = parse_time("09:30:15.500").unwrap();
/// assert_eq!(time_isoformat(&time), "09:30:15.5");
///
/// let midnight = parse_time("00").unwrap();
/// assert_eq!(time_isoformat(&midnight), "00:00:00");
/// assert!(parse_time("9:30:15").is_err());
/// ```
pub fn time_isoformat(time: &NaiveTime) -> String {
    let nanos = time.nanosecond();
    let (second, fraction_nanos) = if nanos >= 1_000_000_000 {
        // chrono represents leap seconds with nanos >= 1e9.
        (60, nanos - 1_000_000_000)
    } else {
        (time.second(), nanos)
    };
    let base = format!("{:02}:{:02}:{:02}", time.hour(), time.minute(), second);
    if fraction_nanos == 0 {
        base
    } else {
        let digits = format!("{fraction_nanos:09}");
        let trimmed = digits.trim_end_matches('0');
        format!("{base}.{trimmed}")
    }
}

/// Parses an ISO 8601 datetime with an optional UTC offset.
///
/// The input is a date (`YYYY-MM-DD` or `YYYYMMDD`), an uppercase `T`, a time
/// (`HH`, `HH:MM`, `HH:MM:SS` or `HHMMSS`, with optional fractional seconds)
/// and an optional offset: `Z`, `z`, `±HH:MM` or `±HHMM`. Without an offset
/// the result is UTC (`+00:00`).
///
/// # Errors
///
/// Returns [`IsodateError::ParserError`] for bad syntax (including a missing
/// `T` or a malformed offset) and [`IsodateError::ISO8601Error`] for
/// out-of-range dates, times or offsets.
///
/// ```
/// use isodate::{datetime_isoformat, parse_datetime};
///
/// let stamp = parse_datetime("2024-01-31T09:30:00+02:00").unwrap();
/// assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:00+02:00");
///
/// let utc = parse_datetime("20240131T093000.5Z").unwrap();
/// assert_eq!(datetime_isoformat(&utc), "2024-01-31T09:30:00.5+00:00");
/// assert!(parse_datetime("2024-01-31 09:30:00").is_err());
/// ```
pub fn parse_datetime(s: &str) -> Result<DateTime<FixedOffset>, IsodateError> {
    let t_pos = s.find('T').ok_or_else(|| {
        parser_error(format!(
            "invalid datetime {s:?}: expected a 'T' between date and time"
        ))
    })?;
    let date_part = &s[..t_pos];
    let rest = &s[t_pos + 1..];

    let (time_part, zone_part) = match rest.find(['+', '-']) {
        Some(sign_pos) => (&rest[..sign_pos], Some(&rest[sign_pos..])),
        None => match rest.strip_suffix('Z').or_else(|| rest.strip_suffix('z')) {
            Some(time_part) => (time_part, Some("Z")),
            None => (rest, None),
        },
    };

    let date = parse_date(date_part)?;
    let time = parse_time(time_part)?;
    let offset = match zone_part {
        Some(zone) => parse_offset(zone)?,
        None => {
            FixedOffset::east_opt(0).ok_or_else(|| iso_error("UTC offset is not representable"))?
        }
    };
    let naive = NaiveDateTime::new(date, time);
    offset
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| iso_error(format!("datetime cannot be represented: {s:?}")))
}

/// Formats a datetime as `YYYY-MM-DDTHH:MM:SS[.f]±HH:MM`.
///
/// UTC is written as `+00:00` (never `Z`). Offsets are written with hours and
/// minutes (`+HH:MM`); offsets whose seconds part is non-zero lose those
/// seconds in the output.
///
/// ```
/// use isodate::{datetime_isoformat, parse_datetime};
///
/// let stamp = parse_datetime("2024-01-31T09:30:00Z").unwrap();
/// assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:00+00:00");
///
/// let stamp = parse_datetime("2024-01-31T09:30:00-0530").unwrap();
/// assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:00-05:30");
/// ```
pub fn datetime_isoformat(dt: &DateTime<FixedOffset>) -> String {
    let offset_seconds = dt.offset().local_minus_utc();
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let magnitude = offset_seconds.unsigned_abs();
    let hours = magnitude / 3_600;
    let minutes = (magnitude % 3_600) / 60;
    format!(
        "{}T{}{}{:02}:{:02}",
        date_isoformat(&dt.date_naive()),
        time_isoformat(&dt.time()),
        sign,
        hours,
        minutes
    )
}

/// Parses an ISO 8601 duration.
///
/// The grammar is an optional `-`, `P`, date components `nY`, `nM` (months),
/// `nW`, `nD` in that order, then optionally `T` followed by time components
/// `nH`, `nM` (minutes), `nS` in that order. Every component is an unsigned
/// integer; only the seconds component may carry a fraction, written with `.`
/// or `,`. At least one component is required, each component may appear only
/// once, and the order is fixed.
///
/// # Errors
///
/// Returns [`IsodateError::ParserError`] for syntax, order and fraction
/// violations, and [`IsodateError::ISO8601Error`] when an integer component
/// does not fit in `i64` or seconds are not finite.
///
/// ```
/// use isodate::{duration_isoformat, parse_duration, IsoDuration};
///
/// let duration = parse_duration("-P1Y2M3W4DT5H6M7,5S").unwrap();
/// assert_eq!(duration.years, 1);
/// assert!(duration.negative);
/// assert_eq!(duration_isoformat(&duration), "-P1Y2M3W4DT5H6M7.5S");
///
/// assert_eq!(parse_duration("P0D").unwrap(), IsoDuration::new());
/// assert!(parse_duration("P").is_err());
/// assert!(parse_duration("PT").is_err());
/// assert!(parse_duration("P0.5D").is_err());
/// ```
pub fn parse_duration(s: &str) -> Result<IsoDuration, IsodateError> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return Err(parser_error("empty duration string"));
    }
    let mut i = 0usize;
    let mut negative = false;
    if bytes[0] == b'-' {
        negative = true;
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'P' {
        return Err(parser_error(format!(
            "invalid duration {s:?}: expected 'P' (after an optional '-')"
        )));
    }
    i += 1;
    if i == bytes.len() {
        return Err(parser_error(format!(
            "invalid duration {s:?}: no components after 'P'"
        )));
    }

    let mut duration = IsoDuration::new();
    duration.negative = negative;
    let mut in_time = false;
    let mut seen_t = false;
    let mut seen_any = false;
    let mut time_components = 0usize;
    let mut last_rank: i32 = -1;

    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'T' {
            if in_time || seen_t {
                return Err(parser_error(format!(
                    "invalid duration {s:?}: duplicate 'T'"
                )));
            }
            if i + 1 == bytes.len() {
                return Err(parser_error(format!(
                    "invalid duration {s:?}: 'T' must be followed by a time component"
                )));
            }
            in_time = true;
            seen_t = true;
            last_rank = -1;
            i += 1;
            continue;
        }
        if !byte.is_ascii_digit() {
            return Err(parser_error(format!(
                "invalid duration {s:?}: expected a number or 'T' at byte {i}"
            )));
        }
        let number_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let number_end = i;

        let mut frac_digits: Option<&str> = None;
        if i < bytes.len() && (bytes[i] == b'.' || bytes[i] == b',') {
            let separator_pos = i;
            i += 1;
            let frac_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == frac_start {
                return Err(parser_error(format!(
                    "invalid duration {s:?}: decimal separator at byte {separator_pos} must be followed by digits"
                )));
            }
            frac_digits = Some(&s[frac_start..i]);
        }
        if i >= bytes.len() {
            return Err(parser_error(format!(
                "invalid duration {s:?}: missing designator after number starting at byte {number_start}"
            )));
        }
        let unit = bytes[i];
        i += 1;

        let (kind, rank, is_seconds) = match (in_time, unit) {
            (false, b'Y') => (DurationField::Years, 0, false),
            (false, b'M') => (DurationField::Months, 1, false),
            (false, b'W') => (DurationField::Weeks, 2, false),
            (false, b'D') => (DurationField::Days, 3, false),
            (true, b'H') => (DurationField::Hours, 0, false),
            (true, b'M') => (DurationField::Minutes, 1, false),
            (true, b'S') => (DurationField::Seconds, 2, true),
            _ => {
                return Err(parser_error(format!(
                    "invalid duration {s:?}: unexpected designator '{}' at byte {}",
                    unit as char,
                    i - 1
                )));
            }
        };
        if rank <= last_rank {
            return Err(parser_error(format!(
                "invalid duration {s:?}: components are duplicated or out of order"
            )));
        }
        last_rank = rank;

        if frac_digits.is_some() && !is_seconds {
            return Err(parser_error(format!(
                "invalid duration {s:?}: only the seconds component may have a fractional part"
            )));
        }

        let digits = &s[number_start..number_end];
        match kind {
            DurationField::Seconds => {
                let mut text = String::with_capacity(digits.len() + 10);
                text.push_str(digits);
                if let Some(fraction) = frac_digits {
                    text.push('.');
                    text.push_str(fraction);
                }
                let value: f64 = text.parse().map_err(|_| {
                    iso_error(format!(
                        "invalid duration {s:?}: seconds value is not a number"
                    ))
                })?;
                if !value.is_finite() {
                    return Err(iso_error(format!(
                        "invalid duration {s:?}: seconds value is out of range"
                    )));
                }
                duration.seconds = value;
            }
            other => {
                let value: i64 = digits.parse().map_err(|_| {
                    iso_error(format!(
                        "invalid duration {s:?}: {} value does not fit in a 64-bit integer",
                        other.name()
                    ))
                })?;
                match other {
                    DurationField::Years => duration.years = value,
                    DurationField::Months => duration.months = value,
                    DurationField::Weeks => duration.weeks = value,
                    DurationField::Days => duration.days = value,
                    DurationField::Hours => duration.hours = value,
                    DurationField::Minutes => duration.minutes = value,
                    DurationField::Seconds => unreachable!("handled above"),
                }
            }
        }
        seen_any = true;
        if in_time {
            time_components += 1;
        }
    }

    if !seen_any {
        return Err(parser_error(format!(
            "invalid duration {s:?}: no components"
        )));
    }
    if seen_t && time_components == 0 {
        return Err(parser_error(format!(
            "invalid duration {s:?}: 'T' must be followed by a time component"
        )));
    }
    Ok(duration)
}

#[derive(Clone, Copy)]
enum DurationField {
    Years,
    Months,
    Weeks,
    Days,
    Hours,
    Minutes,
    Seconds,
}

impl DurationField {
    fn name(self) -> &'static str {
        match self {
            DurationField::Years => "years",
            DurationField::Months => "months",
            DurationField::Weeks => "weeks",
            DurationField::Days => "days",
            DurationField::Hours => "hours",
            DurationField::Minutes => "minutes",
            DurationField::Seconds => "seconds",
        }
    }
}

/// Formats a duration in canonical ISO 8601 form.
///
/// Zero durations become `P0D` (even if `negative` is set). Non-zero durations
/// print `-` when `negative` is set, then `P`, the non-zero date components in
/// `Y`, `M`, `W`, `D` order, and `T` with the non-zero time components in `H`,
/// `M`, `S` order. Component magnitudes are printed; seconds have no trailing
/// zeros (`0.5`, `1`, `1.25`).
///
/// ```
/// use isodate::{duration_isoformat, parse_duration, IsoDuration};
///
/// let duration = parse_duration("P1DT0.50S").unwrap();
/// assert_eq!(duration_isoformat(&duration), "P1DT0.5S");
///
/// let zero = IsoDuration { negative: true, ..IsoDuration::new() };
/// assert_eq!(duration_isoformat(&zero), "P0D");
/// ```
pub fn duration_isoformat(duration: &IsoDuration) -> String {
    if duration.is_zero() {
        return "P0D".to_owned();
    }
    let mut out = String::new();
    if duration.negative {
        out.push('-');
    }
    out.push('P');

    let years = duration.years.unsigned_abs();
    let months = duration.months.unsigned_abs();
    let weeks = duration.weeks.unsigned_abs();
    let days = duration.days.unsigned_abs();
    let hours = duration.hours.unsigned_abs();
    let minutes = duration.minutes.unsigned_abs();
    let seconds = duration.seconds.abs();

    if years != 0 {
        out.push_str(&format!("{years}Y"));
    }
    if months != 0 {
        out.push_str(&format!("{months}M"));
    }
    if weeks != 0 {
        out.push_str(&format!("{weeks}W"));
    }
    if days != 0 {
        out.push_str(&format!("{days}D"));
    }
    if hours != 0 || minutes != 0 || seconds != 0.0 {
        out.push('T');
        if hours != 0 {
            out.push_str(&format!("{hours}H"));
        }
        if minutes != 0 {
            out.push_str(&format!("{minutes}M"));
        }
        if seconds != 0.0 {
            out.push_str(&format_seconds(seconds));
            out.push('S');
        }
    }
    out
}

/// Parses an ISO 8601 interval.
///
/// Accepted shapes are `start/end`, `start/duration` and `duration/end`. An
/// endpoint is a datetime (as accepted by [`parse_datetime`]) or a date-only
/// value (`YYYY-MM-DD` / `YYYYMMDD`), which is read as midnight UTC. A side is
/// treated as a duration when it starts with `P` or `-P`. Open intervals (a
/// leading or trailing `/`) and intervals with two durations are rejected.
///
/// - `start/end` keeps both endpoints and leaves `duration` as `None`; the order
///   is not validated, so inverted intervals are kept as given.
/// - `start/duration` computes `end` by adding the duration to `start`.
/// - `duration/end` computes `start` by subtracting the duration from `end`.
///
/// Calendar arithmetic adds or subtracts the years and months first on the
/// local naive datetime (clamping the day to the end of the target month and
/// keeping the offset), then applies weeks, days, hours, minutes and seconds.
///
/// # Errors
///
/// Returns [`IsodateError::ParserError`] for a bad shape (no `/`, more than one
/// `/`, an empty side, two durations) or invalid endpoint/duration syntax, and
/// [`IsodateError::ISO8601Error`] when the computed side falls outside the
/// representable range.
///
/// ```
/// use isodate::{datetime_isoformat, parse_interval};
///
/// let interval = parse_interval("2024-01-31T00:00:00Z/P1M").unwrap();
/// assert_eq!(
///     datetime_isoformat(&interval.end.unwrap()),
///     "2024-02-29T00:00:00+00:00"
/// );
///
/// let interval = parse_interval("P1D/2024-03-01T00:00:00Z").unwrap();
/// assert_eq!(
///     datetime_isoformat(&interval.start.unwrap()),
///     "2024-02-29T00:00:00+00:00"
/// );
///
/// let interval = parse_interval("2024-01-01/2024-01-02").unwrap();
/// assert_eq!(
///     datetime_isoformat(&interval.end.unwrap()),
///     "2024-01-02T00:00:00+00:00"
/// );
/// assert!(parse_interval("P1D/P2D").is_err());
/// ```
pub fn parse_interval(s: &str) -> Result<Interval, IsodateError> {
    let mut parts = s.split('/');
    let left = parts.next().unwrap_or("");
    let right = parts.next().unwrap_or("");
    if parts.next().is_some() {
        return Err(parser_error(format!(
            "invalid interval {s:?}: expected exactly one '/'"
        )));
    }
    if left.is_empty() || right.is_empty() {
        return Err(parser_error(format!(
            "invalid interval {s:?}: open intervals are not supported"
        )));
    }
    let left_is_duration = looks_like_duration(left);
    let right_is_duration = looks_like_duration(right);
    match (left_is_duration, right_is_duration) {
        (true, true) => Err(parser_error(format!(
            "invalid interval {s:?}: both sides are durations"
        ))),
        (false, false) => {
            let start = parse_interval_endpoint(left)?;
            let end = parse_interval_endpoint(right)?;
            Ok(Interval {
                start: Some(start),
                end: Some(end),
                duration: None,
            })
        }
        (false, true) => {
            let start = parse_interval_endpoint(left)?;
            let duration = parse_duration(right)?;
            let end = apply_duration(start, &duration, 1)?;
            Ok(Interval {
                start: Some(start),
                end: Some(end),
                duration: Some(duration),
            })
        }
        (true, false) => {
            let duration = parse_duration(left)?;
            let end = parse_interval_endpoint(right)?;
            let start = apply_duration(end, &duration, -1)?;
            Ok(Interval {
                start: Some(start),
                end: Some(end),
                duration: Some(duration),
            })
        }
    }
}

/// Formats an interval.
///
/// When `duration` is `None`, the result is `start/end`. When `duration` is
/// `Some`, the result is `start/duration` if `start` is present, otherwise
/// `duration/end`. Parsed intervals always have both endpoints filled, so
/// output is always a complete three-part ISO interval string and an interval
/// parsed from `duration/end` is normalized to `start/duration`.
///
/// Manually built intervals with missing sides produce a best-effort string:
/// an open side becomes empty (`start/`, `/end`), a duration-only interval
/// prints just the duration, and a missing end prints `start/`. An empty
/// interval prints an empty string.
///
/// ```
/// use isodate::{interval_isoformat, parse_interval};
///
/// let interval = parse_interval("2024-01-31T00:00:00Z/P1M").unwrap();
/// assert_eq!(
///     interval_isoformat(&interval),
///     "2024-01-31T00:00:00+00:00/P1M"
/// );
///
/// // duration/end resolves the start and normalizes to start/duration.
/// let normalized = parse_interval("P1M/2024-03-31T00:00:00Z").unwrap();
/// assert_eq!(
///     interval_isoformat(&normalized),
///     "2024-02-29T00:00:00+00:00/P1M"
/// );
/// ```
pub fn interval_isoformat(interval: &Interval) -> String {
    let start = interval.start.as_ref().map(datetime_isoformat);
    let end = interval.end.as_ref().map(datetime_isoformat);
    match (&interval.duration, start, end) {
        (Some(duration), Some(start), _) => format!("{start}/{}", duration_isoformat(duration)),
        (Some(duration), None, Some(end)) => format!("{}/{}", duration_isoformat(duration), end),
        (Some(duration), None, None) => duration_isoformat(duration),
        (None, Some(start), Some(end)) => format!("{start}/{end}"),
        (None, Some(start), None) => format!("{start}/"),
        (None, None, Some(end)) => format!("/{end}"),
        (None, None, None) => String::new(),
    }
}

fn parse_offset(zone: &str) -> Result<FixedOffset, IsodateError> {
    if zone == "Z" || zone == "z" {
        return FixedOffset::east_opt(0)
            .ok_or_else(|| iso_error("UTC offset is not representable"));
    }
    let bytes = zone.as_bytes();
    let sign: i32 = match bytes.first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => {
            return Err(parser_error(format!(
                "invalid UTC offset {zone:?}: expected Z, z, ±HH:MM or ±HHMM"
            )));
        }
    };
    let rest = &zone[1..];
    let rest_bytes = rest.as_bytes();
    let (hour_text, minute_text) = if rest_bytes.len() == 5 && rest_bytes[2] == b':' {
        (&rest[0..2], &rest[3..5])
    } else if rest_bytes.len() == 4 {
        (&rest[0..2], &rest[2..4])
    } else {
        return Err(parser_error(format!(
            "invalid UTC offset {zone:?}: expected ±HH:MM or ±HHMM"
        )));
    };
    let hours = parse_2_digits(hour_text, "offset hours")?;
    let minutes = parse_2_digits(minute_text, "offset minutes")?;
    if hours > 23 || minutes > 59 {
        return Err(iso_error(format!("UTC offset out of range: {zone:?}")));
    }
    let seconds = sign * (hours as i32 * 3_600 + minutes as i32 * 60);
    FixedOffset::east_opt(seconds)
        .ok_or_else(|| iso_error(format!("UTC offset out of range: {zone:?}")))
}

fn looks_like_duration(part: &str) -> bool {
    part.starts_with('P') || part.starts_with("-P")
}

fn parse_interval_endpoint(part: &str) -> Result<DateTime<FixedOffset>, IsodateError> {
    if part.contains('T') {
        return parse_datetime(part);
    }
    let date = parse_date(part)?;
    let naive = date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| iso_error(format!("date cannot be represented as midnight: {part:?}")))?;
    Ok(chrono::Utc.from_utc_datetime(&naive).fixed_offset())
}

/// Applies `duration` to `dt`. `direction` is `1` to add the duration and `-1`
/// to subtract it; the duration's own `negative` flag flips the direction.
fn apply_duration(
    dt: DateTime<FixedOffset>,
    duration: &IsoDuration,
    direction: i8,
) -> Result<DateTime<FixedOffset>, IsodateError> {
    let overflow = || iso_error("interval arithmetic is out of range");
    let sign: i128 = if duration.negative { -1 } else { 1 } * i128::from(direction);
    let total_months = i128::from(duration.years)
        .checked_mul(12)
        .and_then(|months| months.checked_add(i128::from(duration.months)))
        .and_then(|months| months.checked_mul(sign))
        .ok_or_else(overflow)?;

    let local = dt.naive_local();
    let shifted_local = add_months_clamped(local, total_months).ok_or_else(overflow)?;
    let offset = *dt.offset();
    let shifted = offset
        .from_local_datetime(&shifted_local)
        .single()
        .ok_or_else(overflow)?;

    let remainder = IsoDuration {
        negative: false,
        years: 0,
        months: 0,
        weeks: duration.weeks,
        days: duration.days,
        hours: duration.hours,
        minutes: duration.minutes,
        seconds: duration.seconds,
    };
    let delta = remainder.to_chrono_duration().ok_or_else(overflow)?;
    let result = if sign >= 0 {
        shifted.checked_add_signed(delta)
    } else {
        shifted.checked_sub_signed(delta)
    };
    result.ok_or_else(overflow)
}

/// Adds a signed number of months to a naive datetime, clamping the day to the
/// last day of the target month.
fn add_months_clamped(local: NaiveDateTime, delta_months: i128) -> Option<NaiveDateTime> {
    let total = i128::from(local.year())
        .checked_mul(12)?
        .checked_add(i128::from(local.month0()))?
        .checked_add(delta_months)?;
    let target_year = i32::try_from(total.div_euclid(12)).ok()?;
    let target_month = total.rem_euclid(12) as u32 + 1;
    let max_day = max_day_in_month(target_year, target_month)?;
    let target_day = local.day().min(max_day);
    let date = NaiveDate::from_ymd_opt(target_year, target_month, target_day)?;
    Some(NaiveDateTime::new(date, local.time()))
}

fn max_day_in_month(year: i32, month: u32) -> Option<u32> {
    (28..=31)
        .rev()
        .find(|&day| NaiveDate::from_ymd_opt(year, month, day).is_some())
}

fn parse_digits_u32(text: &str, name: &str) -> Result<u32, IsodateError> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(parser_error(format!(
            "invalid {name}: expected ASCII digits, got {text:?}"
        )));
    }
    text.parse::<u32>()
        .map_err(|_| iso_error(format!("{name} value is out of range")))
}

fn parse_2_digits(text: &str, name: &str) -> Result<u32, IsodateError> {
    let bytes = text.as_bytes();
    if bytes.len() != 2 || !bytes[0].is_ascii_digit() || !bytes[1].is_ascii_digit() {
        return Err(parser_error(format!(
            "invalid {name}: expected two ASCII digits, got {text:?}"
        )));
    }
    Ok(u32::from(bytes[0] - b'0') * 10 + u32::from(bytes[1] - b'0'))
}

fn parse_fraction_nanos(digits: &str) -> Result<u32, IsodateError> {
    let bytes = digits.as_bytes();
    if bytes.is_empty() {
        return Err(parser_error(
            "decimal separator must be followed by fractional digits",
        ));
    }
    if bytes.len() > 9 {
        return Err(parser_error("fractional seconds may have at most 9 digits"));
    }
    let mut nanos: u32 = 0;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return Err(parser_error("fractional seconds must be ASCII digits"));
        }
        nanos = nanos * 10 + u32::from(byte - b'0');
    }
    for _ in bytes.len()..9 {
        nanos *= 10;
    }
    Ok(nanos)
}

fn format_seconds(seconds: f64) -> String {
    let text = format!("{seconds}");
    if text.contains('e') || text.contains('E') {
        // Display for f64 does not use exponent notation, but keep a fixed
        // fallback so non-finite or unusual manual values never panic.
        let fixed = format!("{seconds:.9}");
        fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}
