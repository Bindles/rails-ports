//! RFC 5545 recurrence rules shaped like `dateutil.rrule`.
//!
//! Supported rule parts: `FREQ`, `INTERVAL`, `COUNT`, `UNTIL`, `WKST`,
//! `BYMONTH`, `BYMONTHDAY`, `BYYEARDAY`, `BYDAY` (plain and ordinal),
//! `BYHOUR`, `BYMINUTE`, `BYSECOND` and `BYSETPOS`. `BYWEEKNO` is rejected as
//! unsupported, and unknown keys are rejected as invalid.
//!
//! ```
//! use chrono::NaiveDate;
//! use dateutil::{Frequency, RRule};
//!
//! let dtstart = NaiveDate::from_ymd_opt(2024, 1, 1)
//!     .unwrap()
//!     .and_hms_opt(9, 0, 0)
//!     .unwrap();
//! let rule = RRule::parse("FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=4", dtstart).unwrap();
//! let dates: Vec<String> = rule
//!     .occurrences(10)
//!     .iter()
//!     .map(|dt| dt.format("%Y-%m-%d").to_string())
//!     .collect();
//! assert_eq!(dates, ["2024-01-01", "2024-01-03", "2024-01-05", "2024-01-08"]);
//! ```

use std::collections::VecDeque;
use std::fmt;

use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use thiserror::Error;

use crate::relativedelta::{days_in_month, days_in_year};

/// The base repetition frequency of an [`RRule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    /// `FREQ=YEARLY`
    Yearly,
    /// `FREQ=MONTHLY`
    Monthly,
    /// `FREQ=WEEKLY`
    Weekly,
    /// `FREQ=DAILY`
    Daily,
    /// `FREQ=HOURLY`
    Hourly,
    /// `FREQ=MINUTELY`
    Minutely,
    /// `FREQ=SECONDLY`
    Secondly,
}

impl Frequency {
    fn code(self) -> &'static str {
        match self {
            Frequency::Yearly => "YEARLY",
            Frequency::Monthly => "MONTHLY",
            Frequency::Weekly => "WEEKLY",
            Frequency::Daily => "DAILY",
            Frequency::Hourly => "HOURLY",
            Frequency::Minutely => "MINUTELY",
            Frequency::Secondly => "SECONDLY",
        }
    }

    fn is_subdaily(self) -> bool {
        matches!(
            self,
            Frequency::Hourly | Frequency::Minutely | Frequency::Secondly
        )
    }
}

/// Errors returned while parsing an RFC 5545 recurrence rule.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RRuleError {
    /// The rule text is malformed, has unknown keys or invalid values, or
    /// misses `FREQ`.
    #[error("invalid recurrence rule: {0}")]
    Invalid(String),
    /// The rule uses a valid RFC 5545 part that this crate does not support
    /// (`BYWEEKNO`).
    #[error("unsupported recurrence rule: {0}")]
    Unsupported(String),
}

/// One entry of `BYDAY`: an optional ordinal and a weekday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ByDay {
    ord: Option<i8>,
    weekday: Weekday,
}

/// The `UNTIL` limit, keeping the input form so serialization can preserve it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Until {
    Date(NaiveDate),
    DateTime(NaiveDateTime),
}

/// Which range an ordinal `BYDAY` entry counts occurrences in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DayContext {
    Month,
    Year,
}

/// Safety limits for unbounded searches. A rule past them yields no more
/// occurrences instead of looping forever.
const MAX_YEARS: i64 = 400;
const MAX_SUBDAILY_PERIODS: u64 = 1_000_000;
const MAX_TOTAL_CANDIDATES: u64 = 2_000_000;

/// A parsed or builder-constructed RFC 5545 recurrence rule.
///
/// `RRule::new(dtstart)` returns a rule with no frequency (which yields no
/// occurrences). Use the builder methods to set fields, or [`RRule::parse`]
/// to read an `RRULE:` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RRule {
    dtstart: NaiveDateTime,
    freq: Option<Frequency>,
    interval: u32,
    count: Option<u32>,
    until: Option<Until>,
    byday: Vec<ByDay>,
    bymonthday: Vec<i32>,
    byyearday: Vec<i32>,
    bymonth: Vec<u32>,
    byhour: Vec<u32>,
    byminute: Vec<u32>,
    bysecond: Vec<u32>,
    bysetpos: Vec<i32>,
    wkst: Weekday,
    exdate: Vec<NaiveDateTime>,
}

