use chrono::Duration;
use chrono::NaiveDate;
use chrono::NaiveDateTime;
use chrono::Timelike;
use croniter::Croniter;
use croniter::CroniterError;

fn dt(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, mo, d)
        .unwrap()
        .and_hms_opt(h, mi, s)
        .unwrap()
}

fn cron(expr: &str, start: NaiveDateTime) -> Croniter {
    Croniter::new(expr, start).unwrap()
}

fn is_invalid(expr: &str) -> bool {
    matches!(
        Croniter::new(expr, dt(2026, 1, 1, 0, 0, 0)),
        Err(CroniterError::InvalidExpression(_))
    )
}

fn is_out_of_range(expr: &str) -> bool {
    matches!(
        Croniter::new(expr, dt(2026, 1, 1, 0, 0, 0)),
        Err(CroniterError::OutOfRange(_))
    )
}

#[test]
fn five_field_minutes_and_steps() {
    let mut c = cron("*/15 * * * *", dt(2026, 1, 1, 10, 7, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 1, 10, 15, 0),
            dt(2026, 1, 1, 10, 30, 0),
            dt(2026, 1, 1, 10, 45, 0),
            dt(2026, 1, 1, 11, 0, 0),
        ]
    );
    // next_times does not move the cursor.
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 15, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.next_times(0), Vec::<NaiveDateTime>::new());
    assert_eq!(c.next_times(1), vec![dt(2026, 1, 1, 10, 45, 0)]);

    // A step larger than the field range keeps only the first value.
    let mut c = cron("*/100 * * * *", dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 11, 0, 0));

    let c = cron("*/7 * * * *", dt(2026, 1, 1, 10, 1, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 1, 10, 7, 0),
            dt(2026, 1, 1, 10, 14, 0),
            dt(2026, 1, 1, 10, 21, 0),
        ]
    );
}

#[test]
fn five_field_expressions_have_second_zero() {
    let mut c = cron("* * * * *", dt(2026, 1, 1, 10, 30, 15));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 31, 0));

    // Strictly after: a cursor exactly on a match moves to the next minute.
    let mut c = cron("* * * * *", dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 31, 0));

    // Fractional seconds never match and do not stop the next match.
    let with_nanos = dt(2026, 1, 1, 10, 30, 0)
        .with_nanosecond(500_000_000)
        .unwrap();
    let mut c = cron("* * * * *", with_nanos);
    assert!(!c.matches(with_nanos));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 31, 0));
}

#[test]
fn six_fields_add_seconds_last() {
    // Every minute at second 30.
    let mut c = cron("* * * * * 30", dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 30, 30));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 31, 30));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 30, 30));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 29, 30));

    // Minute 30 of every hour, every second.
    let mut c = cron("30 * * * * *", dt(2026, 1, 1, 10, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 30, 1));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 30, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 9, 30, 59));

    // Daily at 00:00:15.
    let mut c = cron("0 0 * * * 15", dt(2026, 1, 1, 0, 0, 20));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 2, 0, 0, 15));

    // Every second.
    let mut c = cron("* * * * * *", dt(2026, 1, 1, 10, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 0, 1));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 1, 10, 0, 2));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 0, 1));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 9, 59, 59));
}

#[test]
fn macros() {
    let mut hourly = cron("@hourly", dt(2026, 1, 1, 10, 30, 15));
    assert_eq!(hourly.get_next().unwrap(), dt(2026, 1, 1, 11, 0, 0));

    for macro_name in ["@daily", "@midnight"] {
        let mut c = cron(macro_name, dt(2026, 3, 5, 11, 22, 33));
        assert_eq!(c.get_next().unwrap(), dt(2026, 3, 6, 0, 0, 0));
    }

    // 2026-01-07 is a Wednesday; the next Sunday is 2026-01-11.
    let mut weekly = cron("@weekly", dt(2026, 1, 7, 12, 0, 0));
    assert_eq!(weekly.get_next().unwrap(), dt(2026, 1, 11, 0, 0, 0));

    let mut monthly = cron("@monthly", dt(2026, 1, 15, 0, 0, 0));
    assert_eq!(monthly.get_next().unwrap(), dt(2026, 2, 1, 0, 0, 0));

    for macro_name in ["@yearly", "@annually"] {
        let mut c = cron(macro_name, dt(2026, 6, 1, 0, 0, 0));
        assert_eq!(c.get_next().unwrap(), dt(2027, 1, 1, 0, 0, 0));
    }

    // Macros are case-insensitive.
    let mut upper = cron("@DAILY", dt(2026, 3, 5, 11, 22, 33));
    assert_eq!(upper.get_next().unwrap(), dt(2026, 3, 6, 0, 0, 0));

    assert!(Croniter::is_valid("@weekly"));
    assert!(is_invalid("@reboot"));
    assert!(is_invalid("@REBOOT"));
    assert!(is_invalid("@unknown"));
    assert!(is_invalid("@daily extra"));
}

