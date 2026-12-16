#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Cron expression parsing and iteration shaped like Python's `croniter`.
//!
//! Supports 5-field expressions (`minute hour day-of-month month day-of-week`),
//! 6-field expressions with seconds **last**, and 7-field expressions with the
//! year last. Also supports the usual macros (`@hourly`, `@daily`, ...), month
//! and weekday names, lists, ranges (with wrap-around), steps, `?`, the
//! day-of-month `L` form and the day-of-week `nL` (last weekday) and `n#k`
//! (k-th weekday) forms.
//!
//! ```
//! use chrono::NaiveDate;
//! use croniter::Croniter;
//!
//! let start = NaiveDate::from_ymd_opt(2026, 1, 1)
//!     .unwrap()
//!     .and_hms_opt(10, 30, 15)
//!     .unwrap();
//! let mut cron = Croniter::new("@hourly", start).unwrap();
//! let next = cron.get_next().unwrap();
//! assert_eq!(
//!     next,
//!     NaiveDate::from_ymd_opt(2026, 1, 1)
//!         .unwrap()
//!         .and_hms_opt(11, 0, 0)
//!         .unwrap()
//! );
//!
//! let mut weekdays = Croniter::new("0 9 * * MON-FRI", start).unwrap();
//! let first = weekdays.get_next().unwrap();
//! assert_eq!(
//!     first,
//!     NaiveDate::from_ymd_opt(2026, 1, 2)
//!         .unwrap()
//!         .and_hms_opt(9, 0, 0)
//!         .unwrap()
//! );
//! ```
//!
//! # Field order
//!
//! | Fields | Meaning |
//! |---|---|
//! | 5 | `minute hour day-of-month month day-of-week` (seconds are `0`) |
//! | 6 | the same, then `second` last |
//! | 7 | the same, then `second` and `year` last |
//!
//! # Day matching
//!
//! Day-of-month and day-of-week use Vixie cron OR semantics: when both fields
//! are restricted, a date matches when *either* matches. When one field is
//! unrestricted (`*` or `?`), only the other one constrains the date.
//!
//! # Limits
//!
//! - Times are naive (`chrono::NaiveDateTime`); there is no timezone or DST
//!   handling.
//! - `get_next` and `get_prev` search at most 400 years from the cursor and
//!   then return `None`; the cursor does not move on `None`.
//! - A 7-field expression only matches years `1970..=2099` (even for `*`).
//!   With 5 or 6 fields the year is unrestricted.
//! - Only seconds `0`, whole minutes, hours, and calendar days are supported;
//!   sub-second parts never match.
//! - Not ported: timezone-aware schedules, `L-3` day offsets, `W` (nearest
//!   weekday), `H` hashed fields, the `second_at_beginning` / `day_or=false`
//!   croniter options, and alternate start/return types.
//! - Month and weekday names are the three-letter English abbreviations
//!   (`JAN`..`DEC`, `SUN`..`SAT`), matched case-insensitively.
//! - `?` is accepted only in the day-of-month and day-of-week fields and only
//!   as the whole field; it means the same as `*`.

use std::collections::BTreeSet;

use chrono::{Datelike, Months, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use thiserror::Error;

/// Errors returned when a cron expression is parsed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CroniterError {
    /// The expression is malformed: wrong field count, bad syntax, an unknown
    /// name or macro, or an invalid step.
    #[error("invalid cron expression: {0}")]
    InvalidExpression(String),
    /// A numeric value is outside the allowed range for its field.
    #[error("cron value out of range: {0}")]
    OutOfRange(String),
}

/// A parsed cron expression with a moving cursor, shaped like `croniter`.
///
/// The cursor starts at the `start` value passed to [`Croniter::new`].
/// [`Croniter::get_next`] and [`Croniter::get_prev`] move the cursor to the
/// returned value; [`Croniter::next_times`] and [`Croniter::matches`] leave it
/// unchanged.
#[derive(Debug, Clone)]
pub struct Croniter {
    spec: CronSpec,
    cursor: NaiveDateTime,
}