impl RRule {
    /// Creates an empty rule anchored at `dtstart` (Monday week start,
    /// `INTERVAL=1`, no frequency, no limits). Fractional seconds on `dtstart`
    /// are truncated to whole seconds.
    pub fn new(dtstart: NaiveDateTime) -> RRule {
        // Recurrences have one-second precision. Normalize the anchor so a
        // fractional second on `dtstart` never drops an otherwise matching
        // occurrence at the same whole second.
        let dtstart = dtstart.with_nanosecond(0).unwrap_or(dtstart);
        RRule {
            dtstart,
            freq: None,
            interval: 1,
            count: None,
            until: None,
            byday: Vec::new(),
            bymonthday: Vec::new(),
            byyearday: Vec::new(),
            bymonth: Vec::new(),
            byhour: Vec::new(),
            byminute: Vec::new(),
            bysecond: Vec::new(),
            bysetpos: Vec::new(),
            wkst: Weekday::Mon,
            exdate: Vec::new(),
        }
    }

    /// Sets the frequency. Replaces any previous frequency.
    pub fn frequency(mut self, freq: Frequency) -> Self {
        self.freq = Some(freq);
        self
    }

    /// Sets the interval. Values below 1 are raised to 1.
    pub fn interval(mut self, n: u32) -> Self {
        self.interval = n.max(1);
        self
    }

    /// Sets the maximum number of generated occurrences (before `EXDATE`
    /// removal).
    pub fn count(mut self, n: u32) -> Self {
        self.count = Some(n);
        self
    }

    /// Sets an inclusive upper limit. Serialized as `YYYYMMDDTHHMMSSZ`.
    pub fn until(mut self, dt: NaiveDateTime) -> Self {
        self.until = Some(Until::DateTime(dt));
        self
    }

    /// Adds a plain `BYDAY` entry (for example `MO`). Repeatable.
    pub fn byweekday(mut self, day: Weekday) -> Self {
        self.byday.push(ByDay {
            ord: None,
            weekday: day,
        });
        normalize_byday(&mut self.byday);
        self
    }

    /// Adds an ordinal `BYDAY` entry (for example `+2TU` or `-1FR`).
    /// An ordinal of 0 is treated as a plain weekday. Repeatable.
    pub fn byweekday_ord(mut self, ord: i8, day: Weekday) -> Self {
        self.byday.push(ByDay {
            ord: if ord == 0 { None } else { Some(ord) },
            weekday: day,
        });
        normalize_byday(&mut self.byday);
        self
    }

    /// Adds a `BYMONTHDAY` value: `1..=31` or `-31..=-1`. Repeatable.
    pub fn bymonthday(mut self, day: i32) -> Self {
        self.bymonthday.push(day);
        self.bymonthday.sort_unstable();
        self.bymonthday.dedup();
        self
    }

    /// Adds a `BYYEARDAY` value: `1..=366` or `-366..=-1`. Repeatable.
    pub fn byyearday(mut self, day: i32) -> Self {
        self.byyearday.push(day);
        self.byyearday.sort_unstable();
        self.byyearday.dedup();
        self
    }

    /// Adds a `BYMONTH` value: `1..=12`. Repeatable.
    pub fn bymonth(mut self, month: u32) -> Self {
        self.bymonth.push(month);
        self.bymonth.sort_unstable();
        self.bymonth.dedup();
        self
    }

    /// Adds a `BYHOUR` value: `0..=23`. Repeatable.
    pub fn byhour(mut self, hour: u32) -> Self {
        self.byhour.push(hour);
        self.byhour.sort_unstable();
        self.byhour.dedup();
        self
    }

    /// Adds a `BYMINUTE` value: `0..=59`. Repeatable.
    pub fn byminute(mut self, minute: u32) -> Self {
        self.byminute.push(minute);
        self.byminute.sort_unstable();
        self.byminute.dedup();
        self
    }

    /// Adds a `BYSECOND` value: `0..=59`. Repeatable.
    pub fn bysecond(mut self, second: u32) -> Self {
        self.bysecond.push(second);
        self.bysecond.sort_unstable();
        self.bysecond.dedup();
        self
    }

    /// Adds a `BYSETPOS` value: `1..=366` or `-366..=-1`. Repeatable.
    pub fn bysetpos(mut self, pos: i32) -> Self {
        self.bysetpos.push(pos);
        self.bysetpos.sort_unstable();
        self.bysetpos.dedup();
        self
    }

    /// Sets the week start day used to group weekly periods (default Monday).
    pub fn wkst(mut self, day: Weekday) -> Self {
        self.wkst = day;
        self
    }

    /// Adds an excluded date-time. Repeatable.
    pub fn exdate(mut self, dt: NaiveDateTime) -> Self {
        self.exdate.push(dt);
        self
    }

    /// Returns the anchor date-time of the rule.
    pub fn dtstart(&self) -> NaiveDateTime {
        self.dtstart
    }