#[test]
fn names_are_case_insensitive() {
    let mut weekdays = cron("0 9 * * MON-FRI", dt(2026, 1, 9, 10, 0, 0)); // Friday
    assert_eq!(weekdays.get_next().unwrap(), dt(2026, 1, 12, 9, 0, 0)); // Monday

    let mut lower = cron("0 9 * * mon-fri", dt(2026, 1, 12, 10, 0, 0)); // Monday
    assert_eq!(lower.get_next().unwrap(), dt(2026, 1, 13, 9, 0, 0));

    let mut months = cron("0 0 1 JAN,JUL *", dt(2026, 2, 1, 0, 0, 0));
    assert_eq!(months.get_next().unwrap(), dt(2026, 7, 1, 0, 0, 0));
    assert_eq!(months.get_next().unwrap(), dt(2027, 1, 1, 0, 0, 0));

    let month_names = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    for (index, name) in month_names.iter().enumerate() {
        let month = index as u32 + 1;
        let c = cron(&format!("0 0 1 {name} *"), dt(2026, 1, 1, 0, 0, 0));
        assert!(c.matches(dt(2026, month, 1, 0, 0, 0)), "{name}");
        let other_month = if month == 1 { 2 } else { 1 };
        assert!(!c.matches(dt(2026, other_month, 1, 0, 0, 0)), "{name}");
        // Lowercase works too.
        let lower_name = name.to_ascii_lowercase();
        assert!(Croniter::is_valid(&format!("0 0 1 {lower_name} *")));
    }

    let weekday_dates = [
        ("SUN", dt(2026, 1, 4, 0, 0, 0)),
        ("MON", dt(2026, 1, 5, 0, 0, 0)),
        ("TUE", dt(2026, 1, 6, 0, 0, 0)),
        ("WED", dt(2026, 1, 7, 0, 0, 0)),
        ("THU", dt(2026, 1, 1, 0, 0, 0)),
        ("FRI", dt(2026, 1, 2, 0, 0, 0)),
        ("SAT", dt(2026, 1, 3, 0, 0, 0)),
    ];
    for (name, date) in weekday_dates {
        let c = cron(&format!("0 0 * * {name}"), dt(2026, 3, 1, 0, 0, 0));
        assert!(c.matches(date), "{name}");
        assert!(!c.matches(date + Duration::days(1)), "{name}");
    }
}

#[test]
fn lists_ranges_and_steps() {
    let c = cron("0 0,12 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 1, 12, 0, 0),
            dt(2026, 1, 2, 0, 0, 0),
            dt(2026, 1, 2, 12, 0, 0)
        ]
    );

    let c = cron("0 9-17 * * *", dt(2026, 1, 1, 8, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 1, 9, 0, 0),
            dt(2026, 1, 1, 10, 0, 0),
            dt(2026, 1, 1, 11, 0, 0),
        ]
    );

    let c = cron("0 9-17/2 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(6),
        vec![
            dt(2026, 1, 1, 9, 0, 0),
            dt(2026, 1, 1, 11, 0, 0),
            dt(2026, 1, 1, 13, 0, 0),
            dt(2026, 1, 1, 15, 0, 0),
            dt(2026, 1, 1, 17, 0, 0),
            dt(2026, 1, 2, 9, 0, 0),
        ]
    );

    // `a/n` runs from a to the end of the field.
    let c = cron("0 10/6 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 1, 10, 0, 0),
            dt(2026, 1, 1, 16, 0, 0),
            dt(2026, 1, 1, 22, 0, 0),
            dt(2026, 1, 2, 10, 0, 0),
        ]
    );

    let c = cron("0 1,5-7,9-12/2 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(7),
        vec![
            dt(2026, 1, 1, 1, 0, 0),
            dt(2026, 1, 1, 5, 0, 0),
            dt(2026, 1, 1, 6, 0, 0),
            dt(2026, 1, 1, 7, 0, 0),
            dt(2026, 1, 1, 9, 0, 0),
            dt(2026, 1, 1, 11, 0, 0),
            dt(2026, 1, 2, 1, 0, 0),
        ]
    );

    let c = cron("0 0 1 */3 *", dt(2026, 2, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 4, 1, 0, 0, 0),
            dt(2026, 7, 1, 0, 0, 0),
            dt(2026, 10, 1, 0, 0, 0),
        ]
    );
}

#[test]
fn wrap_around_ranges() {
    // 2026-01-06 is a Tuesday.
    let c = cron("0 0 * * FRI-MON", dt(2026, 1, 6, 0, 0, 0));
    assert_eq!(
        c.next_times(5),
        vec![
            dt(2026, 1, 9, 0, 0, 0),
            dt(2026, 1, 10, 0, 0, 0),
            dt(2026, 1, 11, 0, 0, 0),
            dt(2026, 1, 12, 0, 0, 0),
            dt(2026, 1, 16, 0, 0, 0),
        ]
    );

    // Hours 22, 23, 0, 1, 2.
    let c = cron("0 22-2 * * *", dt(2026, 1, 1, 23, 30, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 2, 0, 0, 0),
            dt(2026, 1, 2, 1, 0, 0),
            dt(2026, 1, 2, 2, 0, 0),
            dt(2026, 1, 2, 22, 0, 0),
        ]
    );

    // Day of month 25..=31 then 1..=3.
    let c = cron("0 0 25-3 * *", dt(2026, 1, 31, 12, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 2, 1, 0, 0, 0),
            dt(2026, 2, 2, 0, 0, 0),
            dt(2026, 2, 3, 0, 0, 0),
            dt(2026, 2, 25, 0, 0, 0),
        ]
    );

    // 0-7 on day-of-week covers all seven weekdays (7 folds to Sunday = 0).
    let c = cron("0 0 * * 0-7", dt(2026, 1, 1, 0, 0, 0));
    for day in 1..=31 {
        assert!(c.matches(dt(2026, 1, day, 0, 0, 0)), "day {day}");
    }
    let c = cron("0 0 * * 0-7", dt(2026, 1, 1, 5, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 2, 0, 0, 0),
            dt(2026, 1, 3, 0, 0, 0),
            dt(2026, 1, 4, 0, 0, 0),
        ]
    );

    // FRI-SUN and FRI-0 include both the wrapped and the explicit Sunday.
    for expr in ["0 0 * * FRI-SUN", "0 0 * * FRI-0"] {
        let c = cron(expr, dt(2026, 1, 1, 0, 0, 0));
        assert!(c.matches(dt(2026, 1, 2, 0, 0, 0)), "{expr}");
        assert!(c.matches(dt(2026, 1, 3, 0, 0, 0)), "{expr}");
        assert!(c.matches(dt(2026, 1, 4, 0, 0, 0)), "{expr}");
        assert!(!c.matches(dt(2026, 1, 5, 0, 0, 0)), "{expr}");
    }

    // Stepping over a wrapped range uses the wrapped order.
    // FRI-MON is [Fri, Sat, Sun, Mon]; step 2 selects Fri and Sun.
    let c = cron("0 0 * * FRI-MON/2", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 2, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 1, 3, 0, 0, 0)));
    assert!(c.matches(dt(2026, 1, 4, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 1, 5, 0, 0, 0)));
}