impl Croniter {
    /// Parses `expr` and creates an iterator with its cursor at `start`.
    ///
    /// # Errors
    ///
    /// Returns [`CroniterError::InvalidExpression`] for malformed expressions
    /// (including `@reboot` and unknown macros) and
    /// [`CroniterError::OutOfRange`] for numeric values outside the range of
    /// their field.
    pub fn new(expr: &str, start: NaiveDateTime) -> Result<Croniter, CroniterError> {
        let spec = parse_expression(expr)?;
        Ok(Croniter {
            spec,
            cursor: start,
        })
    }

    /// Returns `true` when `expr` parses as a valid cron expression.
    ///
    /// This includes the macros `@yearly`, `@annually`, `@monthly`, `@weekly`,
    /// `@daily`, `@midnight` and `@hourly`. `@reboot` and unknown macros are
    /// not valid.
    pub fn is_valid(expr: &str) -> bool {
        parse_expression(expr).is_ok()
    }

    /// Returns the earliest matching instant strictly after the cursor and
    /// moves the cursor to it.
    ///
    /// Five-field expressions have seconds fixed at `0`. Returns `None` when
    /// no match exists within 400 years of the cursor; the cursor is unchanged
    /// in that case.
    pub fn get_next(&mut self) -> Option<NaiveDateTime> {
        let next = self.spec.next_after(self.cursor)?;
        self.cursor = next;
        Some(next)
    }

    /// Returns the latest matching instant strictly before the cursor and
    /// moves the cursor to it.
    ///
    /// Returns `None` when no match exists within 400 years before the cursor;
    /// the cursor is unchanged in that case.
    pub fn get_prev(&mut self) -> Option<NaiveDateTime> {
        let prev = self.spec.prev_before(self.cursor)?;
        self.cursor = prev;
        Some(prev)
    }

    /// Returns up to `n` matches that follow the cursor, leaving the cursor
    /// unchanged.
    ///
    /// The search stops early when no more matches exist (or after 400 years),
    /// so the returned vector can be shorter than `n`.
    pub fn next_times(&self, n: usize) -> Vec<NaiveDateTime> {
        let mut probe = self.clone();
        let mut out = Vec::new();
        for _ in 0..n {
            match probe.get_next() {
                Some(dt) => out.push(dt),
                None => break,
            }
        }
        out
    }

    /// Returns `true` when `at` matches every field of the expression.
    ///
    /// Instants with a non-zero nanosecond never match. Day-of-month and
    /// day-of-week follow Vixie cron OR semantics (see the crate docs).
    pub fn matches(&self, at: NaiveDateTime) -> bool {
        self.spec.matches(at)
    }
}

// ---------------------------------------------------------------------------
// Parsed representation
// ---------------------------------------------------------------------------

/// Maximum number of years that `get_next` and `get_prev` search.
const SEARCH_YEARS: u32 = 400;
const SEARCH_MONTHS: u32 = SEARCH_YEARS * 12;

const YEAR_MIN: i32 = 1970;
const YEAR_MAX: i32 = 2099;
const YEAR_COUNT: usize = (YEAR_MAX - YEAR_MIN + 1) as usize;
const YEAR_WORDS: usize = YEAR_COUNT.div_ceil(64);

#[derive(Debug, Clone)]
struct CronSpec {
    seconds: u64,
    minutes: u64,
    hours: u32,
    months: u16,
    dom_days: u32,
    dom_last: bool,
    dom_unrestricted: bool,
    dow_days: u8,
    dow_last: u8,
    dow_nth: u64,
    dow_unrestricted: bool,
    /// `None` when no year field was given (any year matches). `Some` for a
    /// 7-field expression: only these years (1970..=2099) match.
    years: Option<[u64; YEAR_WORDS]>,
}

impl CronSpec {
    fn has_second(&self, second: u32) -> bool {
        self.seconds & (1u64 << second) != 0
    }