    /// Parses an `RRULE` line or value.
    ///
    /// The optional `RRULE:` prefix and lowercase text are accepted. Keys are
    /// case-insensitive and may appear in any order. Unknown keys, duplicate
    /// keys, missing `FREQ` and invalid values return [`RRuleError::Invalid`];
    /// `BYWEEKNO` returns [`RRuleError::Unsupported`].
    ///
    /// ```
    /// use chrono::NaiveDate;
    /// use dateutil::RRule;
    ///
    /// let dtstart = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    /// let rule = RRule::parse("rrule:freq=monthly;bymonthday=-1", dtstart).unwrap();
    /// assert_eq!(rule.to_string(), "RRULE:FREQ=MONTHLY;BYMONTHDAY=-1");
    /// ```
    pub fn parse(line: &str, dtstart: NaiveDateTime) -> Result<RRule, RRuleError> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err(invalid("empty rule"));
        }
        let bytes = trimmed.as_bytes();
        let body = if bytes.len() >= 6 && bytes[..6].eq_ignore_ascii_case(b"RRULE:") {
            trimmed[6..].trim()
        } else {
            trimmed
        };
        if body.is_empty() {
            return Err(invalid("missing rule parts"));
        }

        let mut rule = RRule::new(dtstart);
        let mut seen: Vec<String> = Vec::new();
        for part in body.split(';') {
            let part = part.trim();
            if part.is_empty() {
                return Err(invalid("empty rule part"));
            }
            let (key, value) = part
                .split_once('=')
                .ok_or_else(|| invalid(format!("missing '=' in {part:?}")))?;
            let key = key.trim().to_ascii_uppercase();
            let value = value.trim();
            if key.is_empty() {
                return Err(invalid("empty rule key"));
            }
            if value.is_empty() {
                return Err(invalid(format!("empty value for {key}")));
            }
            if seen.iter().any(|k| k == &key) {
                return Err(invalid(format!("duplicate rule part {key}")));
            }
            match key.as_str() {
                "FREQ" => rule.freq = Some(parse_frequency(value)?),
                "INTERVAL" => {
                    let n = parse_unsigned_value(value, "INTERVAL")?;
                    if n == 0 {
                        return Err(invalid("INTERVAL must be at least 1"));
                    }
                    rule.interval = n;
                }
                "COUNT" => rule.count = Some(parse_unsigned_value(value, "COUNT")?),
                "UNTIL" => rule.until = Some(parse_until(value)?),
                "WKST" => rule.wkst = parse_weekday_code(value)?,
                "BYDAY" => {
                    rule.byday.clear();
                    for item in value.split(',') {
                        rule.byday.push(parse_byday_item(item)?);
                    }
                    normalize_byday(&mut rule.byday);
                }
                "BYMONTHDAY" => {
                    rule.bymonthday = parse_signed_list(value, "BYMONTHDAY", 31)?;
                }
                "BYYEARDAY" => {
                    rule.byyearday = parse_signed_list(value, "BYYEARDAY", 366)?;
                }
                "BYMONTH" => rule.bymonth = parse_unsigned_list(value, "BYMONTH", 1, 12)?,
                "BYHOUR" => rule.byhour = parse_unsigned_list(value, "BYHOUR", 0, 23)?,
                "BYMINUTE" => rule.byminute = parse_unsigned_list(value, "BYMINUTE", 0, 59)?,
                "BYSECOND" => rule.bysecond = parse_unsigned_list(value, "BYSECOND", 0, 59)?,
                "BYSETPOS" => {
                    rule.bysetpos = parse_signed_list(value, "BYSETPOS", 366)?;
                }
                "BYWEEKNO" => {
                    return Err(RRuleError::Unsupported(
                        "BYWEEKNO is not supported".to_owned(),
                    ));
                }
                other => {
                    return Err(invalid(format!("unknown rule part {other}")));
                }
            }
            seen.push(key);
        }
        if rule.freq.is_none() {
            return Err(invalid("missing FREQ"));
        }
        Ok(rule)
    }

    /// Returns the first `limit` occurrences, starting from `dtstart`
    /// (inclusive).
    ///
    /// ```
    /// use chrono::{Datelike, NaiveDate};
    /// use dateutil::{Frequency, RRule};
    ///
    /// let dtstart = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap().and_hms_opt(9, 0, 0).unwrap();
    /// let rule = RRule::new(dtstart)
    ///     .frequency(Frequency::Monthly)
    ///     .bymonthday(-1)
    ///     .count(3);
    /// let days: Vec<u32> = rule.occurrences(10).iter().map(|dt| dt.day()).collect();
    /// assert_eq!(days, [31, 29, 31]);
    /// ```
    pub fn occurrences(&self, limit: usize) -> Vec<NaiveDateTime> {
        if limit == 0 {
            return Vec::new();
        }
        OccurrenceGen::new(self).take(limit).collect()
    }

    /// Returns all occurrences in `[after, before]`, inclusive.
    ///
    /// An empty vector is returned when `after > before`.
    pub fn between(&self, after: NaiveDateTime, before: NaiveDateTime) -> Vec<NaiveDateTime> {
        if after > before {
            return Vec::new();
        }
        OccurrenceGen::new(self)
            .take_while(|candidate| *candidate <= before)
            .filter(|candidate| *candidate >= after)
            .collect()
    }

    fn past_horizon(&self, date: NaiveDate) -> bool {
        let limit = i64::from(self.dtstart.year()) + MAX_YEARS;
        i64::from(date.year()) > limit
    }

    fn past_until(&self, candidate: NaiveDateTime) -> bool {
        match self.until {
            None => false,
            Some(Until::Date(date)) => candidate.date() > date,
            Some(Until::DateTime(limit)) => candidate > limit,
        }
    }

    /// Returns the candidates of period `k`, or `None` when the horizon has
    /// been passed.
    fn period_candidates(&self, k: u64, total: &mut u64) -> Option<Vec<NaiveDateTime>> {
        let freq = self.freq?;
        let interval = u64::from(self.interval.max(1));
        let candidates: Vec<NaiveDateTime> = match freq {
            Frequency::Yearly => {
                let offset = i64::try_from(k).ok()?.checked_mul(interval as i64)?;
                let year = i32::try_from(i64::from(self.dtstart.year()) + offset).ok()?;
                if self.past_horizon(NaiveDate::from_ymd_opt(year, 1, 1)?) {
                    return None;
                }
                let mut dates = Vec::new();
                let diy = days_in_year(year);
                for doy in 1..=diy {
                    if let Some(date) = NaiveDate::from_yo_opt(year, doy) {
                        if self.yearly_date_matches(date) {
                            dates.push(date);
                        }
                    }
                }
                self.expand_dates(&dates)
            }
            Frequency::Monthly => {
                let offset = i64::try_from(k).ok()?.checked_mul(interval as i64)?;
                let base = i64::from(self.dtstart.year())
                    .checked_mul(12)?
                    .checked_add(i64::from(self.dtstart.month()) - 1)?;
                let total_months = base.checked_add(offset)?;
                let year = i32::try_from(total_months.div_euclid(12)).ok()?;
                if self.past_horizon(NaiveDate::from_ymd_opt(year, 1, 1)?) {
                    return None;
                }
                let month = (total_months.rem_euclid(12) + 1) as u32;
                if !self.bymonth.is_empty() && !self.bymonth.contains(&month) {
                    Vec::new()
                } else {
                    let mut dates = Vec::new();
                    let dim = days_in_month(year, month);
                    for day in 1..=dim {
                        if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                            if self.monthly_date_matches(date) {
                                dates.push(date);
                            }
                        }
                    }
                    self.expand_dates(&dates)
                }
            }
            Frequency::Weekly => {
                let days_from_wkst = (i64::from(self.dtstart.weekday().num_days_from_monday())
                    - i64::from(self.wkst.num_days_from_monday()))
                .rem_euclid(7);
                let base = self
                    .dtstart
                    .date()
                    .checked_sub_signed(Duration::try_days(days_from_wkst)?)?;
                let weeks = k.checked_mul(interval)?;
                let days = weeks.checked_mul(7)?;
                let start = base.checked_add_days(Days::new(days))?;
                if self.past_horizon(start) {
                    return None;
                }
                let mut dates = Vec::new();
                for offset in 0..7u64 {
                    let date = start.checked_add_days(Days::new(offset))?;
                    if self.weekly_date_matches(date) {
                        dates.push(date);
                    }
                }
                self.expand_dates(&dates)
            }
            Frequency::Daily => {
                let days = k.checked_mul(interval)?;
                let date = self.dtstart.date().checked_add_days(Days::new(days))?;
                if self.past_horizon(date) {
                    return None;
                }
                if self.date_filters_match(date) {
                    self.expand_times(date)
                } else {
                    Vec::new()
                }
            }
            Frequency::Hourly => {
                let base = self.dtstart.date().and_hms_opt(self.dtstart.hour(), 0, 0)?;
                let period = base.checked_add_signed(scaled_duration(k, interval, 3600)?)?;
                if self.past_horizon(period.date()) {
                    return None;
                }
                self.hourly_candidates(period)
            }
            Frequency::Minutely => {
                let base = self.dtstart.with_second(0)?.with_nanosecond(0)?;
                let period = base.checked_add_signed(scaled_duration(k, interval, 60)?)?;
                if self.past_horizon(period.date()) {
                    return None;
                }
                self.minutely_candidates(period)
            }
            Frequency::Secondly => {
                let base = self.dtstart.with_nanosecond(0)?;
                let period = base.checked_add_signed(scaled_duration(k, interval, 1)?)?;
                if self.past_horizon(period.date()) {
                    return None;
                }
                if self.secondly_matches(period) {
                    vec![period]
                } else {
                    Vec::new()
                }
            }
        };
        *total = total.saturating_add(candidates.len() as u64);
        Some(self.apply_bysetpos(candidates))
    }

    fn yearly_date_matches(&self, date: NaiveDate) -> bool {
        let has_byyearday = !self.byyearday.is_empty();
        let has_bymonthday = !self.bymonthday.is_empty();
        let has_byday = !self.byday.is_empty();
        let has_any_day_rule = has_byyearday || has_bymonthday || has_byday;
        if has_byyearday && !self.matches_byyearday(date) {
            return false;
        }
        if !self.bymonth.is_empty() {
            if !self.bymonth.contains(&date.month()) {
                return false;
            }
        } else if !has_any_day_rule && date.month() != self.dtstart.month() {
            // With no BY* day rule at all, month and day come from dtstart.
            return false;
        }

        if has_bymonthday || has_byday {
            if has_bymonthday && !self.matches_bymonthday(date) {
                return false;
            }
            if has_byday {
                let context = if self.bymonth.is_empty() {
                    DayContext::Year
                } else {
                    DayContext::Month
                };
                if !self.matches_byday(date, context) {
                    return false;
                }
            }
        } else if !has_byyearday && date.day() != self.dtstart.day() {
            return false;
        }
        true
    }

    fn monthly_date_matches(&self, date: NaiveDate) -> bool {
        let has_bymonthday = !self.bymonthday.is_empty();
        let has_byday = !self.byday.is_empty();
        if has_bymonthday || has_byday {
            if has_bymonthday && !self.matches_bymonthday(date) {
                return false;
            }
            if has_byday && !self.matches_byday(date, DayContext::Month) {
                return false;
            }
        } else if date.day() != self.dtstart.day() {
            return false;
        }
        self.byyearday.is_empty() || self.matches_byyearday(date)
    }

    fn weekly_date_matches(&self, date: NaiveDate) -> bool {
        if self.byday.is_empty() {
            if date.weekday() != self.dtstart.weekday() {
                return false;
            }
        } else if !self
            .byday
            .iter()
            .any(|entry| entry.weekday == date.weekday())
        {
            return false;
        }
        if !self.bymonth.is_empty() && !self.bymonth.contains(&date.month()) {
            return false;
        }
        if !self.bymonthday.is_empty() && !self.matches_bymonthday(date) {
            return false;
        }
        if !self.byyearday.is_empty() && !self.matches_byyearday(date) {
            return false;
        }
        true
    }

    /// Filters used by `DAILY` and the sub-daily frequencies (ordinal `BYDAY`
    /// entries count as plain weekdays here).
    fn date_filters_match(&self, date: NaiveDate) -> bool {
        if !self.bymonth.is_empty() && !self.bymonth.contains(&date.month()) {
            return false;
        }
        if !self.bymonthday.is_empty() && !self.matches_bymonthday(date) {
            return false;
        }
        if !self.byyearday.is_empty() && !self.matches_byyearday(date) {
            return false;
        }
        if !self.byday.is_empty()
            && !self
                .byday
                .iter()
                .any(|entry| entry.weekday == date.weekday())
        {
            return false;
        }
        true
    }

    fn matches_bymonthday(&self, date: NaiveDate) -> bool {
        let day = date.day() as i32;
        let dim = days_in_month(date.year(), date.month()) as i32;
        self.bymonthday.iter().any(|&value| {
            if value > 0 {
                value == day
            } else {
                value < 0 && dim + 1 + value == day
            }
        })
    }

    fn matches_byyearday(&self, date: NaiveDate) -> bool {
        let doy = date.ordinal() as i32;
        let diy = days_in_year(date.year()) as i32;
        self.byyearday.iter().any(|&value| {
            if value > 0 {
                value == doy
            } else {
                value < 0 && diy + 1 + value == doy
            }
        })
    }

    fn matches_byday(&self, date: NaiveDate, context: DayContext) -> bool {
        let weekday = date.weekday();
        let (pos_start, pos_end) = match context {
            DayContext::Month => {
                let day = date.day() as i32;
                let dim = days_in_month(date.year(), date.month()) as i32;
                ((day - 1) / 7 + 1, -(((dim - day) / 7) + 1))
            }
            DayContext::Year => {
                let doy = date.ordinal() as i32;
                let diy = days_in_year(date.year()) as i32;
                ((doy - 1) / 7 + 1, -(((diy - doy) / 7) + 1))
            }
        };
        self.byday.iter().any(|entry| {
            if entry.weekday != weekday {
                return false;
            }
            match entry.ord {
                None => true,
                Some(ord) => {
                    let ord = i32::from(ord);
                    (ord > 0 && ord == pos_start) || (ord < 0 && ord == pos_end)
                }
            }
        })
    }

    fn expand_dates(&self, dates: &[NaiveDate]) -> Vec<NaiveDateTime> {
        let mut out = Vec::new();
        for &date in dates {
            out.extend(self.expand_times(date));
        }
        out
    }

    fn expand_times(&self, date: NaiveDate) -> Vec<NaiveDateTime> {
        let hours = if self.byhour.is_empty() {
            vec![self.dtstart.hour()]
        } else {
            self.byhour.clone()
        };
        let minutes = if self.byminute.is_empty() {
            vec![self.dtstart.minute()]
        } else {
            self.byminute.clone()
        };
        let seconds = if self.bysecond.is_empty() {
            vec![self.dtstart.second()]
        } else {
            self.bysecond.clone()
        };
        let mut out = Vec::new();
        for &hour in &hours {
            for &minute in &minutes {
                for &second in &seconds {
                    if let Some(time) = NaiveTime::from_hms_opt(hour, minute, second) {
                        out.push(NaiveDateTime::new(date, time));
                    }
                }
            }
        }
        out
    }

    fn hourly_candidates(&self, period: NaiveDateTime) -> Vec<NaiveDateTime> {
        let date = period.date();
        let hour = period.hour();
        if !self.byhour.is_empty() && !self.byhour.contains(&hour) {
            return Vec::new();
        }
        if !self.date_filters_match(date) {
            return Vec::new();
        }
        let minutes = if self.byminute.is_empty() {
            vec![self.dtstart.minute()]
        } else {
            self.byminute.clone()
        };
        let seconds = if self.bysecond.is_empty() {
            vec![self.dtstart.second()]
        } else {
            self.bysecond.clone()
        };
        let mut out = Vec::new();
        for &minute in &minutes {
            for &second in &seconds {
                if let Some(time) = NaiveTime::from_hms_opt(hour, minute, second) {
                    out.push(NaiveDateTime::new(date, time));
                }
            }
        }
        out
    }

    fn minutely_candidates(&self, period: NaiveDateTime) -> Vec<NaiveDateTime> {
        if !self.byhour.is_empty() && !self.byhour.contains(&period.hour()) {
            return Vec::new();
        }
        if !self.byminute.is_empty() && !self.byminute.contains(&period.minute()) {
            return Vec::new();
        }
        if !self.date_filters_match(period.date()) {
            return Vec::new();
        }
        let seconds = if self.bysecond.is_empty() {
            vec![self.dtstart.second()]
        } else {
            self.bysecond.clone()
        };
        let mut out = Vec::new();
        for &second in &seconds {
            if let Some(time) = NaiveTime::from_hms_opt(period.hour(), period.minute(), second) {
                out.push(NaiveDateTime::new(period.date(), time));
            }
        }
        out
    }

    fn secondly_matches(&self, instant: NaiveDateTime) -> bool {
        if !self.byhour.is_empty() && !self.byhour.contains(&instant.hour()) {
            return false;
        }
        if !self.byminute.is_empty() && !self.byminute.contains(&instant.minute()) {
            return false;
        }
        if !self.bysecond.is_empty() && !self.bysecond.contains(&instant.second()) {
            return false;
        }
        self.date_filters_match(instant.date())
    }

    fn apply_bysetpos(&self, mut candidates: Vec<NaiveDateTime>) -> Vec<NaiveDateTime> {
        candidates.sort_unstable();
        candidates.dedup();
        if self.bysetpos.is_empty() {
            return candidates;
        }
        let len = candidates.len() as i64;
        let mut selected = Vec::new();
        for &pos in &self.bysetpos {
            if pos == 0 {
                continue;
            }
            let index = if pos > 0 {
                i64::from(pos) - 1
            } else {
                len + i64::from(pos)
            };
            if (0..len).contains(&index) {
                selected.push(candidates[index as usize]);
            }
        }
        selected.sort_unstable();
        selected.dedup();
        selected
    }
}

