use chrono::{DateTime, Datelike, TimeZone, Timelike, Utc, Weekday};
use fugit::{Cron, Duration, EtOrbi, FugitError};

fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
        .unwrap()
}

fn cron(expr: &str) -> Cron {
    Cron::parse(expr).unwrap()
}

// ---------------------------------------------------------------------------
// Cron evaluation
// ---------------------------------------------------------------------------

#[test]
fn hourly_and_matches() {
    let c = cron("0 * * * *");
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 10, 0, 0)),
        Some(utc(2026, 12, 15, 11, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 10, 0, 1)),
        Some(utc(2026, 12, 15, 11, 0, 0))
    );
    assert_eq!(
        c.next_times(utc(2026, 12, 15, 10, 30, 0), 3),
        vec![
            utc(2026, 12, 15, 11, 0, 0),
            utc(2026, 12, 15, 12, 0, 0),
            utc(2026, 12, 15, 13, 0, 0),
        ]
    );
    assert_eq!(
        c.previous_time(utc(2026, 12, 15, 11, 0, 0)),
        Some(utc(2026, 12, 15, 10, 0, 0))
    );
    assert_eq!(
        c.previous_time(utc(2026, 12, 15, 11, 0, 1)),
        Some(utc(2026, 12, 15, 11, 0, 0))
    );
    assert!(c.matches(utc(2026, 12, 15, 10, 0, 0)));
    assert!(!c.matches(utc(2026, 12, 15, 10, 0, 1)));
    assert!(!c.matches(utc(2026, 12, 15, 10, 1, 0)));
    assert_eq!(
        c.next_time(utc(2026, 12, 31, 23, 30, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
}

#[test]
fn workday_quarter_hours() {
    let c = cron("*/15 9-17 * * 1-5");
    assert_eq!(
        c.next_time(utc(2026, 12, 18, 16, 50, 0)),
        Some(utc(2026, 12, 18, 17, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 18, 17, 0, 0)),
        Some(utc(2026, 12, 18, 17, 15, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 18, 17, 45, 0)),
        Some(utc(2026, 12, 21, 9, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 19, 12, 0, 0)),
        Some(utc(2026, 12, 21, 9, 0, 0))
    );
    assert!(c.matches(utc(2026, 12, 18, 9, 15, 0)));
    assert!(c.matches(utc(2026, 12, 21, 9, 0, 0)));
    assert!(c.matches(utc(2026, 12, 18, 17, 45, 0)));
    assert!(!c.matches(utc(2026, 12, 19, 10, 0, 0)));
    assert!(!c.matches(utc(2026, 12, 18, 18, 15, 0)));
    assert!(!c.matches(utc(2026, 12, 18, 8, 45, 0)));
    assert_eq!(
        c.previous_time(utc(2026, 12, 21, 9, 0, 0)),
        Some(utc(2026, 12, 18, 17, 45, 0))
    );
    assert_eq!(
        c.previous_time(utc(2026, 12, 18, 17, 45, 0)),
        Some(utc(2026, 12, 18, 17, 30, 0))
    );
}

#[test]
fn daily_midnight_rollover() {
    let c = cron("0 0 * * *");
    assert_eq!(
        c.next_time(utc(2026, 12, 31, 23, 59, 59)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
    assert_eq!(
        c.previous_time(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2026, 12, 31, 0, 0, 0))
    );
    assert!(c.matches(utc(2027, 1, 1, 0, 0, 0)));
    assert!(!c.matches(utc(2027, 1, 1, 0, 0, 1)));
    assert_eq!(
        c.next_times(utc(2026, 12, 30, 12, 0, 0), 2),
        vec![utc(2026, 12, 31, 0, 0, 0), utc(2027, 1, 1, 0, 0, 0)]
    );
}

#[test]
fn month_and_year_rollover() {
    let first = cron("30 6 1 * *");
    assert_eq!(
        first.next_time(utc(2026, 1, 31, 23, 0, 0)),
        Some(utc(2026, 2, 1, 6, 30, 0))
    );
    assert_eq!(
        first.next_time(utc(2026, 12, 1, 6, 30, 0)),
        Some(utc(2027, 1, 1, 6, 30, 0))
    );

    let new_year = cron("0 0 1 1 *");
    assert_eq!(
        new_year.next_time(utc(2026, 6, 1, 0, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
    assert_eq!(
        new_year.previous_time(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2026, 1, 1, 0, 0, 0))
    );
    assert!(new_year.matches(utc(2027, 1, 1, 0, 0, 0)));
    assert!(!new_year.matches(utc(2027, 1, 2, 0, 0, 0)));
}

#[test]
fn leap_day_schedule() {
    let c = cron("0 0 29 2 *");
    assert_eq!(
        c.next_time(utc(2026, 3, 1, 0, 0, 0)),
        Some(utc(2028, 2, 29, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2028, 2, 29, 0, 0, 0)),
        Some(utc(2032, 2, 29, 0, 0, 0))
    );
    assert_eq!(
        c.previous_time(utc(2028, 3, 1, 0, 0, 0)),
        Some(utc(2028, 2, 29, 0, 0, 0))
    );
    assert_eq!(
        c.previous_time(utc(2028, 2, 29, 0, 0, 0)),
        Some(utc(2024, 2, 29, 0, 0, 0))
    );
    // 2100 is not a leap year: the next Feb 29 after 2096 is 2104.
    assert_eq!(
        c.next_time(utc(2096, 3, 1, 0, 0, 0)),
        Some(utc(2104, 2, 29, 0, 0, 0))
    );
    assert!(c.matches(utc(2028, 2, 29, 0, 0, 0)));
    assert!(!c.matches(utc(2026, 2, 28, 0, 0, 0)));
}

#[test]
fn six_field_seconds() {
    let every_ten = cron("*/10 * * * * *");
    assert_eq!(
        every_ten.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 15, 12, 0, 10))
    );
    assert_eq!(
        every_ten.next_time(utc(2026, 12, 15, 12, 0, 10)),
        Some(utc(2026, 12, 15, 12, 0, 20))
    );
    assert_eq!(
        every_ten.next_time(utc(2026, 12, 15, 12, 0, 59)),
        Some(utc(2026, 12, 15, 12, 1, 0))
    );
    assert!(every_ten.matches(utc(2026, 12, 15, 12, 0, 0)));
    assert!(every_ten.matches(utc(2026, 12, 15, 12, 0, 30)));
    assert!(!every_ten.matches(utc(2026, 12, 15, 12, 0, 31)));

    let daily = cron("30 15 10 * * *");
    assert_eq!(
        daily.next_time(utc(2026, 12, 15, 10, 15, 30)),
        Some(utc(2026, 12, 16, 10, 15, 30))
    );
    assert_eq!(
        daily.previous_time(utc(2026, 12, 16, 10, 15, 30)),
        Some(utc(2026, 12, 15, 10, 15, 30))
    );
    assert!(daily.matches(utc(2026, 12, 15, 10, 15, 30)));
    assert!(!daily.matches(utc(2026, 12, 15, 10, 15, 0)));
    assert!(!daily.matches(utc(2026, 12, 15, 10, 16, 30)));

    let mixed = cron("0,30 */20 8-9 * * *");
    assert_eq!(
        mixed.next_time(utc(2026, 12, 15, 8, 0, 0)),
        Some(utc(2026, 12, 15, 8, 0, 30))
    );
    assert_eq!(
        mixed.next_time(utc(2026, 12, 15, 8, 0, 30)),
        Some(utc(2026, 12, 15, 8, 20, 0))
    );
    assert_eq!(
        mixed.next_time(utc(2026, 12, 15, 8, 20, 0)),
        Some(utc(2026, 12, 15, 8, 20, 30))
    );
    assert_eq!(
        mixed.next_time(utc(2026, 12, 15, 8, 59, 59)),
        Some(utc(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        mixed.next_time(utc(2026, 12, 15, 9, 59, 59)),
        Some(utc(2026, 12, 16, 8, 0, 0))
    );
}

#[test]
fn named_months_and_days() {
    let c = cron("0 9 * jan mon");
    assert_eq!(
        c.next_time(utc(2026, 1, 5, 9, 0, 0)),
        Some(utc(2026, 1, 12, 9, 0, 0))
    );
    assert!(c.matches(utc(2026, 1, 12, 9, 0, 0)));
    assert!(!c.matches(utc(2026, 1, 12, 9, 1, 0)));
    assert_eq!(
        c.previous_time(utc(2026, 1, 12, 9, 0, 0)),
        Some(utc(2026, 1, 5, 9, 0, 0))
    );
    let after_last_monday = utc(2026, 1, 26, 9, 0, 0);
    assert_eq!(after_last_monday.weekday(), Weekday::Mon);
    assert_eq!(
        c.next_time(after_last_monday),
        Some(utc(2027, 1, 4, 9, 0, 0))
    );

    let quarter = cron("0 0 1 JAN-MAR *");
    assert_eq!(
        quarter.next_time(utc(2026, 3, 1, 0, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
    assert!(quarter.matches(utc(2026, 2, 1, 0, 0, 0)));
    assert!(!quarter.matches(utc(2026, 4, 1, 0, 0, 0)));

    assert_eq!(cron("0 9 * JAN MON"), cron("0 9 * jan mon"));
    assert_eq!(cron("0 9 * DEC FRI"), cron("0 9 * dec fri"));
}

#[test]
fn lists_ranges_and_steps() {
    let c = cron("5,35 8-10/2 * * *");
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 8, 0, 0)),
        Some(utc(2026, 12, 15, 8, 5, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 8, 5, 0)),
        Some(utc(2026, 12, 15, 8, 35, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 8, 35, 0)),
        Some(utc(2026, 12, 15, 10, 5, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 10, 5, 0)),
        Some(utc(2026, 12, 15, 10, 35, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 10, 35, 0)),
        Some(utc(2026, 12, 16, 8, 5, 0))
    );
    assert!(!c.matches(utc(2026, 12, 15, 9, 5, 0)));
    assert!(c.matches(utc(2026, 12, 15, 10, 35, 0)));

    // `a/n` means from a to the field maximum in steps of n.
    let stepped = cron("5/20 * * * *");
    assert_eq!(
        stepped.next_time(utc(2026, 12, 15, 0, 5, 0)),
        Some(utc(2026, 12, 15, 0, 25, 0))
    );
    assert_eq!(
        stepped.next_time(utc(2026, 12, 15, 0, 45, 0)),
        Some(utc(2026, 12, 15, 1, 5, 0))
    );

    let every_two = cron("*/2 * * * *");
    assert_eq!(
        every_two.next_time(utc(2026, 12, 15, 10, 0, 0)),
        Some(utc(2026, 12, 15, 10, 2, 0))
    );
    assert_eq!(
        every_two.next_time(utc(2026, 12, 15, 10, 59, 0)),
        Some(utc(2026, 12, 15, 11, 0, 0))
    );

    // Day-of-week 7 is Sunday, same as 0.
    assert_eq!(cron("0 0 * * 7"), cron("0 0 * * 0"));
    assert_eq!(
        cron("0 0 * * 7").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 20, 0, 0, 0))
    );
    assert_eq!(
        cron("0 0 * * SUN").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 20, 0, 0, 0))
    );

    let weekdays = cron("0 12 * * 1-5");
    assert_eq!(
        weekdays.next_time(utc(2026, 12, 18, 12, 0, 0)),
        Some(utc(2026, 12, 21, 12, 0, 0))
    );
}

#[test]
fn dom_dow_or_semantics() {
    // Both fields restricted: match Friday OR the 13th.
    let c = cron("0 0 13 * 5");
    assert_eq!(
        c.next_time(utc(2026, 12, 1, 0, 0, 0)),
        Some(utc(2026, 12, 4, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 4, 0, 0, 0)),
        Some(utc(2026, 12, 11, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 11, 0, 0, 0)),
        Some(utc(2026, 12, 13, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 13, 0, 0, 0)),
        Some(utc(2026, 12, 18, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 12, 25, 0, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2027, 1, 8, 0, 0, 0)),
        Some(utc(2027, 1, 13, 0, 0, 0))
    );
    assert_eq!(utc(2027, 1, 13, 0, 0, 0).weekday(), Weekday::Wed);
    assert!(c.matches(utc(2026, 12, 13, 0, 0, 0)));
    assert!(c.matches(utc(2026, 12, 11, 0, 0, 0)));
    assert!(!c.matches(utc(2026, 12, 12, 0, 0, 0)));

    // Only day-of-month restricted.
    let thirteenth = cron("0 0 13 * *");
    assert_eq!(
        thirteenth.next_time(utc(2026, 12, 1, 0, 0, 0)),
        Some(utc(2026, 12, 13, 0, 0, 0))
    );
    assert_eq!(
        thirteenth.next_time(utc(2026, 12, 13, 0, 0, 0)),
        Some(utc(2027, 1, 13, 0, 0, 0))
    );

    // Only day-of-week restricted.
    let mondays = cron("0 0 * * 1");
    assert_eq!(
        mondays.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 21, 0, 0, 0))
    );

    // `?` behaves like `*` in day-of-month / day-of-week.
    assert_eq!(cron("0 0 13 * ?"), cron("0 0 13 * *"));
    assert_eq!(cron("0 0 ? * 5"), cron("0 0 * * 5"));
}