    fn has_minute(&self, minute: u32) -> bool {
        self.minutes & (1u64 << minute) != 0
    }

    fn has_hour(&self, hour: u32) -> bool {
        self.hours & (1u32 << hour) != 0
    }

    fn month_allowed(&self, month: u32) -> bool {
        self.months & (1u16 << (month - 1)) != 0
    }

    fn year_matches(&self, year: i32) -> bool {
        match self.years {
            None => true,
            Some(mask) => {
                let offset = year - YEAR_MIN;
                if !(0..YEAR_COUNT as i32).contains(&offset) {
                    return false;
                }
                let index = offset as usize;
                mask[index / 64] & (1u64 << (index % 64)) != 0
            }
        }
    }

    fn date_allowed(&self, date: NaiveDate) -> bool {
        if !self.year_matches(date.year()) {
            return false;
        }
        if !self.month_allowed(date.month()) {
            return false;
        }
        self.day_matches(date)
    }

    fn day_matches(&self, date: NaiveDate) -> bool {
        match (self.dom_unrestricted, self.dow_unrestricted) {
            (true, true) => true,
            (false, true) => self.dom_matches(date),
            (true, false) => self.dow_matches(date),
            (false, false) => self.dom_matches(date) || self.dow_matches(date),
        }
    }

    fn dom_matches(&self, date: NaiveDate) -> bool {
        let day = date.day();
        if self.dom_days & (1u32 << (day - 1)) != 0 {
            return true;
        }
        self.dom_last && day == u32::from(days_in_month(date.year(), date.month()))
    }

    fn dow_matches(&self, date: NaiveDate) -> bool {
        let weekday = date.weekday().num_days_from_sunday();
        if self.dow_days & (1u8 << weekday) != 0 {
            return true;
        }
        let day = date.day();
        let dim = u32::from(days_in_month(date.year(), date.month()));
        if self.dow_last & (1u8 << weekday) != 0 && day + 7 > dim {
            return true;
        }
        if self.dow_nth != 0 {
            let occurrence = (day - 1) / 7 + 1;
            if self.dow_nth & (1u64 << (weekday * 8 + occurrence)) != 0 {
                return true;
            }
        }
        false
    }

    fn matches(&self, at: NaiveDateTime) -> bool {
        if at.nanosecond() != 0 {
            return false;
        }
        if !self.year_matches(at.year()) {
            return false;
        }
        if !self.month_allowed(at.month()) {
            return false;
        }
        if !self.has_hour(at.hour()) {
            return false;
        }
        if !self.has_minute(at.minute()) {
            return false;
        }
        if !self.has_second(at.second()) {
            return false;
        }
        self.day_matches(at.date())
    }

    /// Earliest allowed time-of-day greater than or equal to `h:m:s`.
    fn earliest_time_from(&self, h: u32, m: u32, s: u32) -> Option<NaiveTime> {
        let mut hour_bits = self.hours & (!0u32 << h);
        while hour_bits != 0 {
            let hh = hour_bits.trailing_zeros();
            hour_bits &= hour_bits - 1;
            let m_start = if hh == h { m } else { 0 };
            let mut minute_bits = self.minutes & (!0u64 << m_start);
            while minute_bits != 0 {
                let mm = minute_bits.trailing_zeros();
                minute_bits &= minute_bits - 1;
                let s_start = if hh == h && mm == m { s } else { 0 };
                let second_bits = self.seconds & (!0u64 << s_start);
                if second_bits != 0 {
                    let ss = second_bits.trailing_zeros();
                    return NaiveTime::from_hms_opt(hh, mm, ss);
                }
            }
        }
        None
    }