impl fmt::Display for RRule {
    /// Serializes the rule in canonical `RRULE:...` form.
    ///
    /// Part order: `FREQ`, `INTERVAL`, `COUNT`, `UNTIL`, `WKST`, `BYMONTH`,
    /// `BYMONTHDAY`, `BYYEARDAY`, `BYDAY`, `BYHOUR`, `BYMINUTE`, `BYSECOND`,
    /// `BYSETPOS`. Defaults are omitted (`INTERVAL=1`, `WKST=MO`), list values
    /// are sorted and deduplicated, positive `BYDAY` ordinals carry a `+` sign,
    /// and `UNTIL` keeps its parsed form (date-only `YYYYMMDD`, otherwise
    /// `YYYYMMDDTHHMMSSZ`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if let Some(freq) = self.freq {
            parts.push(format!("FREQ={}", freq.code()));
        }
        if self.interval != 1 {
            parts.push(format!("INTERVAL={}", self.interval));
        }
        if let Some(count) = self.count {
            parts.push(format!("COUNT={count}"));
        }
        if let Some(until) = self.until {
            match until {
                Until::Date(date) => parts.push(format!(
                    "UNTIL={:04}{:02}{:02}",
                    date.year(),
                    date.month(),
                    date.day()
                )),
                Until::DateTime(dt) => parts.push(format!(
                    "UNTIL={:04}{:02}{:02}T{:02}{:02}{:02}Z",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute(),
                    dt.second()
                )),
            }
        }
        if self.wkst != Weekday::Mon {
            parts.push(format!("WKST={}", weekday_code(self.wkst)));
        }
        let months = sorted_unique(&self.bymonth);
        if !months.is_empty() {
            parts.push(format!("BYMONTH={}", join_csv(&months)));
        }
        let monthdays = sorted_unique(&self.bymonthday);
        if !monthdays.is_empty() {
            parts.push(format!("BYMONTHDAY={}", join_csv(&monthdays)));
        }
        let yeardays = sorted_unique(&self.byyearday);
        if !yeardays.is_empty() {
            parts.push(format!("BYYEARDAY={}", join_csv(&yeardays)));
        }
        let mut days = self.byday.clone();
        days.sort_by_key(byday_key);
        days.dedup();
        if !days.is_empty() {
            let codes: Vec<String> = days.iter().map(format_byday).collect();
            parts.push(format!("BYDAY={}", codes.join(",")));
        }
        let hours = sorted_unique(&self.byhour);
        if !hours.is_empty() {
            parts.push(format!("BYHOUR={}", join_csv(&hours)));
        }
        let minutes = sorted_unique(&self.byminute);
        if !minutes.is_empty() {
            parts.push(format!("BYMINUTE={}", join_csv(&minutes)));
        }
        let seconds = sorted_unique(&self.bysecond);
        if !seconds.is_empty() {
            parts.push(format!("BYSECOND={}", join_csv(&seconds)));
        }
        let setpos = sorted_unique(&self.bysetpos);
        if !setpos.is_empty() {
            parts.push(format!("BYSETPOS={}", join_csv(&setpos)));
        }
        write!(f, "RRULE:{}", parts.join(";"))
    }
}