#[test]
fn last_day_of_month() {
    let c = cron("0 12 L * *");
    assert_eq!(
        c.next_time(utc(2026, 2, 1, 0, 0, 0)),
        Some(utc(2026, 2, 28, 12, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2026, 2, 28, 12, 0, 0)),
        Some(utc(2026, 3, 31, 12, 0, 0))
    );
    assert_eq!(
        c.next_time(utc(2028, 2, 1, 0, 0, 0)),
        Some(utc(2028, 2, 29, 12, 0, 0))
    );
    assert_eq!(
        c.previous_time(utc(2026, 3, 15, 0, 0, 0)),
        Some(utc(2026, 2, 28, 12, 0, 0))
    );
    assert!(c.matches(utc(2026, 4, 30, 12, 0, 0)));
    assert!(!c.matches(utc(2026, 4, 29, 12, 0, 0)));
    assert!(!c.matches(utc(2026, 4, 30, 12, 1, 0)));

    let first_or_last = cron("0 12 1,L * *");
    assert_eq!(
        first_or_last.next_time(utc(2026, 12, 1, 12, 0, 0)),
        Some(utc(2026, 12, 31, 12, 0, 0))
    );
    assert_eq!(
        first_or_last.next_time(utc(2026, 12, 31, 12, 0, 0)),
        Some(utc(2027, 1, 1, 12, 0, 0))
    );
}