    /// Latest allowed time-of-day less than or equal to `h:m:s`.
    fn latest_time_until(&self, h: u32, m: u32, s: u32) -> Option<NaiveTime> {
        let mut hour_bits = if h >= 23 {
            self.hours
        } else {
            self.hours & ((1u32 << (h + 1)) - 1)
        };
        while hour_bits != 0 {
            let hh = 31 - hour_bits.leading_zeros();
            hour_bits &= !(1u32 << hh);
            let m_end = if hh == h { m } else { 59 };
            let mut minute_bits = if m_end >= 59 {
                self.minutes
            } else {
                self.minutes & ((1u64 << (m_end + 1)) - 1)
            };
            while minute_bits != 0 {
                let mm = 63 - minute_bits.leading_zeros();
                minute_bits &= !(1u64 << mm);
                let s_end = if hh == h && mm == m { s } else { 59 };
                let second_bits = if s_end >= 59 {
                    self.seconds
                } else {
                    self.seconds & ((1u64 << (s_end + 1)) - 1)
                };
                if second_bits != 0 {
                    let ss = 63 - second_bits.leading_zeros();
                    return NaiveTime::from_hms_opt(hh, mm, ss);
                }
            }
        }
        None
    }

    /// Earliest match strictly after `cursor`, searching at most 400 years.
    fn next_after(&self, cursor: NaiveDateTime) -> Option<NaiveDateTime> {
        let limit = cursor.date().checked_add_months(Months::new(SEARCH_MONTHS));
        let cursor_date = cursor.date();
        let mut date = cursor_date;
        loop {
            if let Some(limit) = limit {
                if date > limit {
                    return None;
                }
            }
            if !self.year_matches(date.year()) {
                let next_year = date.year().checked_add(1)?;
                date = NaiveDate::from_ymd_opt(next_year, 1, 1)?;
                continue;
            }
            if !self.month_allowed(date.month()) {
                date = next_allowed_month_start(date, self.months)?;
                continue;
            }
            if self.date_allowed(date) {
                let time = if date == cursor_date {
                    let (h, m, s) = (cursor.hour(), cursor.minute(), cursor.second());
                    if s < 59 {
                        self.earliest_time_from(h, m, s + 1)
                    } else if m < 59 {
                        self.earliest_time_from(h, m + 1, 0)
                    } else if h < 23 {
                        self.earliest_time_from(h + 1, 0, 0)
                    } else {
                        None
                    }
                } else {
                    self.earliest_time_from(0, 0, 0)
                };
                if let Some(time) = time {
                    return Some(date.and_time(time));
                }
            }
            date = date.succ_opt()?;
        }
    }

    /// Latest match strictly before `cursor`, searching at most 400 years.
    fn prev_before(&self, cursor: NaiveDateTime) -> Option<NaiveDateTime> {
        let limit = cursor.date().checked_sub_months(Months::new(SEARCH_MONTHS));
        let cursor_date = cursor.date();
        let mut date = cursor_date;
        loop {
            if let Some(limit) = limit {
                if date < limit {
                    return None;
                }
            }
            if !self.year_matches(date.year()) {
                let prev_year = date.year().checked_sub(1)?;
                date = NaiveDate::from_ymd_opt(prev_year, 12, 31)?;
                continue;
            }
            if !self.month_allowed(date.month()) {
                date = previous_allowed_month_end(date, self.months)?;
                continue;
            }
            if self.date_allowed(date) {
                let bounds = if date == cursor_date {
                    let (h, m, s) = (cursor.hour(), cursor.minute(), cursor.second());
                    if cursor.nanosecond() > 0 {
                        Some((h, m, s))
                    } else if s > 0 {
                        Some((h, m, s - 1))
                    } else if m > 0 {
                        Some((h, m - 1, 59))
                    } else if h > 0 {
                        Some((h - 1, 59, 59))
                    } else {
                        None
                    }
                } else {
                    Some((23, 59, 59))
                };
                if let Some((h, m, s)) = bounds {
                    if let Some(time) = self.latest_time_until(h, m, s) {
                        return Some(date.and_time(time));
                    }
                }
            }
            date = date.pred_opt()?;
        }
    }
}

fn field_mask_u64(values: &BTreeSet<i64>) -> u64 {
    values
        .iter()
        .fold(0u64, |mask, &value| mask | (1u64 << (value as u32)))
}

