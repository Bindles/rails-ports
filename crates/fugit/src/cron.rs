use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Timelike, Utc};

use crate::FugitError;

/// A 400-year Gregorian cycle in days. Cron rules repeat on this cycle, so if
/// no match exists in this window none exists at all.
const DAYS_IN_400_YEARS: usize = 146_097;

const MONTH_NAMES: &[(&str, u32)] = &[
    ("JAN", 1),
    ("FEB", 2),
    ("MAR", 3),
    ("APR", 4),
    ("MAY", 5),
    ("JUN", 6),
    ("JUL", 7),
    ("AUG", 8),
    ("SEP", 9),
    ("OCT", 10),
    ("NOV", 11),
    ("DEC", 12),
];

const DOW_NAMES: &[(&str, u32)] = &[
    ("SUN", 0),
    ("MON", 1),
    ("TUE", 2),
    ("WED", 3),
    ("THU", 4),
    ("FRI", 5),
    ("SAT", 6),
];

/// Parsed `day-of-month` field.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct DomSpec {
    /// `true` when the whole field was `*` or `?`.
    any: bool,
    /// Explicit days 1..=31.
    days: BTreeSet<u32>,
    /// `L`: the last day of the month.
    last: bool,
}

/// Parsed `day-of-week` field (weekdays normalized to 0 = Sunday .. 6 = Saturday).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct DowSpec {
    /// `true` when the whole field was `*` or `?`.
    any: bool,
    /// Plain weekdays 0..=6.
    days: BTreeSet<u32>,
    /// `nL`: the last occurrence of weekday n in the month.
    last_weekdays: BTreeSet<u32>,
    /// `n#k`: the k-th occurrence (1..=5) of weekday n in the month.
    nth: BTreeSet<(u32, u32)>,
}

/// A parsed cron expression.
///
/// `Cron` is immutable and cheap to query. Two expressions are equal when
/// they parse to the same sets of fields (so `@daily` equals `0 0 * * *` and
/// `0 0 * * 7` equals `0 0 * * 0`).
///
/// # Examples
///
/// ```
/// use chrono::{TimeZone, Utc};
/// use fugit::Cron;
///
/// let cron = Cron::parse("0 9 * * 1-5").unwrap();
/// let monday = Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap();
/// assert!(cron.matches(monday));
/// assert!(!cron.matches(Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap()));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cron {
    seconds: BTreeSet<u32>,
    minutes: BTreeSet<u32>,
    hours: BTreeSet<u32>,
    dom: DomSpec,
    months: BTreeSet<u32>,
    dow: DowSpec,
    dom_wildcard: bool,
    dow_wildcard: bool,
}