#[test]
fn last_weekday_of_month() {
    let last_friday = cron("0 9 * * 5L");
    assert_eq!(
        last_friday.next_time(utc(2026, 12, 1, 0, 0, 0)),
        Some(utc(2026, 12, 25, 9, 0, 0))
    );
    assert_eq!(
        last_friday.next_time(utc(2026, 12, 25, 9, 0, 0)),
        Some(utc(2027, 1, 29, 9, 0, 0))
    );
    assert_eq!(
        last_friday.next_time(utc(2027, 1, 29, 9, 0, 0)),
        Some(utc(2027, 2, 26, 9, 0, 0))
    );
    assert!(last_friday.matches(utc(2026, 12, 25, 9, 0, 0)));
    assert!(last_friday.matches(utc(2026, 11, 27, 9, 0, 0)));
    assert!(!last_friday.matches(utc(2026, 12, 18, 9, 0, 0)));

    let last_sunday = cron("0 9 * * 0L");
    assert_eq!(
        last_sunday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 27, 9, 0, 0))
    );
    assert!(last_sunday.matches(utc(2026, 12, 27, 9, 0, 0)));
    assert!(!last_sunday.matches(utc(2026, 12, 20, 9, 0, 0)));

    let last_monday = cron("0 9 * * 1L");
    assert_eq!(
        last_monday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 28, 9, 0, 0))
    );

    // Weekday names work in the nL form too.
    assert_eq!(cron("0 9 * * FRIL"), cron("0 9 * * 5L"));
}