/// Iterator over a rule's generated occurrences. The buffer holds selected
/// candidates of the current period, already filtered by `dtstart` and
/// `UNTIL`.
struct OccurrenceGen<'a> {
    rule: &'a RRule,
    period: u64,
    buffer: VecDeque<NaiveDateTime>,
    generated: u64,
    total_candidates: u64,
    done: bool,
}

impl<'a> OccurrenceGen<'a> {
    fn new(rule: &'a RRule) -> Self {
        OccurrenceGen {
            rule,
            period: 0,
            buffer: VecDeque::new(),
            generated: 0,
            total_candidates: 0,
            done: rule.freq.is_none(),
        }
    }

    fn refill(&mut self) {
        while self.buffer.is_empty() && !self.done {
            if let Some(count) = self.rule.count {
                if self.generated >= u64::from(count) {
                    self.done = true;
                    break;
                }
            }
            if let Some(freq) = self.rule.freq {
                if freq.is_subdaily() && self.period >= MAX_SUBDAILY_PERIODS {
                    self.done = true;
                    break;
                }
            }
            let k = self.period;
            match self.rule.period_candidates(k, &mut self.total_candidates) {
                None => {
                    self.done = true;
                }
                Some(candidates) => {
                    self.period += 1;
                    for candidate in candidates {
                        if candidate < self.rule.dtstart {
                            continue;
                        }
                        if self.rule.past_until(candidate) {
                            self.done = true;
                            break;
                        }
                        self.buffer.push_back(candidate);
                    }
                    if self.total_candidates > MAX_TOTAL_CANDIDATES {
                        self.done = true;
                    }
                }
            }
        }
    }
}