impl Cron {
    /// Parse a cron expression.
    ///
    /// Accepted forms:
    ///
    /// - 5 fields: `minute hour day-of-month month day-of-week` (seconds are 0)
    /// - 6 fields: `second minute hour day-of-month month day-of-week`
    /// - macros: `@yearly`, `@annually`, `@monthly`, `@weekly`, `@daily`,
    ///   `@midnight`, `@hourly`
    ///
    /// Fields support `*`, `?` (day-of-month / day-of-week only, same as `*`),
    /// lists (`1,15`), ranges (`9-17`), steps (`*/15`, `1-10/2`, `5/20`),
    /// month names (`JAN`-`DEC`), weekday names (`SUN`-`SAT`), numeric
    /// weekdays `0..=7` (0 and 7 are Sunday), `L` in day-of-month (last day of
    /// the month), `nL` in day-of-week (last weekday `n` of the month) and
    /// `n#k` in day-of-week (the `k`-th weekday `n` of the month).
    ///
    /// When both day-of-month and day-of-week are restricted (neither is `*`
    /// or `?`), a date matches when either field matches, matching Vixie cron.
    ///
    /// # Errors
    ///
    /// Returns [`FugitError::InvalidCron`] or [`FugitError::InvalidField`] for
    /// malformed expressions, out-of-range values, zero steps and unknown
    /// names or macros.
    pub fn parse(expr: &str) -> Result<Cron, FugitError> {
        let trimmed = expr.trim();
        if trimmed.is_empty() {
            return Err(FugitError::InvalidCron("expression is empty".to_string()));
        }

        if let Some(rest) = trimmed.strip_prefix('@') {
            let expanded = match rest.to_ascii_lowercase().as_str() {
                "yearly" | "annually" => "0 0 1 1 *",
                "monthly" => "0 0 1 * *",
                "weekly" => "0 0 * * 0",
                "daily" | "midnight" => "0 0 * * *",
                "hourly" => "0 * * * *",
                _ => {
                    return Err(FugitError::InvalidCron(format!(
                        "unsupported macro `@{rest}`"
                    )))
                }
            };
            return Cron::parse(expanded);
        }

        let fields: Vec<&str> = trimmed.split_whitespace().collect();
        let (sec_field, min_field, hour_field, dom_field, month_field, dow_field) =
            match fields.len() {
                5 => ("0", fields[0], fields[1], fields[2], fields[3], fields[4]),
                6 => (
                    fields[0], fields[1], fields[2], fields[3], fields[4], fields[5],
                ),
                n => {
                    return Err(FugitError::InvalidCron(format!(
                        "expected 5 or 6 fields, found {n}"
                    )))
                }
            };

        let (seconds, _) = parse_set(sec_field, 0, 59, &[], "second", false)?;
        let (minutes, _) = parse_set(min_field, 0, 59, &[], "minute", false)?;
        let (hours, _) = parse_set(hour_field, 0, 23, &[], "hour", false)?;
        let (dom, dom_wildcard) = parse_dom(dom_field)?;
        let (months, _) = parse_set(month_field, 1, 12, MONTH_NAMES, "month", false)?;
        let (dow, dow_wildcard) = parse_dow(dow_field)?;

        Ok(Cron {
            seconds,
            minutes,
            hours,
            dom,
            months,
            dow,
            dom_wildcard,
            dow_wildcard,
        })
    }

    /// The first matching instant strictly after `after`, or `None` when the
    /// expression can never match.
    pub fn next_time(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let base = after.with_nanosecond(0)?;
        let start = base.checked_add_signed(chrono::Duration::seconds(1))?;
        self.find_from(start)
    }

    /// Up to `n` matching instants strictly after `after`, in ascending order.
    pub fn next_times(&self, after: DateTime<Utc>, n: usize) -> Vec<DateTime<Utc>> {
        let mut out = Vec::with_capacity(n.min(1024));
        let mut cursor = after;
        for _ in 0..n {
            match self.next_time(cursor) {
                Some(next) => {
                    out.push(next);
                    cursor = next;
                }
                None => break,
            }
        }
        out
    }

    /// The last matching instant strictly before `before`, or `None` when the
    /// expression can never match.
    pub fn previous_time(&self, before: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let base = before.with_nanosecond(0)?;
        let start = if before.nanosecond() > 0 {
            base
        } else {
            base.checked_sub_signed(chrono::Duration::seconds(1))?
        };
        self.find_before(start)
    }

    /// `true` when `at` falls on a matching second, minute, hour and date.
    /// Sub-second components are ignored.
    pub fn matches(&self, at: DateTime<Utc>) -> bool {
        let time = at.time();
        self.seconds.contains(&time.second())
            && self.minutes.contains(&time.minute())
            && self.hours.contains(&time.hour())
            && self.date_matches(at.date_naive())
    }