#[test]
fn nth_weekday_of_month() {
    let second_friday = cron("0 9 * * 5#2");
    assert_eq!(
        second_friday.next_time(utc(2026, 12, 1, 0, 0, 0)),
        Some(utc(2026, 12, 11, 9, 0, 0))
    );
    assert_eq!(
        second_friday.next_time(utc(2026, 12, 11, 9, 0, 0)),
        Some(utc(2027, 1, 8, 9, 0, 0))
    );
    assert!(second_friday.matches(utc(2026, 12, 11, 9, 0, 0)));
    assert!(!second_friday.matches(utc(2026, 12, 4, 9, 0, 0)));
    assert!(!second_friday.matches(utc(2026, 12, 18, 9, 0, 0)));

    let first_sunday = cron("0 9 * * 0#1");
    assert_eq!(
        first_sunday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2027, 1, 3, 9, 0, 0))
    );
    assert!(first_sunday.matches(utc(2026, 12, 6, 9, 0, 0)));
    assert!(!first_sunday.matches(utc(2026, 12, 13, 9, 0, 0)));

    let fifth_friday = cron("0 9 * * 5#5");
    assert_eq!(
        fifth_friday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2027, 1, 29, 9, 0, 0))
    );
    assert_eq!(
        fifth_friday.next_time(utc(2027, 1, 29, 9, 0, 0)),
        Some(utc(2027, 4, 30, 9, 0, 0))
    );
    assert!(fifth_friday.matches(utc(2027, 1, 29, 9, 0, 0)));
    assert!(!fifth_friday.matches(utc(2027, 1, 22, 9, 0, 0)));
}

#[test]
fn macros() {
    assert_eq!(cron("@hourly"), cron("0 * * * *"));
    assert_eq!(cron("@daily"), cron("0 0 * * *"));
    assert_eq!(cron("@midnight"), cron("0 0 * * *"));
    assert_eq!(cron("@weekly"), cron("0 0 * * 0"));
    assert_eq!(cron("@monthly"), cron("0 0 1 * *"));
    assert_eq!(cron("@yearly"), cron("0 0 1 1 *"));
    assert_eq!(cron("@annually"), cron("0 0 1 1 *"));
    assert_eq!(cron("@DAILY"), cron("@daily"));

    assert_eq!(
        cron("@hourly").next_time(utc(2026, 12, 15, 12, 34, 56)),
        Some(utc(2026, 12, 15, 13, 0, 0))
    );
    assert_eq!(
        cron("@daily").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 16, 0, 0, 0))
    );
    assert_eq!(
        cron("@weekly").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 20, 0, 0, 0))
    );
    assert_eq!(
        cron("@monthly").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
    assert_eq!(
        cron("@yearly").next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );
}

#[test]
fn impossible_schedules_return_none() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    for expression in ["0 0 30 2 *", "0 0 31 4 *", "0 0 31 2,4,6,9,11 *"] {
        let c = cron(expression);
        assert_eq!(c.next_time(start), None, "{expression}");
        assert_eq!(c.previous_time(start), None, "{expression}");
        assert!(c.next_times(start, 5).is_empty(), "{expression}");
    }
}

#[test]
fn previous_time_edge_cases() {
    let c = cron("*/10 * * * * *");
    assert_eq!(
        c.previous_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 15, 11, 59, 50))
    );
    assert_eq!(
        c.previous_time(utc(2026, 12, 15, 12, 0, 10)),
        Some(utc(2026, 12, 15, 12, 0, 0))
    );

    // Sub-second inputs: the next tick is strictly after, the previous tick is
    // strictly before.
    let subsecond = utc(2026, 12, 15, 12, 0, 5) + chrono::Duration::milliseconds(500);
    assert_eq!(c.next_time(subsecond), Some(utc(2026, 12, 15, 12, 0, 10)));
    assert_eq!(
        c.previous_time(subsecond),
        Some(utc(2026, 12, 15, 12, 0, 0))
    );

    // 5-field expressions have second 0: 12:00:00.500 is after 12:00:00.
    let hourly = cron("0 * * * *");
    assert_eq!(
        hourly.next_time(utc(2026, 12, 15, 12, 0, 0) + chrono::Duration::milliseconds(500)),
        Some(utc(2026, 12, 15, 13, 0, 0))
    );
    assert_eq!(
        hourly.previous_time(utc(2026, 12, 15, 13, 0, 0) + chrono::Duration::milliseconds(500)),
        Some(utc(2026, 12, 15, 13, 0, 0))
    );
}

#[test]
fn next_times_edge_cases() {
    let c = cron("0 0 * * *");
    assert!(c.next_times(utc(2026, 12, 15, 12, 0, 0), 0).is_empty());
    assert!(cron("0 0 30 2 *")
        .next_times(utc(2026, 1, 1, 0, 0, 0), 3)
        .is_empty());
}

