//! Working-hours arithmetic in Rust, shaped like the `working_hours` gem.
//!
//! A [`WorkingHours`] value holds a weekly schedule (per-weekday opening
//! ranges) plus exact-date and annual holidays, and answers questions about
//! local wall-clock time: is this instant working time, how many working
//! seconds lie between two instants, and where do I land when I add or
//! subtract working time.
//!
//! ```
//! use chrono::{NaiveDate, Weekday};
//! use working_hours::{Config, WorkingHours};
//!
//! let wh = WorkingHours::default(); // Mon-Fri 09:00-17:00
//! let monday_1630 = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(16, 30, 0).unwrap();
//! let tuesday_0930 = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap().and_hms_opt(9, 30, 0).unwrap();
//!
//! assert_eq!(wh.working_seconds_between(monday_1630, tuesday_0930), 3600);
//! assert_eq!(wh.add_working_seconds(monday_1630, 3600), Some(tuesday_0930));
//!
//! // A custom schedule with two ranges and a lunch break.
//! let config = Config::default()
//!     .workday(Weekday::Mon, &[("09:00", "12:00"), ("13:00", "17:00")])
//!     .unwrap();
//! let custom = WorkingHours::new(config);
//! assert_eq!(custom.working_hours_between(
//!     NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(9, 0, 0).unwrap(),
//!     NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(17, 0, 0).unwrap(),
//! ), 7.0);
//! ```
//!
//! # Behaviour
//!
//! - All arithmetic uses `chrono::NaiveDateTime` (local wall-clock time). There
//!   is no timezone or DST handling; convert at the edges if you need it.
//! - A day's ranges are half-open `[start, end)`. Times are `"HH:MM"` or
//!   `"HH:MM:SS"`; `"24:00"` is accepted as an end time only.
//! - Ranges for a day are sorted and must not overlap. Adjacent ranges
//!   (`09:00-12:00` and `12:00-17:00`) are allowed.
//! - Holidays remove a whole day. `annual_holiday(month, day)` removes that
//!   month/day in every year; February 29 is allowed (only leap years have
//!   that date).
//! - Searches for the next or previous working time look ahead/behind at most
//!   400 years (one Gregorian cycle) and return `None` when nothing is found.
//!   `add_working_seconds` / `subtract_working_seconds` return `None` when the
//!   requested span exceeds 400 years of elapsed time.
//! - `working_seconds_between(start, end)` returns `0` when `end <= start`.
//! - Adding and subtracting normalize outside-working-time instants first:
//!   `add_*` moves forward to [`WorkingHours::next_working_time`] and
//!   `subtract_*` moves back to the end of the previous working range.
//!   A zero-length add/subtract still returns that normalized instant.
//!
//! # Limits
//!
//! - No per-date custom hours, time zones, DST transitions or overnight ranges
//!   (a range ending at `"24:00"` is the only way to reach midnight).
//! - No mutable/global configuration; build a [`Config`] and pass it to
//!   [`WorkingHours::new`].

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeSet;

use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use thiserror::Error;

const DAY_SECONDS: u32 = 86_400;
/// One full Gregorian cycle (400 years). Used as the bounded search horizon.
const HORIZON_DAYS: u64 = 146_097;
/// Upper bound on an add/subtract request: 400 years of seconds.
const MAX_SPAN_SECONDS: u64 = 12_648_960_000;

/// Errors returned while building a [`Config`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorkingHoursError {
    /// A time of day was not a valid `"HH:MM"` / `"HH:MM:SS"` value.
    #[error("invalid time: {0}")]
    InvalidTime(String),
    /// A range had its start at or after its end.
    #[error("invalid range: {0}")]
    InvalidRange(String),
    /// Two ranges for the same weekday overlapped.
    #[error("overlapping ranges: {0}")]
    OverlappingRanges(String),
    /// An annual holiday was not a real month/day (Feb 29 is allowed).
    #[error("invalid holiday: {0}")]
    InvalidHoliday(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    start: u32,
    end: u32,
}

/// Weekly working-hour schedule plus holidays.
///
/// `Config::default()` is Monday-Friday 09:00-17:00 with no holidays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    days: [Vec<Range>; 7],
    holidays: BTreeSet<NaiveDate>,
    annual_holidays: BTreeSet<(u32, u32)>,
}

