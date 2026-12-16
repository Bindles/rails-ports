//! Recurrence rules for Rust, shaped like the Ruby `ice_cube` gem.
//!
//! A [`Schedule`] starts at a moment in UTC and holds one or more [`Rule`]s.
//! Each rule has a frequency (secondly through yearly), an interval, optional
//! date and time filters, and optional `count` / `until` limits. Instants that
//! match are returned in ascending order; exceptions (`exdates`) remove exact
//! instants.
//!
//! ```
//! use chrono::{TimeZone, Utc};
//! use ice_cube::{Rule, Schedule, Weekday};
//!
//! // Monday 2026-01-05 at 09:00 UTC.
//! let start = Utc.with_ymd_and_hms(2026, 1, 5, 9, 0, 0).unwrap();
//! let schedule = Schedule::new(start)
//!     .rule(
//!         Rule::weekly()
//!             .day_of_week(Weekday::Mon)
//!             .day_of_week(Weekday::Wed)
//!             .day_of_week(Weekday::Fri),
//!     )
//!     .unwrap();
//!
//! assert_eq!(
//!     schedule.next_occurrence(start).unwrap(),
//!     Utc.with_ymd_and_hms(2026, 1, 7, 9, 0, 0).unwrap()
//! );
//! ```
//!
//! # Semantics
//!
//! - Times are UTC only. Time zones and DST are not modelled; compare and
//!   convert at your application edge.
//! - The base time of day comes from `start`. `hour_of_day`, `minute_of_hour`
//!   and `second_of_minute` replace the start's time fields as allowed sets:
//!   for date frequencies (daily and slower) they expand each matching day
//!   into a cartesian product of allowed times; for sub-daily frequencies they
//!   act as limits on the stepped instants.
//! - `Weekly` periods start on Monday. `Monthly` days may be negative
//!   (`-1` = last day of month); months without that day are skipped.
//!   `day_of_year` is supported on `Yearly` (1..=366, invalid days skipped).
//!   `nth_day_of_week` is supported on `Monthly` only.
//! - `count(n)` limits a rule to its first `n` occurrences counted from
//!   `start` (inclusive); `until(t)` is inclusive. `occurrences` and
//!   `next_occurrence` are strictly after their argument, while `count` is
//!   still consumed from the beginning. Exceptions are applied after count, so
//!   excluding an occurrence does not give the rule a replacement occurrence.
//! - `occurring_between(a, b)` is inclusive on both ends.
//! - Search is bounded by the 400-year Gregorian cycle, so impossible rules
//!   (February 30th, fifth Monday in a month that never has one, ...) return
//!   `None` instead of looping forever. With a `count` limit, occurrences are
//!   counted sequentially from `start`.
//! - RRULE support: `FREQ`, `INTERVAL`, `COUNT`, `UNTIL`, `BYDAY` (with
//!   optional ordinal), `BYMONTHDAY`, `BYMONTH`, `BYHOUR`, `BYMINUTE`,
//!   `BYSECOND`, plus `BYYEARDAY` as an extension for `day_of_year` and
//!   `WKST=MO` (accepted, only Monday is supported). Unknown keys are errors.
//!   A date-only `UNTIL=YYYYMMDD` means 23:59:59 UTC on that date.
//! - Supported modifier combinations: date filters (`month_of_year`,
//!   `day_of_month`, `day_of_week`, `nth_day_of_week`, `day_of_year`) are
//!   rejected on sub-daily frequencies; `nth_day_of_week` is rejected outside
//!   `Monthly`; `day_of_year` is rejected outside `Yearly`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

use chrono::{
    DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike, Utc,
    Weekday as ChronoWeekday,
};

// ---------------------------------------------------------------------------
// Weekday
// ---------------------------------------------------------------------------

/// A day of the week. Weeks start on Monday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weekday {
    /// Monday, the first day of an ice-cube week.
    Mon,
    /// Tuesday.
    Tue,
    /// Wednesday.
    Wed,
    /// Thursday.
    Thu,
    /// Friday.
    Fri,
    /// Saturday.
    Sat,
    /// Sunday.
    Sun,
}

impl Weekday {
    /// Convert from a `chrono::Weekday`.
    pub fn from_chrono(day: ChronoWeekday) -> Weekday {
        match day {
            ChronoWeekday::Mon => Weekday::Mon,
            ChronoWeekday::Tue => Weekday::Tue,
            ChronoWeekday::Wed => Weekday::Wed,
            ChronoWeekday::Thu => Weekday::Thu,
            ChronoWeekday::Fri => Weekday::Fri,
            ChronoWeekday::Sat => Weekday::Sat,
            ChronoWeekday::Sun => Weekday::Sun,
        }
    }

    /// Convert to a `chrono::Weekday`.
    pub fn to_chrono(self) -> ChronoWeekday {
        match self {
            Weekday::Mon => ChronoWeekday::Mon,
            Weekday::Tue => ChronoWeekday::Tue,
            Weekday::Wed => ChronoWeekday::Wed,
            Weekday::Thu => ChronoWeekday::Thu,
            Weekday::Fri => ChronoWeekday::Fri,
            Weekday::Sat => ChronoWeekday::Sat,
            Weekday::Sun => ChronoWeekday::Sun,
        }
    }

    /// The two-letter RRULE code (`MO`, `TU`, ...).
    pub fn code(self) -> &'static str {
        match self {
            Weekday::Mon => "MO",
            Weekday::Tue => "TU",
            Weekday::Wed => "WE",
            Weekday::Thu => "TH",
            Weekday::Fri => "FR",
            Weekday::Sat => "SA",
            Weekday::Sun => "SU",
        }
    }

    /// Parse a two-letter RRULE weekday code, case-insensitively.
    pub fn from_code(code: &str) -> Option<Weekday> {
        match code.trim().to_ascii_uppercase().as_str() {
            "MO" => Some(Weekday::Mon),
            "TU" => Some(Weekday::Tue),
            "WE" => Some(Weekday::Wed),
            "TH" => Some(Weekday::Thu),
            "FR" => Some(Weekday::Fri),
            "SA" => Some(Weekday::Sat),
            "SU" => Some(Weekday::Sun),
            _ => None,
        }
    }

    fn index(self) -> usize {
        match self {
            Weekday::Mon => 0,
            Weekday::Tue => 1,
            Weekday::Wed => 2,
            Weekday::Thu => 3,
            Weekday::Fri => 4,
            Weekday::Sat => 5,
            Weekday::Sun => 6,
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

// ---------------------------------------------------------------------------
// Frequency
// ---------------------------------------------------------------------------

/// How often a [`Rule`] repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    /// Repeat every second.
    Secondly,
    /// Repeat every minute.
    Minutely,
    /// Repeat every hour.
    Hourly,
    /// Repeat every day.
    Daily,
    /// Repeat every week, with weeks starting on Monday.
    Weekly,
    /// Repeat every month on the same day of month.
    Monthly,
    /// Repeat every year on the same month and day.
    Yearly,
}

impl Frequency {
    fn is_subdaily(self) -> bool {
        matches!(
            self,
            Frequency::Secondly | Frequency::Minutely | Frequency::Hourly
        )
    }

    fn token(self) -> &'static str {
        match self {
            Frequency::Secondly => "SECONDLY",
            Frequency::Minutely => "MINUTELY",
            Frequency::Hourly => "HOURLY",
            Frequency::Daily => "DAILY",
            Frequency::Weekly => "WEEKLY",
            Frequency::Monthly => "MONTHLY",
            Frequency::Yearly => "YEARLY",
        }
    }

    /// Number of periods in the 400-year Gregorian cycle, used as a bound for
    /// "no occurrence exists" detection.
    fn cycle_bound(self) -> i64 {
        match self {
            Frequency::Daily => 146_097,
            Frequency::Weekly => 20_871,
            Frequency::Monthly => 4_800,
            Frequency::Yearly => 400,
            _ => 0,
        }
    }
}

impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.token())
    }
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// Errors from building or validating a rule or RRULE.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IceCubeError {
    /// `interval(0)` is not allowed.
    #[error("interval must be at least 1, got {0}")]
    InvalidInterval(u32),
    /// `day_of_month` must be in `1..=31` or `-31..=-1`.
    #[error("day of month must be in 1..=31 or -31..=-1, got {0}")]
    InvalidDayOfMonth(i32),
    /// `day_of_year` must be in `1..=366`.
    #[error("day of year must be in 1..=366, got {0}")]
    InvalidDayOfYear(u32),
    /// `month_of_year` must be in `1..=12`.
    #[error("month must be in 1..=12, got {0}")]
    InvalidMonth(u32),
    /// `hour_of_day` must be in `0..=23`.
    #[error("hour must be in 0..=23, got {0}")]
    InvalidHour(u32),
    /// `minute_of_hour` must be in `0..=59`.
    #[error("minute must be in 0..=59, got {0}")]
    InvalidMinute(u32),
    /// `second_of_minute` must be in `0..=59`.
    #[error("second must be in 0..=59, got {0}")]
    InvalidSecond(u32),
    /// `count(0)` is not allowed.
    #[error("count must be at least 1, got {0}")]
    InvalidCount(u32),
    /// A weekday ordinal must be in `-5..=-1` or `1..=5`.
    #[error("weekday ordinal must be in -5..=-1 or 1..=5, got {0}")]
    InvalidOrdinal(i8),
    /// The modifier is not defined for this frequency.
    #[error("{modifier} is not supported with {frequency} frequency")]
    UnsupportedModifier {
        /// The frequency of the rule.
        frequency: Frequency,
        /// The rejected modifier.
        modifier: &'static str,
    },
    /// A schedule must contain at least one rule to be valid.
    #[error("schedule has no rules")]
    NoRules,
    /// The RRULE text is malformed.
    #[error("invalid RRULE: {0}")]
    InvalidRrule(String),
    /// The RRULE key is not supported.
    #[error("unsupported RRULE key: {0}")]
    UnsupportedRruleKey(String),
}

// ---------------------------------------------------------------------------
// Rule
// ---------------------------------------------------------------------------

/// A recurrence rule. Build it with the constructors and chained setters, then
/// add it to a [`Schedule`] (which validates it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    frequency: Frequency,
    interval: u32,
    days_of_week: Vec<Weekday>,
    nth_days_of_week: Vec<(i8, Weekday)>,
    days_of_month: Vec<i32>,
    days_of_year: Vec<u32>,
    months_of_year: Vec<u32>,
    hours_of_day: Vec<u32>,
    minutes_of_hour: Vec<u32>,
    seconds_of_minute: Vec<u32>,
    count: Option<u32>,
    until: Option<DateTime<Utc>>,
}

impl Rule {
    /// Start a rule with the given frequency and interval 1.
    pub fn new(frequency: Frequency) -> Rule {
        Rule {
            frequency,
            interval: 1,
            days_of_week: Vec::new(),
            nth_days_of_week: Vec::new(),
            days_of_month: Vec::new(),
            days_of_year: Vec::new(),
            months_of_year: Vec::new(),
            hours_of_day: Vec::new(),
            minutes_of_hour: Vec::new(),
            seconds_of_minute: Vec::new(),
            count: None,
            until: None,
        }
    }

    /// A rule that repeats every second.
    pub fn secondly() -> Rule {
        Rule::new(Frequency::Secondly)
    }
    /// A rule that repeats every minute.
    pub fn minutely() -> Rule {
        Rule::new(Frequency::Minutely)
    }
    /// A rule that repeats every hour.
    pub fn hourly() -> Rule {
        Rule::new(Frequency::Hourly)
    }
    /// A rule that repeats every day.
    pub fn daily() -> Rule {
        Rule::new(Frequency::Daily)
    }
    /// A rule that repeats every week.
    pub fn weekly() -> Rule {
        Rule::new(Frequency::Weekly)
    }
    /// A rule that repeats every month.
    pub fn monthly() -> Rule {
        Rule::new(Frequency::Monthly)
    }
    /// A rule that repeats every year.
    pub fn yearly() -> Rule {
        Rule::new(Frequency::Yearly)
    }

    /// Set the interval between periods (must be at least 1).
    pub fn interval(mut self, n: u32) -> Rule {
        self.interval = n;
        self
    }

    /// Add a day of the week. On weekly rules it selects the days; on daily
    /// rules it filters; on monthly and yearly rules it expands to every such
    /// weekday in the matching month(s).
    pub fn day_of_week(mut self, day: Weekday) -> Rule {
        self.days_of_week.push(day);
        self
    }

    /// Add an ordinal weekday such as the second Tuesday (`2, Tue`) or the
    /// last Friday (`-1, Fri`). Monthly rules only.
    pub fn nth_day_of_week(mut self, ordinal: i8, day: Weekday) -> Rule {
        self.nth_days_of_week.push((ordinal, day));
        self
    }

    /// Add a day of the month (`1..=31`, or negative from the end, `-1` being
    /// the last day). Months without that day are skipped.
    pub fn day_of_month(mut self, day: i32) -> Rule {
        self.days_of_month.push(day);
        self
    }