#[test]
fn question_mark_means_star_only_in_day_fields() {
    let a = cron("0 0 ? * MON", dt(2026, 1, 1, 0, 0, 0));
    let b = cron("0 0 * * MON", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(a.next_times(4), b.next_times(4));
    assert_eq!(a.next_times(4)[0], dt(2026, 1, 5, 0, 0, 0));

    let c = cron("0 0 15 * ?", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 15, 0, 0, 0),
            dt(2026, 2, 15, 0, 0, 0),
            dt(2026, 3, 15, 0, 0, 0),
        ]
    );

    let both = cron("0 0 ? * ?", dt(2026, 1, 1, 12, 0, 0));
    assert_eq!(
        both.next_times(2),
        vec![dt(2026, 1, 2, 0, 0, 0), dt(2026, 1, 3, 0, 0, 0)]
    );

    assert!(is_invalid("? 0 * * *"));
    assert!(is_invalid("* ? * * *"));
    assert!(is_invalid("* * * ? *"));
    assert!(is_invalid("* * * * * ?"));
    assert!(is_invalid("* * 1,? * *"));
    assert!(is_invalid("0 0 * * 1,?"));
    assert!(is_invalid("?/2 0 * * *"));
}

#[test]
fn day_of_month_last_day() {
    let c = cron("0 0 L * *", dt(2026, 1, 15, 0, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 31, 0, 0, 0),
            dt(2026, 2, 28, 0, 0, 0),
            dt(2026, 3, 31, 0, 0, 0),
            dt(2026, 4, 30, 0, 0, 0),
        ]
    );

    // Leap February.
    let leap = cron("0 0 L * *", dt(2024, 2, 1, 0, 0, 0));
    assert_eq!(
        leap.next_times(4),
        vec![
            dt(2024, 2, 29, 0, 0, 0),
            dt(2024, 3, 31, 0, 0, 0),
            dt(2024, 4, 30, 0, 0, 0),
            dt(2024, 5, 31, 0, 0, 0),
        ]
    );

    let c = cron("0 0 1,L * *", dt(2026, 1, 1, 12, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 31, 0, 0, 0),
            dt(2026, 2, 1, 0, 0, 0),
            dt(2026, 2, 28, 0, 0, 0),
            dt(2026, 3, 1, 0, 0, 0),
        ]
    );

    let lower = cron("0 0 l * *", dt(2026, 1, 1, 0, 0, 0));
    assert!(lower.matches(dt(2026, 1, 31, 0, 0, 0)));
    assert!(!lower.matches(dt(2026, 1, 30, 0, 0, 0)));

    // Prev from the last day finds the previous month end.
    let mut prev = cron("0 0 L * *", dt(2026, 3, 31, 0, 0, 0));
    assert_eq!(prev.get_prev().unwrap(), dt(2026, 2, 28, 0, 0, 0));
    assert_eq!(prev.get_prev().unwrap(), dt(2026, 1, 31, 0, 0, 0));
    assert_eq!(prev.get_prev().unwrap(), dt(2025, 12, 31, 0, 0, 0));
}

#[test]
fn day_of_week_last_weekday() {
    // Last Friday of each month: Jan 30, Feb 27, Mar 27, Apr 24.
    let c = cron("0 0 * * 5L", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 30, 0, 0, 0),
            dt(2026, 2, 27, 0, 0, 0),
            dt(2026, 3, 27, 0, 0, 0),
            dt(2026, 4, 24, 0, 0, 0),
        ]
    );

    // Last Sunday: Jan 25, Feb 22, Mar 29.
    let c = cron("0 0 * * 0L", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 25, 0, 0, 0),
            dt(2026, 2, 22, 0, 0, 0),
            dt(2026, 3, 29, 0, 0, 0),
        ]
    );

    // 7L is the same as 0L (Sunday); weekday names may precede L too.
    let seven = cron("0 0 * * 7L", dt(2026, 1, 1, 0, 0, 0));
    assert!(seven.matches(dt(2026, 1, 25, 0, 0, 0)));
    assert!(!seven.matches(dt(2026, 1, 18, 0, 0, 0)));
    let named = cron("0 0 * * FRIL", dt(2026, 1, 1, 0, 0, 0));
    assert!(named.matches(dt(2026, 1, 30, 0, 0, 0)));
    assert!(!named.matches(dt(2026, 1, 23, 0, 0, 0)));
    let lower = cron("0 0 * * fril", dt(2026, 1, 1, 0, 0, 0));
    assert!(lower.matches(dt(2026, 1, 30, 0, 0, 0)));

    // A month can have two "last weekday" matches only if listed separately.
    let c = cron("0 0 * * 5L,0L", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 25, 0, 0, 0)));
    assert!(c.matches(dt(2026, 1, 30, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 1, 16, 0, 0, 0)));
}