    fn find_from(&self, start: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let start_date = start.date_naive();
        let time = start.time();
        let (start_h, start_m, start_s) = (time.hour(), time.minute(), time.second());
        let mut date = start_date;

        for _ in 0..DAYS_IN_400_YEARS {
            if self.date_matches(date) {
                let candidate = if date == start_date {
                    self.earliest_time_from(start_h, start_m, start_s)
                } else {
                    self.earliest_time_from(0, 0, 0)
                };
                if let Some(t) = candidate {
                    return Some(DateTime::from_naive_utc_and_offset(date.and_time(t), Utc));
                }
            }
            date = date.succ_opt()?;
        }
        None
    }

    fn find_before(&self, start: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let start_date = start.date_naive();
        let time = start.time();
        let (start_h, start_m, start_s) = (time.hour(), time.minute(), time.second());
        let mut date = start_date;

        for _ in 0..DAYS_IN_400_YEARS {
            if self.date_matches(date) {
                let candidate = if date == start_date {
                    self.latest_time_until(start_h, start_m, start_s)
                } else {
                    self.latest_time_until(23, 59, 59)
                };
                if let Some(t) = candidate {
                    return Some(DateTime::from_naive_utc_and_offset(date.and_time(t), Utc));
                }
            }
            date = date.pred_opt()?;
        }
        None
    }

    /// Earliest allowed time-of-day greater than or equal to the given lower
    /// bound (`h:m:s`).
    fn earliest_time_from(&self, h: u32, m: u32, s: u32) -> Option<NaiveTime> {
        for &hh in self.hours.range(h..) {
            let m_start = if hh == h { m } else { 0 };
            for &mm in self.minutes.range(m_start..) {
                let s_start = if hh == h && mm == m { s } else { 0 };
                if let Some(&ss) = self.seconds.range(s_start..).next() {
                    return NaiveTime::from_hms_opt(hh, mm, ss);
                }
            }
        }
        None
    }

    /// Latest allowed time-of-day less than or equal to the given upper bound
    /// (`h:m:s`).
    fn latest_time_until(&self, h: u32, m: u32, s: u32) -> Option<NaiveTime> {
        for &hh in self.hours.range(..=h).rev() {
            let m_end = if hh == h { m } else { 59 };
            for &mm in self.minutes.range(..=m_end).rev() {
                let s_end = if hh == h && mm == m { s } else { 59 };
                if let Some(&ss) = self.seconds.range(..=s_end).next_back() {
                    return NaiveTime::from_hms_opt(hh, mm, ss);
                }
            }
        }
        None
    }

    fn date_matches(&self, date: NaiveDate) -> bool {
        if !self.months.contains(&date.month()) {
            return false;
        }

        let dom_ok = || {
            self.dom.any
                || self.dom.days.contains(&date.day())
                || (self.dom.last && date.day() == last_day_of_month(date.year(), date.month()))
        };

        let dow_num = date.weekday().num_days_from_sunday();
        let dow_ok = || {
            if self.dow.any || self.dow.days.contains(&dow_num) {
                return true;
            }
            if self.dow.last_weekdays.contains(&dow_num) {
                let last = last_day_of_month(date.year(), date.month());
                if date.day() + 7 > last {
                    return true;
                }
            }
            if !self.dow.nth.is_empty() {
                let nth = (date.day() - 1) / 7 + 1;
                if self.dow.nth.contains(&(dow_num, nth)) {
                    return true;
                }
            }
            false
        };

        match (self.dom_wildcard, self.dow_wildcard) {
            (true, true) => true,
            (true, false) => dow_ok(),
            (false, true) => dom_ok(),
            (false, false) => dom_ok() || dow_ok(),
        }
    }
}

fn last_day_of_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(31)
}

/// Parse a numeric or named endpoint of a field.
fn parse_value(
    token: &str,
    names: &[(&str, u32)],
    field: &'static str,
    raw: &str,
) -> Result<u32, FugitError> {
    let token = token.trim();
    if token.is_empty() {
        return Err(FugitError::field(field, raw, "empty value"));
    }
    if token.bytes().all(|b| b.is_ascii_digit()) {
        return token
            .parse::<u32>()
            .map_err(|_| FugitError::field(field, raw, format!("invalid number `{token}`")));
    }
    let upper = token.to_ascii_uppercase();
    for (name, value) in names {
        if *name == upper {
            return Ok(*value);
        }
    }
    Err(FugitError::field(
        field,
        raw,
        format!("unknown value `{token}`"),
    ))
}