fn field_mask_u32(values: &BTreeSet<i64>) -> u32 {
    values
        .iter()
        .fold(0u32, |mask, &value| mask | (1u32 << (value as u32)))
}

fn field_mask_months(values: &BTreeSet<i64>) -> u16 {
    values
        .iter()
        .fold(0u16, |mask, &value| mask | (1u16 << (value as u32 - 1)))
}

fn field_mask_dom_days(values: &BTreeSet<i64>) -> u32 {
    values
        .iter()
        .fold(0u32, |mask, &value| mask | (1u32 << (value as u32 - 1)))
}

fn field_mask_dow_days(values: &BTreeSet<i64>) -> u8 {
    values
        .iter()
        .fold(0u8, |mask, &value| mask | (1u8 << (value as u32)))
}

fn field_mask_dow_set(values: &BTreeSet<u8>) -> u8 {
    values
        .iter()
        .fold(0u8, |mask, &value| mask | (1u8 << value))
}

fn field_mask_nth_dow(values: &[(u8, u8)]) -> u64 {
    values.iter().fold(0u64, |mask, &(weekday, nth)| {
        mask | (1u64 << (u32::from(weekday) * 8 + u32::from(nth)))
    })
}

fn field_mask_years(values: &BTreeSet<i64>) -> [u64; YEAR_WORDS] {
    let mut mask = [0u64; YEAR_WORDS];
    for &value in values {
        let offset = value - i64::from(YEAR_MIN);
        if (0..YEAR_COUNT as i64).contains(&offset) {
            let index = offset as usize;
            mask[index / 64] |= 1u64 << (index % 64);
        }
    }
    mask
}

/// First day of the next allowed month after `date`'s month.
fn next_allowed_month_start(date: NaiveDate, months: u16) -> Option<NaiveDate> {
    if months == 0 {
        return None;
    }
    let mut year = date.year();
    let mut month = date.month() + 1;
    loop {
        while month <= 12 {
            if months & (1u16 << (month - 1)) != 0 {
                return NaiveDate::from_ymd_opt(year, month, 1);
            }
            month += 1;
        }
        year = year.checked_add(1)?;
        month = 1;
    }
}

/// Last day of the previous allowed month before `date`'s month.
fn previous_allowed_month_end(date: NaiveDate, months: u16) -> Option<NaiveDate> {
    if months == 0 {
        return None;
    }
    let mut year = date.year();
    let mut month = date.month();
    loop {
        if month == 1 {
            year = year.checked_sub(1)?;
            month = 12;
        } else {
            month -= 1;
        }
        if months & (1u16 << (month - 1)) != 0 {
            let day = u32::from(days_in_month(year, month));
            return NaiveDate::from_ymd_opt(year, month, day);
        }
    }
}

fn days_in_month(year: i32, month: u32) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

// ---------------------------------------------------------------------------
// Expression parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    Second,
    Minute,
    Hour,
    Dom,
    Month,
    Dow,
    Year,
}

impl FieldKind {
    fn name(self) -> &'static str {
        match self {
            FieldKind::Second => "second",
            FieldKind::Minute => "minute",
            FieldKind::Hour => "hour",
            FieldKind::Dom => "day-of-month",
            FieldKind::Month => "month",
            FieldKind::Dow => "day-of-week",
            FieldKind::Year => "year",
        }
    }

    /// Lowest accepted raw numeric value.
    fn raw_min(self) -> i64 {
        match self {
            FieldKind::Dom | FieldKind::Month => 1,
            FieldKind::Year => 1970,
            FieldKind::Second | FieldKind::Minute | FieldKind::Hour | FieldKind::Dow => 0,
        }
    }

    /// Highest accepted raw numeric value. For day-of-week this is 7 (an
    /// alias for Sunday, value 0).
    fn raw_max(self) -> i64 {
        match self {
            FieldKind::Second | FieldKind::Minute => 59,
            FieldKind::Hour => 23,
            FieldKind::Dom => 31,
            FieldKind::Month => 12,
            FieldKind::Dow => 7,
            FieldKind::Year => 2099,
        }
    }

    fn allows_question(self) -> bool {
        matches!(self, FieldKind::Dom | FieldKind::Dow)
    }
}