impl Default for Config {
    fn default() -> Self {
        let standard = vec![Range {
            start: 9 * 3_600,
            end: 17 * 3_600,
        }];
        let mut days: [Vec<Range>; 7] = Default::default();
        for day in [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
        ] {
            days[day.num_days_from_monday() as usize] = standard.clone();
        }
        Self {
            days,
            holidays: BTreeSet::new(),
            annual_holidays: BTreeSet::new(),
        }
    }
}

impl Config {
    /// Create the default configuration (Mon-Fri 09:00-17:00, no holidays).
    pub fn new() -> Config {
        Config::default()
    }

    /// Replace the working ranges for one weekday.
    ///
    /// Each range is `("HH:MM" | "HH:MM:SS", "HH:MM" | "HH:MM:SS")`; times
    /// are trimmed and may use one-digit hours. Passing an empty slice removes
    /// that weekday's working time. Ranges are sorted and validated: start
    /// must be before end, no two ranges may overlap, and `"24:00"` is accepted
    /// only as an end time. This consumes the config; on error the config is
    /// dropped, so clone first if the previous value is needed.
    pub fn workday(
        mut self,
        day: Weekday,
        ranges: &[(&str, &str)],
    ) -> Result<Config, WorkingHoursError> {
        let mut parsed = Vec::with_capacity(ranges.len());
        for (start_str, end_str) in ranges {
            let start = parse_clock_time(start_str)?;
            let end = parse_clock_time(end_str)?;
            if start >= DAY_SECONDS {
                return Err(WorkingHoursError::InvalidTime((*start_str).to_string()));
            }
            if start >= end {
                return Err(WorkingHoursError::InvalidRange(format!(
                    "{start_str}-{end_str}: start must be before end"
                )));
            }
            parsed.push(Range { start, end });
        }
        parsed.sort_by_key(|range| range.start);
        for pair in parsed.windows(2) {
            if pair[1].start < pair[0].end {
                return Err(WorkingHoursError::OverlappingRanges(format!(
                    "range starting at {start_str} seconds overlaps the previous range",
                    start_str = format_seconds(pair[1].start)
                )));
            }
        }
        self.days[day.num_days_from_monday() as usize] = parsed;
        Ok(self)
    }

    /// Remove all working ranges for one weekday.
    pub fn remove_workday(mut self, day: Weekday) -> Config {
        self.days[day.num_days_from_monday() as usize].clear();
        self
    }

    /// Mark one exact calendar date as a holiday.
    pub fn holiday(mut self, date: NaiveDate) -> Config {
        self.holidays.insert(date);
        self
    }

    /// Mark a month/day as a holiday in every year.
    ///
    /// The month/day must exist in a leap year (so February 29 is accepted);
    /// otherwise [`WorkingHoursError::InvalidHoliday`] is returned and this
    /// consumed config is dropped.
    pub fn annual_holiday(mut self, month: u32, day: u32) -> Result<Config, WorkingHoursError> {
        if NaiveDate::from_ymd_opt(2024, month, day).is_none() {
            return Err(WorkingHoursError::InvalidHoliday(format!(
                "{month:02}-{day:02}"
            )));
        }
        self.annual_holidays.insert((month, day));
        Ok(self)
    }
}

fn format_seconds(secs: u32) -> String {
    let hours = secs / 3_600;
    let minutes = (secs % 3_600) / 60;
    let seconds = secs % 60;
    if seconds == 0 {
        format!("{hours:02}:{minutes:02}")
    } else {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }
}

/// Parse `"HH:MM"` or `"HH:MM:SS"` into seconds from midnight.
///
/// Hours may be 0..=24; `24` is only valid with zero minutes and seconds.
fn parse_clock_time(input: &str) -> Result<u32, WorkingHoursError> {
    let trimmed = input.trim();
    let bad = || WorkingHoursError::InvalidTime(input.to_string());
    let parts: Vec<&str> = trimmed.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return Err(bad());
    }
    let mut nums = [0u32; 3];
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() || part.len() > 2 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(bad());
        }
        nums[index] = part.parse::<u32>().map_err(|_| bad())?;
    }
    let (hours, minutes, seconds) = if parts.len() == 2 {
        (nums[0], nums[1], 0)
    } else {
        (nums[0], nums[1], nums[2])
    };
    if hours > 24 || minutes > 59 || seconds > 59 {
        return Err(bad());
    }
    if hours == 24 && (minutes != 0 || seconds != 0) {
        return Err(bad());
    }
    Ok(hours * 3_600 + minutes * 60 + seconds)
}