/// Expand one comma-separated item (`*`, `a`, `a-b`, `*/n`, `a-b/n`, `a/n`) into
/// `out`.
fn expand_item(
    item: &str,
    min: u32,
    max: u32,
    names: &[(&str, u32)],
    field: &'static str,
    raw: &str,
    out: &mut BTreeSet<u32>,
) -> Result<(), FugitError> {
    let (base, step) = match item.split_once('/') {
        Some((base, step_str)) => {
            if step_str.is_empty() || step_str.contains('/') {
                return Err(FugitError::field(
                    field,
                    raw,
                    format!("invalid step in `{item}`"),
                ));
            }
            let step = step_str
                .parse::<u32>()
                .map_err(|_| FugitError::field(field, raw, format!("invalid step `{step_str}`")))?;
            if step == 0 {
                return Err(FugitError::field(field, raw, "step must be greater than 0"));
            }
            (base, Some(step))
        }
        None => (item, None),
    };

    let (start, end) = if base == "*" {
        (min, max)
    } else if let Some((a, b)) = base.split_once('-') {
        if b.contains('-') {
            return Err(FugitError::field(
                field,
                raw,
                format!("invalid range `{base}`"),
            ));
        }
        let a = parse_value(a, names, field, raw)?;
        let b = parse_value(b, names, field, raw)?;
        if a > b {
            return Err(FugitError::field(
                field,
                raw,
                format!("range start {a} is greater than end {b}"),
            ));
        }
        (a, b)
    } else {
        let value = parse_value(base, names, field, raw)?;
        if step.is_some() {
            (value, max)
        } else {
            (value, value)
        }
    };

    if start < min || end > max || start > max || end < min {
        return Err(FugitError::field(
            field,
            raw,
            format!("value out of range {min}..={max} in `{item}`"),
        ));
    }

    let step = step.unwrap_or(1) as usize;
    let mut current = start as usize;
    let end_usize = end as usize;
    loop {
        out.insert(current as u32);
        if current >= end_usize {
            break;
        }
        match current.checked_add(step) {
            Some(next) if next <= end_usize => current = next,
            _ => break,
        }
    }
    Ok(())
}

/// Parse a plain set field (seconds, minutes, hours, months).
fn parse_set(
    field_value: &str,
    min: u32,
    max: u32,
    names: &[(&str, u32)],
    field_name: &'static str,
    allow_question: bool,
) -> Result<(BTreeSet<u32>, bool), FugitError> {
    let text = field_value.trim();
    if text.is_empty() {
        return Err(FugitError::field(field_name, field_value, "empty field"));
    }
    if text == "*" {
        return Ok(((min..=max).collect(), true));
    }
    if text == "?" {
        if !allow_question {
            return Err(FugitError::field(
                field_name,
                field_value,
                "`?` is only allowed in day-of-month and day-of-week",
            ));
        }
        return Ok(((min..=max).collect(), true));
    }

    let mut out = BTreeSet::new();
    for item in text.split(',') {
        if item.is_empty() {
            return Err(FugitError::field(
                field_name,
                field_value,
                "empty list item",
            ));
        }
        if item.contains('?') {
            return Err(FugitError::field(
                field_name,
                field_value,
                "`?` must be the whole field",
            ));
        }
        expand_item(item, min, max, names, field_name, field_value, &mut out)?;
    }
    if out.is_empty() {
        return Err(FugitError::field(
            field_name,
            field_value,
            "field matches no values",
        ));
    }
    Ok((out, false))
}