/// A single parsed field, before conversion into the typed spec.
#[derive(Debug, Clone)]
struct ParsedField {
    values: BTreeSet<i64>,
    unrestricted: bool,
    last_day: bool,
    last_dow: BTreeSet<u8>,
    nth_dow: Vec<(u8, u8)>,
}

impl ParsedField {
    fn new(unrestricted: bool) -> ParsedField {
        ParsedField {
            values: BTreeSet::new(),
            unrestricted,
            last_day: false,
            last_dow: BTreeSet::new(),
            nth_dow: Vec::new(),
        }
    }

    /// All raw values of a field (used for `*` and `?`).
    fn full(kind: FieldKind, unrestricted: bool) -> ParsedField {
        let mut parsed = ParsedField::new(unrestricted);
        for raw in kind.raw_min()..=kind.raw_max() {
            parsed.values.insert(normalize_value(kind, raw));
        }
        parsed
    }
}

fn invalid(message: impl Into<String>) -> CroniterError {
    CroniterError::InvalidExpression(message.into())
}

fn invalid_field(kind: FieldKind, message: impl AsRef<str>) -> CroniterError {
    invalid(format!("{} field: {}", kind.name(), message.as_ref()))
}

/// Maps raw day-of-week 7 to 0 (Sunday); leaves every other value unchanged.
fn normalize_value(kind: FieldKind, value: i64) -> i64 {
    if kind == FieldKind::Dow && value == 7 {
        0
    } else {
        value
    }
}

fn month_name(token: &str) -> Option<i64> {
    match token.to_ascii_uppercase().as_str() {
        "JAN" => Some(1),
        "FEB" => Some(2),
        "MAR" => Some(3),
        "APR" => Some(4),
        "MAY" => Some(5),
        "JUN" => Some(6),
        "JUL" => Some(7),
        "AUG" => Some(8),
        "SEP" => Some(9),
        "OCT" => Some(10),
        "NOV" => Some(11),
        "DEC" => Some(12),
        _ => None,
    }
}

fn weekday_name(token: &str) -> Option<i64> {
    match token.to_ascii_uppercase().as_str() {
        "SUN" => Some(0),
        "MON" => Some(1),
        "TUE" => Some(2),
        "WED" => Some(3),
        "THU" => Some(4),
        "FRI" => Some(5),
        "SAT" => Some(6),
        _ => None,
    }
}

/// Parses one raw value (number or name) and checks the field bounds.
fn parse_value(kind: FieldKind, token: &str) -> Result<i64, CroniterError> {
    if token.is_empty() {
        return Err(invalid_field(kind, "empty value"));
    }
    let named = match kind {
        FieldKind::Month => month_name(token),
        FieldKind::Dow => weekday_name(token),
        _ => None,
    };
    let value = match named {
        Some(value) => value,
        None => token
            .parse::<i64>()
            .map_err(|_| invalid_field(kind, format!("invalid value '{token}'")))?,
    };
    let (min, max) = (kind.raw_min(), kind.raw_max());
    if value < min || value > max {
        return Err(CroniterError::OutOfRange(format!(
            "{} value {value} is outside {min}..={max} (in '{token}')",
            kind.name()
        )));
    }
    Ok(value)
}