#[test]
fn day_of_week_nth_weekday() {
    // Third Friday: Jan 16, Feb 20, Mar 20, Apr 17.
    let c = cron("0 0 * * 5#3", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(4),
        vec![
            dt(2026, 1, 16, 0, 0, 0),
            dt(2026, 2, 20, 0, 0, 0),
            dt(2026, 3, 20, 0, 0, 0),
            dt(2026, 4, 17, 0, 0, 0),
        ]
    );

    // First Sunday: Jan 4, Feb 1, Mar 1.
    let c = cron("0 0 * * 0#1", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 4, 0, 0, 0),
            dt(2026, 2, 1, 0, 0, 0),
            dt(2026, 3, 1, 0, 0, 0),
        ]
    );

    // Fifth Friday only exists in some months: Jan 30, May 29, Jul 31.
    let c = cron("0 0 * * 5#5", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2026, 1, 30, 0, 0, 0),
            dt(2026, 5, 29, 0, 0, 0),
            dt(2026, 7, 31, 0, 0, 0),
        ]
    );

    // 7#3 uses Sunday (7 folds to 0).
    let seven = cron("0 0 * * 7#1", dt(2026, 1, 1, 0, 0, 0));
    assert!(seven.matches(dt(2026, 1, 4, 0, 0, 0)));
    assert!(!seven.matches(dt(2026, 1, 11, 0, 0, 0)));

    // Lists may mix plain weekdays, nth weekdays and last weekdays.
    let c = cron("0 0 * * 5#3,5L", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 16, 0, 0, 0)));
    assert!(c.matches(dt(2026, 1, 30, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 1, 23, 0, 0, 0)));

    // Prev works with nth weekdays too.
    let mut c = cron("0 0 * * 5#3", dt(2026, 2, 20, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 16, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2025, 12, 19, 0, 0, 0));
}

#[test]
fn day_of_week_a_over_n_and_seven() {
    // 1/2 runs Mon, Wed, Fri, Sun (raw 1,3,5,7 with 7 folded to Sunday).
    let c = cron("0 0 * * 1/2", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 2, 0, 0, 0))); // Friday
    assert!(c.matches(dt(2026, 1, 4, 0, 0, 0))); // Sunday
    assert!(c.matches(dt(2026, 1, 5, 0, 0, 0))); // Monday
    assert!(c.matches(dt(2026, 1, 7, 0, 0, 0))); // Wednesday
    assert!(!c.matches(dt(2026, 1, 3, 0, 0, 0))); // Saturday
    assert!(!c.matches(dt(2026, 1, 6, 0, 0, 0))); // Tuesday

    // Plain 7 is Sunday.
    let mut seven = cron("0 0 * * 7", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(seven.get_next().unwrap(), dt(2026, 1, 4, 0, 0, 0));
    assert_eq!(seven.get_next().unwrap(), dt(2026, 1, 11, 0, 0, 0));
    assert!(!seven.matches(dt(2026, 1, 5, 0, 0, 0)));
}

#[test]
fn vixie_or_semantics_for_dom_and_dow() {
    // 2026-01-01 is a Thursday and the 1st. Both fields are restricted, so
    // the schedule fires on the 1st of each month and on every Monday.
    let c = cron("0 0 1 * MON", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(6),
        vec![
            dt(2026, 1, 5, 0, 0, 0),
            dt(2026, 1, 12, 0, 0, 0),
            dt(2026, 1, 19, 0, 0, 0),
            dt(2026, 1, 26, 0, 0, 0),
            dt(2026, 2, 1, 0, 0, 0),
            dt(2026, 2, 2, 0, 0, 0),
        ]
    );

    let c = cron("0 0 1 * MON", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 1, 0, 0, 0))); // 1st (Thursday)
    assert!(c.matches(dt(2026, 1, 5, 0, 0, 0))); // Monday
    assert!(c.matches(dt(2026, 2, 1, 0, 0, 0))); // 1st (Sunday)
    assert!(!c.matches(dt(2026, 1, 2, 0, 0, 0))); // Friday the 2nd
    assert!(!c.matches(dt(2026, 1, 6, 0, 0, 0))); // Tuesday the 6th
    assert!(!c.matches(dt(2026, 1, 13, 0, 0, 0))); // Tuesday the 13th
    assert!(!c.matches(dt(2026, 1, 14, 0, 0, 0))); // Wednesday the 14th

    let c = cron("0 0 13 * FRI", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 13, 0, 0, 0))); // 13th (Tuesday)
    assert!(c.matches(dt(2026, 1, 2, 0, 0, 0))); // Friday the 2nd
    assert!(!c.matches(dt(2026, 1, 14, 0, 0, 0))); // Wednesday the 14th
    assert!(c.matches(dt(2026, 1, 9, 0, 0, 0))); // Friday the 9th
    assert!(!c.matches(dt(2026, 1, 8, 0, 0, 0))); // Thursday the 8th
}