/// Working-hours calculator for one weekly schedule.
#[derive(Debug, Clone)]
pub struct WorkingHours {
    config: Config,
}

impl Default for WorkingHours {
    fn default() -> Self {
        WorkingHours::new(Config::default())
    }
}

impl WorkingHours {
    /// Build a calculator from a configuration.
    pub fn new(config: Config) -> WorkingHours {
        WorkingHours { config }
    }

    /// Access the configuration this calculator was built with.
    pub fn config(&self) -> &Config {
        &self.config
    }

    fn is_holiday(&self, date: NaiveDate) -> bool {
        self.config.holidays.contains(&date)
            || self
                .config
                .annual_holidays
                .contains(&(date.month(), date.day()))
    }

    fn ranges(&self, date: NaiveDate) -> &[Range] {
        if self.is_holiday(date) {
            &[]
        } else {
            &self.config.days[date.weekday().num_days_from_monday() as usize]
        }
    }

    /// True when `at` falls inside a working range on a non-holiday weekday.
    pub fn is_working_time(&self, at: NaiveDateTime) -> bool {
        let secs = at.time().num_seconds_from_midnight();
        self.ranges(at.date())
            .iter()
            .any(|range| range.start <= secs && secs < range.end)
    }

    /// Return `at` when it is working time, otherwise the start of the next
    /// working range. Returns `None` when no working time exists within the
    /// next 400 years.
    pub fn next_working_time(&self, at: NaiveDateTime) -> Option<NaiveDateTime> {
        if self.is_working_time(at) {
            return Some(at);
        }
        let mut date = at.date();
        for _ in 0..=HORIZON_DAYS {
            for range in self.ranges(date) {
                if let Some(start) = instant_at(date, range.start) {
                    if start > at {
                        return Some(start);
                    }
                }
            }
            date = date.checked_add_days(Days::new(1))?;
        }
        None
    }

    /// Sum the overlap of `[start, end)` with all working ranges.
    ///
    /// Returns `0` when `end <= start`.
    pub fn working_seconds_between(&self, start: NaiveDateTime, end: NaiveDateTime) -> i64 {
        if end <= start {
            return 0;
        }
        let mut total: i64 = 0;
        let mut date = start.date();
        let last_date = end.date();
        while date <= last_date {
            let base = date.and_time(NaiveTime::MIN);
            for range in self.ranges(date) {
                let Some(range_start) =
                    base.checked_add_signed(Duration::seconds(i64::from(range.start)))
                else {
                    continue;
                };
                let Some(range_end) =
                    base.checked_add_signed(Duration::seconds(i64::from(range.end)))
                else {
                    continue;
                };
                let overlap_start = range_start.max(start);
                let overlap_end = range_end.min(end);
                if overlap_end > overlap_start {
                    total = total.saturating_add((overlap_end - overlap_start).num_seconds());
                }
            }
            match date.succ_opt() {
                Some(next) => date = next,
                None => break,
            }
        }
        total
    }

    /// Whole working minutes between two instants (`seconds / 60`).
    pub fn working_minutes_between(&self, start: NaiveDateTime, end: NaiveDateTime) -> i64 {
        self.working_seconds_between(start, end) / 60
    }

    /// Working hours between two instants as a floating-point number.
    pub fn working_hours_between(&self, start: NaiveDateTime, end: NaiveDateTime) -> f64 {
        self.working_seconds_between(start, end) as f64 / 3_600.0
    }

    /// End instant (or boundary) of the latest working range at or before `at`.
    fn previous_range_end(&self, at: NaiveDateTime) -> Option<NaiveDateTime> {
        let mut date = at.date();
        for _ in 0..=HORIZON_DAYS {
            for range in self.ranges(date).iter().rev() {
                if let Some(end) = instant_at(date, range.end) {
                    if end <= at {
                        return Some(end);
                    }
                }
            }
            date = date.checked_sub_days(Days::new(1))?;
        }
        None
    }