#[test]
fn accepts_extra_whitespace_and_dates_with_weekday() {
    let c = cron("  0   12  * * *  ");
    assert_eq!(
        c.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 16, 12, 0, 0))
    );
    // Sanity check a known weekday from chrono itself.
    assert_eq!(utc(2026, 12, 15, 0, 0, 0).weekday(), Weekday::Tue);
    assert_eq!(utc(2026, 12, 18, 0, 0, 0).day(), 18);
}

#[test]
fn cron_parse_errors() {
    let invalid_cron = ["", "   ", "0 0 * *", "* * * * * * *", "@reboot", "@nope"];
    for expression in invalid_cron {
        assert!(
            matches!(Cron::parse(expression), Err(FugitError::InvalidCron(_))),
            "expected InvalidCron for {expression:?}"
        );
    }

    let invalid_fields = [
        "60 0 * * *",
        "0 24 * * *",
        "0 0 0 * *",
        "0 0 32 * *",
        "0 0 * 0 *",
        "0 0 * 13 *",
        "0 0 * * 8",
        "*/0 * * * *",
        "10-5 * * * *",
        "0 0 * * FOO",
        "0 0 * JANUARY *",
        "? * * * *",
        "0 ? * * *",
        "0 0 * ? *",
        "0 0 5L * *",
        "0 0 * * L",
        "0 0 * * 5#6",
        "0 0 * * 5#0",
        "0 0 * * 8L",
        "0 0 1,,2 * *",
        "0 0 1, * *",
        "5- * * * *",
        "-5 * * * *",
        "0 0 * * MON#1#2",
        "*/abc * * * *",
        "0 0 * * 5/0",
        "0 0 * * 5#x",
        "0 0 L5 * *",
        "0 0 1-5/2/3 * *",
        "0 0 * * MON-",
    ];
    for expression in invalid_fields {
        assert!(
            matches!(
                Cron::parse(expression),
                Err(FugitError::InvalidField { .. })
            ),
            "expected InvalidField for {expression:?}"
        );
    }

    let err = Cron::parse("60 0 * * *").unwrap_err();
    assert!(matches!(
        err,
        FugitError::InvalidField {
            field: "minute",
            ..
        }
    ));
    let err = Cron::parse("0 0 * * 8").unwrap_err();
    assert!(matches!(
        err,
        FugitError::InvalidField {
            field: "day-of-week",
            ..
        }
    ));
}

// ---------------------------------------------------------------------------
// Duration
// ---------------------------------------------------------------------------

#[test]
fn duration_parse_and_display() {
    let cases: &[(&str, f64, &str)] = &[
        ("1s", 1.0, "1s"),
        ("30s", 30.0, "30s"),
        ("30 seconds", 30.0, "30s"),
        ("15 secs", 15.0, "15s"),
        ("1m", 60.0, "1m"),
        ("61s", 61.0, "1m1s"),
        ("90m", 5400.0, "1h30m"),
        ("90 minutes", 5400.0, "1h30m"),
        ("1.5h", 5400.0, "1h30m"),
        ("1h 30m", 5400.0, "1h30m"),
        ("1h30m", 5400.0, "1h30m"),
        ("  1h   30m  ", 5400.0, "1h30m"),
        ("2 hrs", 7200.0, "2h"),
        ("3600s", 3600.0, "1h"),
        ("3599s", 3599.0, "59m59s"),
        ("1d12h30m", 131_400.0, "1d12h30m"),
        ("2 days 3 hours", 183_600.0, "2d3h"),
        ("1w", 604_800.0, "1w"),
        ("2w", 1_209_600.0, "2w"),
        ("3 wks", 1_814_400.0, "3w"),
        ("1mo", 2_592_000.0, "1mo"),
        ("1 month", 2_592_000.0, "1mo"),
        ("1y", 31_536_000.0, "1y"),
        ("2 yrs", 63_072_000.0, "2y"),
        ("400d", 34_560_000.0, "1y1mo5d"),
        (
            "1 year 2 months 3 days 4 hours 5 minutes 6 seconds",
            36_993_906.0,
            "1y2mo3d4h5m6s",
        ),
        ("0.5s", 0.5, "0.5s"),
        ("1.25s", 1.25, "1.25s"),
        (".5h", 1800.0, "30m"),
        ("0s", 0.0, "0s"),
        ("0 seconds", 0.0, "0s"),
    ];

    for (input, seconds, display) in cases {
        let parsed = Duration::parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
        assert!(
            (parsed.seconds() - seconds).abs() < 1e-6,
            "{input}: got {} expected {seconds}",
            parsed.seconds()
        );
        assert_eq!(parsed.to_string(), *display, "{input}");
    }
}

#[test]
fn duration_errors() {
    for input in [
        "",
        "   ",
        "abc",
        "1x",
        "-1h",
        "+1h",
        "1",
        "h",
        "1h 30",
        "1h-30m",
        "1..5h",
        "1h garbage",
        "1h,30m",
        "1e3s",
        "1.2.3s",
    ] {
        assert!(
            matches!(
                Duration::parse(input),
                Err(FugitError::InvalidDuration { .. })
            ),
            "expected InvalidDuration for {input:?}"
        );
    }

    let err = Duration::parse("1x").unwrap_err();
    let message = err.to_string();
    assert!(message.contains("1x"));
    assert!(message.contains("unknown unit"));
}