fn parse_field(field: &str, kind: FieldKind) -> Result<ParsedField, CroniterError> {
    if field.is_empty() {
        return Err(invalid_field(kind, "field is empty"));
    }
    if field == "*" {
        return Ok(ParsedField::full(kind, true));
    }
    if field == "?" {
        if !kind.allows_question() {
            return Err(invalid_field(kind, "'?' is only allowed in day fields"));
        }
        return Ok(ParsedField::full(kind, true));
    }

    let mut out = ParsedField::new(false);
    for item in field.split(',') {
        if item.is_empty() {
            return Err(invalid_field(kind, "empty list item"));
        }
        parse_item(kind, item, &mut out)?;
    }

    if kind == FieldKind::Dom {
        if out.values.is_empty() && !out.last_day {
            return Err(invalid_field(kind, "no day values"));
        }
    } else if kind == FieldKind::Dow {
        if out.values.is_empty() && out.last_dow.is_empty() && out.nth_dow.is_empty() {
            return Err(invalid_field(kind, "no weekday values"));
        }
    } else if out.values.is_empty() {
        return Err(invalid_field(kind, "no values"));
    }

    // Keep the nth-weekday list deterministic and free of duplicates.
    out.nth_dow.sort_unstable();
    out.nth_dow.dedup();
    Ok(out)
}

fn parse_item(kind: FieldKind, item: &str, out: &mut ParsedField) -> Result<(), CroniterError> {
    if item == "?" {
        return Err(invalid_field(kind, "'?' must be the whole field"));
    }

    // Day-of-month `L`: the last day of the month.
    if kind == FieldKind::Dom {
        if item.eq_ignore_ascii_case("L") {
            out.last_day = true;
            return Ok(());
        }
        if item.contains('L') || item.contains('l') {
            return Err(invalid_field(
                kind,
                format!("'L' must be a standalone list item, got '{item}'"),
            ));
        }
    }

    // Day-of-week special forms: `n#k` (k-th weekday) and `nL` (last weekday).
    if kind == FieldKind::Dow {
        if let Some((weekday_part, occurrence_part)) = item.split_once('#') {
            if weekday_part.is_empty() || occurrence_part.is_empty() {
                return Err(invalid_field(
                    kind,
                    format!("invalid nth-weekday form '{item}'"),
                ));
            }
            let weekday = normalize_value(kind, parse_value(kind, weekday_part)?);
            let occurrence = occurrence_part
                .parse::<i64>()
                .map_err(|_| invalid_field(kind, format!("invalid occurrence in '{item}'")))?;
            if !(1..=5).contains(&occurrence) {
                return Err(CroniterError::OutOfRange(format!(
                    "day-of-week occurrence {occurrence} is outside 1..=5 (in '{item}')"
                )));
            }
            out.nth_dow.push((weekday as u8, occurrence as u8));
            return Ok(());
        }
        if item.len() >= 2 && (item.ends_with('L') || item.ends_with('l')) {
            let weekday_part = &item[..item.len() - 1];
            let weekday = normalize_value(kind, parse_value(kind, weekday_part)?);
            out.last_dow.insert(weekday as u8);
            return Ok(());
        }
    } else if item.contains('#') {
        return Err(invalid_field(
            kind,
            format!("'#' is only allowed in day-of-week, got '{item}'"),
        ));
    }

    // Split an optional `/step`.
    let (base, step) = match item.split_once('/') {
        Some((base, step_part)) => {
            if base.is_empty() || step_part.is_empty() || step_part.contains('/') {
                return Err(invalid_field(kind, format!("invalid step syntax '{item}'")));
            }
            let step_value = step_part.parse::<i64>().map_err(|_| {
                invalid_field(kind, format!("invalid step '{step_part}' in '{item}'"))
            })?;
            if step_value <= 0 {
                return Err(invalid_field(
                    kind,
                    format!("step must be positive, got '{step_part}'"),
                ));
            }
            let step = usize::try_from(step_value).unwrap_or(usize::MAX).max(1);
            (base, Some(step))
        }
        None => (item, None),
    };

    let mut raw_values: Vec<i64> = Vec::new();
    if base == "*" {
        raw_values.extend(kind.raw_min()..=kind.raw_max());
    } else if let Some((left, right)) = base.split_once('-') {
        if left.is_empty() || right.is_empty() || right.contains('-') {
            return Err(invalid_field(kind, format!("invalid range '{base}'")));
        }
        let start = parse_value(kind, left)?;
        let end = parse_value(kind, right)?;
        if start <= end {
            raw_values.extend(start..=end);
        } else {
            // Wrap-around range (for example FRI-MON or 22-2).
            raw_values.extend(start..=kind.raw_max());
            raw_values.extend(kind.raw_min()..=end);
        }
    } else {
        let value = parse_value(kind, base)?;
        if step.is_some() {
            // `a/n` runs from `a` to the end of the field.
            raw_values.extend(value..=kind.raw_max());
        } else {
            out.values.insert(normalize_value(kind, value));
            return Ok(());
        }
    }

    // Day-of-week sequences are folded to 0..=6 and deduplicated before a
    // step is applied, so `FRI-MON/2` steps over [Fri, Sat, Sun, Mon] (not over
    // both raw Sunday values 0 and 7).
    if kind == FieldKind::Dow {
        let mut seen = [false; 7];
        let mut folded = Vec::with_capacity(raw_values.len());
        for raw in raw_values {
            let weekday = normalize_value(kind, raw) as usize;
            if let Some(slot) = seen.get_mut(weekday) {
                if !*slot {
                    *slot = true;
                    folded.push(weekday as i64);
                }
            }
        }
        raw_values = folded;
    }

    match step {
        Some(step) => {
            for raw in raw_values.into_iter().step_by(step) {
                out.values.insert(normalize_value(kind, raw));
            }
        }
        None => {
            for raw in raw_values {
                out.values.insert(normalize_value(kind, raw));
            }
        }
    }
    Ok(())
}