impl Iterator for OccurrenceGen<'_> {
    type Item = NaiveDateTime;

    fn next(&mut self) -> Option<NaiveDateTime> {
        loop {
            if self.buffer.is_empty() {
                self.refill();
            }
            let candidate = self.buffer.pop_front()?;
            if let Some(count) = self.rule.count {
                if self.generated >= u64::from(count) {
                    self.buffer.clear();
                    self.done = true;
                    return None;
                }
            }
            self.generated += 1;
            if self.rule.exdate.contains(&candidate) {
                continue;
            }
            return Some(candidate);
        }
    }
}

fn invalid<S: Into<String>>(message: S) -> RRuleError {
    RRuleError::Invalid(message.into())
}

fn scaled_duration(k: u64, interval: u64, unit_seconds: u64) -> Option<Duration> {
    let seconds = k.checked_mul(interval)?.checked_mul(unit_seconds)?;
    Duration::try_seconds(i64::try_from(seconds).ok()?)
}

fn parse_frequency(value: &str) -> Result<Frequency, RRuleError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "YEARLY" => Ok(Frequency::Yearly),
        "MONTHLY" => Ok(Frequency::Monthly),
        "WEEKLY" => Ok(Frequency::Weekly),
        "DAILY" => Ok(Frequency::Daily),
        "HOURLY" => Ok(Frequency::Hourly),
        "MINUTELY" => Ok(Frequency::Minutely),
        "SECONDLY" => Ok(Frequency::Secondly),
        _ => Err(invalid(format!("invalid FREQ {value:?}"))),
    }
}

