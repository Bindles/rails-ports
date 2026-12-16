use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike, Weekday};
use dateutil::Relativedelta;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    date(y, m, d).and_hms_opt(h, mi, s).unwrap()
}

fn apply_date(delta: &Relativedelta, d: NaiveDate) -> NaiveDate {
    delta.apply_date(d).unwrap()
}

fn apply(delta: &Relativedelta, value: NaiveDateTime) -> NaiveDateTime {
    delta.apply(value).unwrap()
}

#[test]
fn zero_delta_returns_input() {
    let delta = Relativedelta::new();
    assert_eq!(apply_date(&delta, date(2024, 1, 31)), date(2024, 1, 31));
    assert_eq!(
        apply_date(&Relativedelta::default(), date(2023, 2, 28)),
        date(2023, 2, 28)
    );
    let start = dt(2024, 2, 29, 12, 34, 56);
    assert_eq!(apply(&delta, start), start);
    assert_eq!(delta, Relativedelta::new());
}

#[test]
fn month_end_clamping() {
    // 2024 is a leap year: January 31 plus one month lands on February 29.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 1, 31)),
        date(2024, 2, 29)
    );
    // 2023 is not a leap year: February 28.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2023, 1, 31)),
        date(2023, 2, 28)
    );
    // Adding two months directly keeps March 31.
    assert_eq!(
        apply_date(&Relativedelta::new().months(2), date(2024, 1, 31)),
        date(2024, 3, 31)
    );
    // A non-last day is clamped, not promoted to the last day.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 1, 30)),
        date(2024, 2, 29)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2023, 1, 30)),
        date(2023, 2, 28)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 1, 15)),
        date(2024, 2, 15)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 3, 31)),
        date(2024, 4, 30)
    );
}

#[test]
fn last_day_of_month_is_preserved() {
    // February 29 is the last day of February 2024; one month later is the
    // last day of March.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 2, 29)),
        date(2024, 3, 31)
    );
    // April 30 -> May 31.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1), date(2024, 4, 30)),
        date(2024, 5, 31)
    );
    // Sequential bumps: Jan 31 -> Feb 29 -> Mar 31 -> Apr 30 -> May 31.
    let mut d = date(2024, 1, 31);
    let bump = Relativedelta::new().months(1);
    d = apply_date(&bump, d);
    assert_eq!(d, date(2024, 2, 29));
    d = apply_date(&bump, d);
    assert_eq!(d, date(2024, 3, 31));
    d = apply_date(&bump, d);
    assert_eq!(d, date(2024, 4, 30));
    d = apply_date(&bump, d);
    assert_eq!(d, date(2024, 5, 31));
}

#[test]
fn year_offsets_and_leap_years() {
    assert_eq!(
        apply_date(&Relativedelta::new().years(1), date(2024, 2, 29)),
        date(2025, 2, 28)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(4), date(2024, 2, 29)),
        date(2028, 2, 29)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(1), date(2023, 2, 28)),
        date(2024, 2, 29)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(2), date(2024, 6, 15)),
        date(2026, 6, 15)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(-1), date(2024, 2, 29)),
        date(2023, 2, 28)
    );
    // Combined years and months, with end-of-month preservation.
    assert_eq!(
        apply_date(&Relativedelta::new().years(1).months(1), date(2024, 1, 31)),
        date(2025, 2, 28)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(1).months(1), date(2023, 1, 31)),
        date(2024, 2, 29)
    );
}

#[test]
fn negative_month_offsets() {
    assert_eq!(
        apply_date(&Relativedelta::new().months(-1), date(2024, 3, 31)),
        date(2024, 2, 29)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(-2), date(2024, 3, 15)),
        date(2024, 1, 15)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(-2), date(2024, 1, 15)),
        date(2023, 11, 15)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(-2), date(2024, 1, 31)),
        date(2023, 11, 30)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().months(-14), date(2024, 3, 10)),
        date(2023, 1, 10)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().years(-2).months(3), date(2024, 5, 31)),
        date(2022, 8, 31)
    );
}

#[test]
fn weeks_and_days() {
    assert_eq!(
        apply_date(&Relativedelta::new().weeks(2).days(3), date(2024, 1, 1)),
        date(2024, 1, 18)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().days(-1), date(2024, 1, 1)),
        date(2023, 12, 31)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weeks(1), date(2023, 12, 28)),
        date(2024, 1, 4)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weeks(-2).days(1), date(2024, 3, 1)),
        date(2024, 2, 17)
    );
    // Months are applied before days.
    assert_eq!(
        apply_date(&Relativedelta::new().months(1).days(1), date(2024, 1, 31)),
        date(2024, 3, 1)
    );
    // Builder call order does not change the apply order: Jan 31 + 1 month is
    // Feb 29, then 31 days later is Mar 31.
    assert_eq!(
        apply_date(&Relativedelta::new().days(31).months(1), date(2024, 1, 31)),
        date(2024, 3, 31)
    );
}

#[test]
fn weekday_positive_ordinals() {
    // 2024-01-02 is a Tuesday.
    let tue = date(2024, 1, 2);
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(1, Weekday::Fri), tue),
        date(2024, 1, 5)
    );
    // Counting today as the first occurrence.
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(1, Weekday::Tue), tue),
        date(2024, 1, 2)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(2, Weekday::Tue), tue),
        date(2024, 1, 9)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(2, Weekday::Fri), tue),
        date(2024, 1, 12)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(1, Weekday::Mon), tue),
        date(2024, 1, 8)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(3, Weekday::Wed), tue),
        date(2024, 1, 17)
    );
}