fn macro_expansion(trimmed: &str) -> Result<&'static str, CroniterError> {
    match trimmed.to_ascii_lowercase().as_str() {
        "@yearly" | "@annually" => Ok("0 0 1 1 *"),
        "@monthly" => Ok("0 0 1 * *"),
        "@weekly" => Ok("0 0 * * 0"),
        "@daily" | "@midnight" => Ok("0 0 * * *"),
        "@hourly" => Ok("0 * * * *"),
        "@reboot" => Err(invalid("@reboot has no schedule time and is not supported")),
        other => Err(invalid(format!("unknown macro '{other}'"))),
    }
}

fn parse_expression(expr: &str) -> Result<CronSpec, CroniterError> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Err(invalid("expression is empty"));
    }

    let expanded = if trimmed.starts_with('@') {
        Some(macro_expansion(trimmed)?)
    } else {
        None
    };
    let fields_source = expanded.unwrap_or(trimmed);
    let fields: Vec<&str> = fields_source.split_whitespace().collect();
    let count = fields.len();
    if !(5..=7).contains(&count) {
        return Err(invalid(format!(
            "expected 5, 6, or 7 fields, found {count}"
        )));
    }

    let minutes = parse_field(fields[0], FieldKind::Minute)?;
    let hours = parse_field(fields[1], FieldKind::Hour)?;
    let dom = parse_field(fields[2], FieldKind::Dom)?;
    let months = parse_field(fields[3], FieldKind::Month)?;
    let dow = parse_field(fields[4], FieldKind::Dow)?;
    let seconds = if count >= 6 {
        parse_field(fields[5], FieldKind::Second)?
    } else {
        let mut parsed = ParsedField::new(false);
        parsed.values.insert(0);
        parsed
    };
    let years = if count == 7 {
        let year_field = parse_field(fields[6], FieldKind::Year)?;
        Some(field_mask_years(&year_field.values))
    } else {
        None
    };

    Ok(CronSpec {
        seconds: field_mask_u64(&seconds.values),
        minutes: field_mask_u64(&minutes.values),
        hours: field_mask_u32(&hours.values),
        months: field_mask_months(&months.values),
        dom_days: field_mask_dom_days(&dom.values),
        dom_last: dom.last_day,
        dom_unrestricted: dom.unrestricted,
        dow_days: field_mask_dow_days(&dow.values),
        dow_last: field_mask_dow_set(&dow.last_dow),
        dow_nth: field_mask_nth_dow(&dow.nth_dow),
        dow_unrestricted: dow.unrestricted,
        years,
    })
}
