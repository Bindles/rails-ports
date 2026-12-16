//! `relativedelta`: calendar-aware date and time arithmetic shaped like
//! python-dateutil's `relativedelta`.
//!
//! A [`Relativedelta`] holds signed year, month, week, day, hour, minute and
//! second offsets plus an optional weekday rule. Calling [`Relativedelta::apply`]
//! or [`Relativedelta::apply_date`] applies them in this order:
//!
//! 1. years and months, with clamping to the target month end. If the input
//!    date is the last day of its month, the result is the last day of the
//!    target month.
//! 2. weeks and days.
//! 3. the weekday rule, if any (positive ordinals count forward with today as
//!    the first occurrence; negative ordinals count backward with today as the
//!    last one).
//! 4. hours, minutes and seconds (for [`Relativedelta::apply`] only).
//!
//! ```
//! use chrono::{NaiveDate, Weekday};
//! use dateutil::Relativedelta;
//!
//! let jan31 = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
//! assert_eq!(
//!     Relativedelta::new().months(1).apply_date(jan31),
//!     NaiveDate::from_ymd_opt(2024, 2, 29)
//! );
//! let tue = NaiveDate::from_ymd_opt(2024, 1, 2).unwrap();
//! assert_eq!(
//!     Relativedelta::new().weekday(1, Weekday::Fri).apply_date(tue),
//!     NaiveDate::from_ymd_opt(2024, 1, 5)
//! );
//! ```

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Weekday};

/// Returns whether `year` is a leap year in the proleptic Gregorian calendar.
pub(crate) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Returns the number of days in `month` (1..=12) of `year`.
pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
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

/// Returns the number of days in `year` (365 or 366).
pub(crate) fn days_in_year(year: i32) -> u32 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// A calendar-aware relative offset, shaped like `dateutil.relativedelta`.
///
/// All fields are signed. Builder methods consume and return the value, so
/// calls chain:
///
/// ```
/// use chrono::{NaiveDate, NaiveDateTime};
/// use dateutil::Relativedelta;
///
/// let start = NaiveDate::from_ymd_opt(2024, 1, 31)
///     .unwrap()
///     .and_hms_opt(10, 0, 0)
///     .unwrap();
/// let end = Relativedelta::new().months(1).days(1).hours(2).apply(start);
/// assert_eq!(
///     end,
///     NaiveDate::from_ymd_opt(2024, 3, 1)
///         .unwrap()
///         .and_hms_opt(12, 0, 0)
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Relativedelta {
    years: i32,
    months: i32,
    weeks: i32,
    days: i32,
    hours: i32,
    minutes: i32,
    seconds: i32,
    weekday: Option<(i8, Weekday)>,
}

impl Relativedelta {
    /// Creates a zero delta (applying it returns the input unchanged).
    pub fn new() -> Relativedelta {
        Relativedelta::default()
    }

    /// Sets the year offset. Replaces any previous value.
    pub fn years(mut self, n: i32) -> Self {
        self.years = n;
        self
    }

    /// Sets the month offset. Replaces any previous value.
    pub fn months(mut self, n: i32) -> Self {
        self.months = n;
        self
    }

    /// Sets the week offset (each week is 7 days). Replaces any previous value.
    pub fn weeks(mut self, n: i32) -> Self {
        self.weeks = n;
        self
    }

    /// Sets the day offset. Replaces any previous value.
    pub fn days(mut self, n: i32) -> Self {
        self.days = n;
        self
    }

    /// Sets the hour offset. Replaces any previous value.
    pub fn hours(mut self, n: i32) -> Self {
        self.hours = n;
        self
    }

    /// Sets the minute offset. Replaces any previous value.
    pub fn minutes(mut self, n: i32) -> Self {
        self.minutes = n;
        self
    }

    /// Sets the second offset. Replaces any previous value.
    pub fn seconds(mut self, n: i32) -> Self {
        self.seconds = n;
        self
    }

    /// Sets the weekday rule. Replaces any previous rule.
    ///
    /// Positive `ord` moves forward to the `ord`-th occurrence of `day`,
    /// counting today as 1. Negative `ord` moves backward, counting today as
    /// -1. An `ord` of 0 is ignored when the delta is applied.
    ///
    /// ```
    /// use chrono::{NaiveDate, Weekday};
    /// use dateutil::Relativedelta;
    ///
    /// let tue = NaiveDate::from_ymd_opt(2024, 1, 2).unwrap();
    /// let delta = Relativedelta::new().weekday(-1, Weekday::Mon);
    /// assert_eq!(delta.apply_date(tue), NaiveDate::from_ymd_opt(2024, 1, 1));
    /// ```
    pub fn weekday(mut self, ord: i8, day: Weekday) -> Self {
        self.weekday = Some((ord, day));
        self
    }

    /// Applies the date part of the delta to `date`.
    ///
    /// Hours, minutes and seconds are ignored. Returns `None` when the result
    /// would leave the representable date range.
    pub fn apply_date(&self, date: NaiveDate) -> Option<NaiveDate> {
        let mut result = date;

        // 1. Years and months, with end-of-month preservation.
        let total_months = i64::from(self.years)
            .checked_mul(12)?
            .checked_add(i64::from(self.months))?;
        if total_months != 0 {
            let was_last_day = date.day() == days_in_month(date.year(), date.month());
            let base = i64::from(date.year()).checked_mul(12)?;
            let total = base
                .checked_add(i64::from(date.month()) - 1)?
                .checked_add(total_months)?;
            let new_year = i32::try_from(total.div_euclid(12)).ok()?;
            let new_month = (total.rem_euclid(12) + 1) as u32;
            let dim = days_in_month(new_year, new_month);
            let new_day = if was_last_day {
                dim
            } else {
                date.day().min(dim)
            };
            result = NaiveDate::from_ymd_opt(new_year, new_month, new_day)?;
        }

        // 2. Weeks and days.
        let total_days = i64::from(self.weeks)
            .checked_mul(7)?
            .checked_add(i64::from(self.days))?;
        if total_days != 0 {
            result = result.checked_add_signed(Duration::try_days(total_days)?)?;
        }

        // 3. Weekday rule.
        if let Some((ord, weekday)) = self.weekday {
            if ord != 0 {
                let target = i64::from(weekday.num_days_from_monday());
                let current = i64::from(result.weekday().num_days_from_monday());
                let nth = i64::from(ord);
                let jump = if nth > 0 {
                    (nth - 1)
                        .checked_mul(7)?
                        .checked_add((7 - current + target) % 7)?
                } else {
                    let back = ((-nth) - 1)
                        .checked_mul(7)?
                        .checked_add((current - target + 7) % 7)?;
                    -back
                };
                result = result.checked_add_signed(Duration::try_days(jump)?)?;
            }
        }

        Some(result)
    }

    /// Applies the full delta (date and time parts) to `dt`.
    ///
    /// The nanosecond part of `dt` is preserved. Returns `None` when the result
    /// would leave the representable range.
    pub fn apply(&self, dt: NaiveDateTime) -> Option<NaiveDateTime> {
        let date = self.apply_date(dt.date())?;
        let mut result = date.and_time(dt.time());
        let total_seconds = i64::from(self.hours)
            .checked_mul(3600)?
            .checked_add(i64::from(self.minutes) * 60)?
            .checked_add(i64::from(self.seconds))?;
        if total_seconds != 0 {
            result = result.checked_add_signed(Duration::try_seconds(total_seconds)?)?;
        }
        Some(result)
    }
}