fn parse_dom(field_value: &str) -> Result<(DomSpec, bool), FugitError> {
    let text = field_value.trim();
    if text.is_empty() {
        return Err(FugitError::field(
            "day-of-month",
            field_value,
            "empty field",
        ));
    }
    if text == "*" || text == "?" {
        return Ok((
            DomSpec {
                any: true,
                ..DomSpec::default()
            },
            true,
        ));
    }

    let mut spec = DomSpec::default();
    for item in text.split(',') {
        if item.is_empty() {
            return Err(FugitError::field(
                "day-of-month",
                field_value,
                "empty list item",
            ));
        }
        if item.eq_ignore_ascii_case("L") {
            spec.last = true;
            continue;
        }
        if item.contains('?') || item.contains('L') || item.contains('l') {
            return Err(FugitError::field(
                "day-of-month",
                field_value,
                format!("invalid day-of-month item `{item}`"),
            ));
        }
        expand_item(
            item,
            1,
            31,
            &[],
            "day-of-month",
            field_value,
            &mut spec.days,
        )?;
    }
    if spec.days.is_empty() && !spec.last {
        return Err(FugitError::field(
            "day-of-month",
            field_value,
            "field matches no values",
        ));
    }
    Ok((spec, false))
}

fn parse_dow(field_value: &str) -> Result<(DowSpec, bool), FugitError> {
    let text = field_value.trim();
    if text.is_empty() {
        return Err(FugitError::field("day-of-week", field_value, "empty field"));
    }
    if text == "*" || text == "?" {
        return Ok((
            DowSpec {
                any: true,
                ..DowSpec::default()
            },
            true,
        ));
    }

    let mut spec = DowSpec::default();
    for item in text.split(',') {
        if item.is_empty() {
            return Err(FugitError::field(
                "day-of-week",
                field_value,
                "empty list item",
            ));
        }
        if item.contains('?') {
            return Err(FugitError::field(
                "day-of-week",
                field_value,
                "`?` must be the whole field",
            ));
        }

        let upper = item.to_ascii_uppercase();
        if let Some(prefix) = upper.strip_suffix('L') {
            if prefix.is_empty() {
                return Err(FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("invalid day-of-week item `{item}`"),
                ));
            }
            let weekday = parse_value(prefix, DOW_NAMES, "day-of-week", field_value)?;
            if weekday > 7 {
                return Err(FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("value out of range 0..=7 in `{item}`"),
                ));
            }
            spec.last_weekdays.insert(weekday % 7);
            continue;
        }

        if let Some((left, right)) = item.split_once('#') {
            if right.contains('#') {
                return Err(FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("invalid day-of-week item `{item}`"),
                ));
            }
            let weekday = parse_value(left, DOW_NAMES, "day-of-week", field_value)?;
            if weekday > 7 {
                return Err(FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("value out of range 0..=7 in `{item}`"),
                ));
            }
            let nth = right.parse::<u32>().map_err(|_| {
                FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("invalid nth occurrence in `{item}`"),
                )
            })?;
            if !(1..=5).contains(&nth) {
                return Err(FugitError::field(
                    "day-of-week",
                    field_value,
                    format!("nth occurrence must be 1..=5 in `{item}`"),
                ));
            }
            spec.nth.insert((weekday % 7, nth));
            continue;
        }

        expand_item(
            item,
            0,
            7,
            DOW_NAMES,
            "day-of-week",
            field_value,
            &mut spec.days,
        )?;
    }

    // Normalize numeric 7 (Sunday) to 0 and deduplicate.
    let normalized: BTreeSet<u32> = spec.days.iter().map(|day| day % 7).collect();
    spec.days = normalized;

    if spec.days.is_empty() && spec.last_weekdays.is_empty() && spec.nth.is_empty() {
        return Err(FugitError::field(
            "day-of-week",
            field_value,
            "field matches no values",
        ));
    }
    Ok((spec, false))
}