fn parse_unsigned_value(value: &str, key: &str) -> Result<u32, RRuleError> {
    value
        .trim()
        .parse::<u32>()
        .map_err(|_| invalid(format!("invalid {key} value {value:?}")))
}

fn parse_until(value: &str) -> Result<Until, RRuleError> {
    let bytes = value.as_bytes();
    if bytes.len() == 8 && bytes.iter().all(u8::is_ascii_digit) {
        let year: i32 = value[0..4]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let month: u32 = value[4..6]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let day: u32 = value[6..8]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let date = NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| invalid(format!("invalid UNTIL date {value:?}")))?;
        return Ok(Until::Date(date));
    }
    let is_datetime = bytes.len() == 16
        && (bytes[15] == b'Z' || bytes[15] == b'z')
        && bytes[..15].iter().enumerate().all(|(index, byte)| {
            if index == 8 {
                *byte == b'T' || *byte == b't'
            } else {
                byte.is_ascii_digit()
            }
        });
    if is_datetime {
        let date = parse_basic_date(&value[0..8])
            .ok_or_else(|| invalid(format!("invalid UNTIL date {value:?}")))?;
        let hour: u32 = value[9..11]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let minute: u32 = value[11..13]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let second: u32 = value[13..15]
            .parse()
            .map_err(|_| invalid(format!("invalid UNTIL {value:?}")))?;
        let time = NaiveTime::from_hms_opt(hour, minute, second)
            .ok_or_else(|| invalid(format!("invalid UNTIL time {value:?}")))?;
        return Ok(Until::DateTime(NaiveDateTime::new(date, time)));
    }
    Err(invalid(format!("invalid UNTIL value {value:?}")))
}