// ---------------------------------------------------------------------------
// EtOrbi natural language
// ---------------------------------------------------------------------------

#[test]
fn etorbi_seconds_and_minutes() {
    let every_second = EtOrbi::parse("every second").unwrap();
    assert_eq!(every_second, cron("* * * * * *"));
    assert_eq!(
        every_second.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 15, 12, 0, 1))
    );
    assert_eq!(
        every_second.next_time(utc(2026, 12, 15, 12, 0, 59)),
        Some(utc(2026, 12, 15, 12, 1, 0))
    );
    assert!(every_second.matches(utc(2026, 12, 15, 12, 0, 1)));

    let every_five = EtOrbi::parse("every 5 seconds").unwrap();
    assert_eq!(every_five, EtOrbi::parse("every 5s").unwrap());
    assert_eq!(every_five, cron("*/5 * * * * *"));
    assert_eq!(
        every_five.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 15, 12, 0, 5))
    );
    assert_eq!(
        every_five.next_time(utc(2026, 12, 15, 12, 0, 7)),
        Some(utc(2026, 12, 15, 12, 0, 10))
    );
    assert_eq!(EtOrbi::parse("every 1 second").unwrap(), every_second);

    let every_minute = EtOrbi::parse("every minute").unwrap();
    assert_eq!(every_minute, cron("* * * * *"));
    assert_eq!(
        every_minute.next_time(utc(2026, 12, 15, 12, 0, 30)),
        Some(utc(2026, 12, 15, 12, 1, 0))
    );
    assert_eq!(EtOrbi::parse("every 1 minutes").unwrap(), every_minute);

    let every_fifteen = EtOrbi::parse("every 15 minutes").unwrap();
    assert_eq!(every_fifteen, EtOrbi::parse("every 15m").unwrap());
    assert_eq!(every_fifteen, cron("*/15 * * * *"));
    assert_eq!(
        every_fifteen.next_time(utc(2026, 12, 15, 12, 7, 0)),
        Some(utc(2026, 12, 15, 12, 15, 0))
    );
    assert_eq!(
        every_fifteen.next_time(utc(2026, 12, 15, 12, 45, 0)),
        Some(utc(2026, 12, 15, 13, 0, 0))
    );
}

#[test]
fn etorbi_hours_and_daily_times() {
    let every_hour = EtOrbi::parse("every hour").unwrap();
    assert_eq!(every_hour, cron("0 * * * *"));
    assert_eq!(
        every_hour.next_time(utc(2026, 12, 15, 12, 30, 0)),
        Some(utc(2026, 12, 15, 13, 0, 0))
    );
    assert_eq!(EtOrbi::parse("every 1 hours").unwrap(), every_hour);

    let every_three = EtOrbi::parse("every 3 hours").unwrap();
    assert_eq!(every_three, EtOrbi::parse("every 3h").unwrap());
    assert_eq!(every_three, cron("0 */3 * * *"));
    assert_eq!(
        every_three.next_time(utc(2026, 12, 15, 10, 30, 0)),
        Some(utc(2026, 12, 15, 12, 0, 0))
    );
    assert_eq!(
        every_three.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 15, 15, 0, 0))
    );
    assert!(every_three.matches(utc(2026, 12, 15, 9, 0, 0)));
    assert!(!every_three.matches(utc(2026, 12, 15, 10, 0, 0)));

    let noon = EtOrbi::parse("every day at noon").unwrap();
    assert_eq!(noon, cron("0 12 * * *"));
    assert_eq!(
        noon.next_time(utc(2026, 12, 15, 12, 0, 0)),
        Some(utc(2026, 12, 16, 12, 0, 0))
    );

    let midnight = EtOrbi::parse("every day at midnight").unwrap();
    assert_eq!(midnight, cron("0 0 * * *"));
    assert_eq!(
        midnight.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 16, 0, 0, 0))
    );

    let ten_thirty = EtOrbi::parse("every day at 10:30").unwrap();
    assert_eq!(ten_thirty, cron("30 10 * * *"));
    assert_eq!(
        ten_thirty.next_time(utc(2026, 12, 15, 10, 30, 0)),
        Some(utc(2026, 12, 16, 10, 30, 0))
    );
    assert_eq!(EtOrbi::parse("EVERY DAY AT 10:30").unwrap(), ten_thirty);
    assert_eq!(
        EtOrbi::parse("  every   day  at  10:30 ").unwrap(),
        ten_thirty
    );

    let at_nine_oh_five = EtOrbi::parse("at 9:05").unwrap();
    assert_eq!(at_nine_oh_five, cron("5 9 * * *"));
    assert_eq!(EtOrbi::parse("daily at 9:05").unwrap(), at_nine_oh_five);
    assert_eq!(EtOrbi::parse("at 09:05").unwrap(), at_nine_oh_five);
    assert_eq!(
        at_nine_oh_five.next_time(utc(2026, 12, 15, 9, 5, 0)),
        Some(utc(2026, 12, 16, 9, 5, 0))
    );
}