#[test]
fn weekday_negative_ordinals_and_zero() {
    let tue = date(2024, 1, 2);
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(-1, Weekday::Mon), tue),
        date(2024, 1, 1)
    );
    // Today counts as the last occurrence.
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(-1, Weekday::Tue), tue),
        date(2024, 1, 2)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(-2, Weekday::Mon), tue),
        date(2023, 12, 25)
    );
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(-2, Weekday::Thu), tue),
        date(2023, 12, 21)
    );
    // Ordinal 0 is ignored.
    assert_eq!(
        apply_date(&Relativedelta::new().weekday(0, Weekday::Fri), tue),
        tue
    );
    // Weekday rules run after days.
    assert_eq!(
        apply_date(&Relativedelta::new().days(1).weekday(1, Weekday::Fri), tue),
        date(2024, 1, 5)
    );
    // Leap-day anchor: 2024-02-29 is a Thursday; the next Monday is March 4.
    assert_eq!(
        apply_date(
            &Relativedelta::new().months(1).weekday(1, Weekday::Mon),
            date(2024, 1, 31)
        ),
        date(2024, 3, 4)
    );
}

#[test]
fn weekday_with_delta_builder_overrides() {
    let tue = date(2024, 1, 2);
    // The last call wins.
    let delta = Relativedelta::new()
        .weekday(1, Weekday::Fri)
        .weekday(1, Weekday::Wed);
    assert_eq!(apply_date(&delta, tue), date(2024, 1, 3));
    // The last call to a numeric field wins too.
    let delta = Relativedelta::new().days(1).days(5).months(1).months(0);
    assert_eq!(apply_date(&delta, tue), date(2024, 1, 7));
}

#[test]
fn time_offsets() {
    let start = dt(2024, 1, 1, 10, 0, 0);
    assert_eq!(
        apply(&Relativedelta::new().hours(5), start),
        dt(2024, 1, 1, 15, 0, 0)
    );
    assert_eq!(
        apply(&Relativedelta::new().minutes(90), start),
        dt(2024, 1, 1, 11, 30, 0)
    );
    assert_eq!(
        apply(&Relativedelta::new().seconds(-30), start),
        dt(2024, 1, 1, 9, 59, 30)
    );
    assert_eq!(
        apply(
            &Relativedelta::new().hours(1).minutes(30).seconds(15),
            start
        ),
        dt(2024, 1, 1, 11, 30, 15)
    );
    assert_eq!(
        apply(&Relativedelta::new().hours(14), dt(2024, 1, 1, 23, 30, 0)),
        dt(2024, 1, 2, 13, 30, 0)
    );
    assert_eq!(
        apply(&Relativedelta::new().seconds(-1), dt(2024, 3, 1, 0, 0, 0)),
        dt(2024, 2, 29, 23, 59, 59)
    );
    assert_eq!(
        apply(&Relativedelta::new().hours(-25), dt(2024, 1, 2, 1, 0, 0)),
        dt(2024, 1, 1, 0, 0, 0)
    );
}

#[test]
fn combined_apply_order() {
    // Months -> days -> weekday -> time.
    let start = dt(2024, 1, 31, 23, 30, 0);
    let delta = Relativedelta::new()
        .months(1)
        .days(1)
        .weekday(1, Weekday::Fri)
        .hours(1);
    // Jan 31 + 1 month = Feb 29 (Thu); + 1 day = Mar 1 (Fri); weekday(1, Fri)
    // keeps Mar 1; + 1 hour = 2024-03-02 00:30.
    assert_eq!(apply(&delta, start), dt(2024, 3, 2, 0, 30, 0));
}

#[test]
fn apply_preserves_nanoseconds() {
    let start = date(2024, 1, 1)
        .and_hms_nano_opt(10, 0, 0, 123_456_789)
        .unwrap();
    let result = apply(&Relativedelta::new().seconds(1), start);
    assert_eq!(result.nanosecond(), 123_456_789);
    assert_eq!(
        result.time(),
        NaiveTime::from_hms_nano_opt(10, 0, 1, 123_456_789).unwrap()
    );
    // The date part has no nanoseconds to lose.
    let day_only = apply_date(
        &Relativedelta::new().hours(23).minutes(59),
        date(2024, 1, 1),
    );
    assert_eq!(day_only, date(2024, 1, 1));
    let dt_result = apply(
        &Relativedelta::new().hours(23).minutes(59),
        dt(2024, 1, 1, 0, 0, 0),
    );
    assert_eq!(dt_result, dt(2024, 1, 1, 23, 59, 0));
}

#[test]
fn overflow_returns_none() {
    assert_eq!(
        Relativedelta::new().days(1).apply_date(NaiveDate::MAX),
        None
    );
    assert_eq!(
        Relativedelta::new().days(-1).apply_date(NaiveDate::MIN),
        None
    );
    assert_eq!(
        Relativedelta::new()
            .years(300_000)
            .apply_date(date(2024, 1, 1)),
        None
    );
    let max_dt = NaiveDate::MAX.and_hms_opt(23, 59, 59).unwrap();
    assert_eq!(Relativedelta::new().seconds(2).apply(max_dt), None);
    let min_dt = NaiveDate::MIN.and_hms_opt(0, 0, 0).unwrap();
    assert_eq!(Relativedelta::new().seconds(-1).apply(min_dt), None);
    // Large field values that fit in i32 do not panic.
    let huge = Relativedelta::new()
        .weeks(i32::MAX)
        .days(i32::MAX)
        .hours(i32::MAX);
    assert_eq!(huge.apply(max_dt), None);
    assert_eq!(huge.apply_date(date(2024, 1, 1)), None);
}