#[test]
fn vixie_or_with_unrestricted_side() {
    // Only day-of-month restricts.
    let c = cron("0 0 15 * *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(2),
        vec![dt(2026, 1, 15, 0, 0, 0), dt(2026, 2, 15, 0, 0, 0)]
    );
    assert!(c.matches(dt(2026, 3, 15, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 3, 16, 0, 0, 0)));

    // Only day-of-week restricts.
    let c = cron("0 0 * * MON", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(2),
        vec![dt(2026, 1, 5, 0, 0, 0), dt(2026, 1, 12, 0, 0, 0)]
    );
    assert!(c.matches(dt(2026, 1, 19, 0, 0, 0)));
    assert!(!c.matches(dt(2026, 1, 20, 0, 0, 0)));

    // Leap-day day-of-month with a weekday: month=2 still applies, and the
    // day rule is OR, so every Monday in February matches (not only Feb 29).
    let c = cron("0 0 29 2 MON", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(6),
        vec![
            dt(2026, 2, 2, 0, 0, 0),
            dt(2026, 2, 9, 0, 0, 0),
            dt(2026, 2, 16, 0, 0, 0),
            dt(2026, 2, 23, 0, 0, 0),
            dt(2027, 2, 1, 0, 0, 0),
            dt(2027, 2, 8, 0, 0, 0),
        ]
    );
    assert!(c.matches(dt(2028, 2, 29, 0, 0, 0))); // Feb 29 (Tuesday) matches by day-of-month
    assert!(c.matches(dt(2028, 2, 28, 0, 0, 0))); // Monday matches by day-of-week
    assert!(!c.matches(dt(2027, 2, 28, 0, 0, 0))); // Sunday the 28th matches neither
}

#[test]
fn last_day_and_last_friday_or_together() {
    // Both fields restricted: last day of the month OR last Friday of the month.
    let c = cron("0 0 L * 5L", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 1, 30, 0, 0, 0))); // last Friday
    assert!(c.matches(dt(2026, 1, 31, 0, 0, 0))); // last day (Saturday)
    assert!(c.matches(dt(2026, 2, 27, 0, 0, 0))); // last Friday
    assert!(c.matches(dt(2026, 2, 28, 0, 0, 0))); // last day
    assert!(!c.matches(dt(2026, 2, 23, 0, 0, 0))); // Monday the 23rd
    let next = cron("0 0 L * 5L", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        next.next_times(4),
        vec![
            dt(2026, 1, 30, 0, 0, 0),
            dt(2026, 1, 31, 0, 0, 0),
            dt(2026, 2, 27, 0, 0, 0),
            dt(2026, 2, 28, 0, 0, 0),
        ]
    );
}

#[test]
fn leap_days() {
    let c = cron("0 0 29 2 *", dt(2023, 3, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2024, 2, 29, 0, 0, 0),
            dt(2028, 2, 29, 0, 0, 0),
            dt(2032, 2, 29, 0, 0, 0),
        ]
    );

    let c = cron("0 0 29 2 *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(3),
        vec![
            dt(2028, 2, 29, 0, 0, 0),
            dt(2032, 2, 29, 0, 0, 0),
            dt(2036, 2, 29, 0, 0, 0),
        ]
    );

    let mut c = cron("0 0 29 2 *", dt(2028, 2, 29, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2024, 2, 29, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2020, 2, 29, 0, 0, 0));

    // 2100 is not a leap year (divisible by 100, not by 400).
    let c = cron("0 0 29 2 *", dt(2096, 3, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(2),
        vec![dt(2104, 2, 29, 0, 0, 0), dt(2108, 2, 29, 0, 0, 0)]
    );

    let c = cron("0 0 29 2 *", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2024, 2, 29, 0, 0, 0)));
    assert!(!c.matches(dt(2023, 2, 28, 0, 0, 0)));
    assert!(!c.matches(dt(2024, 2, 28, 0, 0, 0)));
}

#[test]
fn get_prev_basics() {
    let mut c = cron("0 * * * *", dt(2026, 1, 1, 10, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 9, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 8, 0, 0));

    let mut c = cron("0 * * * *", dt(2026, 1, 1, 10, 30, 15));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 10, 0, 0));

    let mut c = cron("0 0 1 * *", dt(2026, 3, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 2, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2025, 12, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2025, 11, 1, 0, 0, 0));

    // Prev is strictly before: a cursor on a weekday match moves to the
    // previous weekday.
    let mut c = cron("0 9 * * MON-FRI", dt(2026, 1, 12, 9, 0, 0)); // Monday
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 9, 9, 0, 0)); // Friday

    let mut c = cron("@weekly", dt(2026, 1, 11, 0, 0, 0)); // Sunday
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 4, 0, 0, 0));

    let mut c = cron("* * * * * 30", dt(2026, 1, 1, 0, 0, 30));
    assert_eq!(c.get_prev().unwrap(), dt(2025, 12, 31, 23, 59, 30));

    // next_times after get_prev continues from the moved cursor.
    let c = cron("0 0 * * *", dt(2026, 1, 10, 12, 0, 0));
    let mut moving = c.clone();
    assert_eq!(moving.get_prev().unwrap(), dt(2026, 1, 10, 0, 0, 0));
    assert_eq!(moving.get_prev().unwrap(), dt(2026, 1, 9, 0, 0, 0));
    assert_eq!(moving.get_next().unwrap(), dt(2026, 1, 10, 0, 0, 0));
    assert_eq!(c.next_times(1), vec![dt(2026, 1, 11, 0, 0, 0)]);
}

#[test]
fn month_day_and_year_boundaries() {
    let mut c = cron("0 0 1 * *", dt(2026, 12, 15, 0, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2027, 1, 1, 0, 0, 0));

    let mut c = cron("0 23 * * *", dt(2026, 1, 1, 23, 30, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 2, 23, 0, 0));

    let c = cron("59 23 31 12 *", dt(2026, 6, 1, 0, 0, 0));
    assert_eq!(
        c.next_times(2),
        vec![dt(2026, 12, 31, 23, 59, 0), dt(2027, 12, 31, 23, 59, 0)]
    );

    let mut c = cron("0 0 1 1 *", dt(2027, 1, 1, 0, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2028, 1, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2027, 1, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 0, 0, 0));

    // End of a day / start of a month in prev direction.
    let mut c = cron("0 0 * * *", dt(2026, 3, 1, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 2, 28, 0, 0, 0));
    assert_eq!(c.next_times(1), vec![dt(2026, 3, 1, 0, 0, 0)]);
}