    /// Add an ordinal day of the year (`1..=366`). Yearly rules only.
    pub fn day_of_year(mut self, day: u32) -> Rule {
        self.days_of_year.push(day);
        self
    }

    /// Add a month of the year (`1..=12`). A filter on daily/weekly/monthly
    /// rules and the selected months on yearly rules.
    pub fn month_of_year(mut self, month: u32) -> Rule {
        self.months_of_year.push(month);
        self
    }

    /// Add an allowed hour (`0..=23`).
    pub fn hour_of_day(mut self, hour: u32) -> Rule {
        self.hours_of_day.push(hour);
        self
    }

    /// Add an allowed minute (`0..=59`).
    pub fn minute_of_hour(mut self, minute: u32) -> Rule {
        self.minutes_of_hour.push(minute);
        self
    }

    /// Add an allowed second (`0..=59`).
    pub fn second_of_minute(mut self, second: u32) -> Rule {
        self.seconds_of_minute.push(second);
        self
    }

    /// Limit the rule to its first `n` occurrences from the schedule start.
    pub fn count(mut self, n: u32) -> Rule {
        self.count = Some(n);
        self
    }

    /// Limit the rule to occurrences at or before `at` (inclusive).
    pub fn until(mut self, at: DateTime<Utc>) -> Rule {
        self.until = Some(at);
        self
    }

    /// The frequency of this rule.
    pub fn frequency(&self) -> Frequency {
        self.frequency
    }

    /// The interval of this rule.
    pub fn interval_value(&self) -> u32 {
        self.interval
    }

    /// Serialize the rule as an iCalendar RRULE line (without the `RRULE:`
    /// prefix). Keys are emitted in a canonical order; defaults and empty
    /// lists are omitted.
    pub fn to_rrule(&self) -> String {
        let rule = self.normalized();
        let mut parts = Vec::new();
        parts.push(format!("FREQ={}", rule.frequency.token()));
        if rule.interval != 1 {
            parts.push(format!("INTERVAL={}", rule.interval));
        }
        let mut byday: Vec<String> = Vec::new();
        for day in &rule.days_of_week {
            byday.push(day.code().to_string());
        }
        for (ordinal, day) in &rule.nth_days_of_week {
            if *ordinal > 0 {
                byday.push(format!("+{ordinal}{}", day.code()));
            } else {
                byday.push(format!("{ordinal}{}", day.code()));
            }
        }
        if !byday.is_empty() {
            parts.push(format!("BYDAY={}", byday.join(",")));
        }
        if !rule.days_of_month.is_empty() {
            parts.push(format!("BYMONTHDAY={}", join_i32(&rule.days_of_month)));
        }
        if !rule.months_of_year.is_empty() {
            parts.push(format!("BYMONTH={}", join_u32(&rule.months_of_year)));
        }
        if !rule.days_of_year.is_empty() {
            parts.push(format!("BYYEARDAY={}", join_u32(&rule.days_of_year)));
        }
        if !rule.hours_of_day.is_empty() {
            parts.push(format!("BYHOUR={}", join_u32(&rule.hours_of_day)));
        }
        if !rule.minutes_of_hour.is_empty() {
            parts.push(format!("BYMINUTE={}", join_u32(&rule.minutes_of_hour)));
        }
        if !rule.seconds_of_minute.is_empty() {
            parts.push(format!("BYSECOND={}", join_u32(&rule.seconds_of_minute)));
        }
        if let Some(count) = rule.count {
            parts.push(format!("COUNT={count}"));
        }
        if let Some(until) = rule.until {
            parts.push(format!("UNTIL={}", until.format("%Y%m%dT%H%M%SZ")));
        }
        parts.join(";")
    }

    fn normalized(&self) -> Rule {
        let mut rule = self.clone();
        rule.days_of_week.sort();
        rule.days_of_week.dedup();
        rule.nth_days_of_week
            .sort_by_key(|(ordinal, day)| (day.index(), *ordinal));
        rule.nth_days_of_week.dedup();
        rule.days_of_month.sort_unstable();
        rule.days_of_month.dedup();
        rule.days_of_year.sort_unstable();
        rule.days_of_year.dedup();
        rule.months_of_year.sort_unstable();
        rule.months_of_year.dedup();
        rule.hours_of_day.sort_unstable();
        rule.hours_of_day.dedup();
        rule.minutes_of_hour.sort_unstable();
        rule.minutes_of_hour.dedup();
        rule.seconds_of_minute.sort_unstable();
        rule.seconds_of_minute.dedup();
        rule
    }

    fn validate(&self) -> Result<(), IceCubeError> {
        if self.interval == 0 {
            return Err(IceCubeError::InvalidInterval(0));
        }
        for &day in &self.days_of_month {
            if day == 0 || !(-31..=31).contains(&day) {
                return Err(IceCubeError::InvalidDayOfMonth(day));
            }
        }
        for &day in &self.days_of_year {
            if !(1..=366).contains(&day) {
                return Err(IceCubeError::InvalidDayOfYear(day));
            }
        }
        for &month in &self.months_of_year {
            if !(1..=12).contains(&month) {
                return Err(IceCubeError::InvalidMonth(month));
            }
        }
        for &hour in &self.hours_of_day {
            if hour > 23 {
                return Err(IceCubeError::InvalidHour(hour));
            }
        }
        for &minute in &self.minutes_of_hour {
            if minute > 59 {
                return Err(IceCubeError::InvalidMinute(minute));
            }
        }
        for &second in &self.seconds_of_minute {
            if second > 59 {
                return Err(IceCubeError::InvalidSecond(second));
            }
        }
        if self.count == Some(0) {
            return Err(IceCubeError::InvalidCount(0));
        }
        for &(ordinal, _) in &self.nth_days_of_week {
            if ordinal == 0 || !(-5..=5).contains(&ordinal) {
                return Err(IceCubeError::InvalidOrdinal(ordinal));
            }
        }
        if !self.nth_days_of_week.is_empty() && self.frequency != Frequency::Monthly {
            return Err(IceCubeError::UnsupportedModifier {
                frequency: self.frequency,
                modifier: "nth_day_of_week",
            });
        }
        if !self.days_of_year.is_empty() && self.frequency != Frequency::Yearly {
            return Err(IceCubeError::UnsupportedModifier {
                frequency: self.frequency,
                modifier: "day_of_year",
            });
        }
        if self.frequency.is_subdaily() {
            if !self.days_of_week.is_empty() {
                return Err(IceCubeError::UnsupportedModifier {
                    frequency: self.frequency,
                    modifier: "day_of_week",
                });
            }
            if !self.days_of_month.is_empty() {
                return Err(IceCubeError::UnsupportedModifier {
                    frequency: self.frequency,
                    modifier: "day_of_month",
                });
            }
            if !self.months_of_year.is_empty() {
                return Err(IceCubeError::UnsupportedModifier {
                    frequency: self.frequency,
                    modifier: "month_of_year",
                });
            }
        }
        Ok(())
    }