#[test]
fn etorbi_weekdays() {
    let weekday = EtOrbi::parse("every weekday at 9:00").unwrap();
    assert_eq!(weekday, cron("0 9 * * 1-5"));
    assert_eq!(
        weekday.next_time(utc(2026, 12, 18, 9, 0, 0)),
        Some(utc(2026, 12, 21, 9, 0, 0))
    );
    assert_eq!(
        weekday.next_time(utc(2026, 12, 19, 12, 0, 0)),
        Some(utc(2026, 12, 21, 9, 0, 0))
    );

    let monday = EtOrbi::parse("every monday at 8:00").unwrap();
    assert_eq!(monday, cron("0 8 * * 1"));
    assert_eq!(
        monday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 21, 8, 0, 0))
    );
    assert_eq!(EtOrbi::parse("every mon at 8:00").unwrap(), monday);

    let tuesday = EtOrbi::parse("every tue at 23:15").unwrap();
    assert_eq!(tuesday, cron("15 23 * * 2"));
    assert_eq!(
        tuesday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 15, 23, 15, 0))
    );

    let wednesday = EtOrbi::parse("every wednesday at 8:05").unwrap();
    assert_eq!(wednesday, cron("5 8 * * 3"));
    assert_eq!(EtOrbi::parse("every wed at 8:05").unwrap(), wednesday);

    let thursday = EtOrbi::parse("every thu at 8:05").unwrap();
    assert_eq!(thursday, cron("5 8 * * 4"));
    assert_eq!(EtOrbi::parse("every thursday at 8:05").unwrap(), thursday);

    let friday = EtOrbi::parse("every fri at 17:30").unwrap();
    assert_eq!(friday, cron("30 17 * * 5"));
    assert_eq!(
        friday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 18, 17, 30, 0))
    );

    let saturday = EtOrbi::parse("every sat at 8:05").unwrap();
    assert_eq!(saturday, cron("5 8 * * 6"));

    let sunday = EtOrbi::parse("every sunday at 00:00").unwrap();
    assert_eq!(sunday, cron("0 0 * * 0"));
    assert_eq!(EtOrbi::parse("every sun at 00:00").unwrap(), sunday);
    assert_eq!(
        sunday.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2026, 12, 20, 0, 0, 0))
    );
}

#[test]
fn etorbi_monthly_ordinals() {
    let first = EtOrbi::parse("every month on the 1st at 00:00").unwrap();
    assert_eq!(first, cron("0 0 1 * *"));
    assert_eq!(
        first.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2027, 1, 1, 0, 0, 0))
    );

    let fifteenth = EtOrbi::parse("every month on the 15th at 12:30").unwrap();
    assert_eq!(fifteenth, cron("30 12 15 * *"));
    assert_eq!(
        fifteenth.next_time(utc(2026, 12, 15, 12, 30, 0)),
        Some(utc(2027, 1, 15, 12, 30, 0))
    );

    let ordinals: &[(&str, &str)] = &[
        ("2nd", "0 6 2 * *"),
        ("3rd", "0 6 3 * *"),
        ("4th", "0 6 4 * *"),
        ("11th", "0 6 11 * *"),
        ("12th", "0 6 12 * *"),
        ("13th", "0 6 13 * *"),
        ("21st", "0 6 21 * *"),
        ("22nd", "0 6 22 * *"),
        ("23rd", "0 6 23 * *"),
        ("31st", "0 6 31 * *"),
    ];
    for (ordinal, expected) in ordinals {
        let parsed = EtOrbi::parse(&format!("every month on the {ordinal} at 6:00")).unwrap();
        assert_eq!(parsed, cron(expected), "{ordinal}");
    }

    let thirty_first = EtOrbi::parse("every month on the 31st at 23:59").unwrap();
    assert_eq!(thirty_first, cron("59 23 31 * *"));
    assert_eq!(
        thirty_first.next_time(utc(2026, 4, 1, 0, 0, 0)),
        Some(utc(2026, 5, 31, 23, 59, 0))
    );
    assert_eq!(
        thirty_first.next_time(utc(2026, 5, 31, 23, 59, 0)),
        Some(utc(2026, 7, 31, 23, 59, 0))
    );
}

#[test]
fn etorbi_rejects_unsupported_phrases() {
    for phrase in [
        "",
        "   ",
        "sometimes",
        "every 5 lightyears",
        "every day at 25:00",
        "every day at 12:60",
        "every month on the 32nd at 10:00",
        "every month on the 0th at 10:00",
        "every month on the 2th at 10:00",
        "every 0 minutes",
        "every 60 seconds",
        "every 60 minutes",
        "every 24 hours",
        "every 5 minutes please",
        "every weekday",
        "every weekday at 9",
        "every monday at 8",
        "every blue moon at 8:00",
        "at noon",
        "every 5",
        "every day at 9:00:00",
        "every year at 9:00",
        "every 5 minutes at 10:00",
    ] {
        let err = EtOrbi::parse(phrase).unwrap_err();
        assert!(
            matches!(err, FugitError::InvalidNaturalLanguage { .. }),
            "expected InvalidNaturalLanguage for {phrase:?}, got {err:?}"
        );
        assert!(
            err.to_string().contains(phrase.trim()),
            "error should name the input {phrase:?}: {err}"
        );
    }
}