#[test]
fn cursor_moves_only_on_success() {
    let start = dt(2026, 1, 1, 0, 0, 0);
    let mut c = cron("0 0 * * *", start);
    assert!(c.matches(start));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 2, 0, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2026, 1, 3, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 2, 0, 0, 0));
    assert_eq!(c.get_prev().unwrap(), dt(2026, 1, 1, 0, 0, 0));

    let c = cron("0 0 * * *", start);
    assert_eq!(
        c.next_times(2),
        vec![dt(2026, 1, 2, 0, 0, 0), dt(2026, 1, 3, 0, 0, 0)]
    );
    let mut probe = c.clone();
    assert_eq!(probe.get_next().unwrap(), dt(2026, 1, 2, 0, 0, 0));
}

#[test]
fn matches_checks_every_field() {
    let c = cron("15 10 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.matches(dt(2026, 6, 15, 10, 15, 0)));
    assert!(!c.matches(dt(2026, 6, 15, 10, 15, 1)));
    assert!(!c.matches(dt(2026, 6, 15, 10, 16, 0)));
    assert!(!c.matches(dt(2026, 6, 15, 11, 15, 0)));
    assert!(!c.matches(dt(2026, 6, 15, 10, 15, 0).with_nanosecond(1).unwrap()));

    let seconds = cron("15 10 * * * 7", dt(2026, 1, 1, 0, 0, 0));
    assert!(seconds.matches(dt(2026, 6, 15, 10, 15, 7)));
    assert!(!seconds.matches(dt(2026, 6, 15, 10, 15, 0)));
    assert!(!seconds.matches(dt(2026, 6, 15, 10, 15, 30)));

    let five = cron("0 0 1 1 *", dt(2026, 1, 1, 0, 0, 0));
    assert!(five.matches(dt(2030, 1, 1, 0, 0, 0)));
    assert!(five.matches(dt(2200, 1, 1, 0, 0, 0)));
    assert!(five.matches(dt(1960, 1, 1, 0, 0, 0)));
    assert!(!five.matches(dt(2030, 1, 2, 0, 0, 0)));
    assert!(!five.matches(dt(2030, 2, 1, 0, 0, 0)));
    assert!(!five.matches(dt(2030, 1, 1, 0, 0, 1)));

    let with_year = cron("0 0 1 1 * 0 2030", dt(2026, 1, 1, 0, 0, 0));
    assert!(with_year.matches(dt(2030, 1, 1, 0, 0, 0)));
    assert!(!with_year.matches(dt(2031, 1, 1, 0, 0, 0)));
    assert!(!with_year.matches(dt(2029, 1, 1, 0, 0, 0)));
}

#[test]
fn seven_field_year() {
    let mut c = cron("0 0 1 1 * 0 2030", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(c.get_next().unwrap(), dt(2030, 1, 1, 0, 0, 0));
    assert_eq!(c.get_next(), None);
    // The failed get_next left the cursor at 2030-01-01 00:00:00.
    assert_eq!(c.get_prev(), None);

    let mut past = cron("0 0 1 1 * 0 1970", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(past.get_prev().unwrap(), dt(1970, 1, 1, 0, 0, 0));
    assert_eq!(past.get_prev(), None);

    let leap = cron("0 0 29 2 * 0 2028,2032", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        leap.next_times(3),
        vec![dt(2028, 2, 29, 0, 0, 0), dt(2032, 2, 29, 0, 0, 0)]
    );

    // Years 2026, 2028, 2030: daily at midnight in those years only.
    let stepped = cron("0 0 * * * 0 2026-2030/2", dt(2027, 6, 1, 0, 0, 0));
    assert_eq!(
        stepped.next_times(3),
        vec![
            dt(2028, 1, 1, 0, 0, 0),
            dt(2028, 1, 2, 0, 0, 0),
            dt(2028, 1, 3, 0, 0, 0),
        ]
    );
    assert!(stepped.matches(dt(2030, 12, 31, 0, 0, 0)));
    assert!(!stepped.matches(dt(2029, 1, 1, 0, 0, 0)));
    assert!(!stepped.matches(dt(2027, 1, 1, 0, 0, 0)));
    assert!(stepped.matches(dt(2026, 1, 1, 0, 0, 0)));

    // A 7-field `*` year is restricted to 1970..=2099.
    let any_year = cron("0 0 * * * 0 *", dt(2026, 1, 1, 0, 0, 0));
    assert!(any_year.matches(dt(1970, 1, 1, 0, 0, 0)));
    assert!(any_year.matches(dt(2099, 12, 31, 0, 0, 0)));
    assert!(!any_year.matches(dt(1969, 12, 31, 0, 0, 0)));
    assert!(!any_year.matches(dt(2100, 1, 1, 0, 0, 0)));

    let mut end = cron("0 0 * * * 0 *", dt(2099, 12, 30, 12, 0, 0));
    assert_eq!(end.get_next().unwrap(), dt(2099, 12, 31, 0, 0, 0));
    assert_eq!(end.get_next(), None);

    let mut begin = cron("0 0 * * * 0 *", dt(1969, 12, 31, 12, 0, 0));
    assert_eq!(begin.get_next().unwrap(), dt(1970, 1, 1, 0, 0, 0));

    // Seven-field expression with a leap day in a listed non-leap year does
    // not produce that date, but the listed leap year still works.
    let listed = cron("0 0 29 2 * 0 2029,2032", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(listed.next_times(2), vec![dt(2032, 2, 29, 0, 0, 0)]);

    assert!(is_out_of_range("0 0 * * * 0 1969"));
    assert!(is_out_of_range("0 0 * * * 0 2100"));
}

#[test]
fn impossible_dates_return_none() {
    for expr in ["0 0 30 2 *", "0 0 31 2 *", "0 0 31 4 *"] {
        let mut c = cron(expr, dt(2026, 1, 1, 0, 0, 0));
        assert_eq!(c.get_next(), None, "{expr}");
        assert_eq!(c.next_times(5), Vec::<NaiveDateTime>::new(), "{expr}");
        assert_eq!(c.get_prev(), None, "{expr}");
        assert!(!c.matches(dt(2026, 3, 31, 0, 0, 0)), "{expr}");
        assert!(!c.matches(dt(2026, 4, 30, 0, 0, 0)), "{expr}");
    }

    // A valid expression that only matches in the past relative to a limited
    // year field returns None for next.
    let mut only_past = cron("0 0 1 1 * 0 1975", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(only_past.get_next(), None);
    // ... and prev still finds it within the 400-year horizon.
    assert_eq!(only_past.get_prev().unwrap(), dt(1975, 1, 1, 0, 0, 0));
}

#[test]
fn malformed_expressions_are_invalid() {
    assert!(is_invalid(""));
    assert!(is_invalid("   "));
    assert!(is_invalid("* * * *"));
    assert!(is_invalid("* * * * * * * *"));
    assert!(is_invalid("@reboot"));
    assert!(is_invalid("@unknown"));
    assert!(is_invalid("*/0 * * * *"));
    assert!(is_invalid("0-5/0 * * * *"));
    assert!(is_invalid("*/x * * * *"));
    assert!(is_invalid("1-2-3 * * * *"));
    assert!(is_invalid("1,,2 * * * *"));
    assert!(is_invalid("1, * * * *"));
    assert!(is_invalid("* * L-3 * *"));
    assert!(is_invalid("* * 1L * *"));
    assert!(is_invalid("* * * * L"));
    assert!(is_invalid("0 0 * * 5#3/2"));
    assert!(is_invalid("0 0 * * #3"));
    assert!(is_invalid("0 0 * * 5#"));
    assert!(is_invalid("0 0 * * 5#3#2"));
    assert!(is_invalid("? 0 * * *"));
    assert!(is_invalid("* * * ? *"));
    assert!(is_invalid("0 0 ?/2 * *"));
    assert!(is_invalid("abc * * * *"));
    assert!(is_invalid("0 0 * * FRIDAY"));
    assert!(is_invalid("0 0 1 JANUARY *"));
    assert!(is_invalid("0 0 * JAN-XYZ *"));
    assert!(is_invalid("0 0 * * * 0 20x0"));
    assert!(is_invalid("0 0 * * * -5"));
    assert!(is_invalid("* * -1 * *"));

    // is_valid agrees with new().
    for expr in [
        "* * * * *",
        "*/5 * * * *",
        "0 0 1 1 *",
        "@weekly",
        "0 0 L * *",
        "0 0 * * 5#3",
        "0 0 * * 5L",
        "0 0 * * ?",
        "0 0 ? * MON",
        "0 0 * * * 30",
        "0 0 * * * 0 2030",
        "0 0 * 1-12/3 *",
        "  0   12\t* * *  ",
    ] {
        assert!(Croniter::is_valid(expr), "{expr}");
    }
    for expr in [
        "",
        "@reboot",
        "* * * *",
        "* * * * * * * *",
        "60 * * * *",
        "0 0 * * 8",
        "*/0 * * * *",
        "0 0 * * 5#6",
    ] {
        assert!(!Croniter::is_valid(expr), "{expr}");
    }
}

#[test]
fn out_of_range_values() {
    assert!(is_out_of_range("60 * * * *"));
    assert!(is_out_of_range("* 24 * * *"));
    assert!(is_out_of_range("* * 0 * *"));
    assert!(is_out_of_range("* * 32 * *"));
    assert!(is_out_of_range("* * * 0 *"));
    assert!(is_out_of_range("* * * 13 *"));
    assert!(is_out_of_range("* * * * 8"));
    assert!(is_out_of_range("* * * * * 60"));
    assert!(is_out_of_range("0 0 * * 5#6"));
    assert!(is_out_of_range("0 0 * * 5#0"));
    assert!(is_out_of_range("0 0 * * 8L"));
    assert!(is_out_of_range("0 0 * * 8#1"));
    assert!(is_out_of_range("0 0 * * * 0 1969"));
    assert!(is_out_of_range("0 0 * * * 0 2100"));

    // Field order: the 6th field is seconds and the 3rd field is day-of-month.
    assert!(is_out_of_range("0 0 * * * 2030"));
    assert!(is_out_of_range("0 0 0 * * *"));
    assert!(is_out_of_range("* * * * * 0 2030-2100"));
}

#[test]
fn datetime_display_matches_readme() {
    assert_eq!(dt(2026, 1, 31, 0, 0, 0).to_string(), "2026-01-31 00:00:00");
    assert_eq!(dt(2026, 1, 2, 9, 0, 0).to_string(), "2026-01-02 09:00:00");
}

#[test]
fn error_display_and_traits() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<CroniterError>();

    let invalid = CroniterError::InvalidExpression("bad field".to_owned());
    assert_eq!(invalid.to_string(), "invalid cron expression: bad field");
    let range = CroniterError::OutOfRange("minute value 60".to_owned());
    assert_eq!(
        range.to_string(),
        "cron value out of range: minute value 60"
    );
    assert_ne!(invalid, range);
    let cloned = invalid.clone();
    assert_eq!(cloned, invalid);
}

#[test]
fn sparse_calendar_and_year_fast_paths() {
    let mut leap = cron("0 0 29 2 *", dt(2025, 3, 1, 0, 0, 0));
    assert_eq!(leap.get_next(), Some(dt(2028, 2, 29, 0, 0, 0)));
    let mut leap_prev = cron("0 0 29 2 *", dt(2027, 1, 1, 0, 0, 0));
    assert_eq!(leap_prev.get_prev(), Some(dt(2024, 2, 29, 0, 0, 0)));
    assert!(leap.matches(dt(2028, 2, 29, 0, 0, 0)));
    assert!(!leap.matches(dt(2025, 2, 28, 0, 0, 0)));

    let mut months = cron("0 0 1 3,11 *", dt(2026, 12, 15, 0, 0, 0));
    assert_eq!(months.get_next(), Some(dt(2027, 3, 1, 0, 0, 0)));
    let mut months_prev = cron("0 0 1 3,11 *", dt(2027, 2, 15, 0, 0, 0));
    assert_eq!(months_prev.get_prev(), Some(dt(2026, 11, 1, 0, 0, 0)));

    let mut year = cron("0 0 1 1 * 0 2030", dt(2026, 6, 1, 0, 0, 0));
    assert_eq!(year.get_next(), Some(dt(2030, 1, 1, 0, 0, 0)));
    let mut year_prev = cron("0 0 1 1 * 0 2030", dt(2031, 1, 1, 0, 0, 0));
    assert_eq!(year_prev.get_prev(), Some(dt(2030, 1, 1, 0, 0, 0)));
    assert!(year.matches(dt(2030, 1, 1, 0, 0, 0)));
    assert!(!year.matches(dt(2029, 1, 1, 0, 0, 0)));
}

#[test]
fn sparse_rules_and_subseconds_match_old_contract() {
    let mut max_next = cron("59 23 31 12 * 59", dt(2026, 12, 31, 23, 59, 58));
    assert_eq!(max_next.get_next(), Some(dt(2026, 12, 31, 23, 59, 59)));
    assert_eq!(max_next.get_next(), Some(dt(2027, 12, 31, 23, 59, 59)));
    let mut max_prev = cron("59 23 31 12 * 59", dt(2027, 1, 1, 0, 0, 0));
    assert_eq!(max_prev.get_prev(), Some(dt(2026, 12, 31, 23, 59, 59)));

    let mut or_rule = cron("0 0 13 11 1", dt(2026, 11, 1, 0, 0, 0));
    assert_eq!(or_rule.get_next(), Some(dt(2026, 11, 2, 0, 0, 0)));
    assert_eq!(or_rule.get_next(), Some(dt(2026, 11, 9, 0, 0, 0)));
    assert_eq!(or_rule.get_next(), Some(dt(2026, 11, 13, 0, 0, 0)));
    assert_eq!(or_rule.get_next(), Some(dt(2026, 11, 16, 0, 0, 0)));
    assert!(or_rule.matches(dt(2026, 11, 13, 0, 0, 0)));
    assert!(!or_rule.matches(dt(2026, 11, 17, 0, 0, 0)));

    let mut impossible = cron("0 0 31 2 *", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(impossible.get_next(), None);
    assert_eq!(impossible.get_prev(), None);
    assert!(!impossible.matches(dt(2026, 1, 1, 0, 0, 0)));

    let with_ns = dt(2026, 1, 1, 0, 0, 0)
        .with_nanosecond(500_000_000)
        .unwrap();
    let mut next = cron("0 0 1 1 * 0", with_ns);
    assert!(!next.matches(with_ns));
    assert_eq!(next.get_next(), Some(dt(2027, 1, 1, 0, 0, 0)));
    let mut prev = cron("0 0 1 1 * 0", with_ns);
    assert_eq!(prev.get_prev(), Some(dt(2026, 1, 1, 0, 0, 0)));
    let mut prev_exact = cron("0 0 1 1 * 0", dt(2026, 1, 1, 0, 0, 0));
    assert_eq!(prev_exact.get_prev(), Some(dt(2025, 1, 1, 0, 0, 0)));
}

#[test]
fn century_leap_years_follow_gregorian_rules() {
    let mut next = cron("0 0 29 2 *", dt(1897, 1, 1, 0, 0, 0));
    assert_eq!(next.get_next(), Some(dt(1904, 2, 29, 0, 0, 0)));
    let mut prev = cron("0 0 29 2 *", dt(1901, 1, 1, 0, 0, 0));
    assert_eq!(prev.get_prev(), Some(dt(1896, 2, 29, 0, 0, 0)));

    let mut next_2100 = cron("0 0 29 2 *", dt(2097, 1, 1, 0, 0, 0));
    assert_eq!(next_2100.get_next(), Some(dt(2104, 2, 29, 0, 0, 0)));
    let mut prev_2000 = cron("0 0 29 2 *", dt(2001, 1, 1, 0, 0, 0));
    assert_eq!(prev_2000.get_prev(), Some(dt(2000, 2, 29, 0, 0, 0)));
    assert!(next_2100.matches(dt(2104, 2, 29, 0, 0, 0)));
    assert!(!next_2100.matches(dt(2100, 2, 28, 0, 0, 0)));

    let c = cron("0 0 * * *", dt(2026, 1, 1, 0, 0, 0));
    assert!(c.next_times(0).is_empty());
}