fn parse_basic_date(value: &str) -> Option<NaiveDate> {
    if value.len() != 8 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year: i32 = value[0..4].parse().ok()?;
    let month: u32 = value[4..6].parse().ok()?;
    let day: u32 = value[6..8].parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

fn parse_weekday_code(value: &str) -> Result<Weekday, RRuleError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "MO" => Ok(Weekday::Mon),
        "TU" => Ok(Weekday::Tue),
        "WE" => Ok(Weekday::Wed),
        "TH" => Ok(Weekday::Thu),
        "FR" => Ok(Weekday::Fri),
        "SA" => Ok(Weekday::Sat),
        "SU" => Ok(Weekday::Sun),
        _ => Err(invalid(format!("invalid weekday {value:?}"))),
    }
}

fn parse_byday_item(item: &str) -> Result<ByDay, RRuleError> {
    let item = item.trim();
    if !item.is_ascii() || item.len() < 2 {
        return Err(invalid(format!("invalid BYDAY item {item:?}")));
    }
    let split = item.len() - 2;
    let weekday = parse_weekday_code(&item[split..])?;
    let number_part = &item[..split];
    if number_part.is_empty() {
        return Ok(ByDay { ord: None, weekday });
    }
    let ord: i32 = number_part
        .parse()
        .map_err(|_| invalid(format!("invalid BYDAY ordinal in {item:?}")))?;
    if ord == 0 || !(-53..=53).contains(&ord) {
        return Err(invalid(format!("BYDAY ordinal out of range in {item:?}")));
    }
    Ok(ByDay {
        ord: Some(ord as i8),
        weekday,
    })
}

fn parse_signed_list(value: &str, key: &str, max_abs: i32) -> Result<Vec<i32>, RRuleError> {
    let mut out = Vec::new();
    for item in value.split(',') {
        let parsed: i32 = item
            .trim()
            .parse()
            .map_err(|_| invalid(format!("invalid {key} value {item:?}")))?;
        if parsed == 0 || !(-max_abs..=max_abs).contains(&parsed) {
            return Err(invalid(format!("{key} value out of range: {item:?}")));
        }
        out.push(parsed);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn parse_unsigned_list(value: &str, key: &str, min: u32, max: u32) -> Result<Vec<u32>, RRuleError> {
    let mut out = Vec::new();
    for item in value.split(',') {
        let parsed = parse_unsigned_value(item, key)?;
        if !(min..=max).contains(&parsed) {
            return Err(invalid(format!("{key} value out of range: {item:?}")));
        }
        out.push(parsed);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn weekday_code(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "MO",
        Weekday::Tue => "TU",
        Weekday::Wed => "WE",
        Weekday::Thu => "TH",
        Weekday::Fri => "FR",
        Weekday::Sat => "SA",
        Weekday::Sun => "SU",
    }
}

fn byday_key(entry: &ByDay) -> (i32, i32) {
    (
        i32::from(entry.ord.unwrap_or(0)),
        entry.weekday.num_days_from_monday() as i32,
    )
}

fn normalize_byday(entries: &mut Vec<ByDay>) {
    entries.sort_by_key(byday_key);
    entries.dedup();
}

fn format_byday(entry: &ByDay) -> String {
    let code = weekday_code(entry.weekday);
    match entry.ord {
        None => code.to_owned(),
        Some(ord) if ord > 0 => format!("+{ord}{code}"),
        Some(ord) => format!("{ord}{code}"),
    }
}

fn sorted_unique<T: Ord + Copy>(values: &[T]) -> Vec<T> {
    let mut out = values.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

fn join_csv<T: fmt::Display>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