#[test]
fn sparse_calendar_fast_paths() {
    let leap = cron("0 0 29 2 *");
    assert_eq!(
        leap.next_time(utc(2025, 3, 1, 0, 0, 0)),
        Some(utc(2028, 2, 29, 0, 0, 0))
    );
    assert_eq!(
        leap.previous_time(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2024, 2, 29, 0, 0, 0))
    );
    assert!(leap.matches(utc(2024, 2, 29, 0, 0, 0)));
    assert!(!leap.matches(utc(2025, 2, 28, 0, 0, 0)));

    let months = cron("0 0 1 3,11 *");
    assert_eq!(
        months.next_time(utc(2026, 12, 15, 0, 0, 0)),
        Some(utc(2027, 3, 1, 0, 0, 0))
    );
    assert_eq!(
        months.previous_time(utc(2027, 2, 15, 0, 0, 0)),
        Some(utc(2026, 11, 1, 0, 0, 0))
    );

    let edge = cron("59 23 31 12 *");
    assert_eq!(
        edge.next_time(utc(2026, 12, 31, 23, 59, 0)),
        Some(utc(2027, 12, 31, 23, 59, 0))
    );
    assert_eq!(
        edge.previous_time(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2026, 12, 31, 23, 59, 0))
    );

    let max = cron("59 59 23 31 12 *");
    assert_eq!(
        max.next_time(utc(2026, 12, 31, 23, 59, 58)),
        Some(utc(2026, 12, 31, 23, 59, 59))
    );
    assert_eq!(
        max.next_time(utc(2026, 12, 31, 23, 59, 59)),
        Some(utc(2027, 12, 31, 23, 59, 59))
    );
    assert_eq!(
        max.previous_time(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2026, 12, 31, 23, 59, 59))
    );
    assert!(max.matches(utc(2026, 12, 31, 23, 59, 59)));
}

#[test]
fn month_skip_complex_rules_and_subseconds() {
    let or_rule = cron("0 0 13 11 1");
    assert_eq!(
        or_rule.next_time(utc(2026, 11, 1, 0, 0, 0)),
        Some(utc(2026, 11, 2, 0, 0, 0))
    );
    assert_eq!(
        or_rule.next_time(utc(2026, 11, 2, 0, 0, 0)),
        Some(utc(2026, 11, 9, 0, 0, 0))
    );
    assert_eq!(
        or_rule.next_time(utc(2026, 11, 9, 0, 0, 0)),
        Some(utc(2026, 11, 13, 0, 0, 0))
    );
    assert_eq!(
        or_rule.next_time(utc(2026, 11, 27, 0, 0, 0)),
        Some(utc(2026, 11, 30, 0, 0, 0))
    );
    assert!(or_rule.matches(utc(2026, 11, 13, 0, 0, 0)));
    assert!(or_rule.matches(utc(2026, 11, 16, 0, 0, 0)));
    assert!(!or_rule.matches(utc(2026, 11, 17, 0, 0, 0)));

    let last_friday = cron("0 0 0 * 2 5L");
    assert_eq!(
        last_friday.next_time(utc(2026, 1, 1, 0, 0, 0)),
        Some(utc(2026, 2, 27, 0, 0, 0))
    );
    assert_eq!(
        last_friday.previous_time(utc(2027, 3, 1, 0, 0, 0)),
        Some(utc(2027, 2, 26, 0, 0, 0))
    );

    let first_monday = cron("0 0 0 * 2 1#1");
    assert_eq!(
        first_monday.next_time(utc(2026, 1, 1, 0, 0, 0)),
        Some(utc(2026, 2, 2, 0, 0, 0))
    );
    assert!(first_monday.matches(utc(2026, 2, 2, 0, 0, 0)));
    assert!(!first_monday.matches(utc(2026, 2, 9, 0, 0, 0)));

    let impossible = cron("0 0 31 2 *");
    assert_eq!(impossible.next_time(utc(2026, 1, 1, 0, 0, 0)), None);
    assert_eq!(impossible.previous_time(utc(2026, 1, 1, 0, 0, 0)), None);

    let sub = cron("0 * * * * *");
    let with_ns = utc(2026, 12, 15, 10, 30, 0)
        .with_nanosecond(500_000_000)
        .unwrap();
    assert!(sub.matches(with_ns));
    assert_eq!(sub.next_time(with_ns), Some(utc(2026, 12, 15, 10, 31, 0)));
    assert_eq!(
        sub.previous_time(with_ns),
        Some(utc(2026, 12, 15, 10, 30, 0))
    );
    assert_eq!(
        sub.previous_time(utc(2026, 12, 15, 10, 30, 0)),
        Some(utc(2026, 12, 15, 10, 29, 0))
    );
}

#[test]
fn duration_non_finite_totals_are_rejected() {
    // A finite number multiplied by a unit can overflow f64; parsing must
    // reject it instead of returning a non-finite Duration.
    let huge = format!("1{}y", "0".repeat(308));
    assert!(matches!(
        Duration::parse(&huge),
        Err(FugitError::InvalidDuration { .. })
    ));

    // Two finite segments can also sum to infinity.
    let repeated = format!("1{}s 1{}s", "0".repeat(308), "0".repeat(308));
    assert!(matches!(
        Duration::parse(&repeated),
        Err(FugitError::InvalidDuration { .. })
    ));
}