    fn step_seconds(&self) -> Option<i64> {
        let interval = i64::from(self.interval);
        match self.frequency {
            Frequency::Secondly => Some(interval),
            Frequency::Minutely => interval.checked_mul(60),
            Frequency::Hourly => interval.checked_mul(3_600),
            _ => None,
        }
    }

    fn has_time_filters(&self) -> bool {
        !self.hours_of_day.is_empty()
            || !self.minutes_of_hour.is_empty()
            || !self.seconds_of_minute.is_empty()
    }

    fn subdaily_time_filters_match(&self, at: &DateTime<Utc>) -> bool {
        if !self.hours_of_day.is_empty() && !self.hours_of_day.contains(&at.hour()) {
            return false;
        }
        if !self.minutes_of_hour.is_empty() && !self.minutes_of_hour.contains(&at.minute()) {
            return false;
        }
        if !self.seconds_of_minute.is_empty() && !self.seconds_of_minute.contains(&at.second()) {
            return false;
        }
        true
    }

    fn times_of_day(&self, start: &DateTime<Utc>) -> Vec<NaiveTime> {
        let start_hour = start.hour();
        let hours: &[u32] = if self.hours_of_day.is_empty() {
            std::slice::from_ref(&start_hour)
        } else {
            &self.hours_of_day
        };
        let start_minute = start.minute();
        let minutes: &[u32] = if self.minutes_of_hour.is_empty() {
            std::slice::from_ref(&start_minute)
        } else {
            &self.minutes_of_hour
        };
        let start_second = start.second();
        let seconds: &[u32] = if self.seconds_of_minute.is_empty() {
            std::slice::from_ref(&start_second)
        } else {
            &self.seconds_of_minute
        };
        let mut out = Vec::with_capacity(hours.len() * minutes.len() * seconds.len());
        for &hour in hours {
            for &minute in minutes {
                for &second in seconds {
                    if let Some(time) = NaiveTime::from_hms_opt(hour, minute, second) {
                        out.push(time);
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    fn date_filters_match(&self, date: NaiveDate) -> bool {
        if !self.months_of_year.is_empty() && !self.months_of_year.contains(&date.month()) {
            return false;
        }
        if !self.days_of_month.is_empty() && !dom_matches(date, &self.days_of_month) {
            return false;
        }
        if !self.days_of_week.is_empty()
            && !self
                .days_of_week
                .contains(&Weekday::from_chrono(date.weekday()))
        {
            return false;
        }
        true
    }

    fn period_index_for_date(&self, start_date: NaiveDate, date: NaiveDate) -> Option<i64> {
        let interval = i64::from(self.interval);
        if interval == 0 {
            return None;
        }
        match self.frequency {
            Frequency::Daily => Some(
                date.signed_duration_since(start_date)
                    .num_days()
                    .div_euclid(interval),
            ),
            Frequency::Weekly => {
                let monday = start_monday(start_date)?;
                let days = date.signed_duration_since(monday).num_days();
                Some(days.div_euclid(7 * interval))
            }
            Frequency::Monthly => {
                let months = (i64::from(date.year()) - i64::from(start_date.year())) * 12
                    + (i64::from(date.month()) - i64::from(start_date.month()));
                Some(months.div_euclid(interval))
            }
            Frequency::Yearly => {
                Some((i64::from(date.year()) - i64::from(start_date.year())).div_euclid(interval))
            }
            _ => None,
        }
    }

    fn period_start_date(&self, start_date: NaiveDate, k: i64) -> Option<NaiveDate> {
        let interval = i64::from(self.interval);
        match self.frequency {
            Frequency::Daily => add_days(start_date, k.checked_mul(interval)?),
            Frequency::Weekly => {
                let monday = start_monday(start_date)?;
                add_days(monday, k.checked_mul(interval)?.checked_mul(7)?)
            }
            Frequency::Monthly => {
                let base = i64::from(start_date.year()) * 12 + (i64::from(start_date.month()) - 1);
                let total = base.checked_add(k.checked_mul(interval)?)?;
                let year = i32::try_from(total.div_euclid(12)).ok()?;
                let month = (total.rem_euclid(12) + 1) as u32;
                NaiveDate::from_ymd_opt(year, month, 1)
            }
            Frequency::Yearly => {
                let year64 = i64::from(start_date.year()).checked_add(k.checked_mul(interval)?)?;
                let year = i32::try_from(year64).ok()?;
                NaiveDate::from_ymd_opt(year, 1, 1)
            }
            _ => None,
        }
    }

    fn matching_dates_in_period(&self, start: &DateTime<Utc>, k: i64) -> Option<Vec<NaiveDate>> {
        let start_date = start.date_naive();
        let interval = i64::from(self.interval);
        match self.frequency {
            Frequency::Daily => {
                let date = add_days(start_date, k.checked_mul(interval)?)?;
                if self.date_filters_match(date) {
                    Some(vec![date])
                } else {
                    Some(Vec::new())
                }
            }
            Frequency::Weekly => {
                let monday = start_monday(start_date)?;
                let week_start = add_days(monday, k.checked_mul(interval)?.checked_mul(7)?)?;
                let default_day = Weekday::from_chrono(start_date.weekday());
                let mut out = Vec::new();
                for offset in 0..7_i64 {
                    let date = add_days(week_start, offset)?;
                    if !self.date_filters_match(date) {
                        continue;
                    }
                    let weekday = Weekday::from_chrono(date.weekday());
                    let allowed = if self.days_of_week.is_empty() {
                        weekday == default_day
                    } else {
                        self.days_of_week.contains(&weekday)
                    };
                    if allowed {
                        out.push(date);
                    }
                }
                Some(out)
            }
            Frequency::Monthly => {
                let base = i64::from(start_date.year()) * 12 + (i64::from(start_date.month()) - 1);
                let total = base.checked_add(k.checked_mul(interval)?)?;
                let year = i32::try_from(total.div_euclid(12)).ok()?;
                let month = (total.rem_euclid(12) + 1) as u32;
                NaiveDate::from_ymd_opt(year, month, 1)?;
                let dim = days_in_month(year, month)?;
                if !self.months_of_year.is_empty() && !self.months_of_year.contains(&month) {
                    return Some(Vec::new());
                }
                let has_dom = !self.days_of_month.is_empty();
                let has_dow = !self.days_of_week.is_empty() || !self.nth_days_of_week.is_empty();
                let mut out = Vec::new();
                if !has_dom && !has_dow {
                    let day = start_date.day();
                    if day <= dim {
                        out.push(NaiveDate::from_ymd_opt(year, month, day)?);
                    }
                    return Some(out);
                }
                let dom_allowed: Vec<u32> = if has_dom {
                    let mut days: Vec<u32> = self
                        .days_of_month
                        .iter()
                        .filter_map(|&day| resolve_dom(dim, day))
                        .collect();
                    days.sort_unstable();
                    days.dedup();
                    days
                } else {
                    (1..=dim).collect()
                };
                let weekday_flags: Option<Vec<bool>> = if has_dow {
                    let mut flags = vec![false; (dim + 1) as usize];
                    if !self.days_of_week.is_empty() {
                        for &day in &dom_allowed {
                            if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                                if self
                                    .days_of_week
                                    .contains(&Weekday::from_chrono(date.weekday()))
                                {
                                    flags[day as usize] = true;
                                }
                            }
                        }
                    }
                    for &(ordinal, weekday) in &self.nth_days_of_week {
                        if let Some(day) = nth_weekday_day(year, month, dim, ordinal, weekday) {
                            flags[day as usize] = true;
                        }
                    }
                    Some(flags)
                } else {
                    None
                };
                for day in dom_allowed {
                    if let Some(ref flags) = weekday_flags {
                        if !flags[day as usize] {
                            continue;
                        }
                    }
                    out.push(NaiveDate::from_ymd_opt(year, month, day)?);
                }
                Some(out)
            }
            Frequency::Yearly => {
                let year64 = i64::from(start_date.year()).checked_add(k.checked_mul(interval)?)?;
                let year = i32::try_from(year64).ok()?;
                NaiveDate::from_ymd_opt(year, 1, 1)?;
                let mut out: Vec<NaiveDate> = Vec::new();
                if !self.days_of_year.is_empty() {
                    for &day_of_year in &self.days_of_year {
                        if let Some(date) = NaiveDate::from_yo_opt(year, day_of_year) {
                            if self.date_filters_match(date) {
                                out.push(date);
                            }
                        }
                    }
                } else {
                    let months: Vec<u32> = if self.months_of_year.is_empty() {
                        vec![start_date.month()]
                    } else {
                        self.months_of_year.clone()
                    };
                    if !self.days_of_week.is_empty() {
                        for &month in &months {
                            let dim = days_in_month(year, month)?;
                            for day in 1..=dim {
                                let date = NaiveDate::from_ymd_opt(year, month, day)?;
                                if !self
                                    .days_of_week
                                    .contains(&Weekday::from_chrono(date.weekday()))
                                {
                                    continue;
                                }
                                if !self.days_of_month.is_empty()
                                    && !dom_matches(date, &self.days_of_month)
                                {
                                    continue;
                                }
                                out.push(date);
                            }
                        }
                    } else if !self.days_of_month.is_empty() {
                        for &month in &months {
                            let dim = days_in_month(year, month)?;
                            for &day in &self.days_of_month {
                                if let Some(day) = resolve_dom(dim, day) {
                                    out.push(NaiveDate::from_ymd_opt(year, month, day)?);
                                }
                            }
                        }
                    } else {
                        let day = start_date.day();
                        for &month in &months {
                            let dim = days_in_month(year, month)?;
                            if day <= dim {
                                out.push(NaiveDate::from_ymd_opt(year, month, day)?);
                            }
                        }
                    }
                }
                out.sort_unstable();
                out.dedup();
                Some(out)
            }
            _ => None,
        }
    }

    /// Call `f` for each occurrence at or after `start` in ascending order,
    /// honoring `until`. Stops early when `f` returns `false`.
    fn each_from_start<F>(&self, start: DateTime<Utc>, mut f: F)
    where
        F: FnMut(DateTime<Utc>) -> bool,
    {
        if let Some(step) = self.step_seconds() {
            let start_sec = start.timestamp();
            let has_filters = self.has_time_filters();
            let mut k: i64 = 0;
            let mut since_match: u64 = 0;
            loop {
                let Some(offset) = k.checked_mul(step) else {
                    return;
                };
                let Some(total) = start_sec.checked_add(offset) else {
                    return;
                };
                let Some(local) = DateTime::<Utc>::from_timestamp(total, 0) else {
                    return;
                };
                if let Some(until) = self.until {
                    if local > until {
                        return;
                    }
                }
                let matches = !has_filters || self.subdaily_time_filters_match(&local);
                if matches {
                    since_match = 0;
                    if !f(local) {
                        return;
                    }
                } else {
                    since_match += 1;
                    if since_match >= 86_400 {
                        return;
                    }
                }
                k += 1;
            }
        }
        let times = self.times_of_day(&start);
        let start_date = start.date_naive();
        let max_gap = self.frequency.cycle_bound();
        let mut empty_streak: i64 = 0;
        let mut k: i64 = 0;
        loop {
            if let Some(until) = self.until {
                match self.period_start_date(start_date, k) {
                    Some(period_start) if period_start <= until.date_naive() => {}
                    _ => return,
                }
            }
            let Some(dates) = self.matching_dates_in_period(&start, k) else {
                return;
            };
            if dates.is_empty() {
                empty_streak += 1;
                if empty_streak >= max_gap {
                    return;
                }
            } else {
                empty_streak = 0;
                for date in dates {
                    for time in &times {
                        let local = date.and_time(*time).and_utc();
                        if local < start {
                            continue;
                        }
                        if let Some(until) = self.until {
                            if local > until {
                                return;
                            }
                        }
                        if !f(local) {
                            return;
                        }
                    }
                }
            }
            let Some(next) = k.checked_add(1) else {
                return;
            };
            k = next;
        }
    }

    fn next_date_unbounded(
        &self,
        start: DateTime<Utc>,
        lower_inclusive: DateTime<Utc>,
        times: &[NaiveTime],
    ) -> Option<DateTime<Utc>> {
        let effective_lower = lower_inclusive.max(start);
        if let Some(until) = self.until {
            if effective_lower > until {
                return None;
            }
        }
        let start_date = start.date_naive();
        let k0 = self
            .period_index_for_date(start_date, effective_lower.date_naive())?
            .max(0);
        let max_iters = self.frequency.cycle_bound();
        for i in 0..=max_iters {
            let k = k0.checked_add(i)?;
            if let Some(until) = self.until {
                let period_start = self.period_start_date(start_date, k)?;
                if period_start > until.date_naive() {
                    return None;
                }
            }
            let dates = self.matching_dates_in_period(&start, k)?;
            for date in dates {
                for time in times {
                    let local = date.and_time(*time).and_utc();
                    if local < effective_lower {
                        continue;
                    }
                    if let Some(until) = self.until {
                        if local > until {
                            return None;
                        }
                    }
                    return Some(local);
                }
            }
        }
        None
    }

    fn subdaily_next(
        &self,
        start: DateTime<Utc>,
        lower_inclusive: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        let step = self.step_seconds()?;
        let effective_lower = lower_inclusive.max(start);
        if let Some(until) = self.until {
            if effective_lower > until {
                return None;
            }
        }
        let start_sec = start.timestamp();
        let min_sec = ceil_second(effective_lower);
        let delta = min_sec.checked_sub(start_sec)?;
        let k_min: i64 = if delta <= 0 {
            0
        } else {
            ceil_div_positive(delta, step)?
        };
        let has_filters = self.has_time_filters();
        let max_scan: u64 = if has_filters { 86_400 } else { 1 };
        let mut k = k_min;
        for _ in 0..max_scan {
            let offset = k.checked_mul(step)?;
            let total = start_sec.checked_add(offset)?;
            let local = DateTime::<Utc>::from_timestamp(total, 0)?;
            if let Some(until) = self.until {
                if local > until {
                    return None;
                }
            }
            if local >= effective_lower
                && (!has_filters || self.subdaily_time_filters_match(&local))
            {
                return Some(local);
            }
            k = k.checked_add(1)?;
        }
        None
    }

    fn subdaily_previous(
        &self,
        start: DateTime<Utc>,
        before: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        let step = self.step_seconds()?;
        let upper0 = before.checked_sub_signed(TimeDelta::nanoseconds(1))?;
        let upper = match self.until {
            Some(until) => upper0.min(until),
            None => upper0,
        };
        if upper < start {
            return None;
        }
        let upper_sec = floor_second(upper);
        let start_sec = start.timestamp();
        let delta = upper_sec.checked_sub(start_sec)?;
        if delta < 0 {
            return None;
        }
        let mut k = delta / step;
        let has_filters = self.has_time_filters();
        let max_scan: u64 = if has_filters { 86_400 } else { 1 };
        for _ in 0..max_scan {
            if k < 0 {
                return None;
            }
            let offset = k.checked_mul(step)?;
            let total = start_sec.checked_add(offset)?;
            let local = DateTime::<Utc>::from_timestamp(total, 0)?;
            if local <= upper && (!has_filters || self.subdaily_time_filters_match(&local)) {
                return Some(local);
            }
            k -= 1;
        }
        None
    }

    fn previous_date_unbounded(
        &self,
        start: DateTime<Utc>,
        before: DateTime<Utc>,
        times: &[NaiveTime],
    ) -> Option<DateTime<Utc>> {
        let upper0 = before.checked_sub_signed(TimeDelta::nanoseconds(1))?;
        let upper = match self.until {
            Some(until) => upper0.min(until),
            None => upper0,
        };
        if upper < start {
            return None;
        }
        let start_date = start.date_naive();
        let k0 = self
            .period_index_for_date(start_date, upper.date_naive())?
            .max(0);
        let max_iters = self.frequency.cycle_bound();
        let mut k = k0;
        for _ in 0..=max_iters {
            let dates = self.matching_dates_in_period(&start, k)?;
            for date in dates.iter().rev() {
                for time in times.iter().rev() {
                    let local = date.and_time(*time).and_utc();
                    if local > upper {
                        continue;
                    }
                    if local < start {
                        return None;
                    }
                    return Some(local);
                }
            }
            if k == 0 {
                return None;
            }
            k -= 1;
        }
        None
    }

    fn next_after(
        &self,
        start: DateTime<Utc>,
        after: DateTime<Utc>,
        times: &[NaiveTime],
    ) -> Option<DateTime<Utc>> {
        if let Some(want) = self.count {
            let mut emitted: u32 = 0;
            let mut found: Option<DateTime<Utc>> = None;
            self.each_from_start(start, |occ| {
                if emitted >= want {
                    return false;
                }
                emitted += 1;
                if occ > after {
                    found = Some(occ);
                    return false;
                }
                true
            });
            return found;
        }
        let lower = after
            .checked_add_signed(TimeDelta::nanoseconds(1))?
            .max(start);
        if self.frequency.is_subdaily() {
            self.subdaily_next(start, lower)
        } else {
            self.next_date_unbounded(start, lower, times)
        }
    }

    fn previous_before(
        &self,
        start: DateTime<Utc>,
        before: DateTime<Utc>,
        times: &[NaiveTime],
    ) -> Option<DateTime<Utc>> {
        if let Some(want) = self.count {
            let mut emitted: u32 = 0;
            let mut last: Option<DateTime<Utc>> = None;
            self.each_from_start(start, |occ| {
                if emitted >= want {
                    return false;
                }
                if occ >= before {
                    return false;
                }
                emitted += 1;
                last = Some(occ);
                true
            });
            return last;
        }
        if self.frequency.is_subdaily() {
            self.subdaily_previous(start, before)
        } else {
            self.previous_date_unbounded(start, before, times)
        }
    }
}

// ---------------------------------------------------------------------------
// Schedule
// ---------------------------------------------------------------------------

/// A start time, a set of recurrence rules and a set of excluded instants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    start: DateTime<Utc>,
    rules: Vec<Rule>,
    exdates: Vec<DateTime<Utc>>,
}

impl Schedule {
    /// Create an empty schedule starting at `start`.
    pub fn new(start: DateTime<Utc>) -> Schedule {
        Schedule {
            start,
            rules: Vec::new(),
            exdates: Vec::new(),
        }
    }

    /// The schedule's start instant.
    pub fn start(&self) -> DateTime<Utc> {
        self.start
    }

    /// The validated rules on this schedule.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The excluded instants on this schedule.
    pub fn exceptions(&self) -> &[DateTime<Utc>] {
        &self.exdates
    }

    /// Add a validated rule, builder style.
    pub fn rule(mut self, rule: Rule) -> Result<Schedule, IceCubeError> {
        self.add_rule(rule)?;
        Ok(self)
    }

    /// Normalize, validate and add a rule.
    pub fn add_rule(&mut self, rule: Rule) -> Result<(), IceCubeError> {
        let rule = rule.normalized();
        rule.validate()?;
        self.rules.push(rule);
        Ok(())
    }

    /// Exclude an exact instant from the schedule.
    pub fn add_exception(&mut self, at: DateTime<Utc>) {
        self.exdates.push(at);
        self.exdates.sort_unstable();
        self.exdates.dedup();
    }

    /// Check that the schedule is usable (it has at least one rule).
    pub fn validate(&self) -> Result<(), IceCubeError> {
        if self.rules.is_empty() {
            Err(IceCubeError::NoRules)
        } else {
            Ok(())
        }
    }

    /// Parse an iCalendar RRULE line and attach it to a schedule starting at
    /// `start`. A leading `RRULE:` prefix is accepted.
    pub fn from_rrule_line(line: &str, start: DateTime<Utc>) -> Result<Schedule, IceCubeError> {
        let stripped = line.trim();
        let body = match stripped.get(..6) {
            Some(prefix) if prefix.eq_ignore_ascii_case("RRULE:") => stripped[6..].trim(),
            _ => stripped,
        };
        if body.is_empty() {
            return Err(IceCubeError::InvalidRrule("empty RRULE".to_string()));
        }
        let mut rule = Rule::new(Frequency::Daily);
        let mut has_freq = false;
        let mut seen: Vec<String> = Vec::new();
        for part in body.split(';') {
            let part = part.trim();
            if part.is_empty() {
                return Err(IceCubeError::InvalidRrule(format!(
                    "empty part in RRULE {line:?}"
                )));
            }
            let Some((raw_key, raw_value)) = part.split_once('=') else {
                return Err(IceCubeError::InvalidRrule(format!(
                    "missing '=' in {part:?}"
                )));
            };
            let key = raw_key.trim().to_ascii_uppercase();
            let value = raw_value.trim();
            if key.is_empty() || value.is_empty() {
                return Err(IceCubeError::InvalidRrule(format!(
                    "empty key or value in {part:?}"
                )));
            }
            if seen.contains(&key) {
                return Err(IceCubeError::InvalidRrule(format!(
                    "duplicate RRULE key {key}"
                )));
            }
            seen.push(key.clone());
            match key.as_str() {
                "FREQ" => {
                    rule.frequency = parse_frequency(value)?;
                    has_freq = true;
                }
                "INTERVAL" => {
                    rule.interval = parse_number::<u32>(value, "INTERVAL")?;
                }
                "COUNT" => {
                    rule.count = Some(parse_number::<u32>(value, "COUNT")?);
                }
                "UNTIL" => {
                    rule.until = Some(parse_until(value)?);
                }
                "BYDAY" => {
                    for item in value.split(',') {
                        let item = item.trim();
                        if item.is_empty() {
                            return Err(IceCubeError::InvalidRrule(format!(
                                "empty BYDAY entry in {value:?}"
                            )));
                        }
                        let (ordinal, code) = split_byday(item)?;
                        let day = Weekday::from_code(code).ok_or_else(|| {
                            IceCubeError::InvalidRrule(format!("invalid BYDAY weekday {code:?}"))
                        })?;
                        match ordinal {
                            Some(ordinal) => rule.nth_days_of_week.push((ordinal, day)),
                            None => rule.days_of_week.push(day),
                        }
                    }
                }
                "BYMONTHDAY" => {
                    for item in value.split(',') {
                        rule.days_of_month
                            .push(parse_number::<i32>(item, "BYMONTHDAY")?);
                    }
                }
                "BYMONTH" => {
                    for item in value.split(',') {
                        rule.months_of_year
                            .push(parse_number::<u32>(item, "BYMONTH")?);
                    }
                }
                "BYYEARDAY" => {
                    for item in value.split(',') {
                        rule.days_of_year
                            .push(parse_number::<u32>(item, "BYYEARDAY")?);
                    }
                }
                "BYHOUR" => {
                    for item in value.split(',') {
                        rule.hours_of_day.push(parse_number::<u32>(item, "BYHOUR")?);
                    }
                }
                "BYMINUTE" => {
                    for item in value.split(',') {
                        rule.minutes_of_hour
                            .push(parse_number::<u32>(item, "BYMINUTE")?);
                    }
                }
                "BYSECOND" => {
                    for item in value.split(',') {
                        rule.seconds_of_minute
                            .push(parse_number::<u32>(item, "BYSECOND")?);
                    }
                }
                "WKST" => {
                    if !value.eq_ignore_ascii_case("MO") {
                        return Err(IceCubeError::InvalidRrule(
                            "only WKST=MO is supported".to_string(),
                        ));
                    }
                }
                other => return Err(IceCubeError::UnsupportedRruleKey(other.to_string())),
            }
        }
        if !has_freq {
            return Err(IceCubeError::InvalidRrule("missing FREQ".to_string()));
        }
        Schedule::new(start).rule(rule)
    }

    /// Serialize the schedule as an RRULE line. Returns `Some` only when the
    /// schedule has exactly one rule; exceptions are not part of RRULE.
    pub fn to_rrule_line(&self) -> Option<String> {
        if self.rules.len() == 1 {
            Some(self.rules[0].to_rrule())
        } else {
            None
        }
    }

    /// The first occurrence strictly after `after`.
    pub fn next_occurrence(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let mut cursor = after;
        loop {
            let mut best: Option<DateTime<Utc>> = None;
            for rule in &self.rules {
                let times = rule.times_of_day(&self.start);
                if let Some(candidate) = rule.next_after(self.start, cursor, &times) {
                    best = Some(match best {
                        Some(current) => current.min(candidate),
                        None => candidate,
                    });
                }
            }
            let candidate = best?;
            if self.exdates.contains(&candidate) {
                cursor = candidate;
                continue;
            }
            return Some(candidate);
        }
    }

    /// The last occurrence strictly before `before` (never earlier than the
    /// schedule start).
    pub fn previous_occurrence(&self, before: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let mut cursor = before;
        loop {
            let mut best: Option<DateTime<Utc>> = None;
            for rule in &self.rules {
                let times = rule.times_of_day(&self.start);
                if let Some(candidate) = rule.previous_before(self.start, cursor, &times) {
                    best = Some(match best {
                        Some(current) => current.max(candidate),
                        None => candidate,
                    });
                }
            }
            let candidate = best?;
            if self.exdates.contains(&candidate) {
                cursor = candidate;
                continue;
            }
            return Some(candidate);
        }
    }

    /// Up to `limit` occurrences strictly after `after`, in ascending order.
    pub fn occurrences(&self, after: DateTime<Utc>, limit: usize) -> Vec<DateTime<Utc>> {
        let mut out = Vec::new();
        let mut cursor = after;
        while out.len() < limit {
            match self.next_occurrence(cursor) {
                Some(occurrence) => {
                    out.push(occurrence);
                    cursor = occurrence;
                }
                None => break,
            }
        }
        out
    }

    /// Occurrences in the inclusive range `[after, before]`, in ascending
    /// order.
    pub fn occurring_between(
        &self,
        after: DateTime<Utc>,
        before: DateTime<Utc>,
    ) -> Vec<DateTime<Utc>> {
        let mut out = Vec::new();
        if before < after {
            return out;
        }
        let mut cursor = after
            .checked_sub_signed(TimeDelta::nanoseconds(1))
            .unwrap_or(after);
        loop {
            match self.next_occurrence(cursor) {
                Some(occurrence) if occurrence <= before => {
                    out.push(occurrence);
                    cursor = occurrence;
                }
                _ => break,
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Date and time helpers
// ---------------------------------------------------------------------------

fn start_monday(date: NaiveDate) -> Option<NaiveDate> {
    let days = i64::from(date.weekday().num_days_from_monday());
    add_days(date, -days)
}

fn add_days(date: NaiveDate, delta: i64) -> Option<NaiveDate> {
    let delta = TimeDelta::try_days(delta)?;
    date.checked_add_signed(delta)
}

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    NaiveDate::from_ymd_opt(year, month, 1)?;
    Some(days)
}

fn resolve_dom(dim: u32, day: i32) -> Option<u32> {
    if day > 0 {
        if day <= dim as i32 {
            Some(day as u32)
        } else {
            None
        }
    } else if day < 0 {
        let resolved = dim as i32 + 1 + day;
        if resolved >= 1 {
            Some(resolved as u32)
        } else {
            None
        }
    } else {
        None
    }
}

fn dom_matches(date: NaiveDate, days: &[i32]) -> bool {
    let Some(dim) = days_in_month(date.year(), date.month()) else {
        return false;
    };
    let day = date.day();
    days.iter()
        .any(|&wanted| resolve_dom(dim, wanted) == Some(day))
}

fn nth_weekday_day(year: i32, month: u32, dim: u32, ordinal: i8, weekday: Weekday) -> Option<u32> {
    let target = i64::from(weekday.to_chrono().num_days_from_monday());
    if ordinal > 0 {
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let first_index = i64::from(first.weekday().num_days_from_monday());
        let offset = (target - first_index).rem_euclid(7);
        let day = 1 + offset + (i64::from(ordinal) - 1) * 7;
        if day <= i64::from(dim) {
            Some(day as u32)
        } else {
            None
        }
    } else if ordinal < 0 {
        let last = NaiveDate::from_ymd_opt(year, month, dim)?;
        let last_index = i64::from(last.weekday().num_days_from_monday());
        let offset = (last_index - target).rem_euclid(7);
        let day = i64::from(dim) - offset + (i64::from(ordinal) + 1) * 7;
        if day >= 1 {
            Some(day as u32)
        } else {
            None
        }
    } else {
        None
    }
}

fn floor_second(at: DateTime<Utc>) -> i64 {
    let secs = at.timestamp();
    match DateTime::<Utc>::from_timestamp(secs, 0) {
        Some(whole) if whole > at => secs.saturating_sub(1),
        _ => secs,
    }
}

fn ceil_second(at: DateTime<Utc>) -> i64 {
    let secs = at.timestamp();
    match DateTime::<Utc>::from_timestamp(secs, 0) {
        Some(whole) if whole < at => secs.saturating_add(1),
        _ => secs,
    }
}

fn ceil_div_positive(a: i64, b: i64) -> Option<i64> {
    if a <= 0 || b <= 0 {
        return None;
    }
    let quotient = (i128::from(a) + i128::from(b) - 1) / i128::from(b);
    i64::try_from(quotient).ok()
}

fn join_u32(values: &[u32]) -> String {
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn join_i32(values: &[i32]) -> String {
    values
        .iter()
        .map(i32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_frequency(value: &str) -> Result<Frequency, IceCubeError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "SECONDLY" => Ok(Frequency::Secondly),
        "MINUTELY" => Ok(Frequency::Minutely),
        "HOURLY" => Ok(Frequency::Hourly),
        "DAILY" => Ok(Frequency::Daily),
        "WEEKLY" => Ok(Frequency::Weekly),
        "MONTHLY" => Ok(Frequency::Monthly),
        "YEARLY" => Ok(Frequency::Yearly),
        _ => Err(IceCubeError::InvalidRrule(format!(
            "invalid FREQ value {value:?}"
        ))),
    }
}

fn parse_number<T>(value: &str, key: &str) -> Result<T, IceCubeError>
where
    T: std::str::FromStr,
{
    value
        .trim()
        .parse::<T>()
        .map_err(|_| IceCubeError::InvalidRrule(format!("invalid {key} value {value:?}")))
}

fn split_byday(item: &str) -> Result<(Option<i8>, &str), IceCubeError> {
    let index = item
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(item.len());
    let (prefix, code) = item.split_at(index);
    if code.len() != 2 || !code.is_ascii() {
        return Err(IceCubeError::InvalidRrule(format!(
            "invalid BYDAY entry {item:?}"
        )));
    }
    if prefix.is_empty() {
        Ok((None, code))
    } else {
        let ordinal: i8 = prefix
            .parse()
            .map_err(|_| IceCubeError::InvalidRrule(format!("invalid BYDAY ordinal {prefix:?}")))?;
        Ok((Some(ordinal), code))
    }
}

fn parse_until(value: &str) -> Result<DateTime<Utc>, IceCubeError> {
    let value = value.trim();
    if value.len() == 8 && value.bytes().all(|b| b.is_ascii_digit()) {
        let date = NaiveDate::parse_from_str(value, "%Y%m%d")
            .map_err(|_| IceCubeError::InvalidRrule(format!("invalid UNTIL value {value:?}")))?;
        let time = NaiveTime::from_hms_opt(23, 59, 59)
            .ok_or_else(|| IceCubeError::InvalidRrule(format!("invalid UNTIL value {value:?}")))?;
        return Ok(date.and_time(time).and_utc());
    }
    if value.len() == 16 && value.is_ascii() {
        let upper = value.to_ascii_uppercase();
        let bytes = upper.as_bytes();
        if bytes[8] == b'T' && bytes[15] == b'Z' {
            let naive =
                NaiveDateTime::parse_from_str(&upper[..15], "%Y%m%dT%H%M%S").map_err(|_| {
                    IceCubeError::InvalidRrule(format!("invalid UNTIL value {value:?}"))
                })?;
            return Ok(naive.and_utc());
        }
    }
    Err(IceCubeError::InvalidRrule(format!(
        "invalid UNTIL value {value:?}"
    )))
}