    /// Start instant of the working range that strictly starts before `cur`
    /// and ends at or after `cur` (used when subtracting backwards).
    ///
    /// A range that ends at midnight is found through the previous day.
    fn interval_start_before(&self, cur: NaiveDateTime) -> Option<NaiveDateTime> {
        let date = cur.date();
        let base = date.and_time(NaiveTime::MIN);
        let local_secs = (cur - base).num_seconds() as u32;
        for range in self.ranges(date) {
            if range.start < local_secs && local_secs <= range.end {
                if let Some(start) = instant_at(date, range.start) {
                    if start < cur {
                        return Some(start);
                    }
                }
            }
        }
        if local_secs == 0 {
            if let Some(prev) = date.checked_sub_days(Days::new(1)) {
                for range in self.ranges(prev) {
                    if range.end == DAY_SECONDS && range.start < DAY_SECONDS {
                        if let Some(start) = instant_at(prev, range.start) {
                            if start < cur {
                                return Some(start);
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// End instant of the working range containing `cur` (`start <= cur < end`).
    fn interval_end_after(&self, cur: NaiveDateTime) -> Option<NaiveDateTime> {
        let date = cur.date();
        let base = date.and_time(NaiveTime::MIN);
        let local_secs = (cur - base).num_seconds() as u32;
        for range in self.ranges(date) {
            if range.start <= local_secs && local_secs < range.end {
                return instant_at(date, range.end);
            }
        }
        None
    }

    /// Add working seconds to `start`, skipping non-working time.
    ///
    /// `start` is normalized first: if it is outside working time it moves
    /// forward to the next working instant ([`WorkingHours::next_working_time`]).
    /// A non-negative `seconds` value advances through working ranges; when
    /// the span ends exactly at a range end, that boundary instant is returned.
    /// A negative `seconds` value delegates to
    /// [`WorkingHours::subtract_working_seconds`].
    ///
    /// Returns `None` when there is no working time at or after `start`, when
    /// the schedule has no reachable working time, or when the result would
    /// be more than 400 years away.
    pub fn add_working_seconds(&self, start: NaiveDateTime, seconds: i64) -> Option<NaiveDateTime> {
        if seconds < 0 {
            return self.subtract_working_seconds(start, seconds.checked_neg()?);
        }
        if seconds as u64 > MAX_SPAN_SECONDS {
            return None;
        }
        let mut cur = self.next_working_time(start)?;
        let mut remaining = seconds as u64;
        while remaining > 0 {
            let end = self.interval_end_after(cur)?;
            let available = (end - cur).num_seconds() as u64;
            if available == 0 {
                return None;
            }
            if remaining <= available {
                return cur.checked_add_signed(Duration::seconds(remaining as i64));
            }
            remaining -= available;
            cur = self.next_working_time(end)?;
        }
        Some(cur)
    }

    /// Subtract working seconds from `start`, skipping non-working time.
    ///
    /// `start` is normalized first: if it is outside working time it moves
    /// back to the end of the previous working range. A non-negative `seconds`
    /// value moves backwards through working ranges; when the span ends
    /// exactly at a range start, that start instant is returned. A negative
    /// `seconds` value delegates to [`WorkingHours::add_working_seconds`].
    ///
    /// Returns `None` when there is no working time at or before `start`, when
    /// the schedule has no working time, or when the result would be more than
    /// 400 years away.
    pub fn subtract_working_seconds(
        &self,
        start: NaiveDateTime,
        seconds: i64,
    ) -> Option<NaiveDateTime> {
        if seconds < 0 {
            return self.add_working_seconds(start, seconds.checked_neg()?);
        }
        if seconds as u64 > MAX_SPAN_SECONDS {
            return None;
        }
        let mut cur = if self.is_working_time(start) {
            start
        } else {
            self.previous_range_end(start)?
        };
        let mut remaining = seconds as u64;
        while remaining > 0 {
            if let Some(range_start) = self.interval_start_before(cur) {
                let available = (cur - range_start).num_seconds() as u64;
                if available > 0 {
                    if remaining <= available {
                        return cur.checked_sub_signed(Duration::seconds(remaining as i64));
                    }
                    remaining -= available;
                    cur = range_start;
                    continue;
                }
            }
            let previous_end = self.previous_range_end(cur)?;
            if previous_end >= cur {
                return None;
            }
            cur = previous_end;
        }
        Some(cur)
    }
}

fn instant_at(date: NaiveDate, secs: u32) -> Option<NaiveDateTime> {
    date.and_time(NaiveTime::MIN)
        .checked_add_signed(Duration::seconds(i64::from(secs)))
}
