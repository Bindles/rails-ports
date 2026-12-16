use chrono::{NaiveDate, NaiveDateTime, Weekday};
use working_hours::{Config, WorkingHours, WorkingHoursError};

fn dt(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_hms_opt(hour, minute, second)
        .unwrap()
}

fn default_wh() -> WorkingHours {
    WorkingHours::default()
}

// 2026-12-14 is a Monday; 2026-12-15 Tuesday; 18 Friday; 19 Saturday; 20 Sunday; 21 Monday.

#[test]
fn default_week_boundaries() {
    let wh = default_wh();
    // Monday
    assert!(!wh.is_working_time(dt(2026, 12, 14, 8, 59, 59)));
    assert!(wh.is_working_time(dt(2026, 12, 14, 9, 0, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 14, 12, 0, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 14, 16, 59, 59)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 17, 0, 0)));
    // Tuesday-Friday work days
    assert!(wh.is_working_time(dt(2026, 12, 15, 10, 0, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 18, 10, 0, 0)));
    // Weekend
    assert!(!wh.is_working_time(dt(2026, 12, 19, 10, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 20, 10, 0, 0)));
    // Saturday and Sunday boundaries
    assert!(!wh.is_working_time(dt(2026, 12, 19, 9, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 20, 16, 0, 0)));
}

#[test]
fn custom_workday_and_removed_day() {
    let mut config = Config::default();
    for day in [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
    ] {
        config = config.remove_workday(day);
    }
    let config = config
        .workday(Weekday::Sun, &[("10:00", "14:00")])
        .unwrap()
        .workday(Weekday::Thu, &[("10:00", "14:00")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(!wh.is_working_time(dt(2026, 12, 18, 11, 0, 0))); // Friday removed
    assert!(!wh.is_working_time(dt(2026, 12, 14, 11, 0, 0))); // Monday removed
    assert!(wh.is_working_time(dt(2026, 12, 17, 11, 0, 0))); // Thursday 10-14
    assert!(wh.is_working_time(dt(2026, 12, 20, 10, 0, 0))); // Sunday start
    assert!(!wh.is_working_time(dt(2026, 12, 20, 14, 0, 0))); // Sunday end exclusive
                                                              // 1-digit hour and HH:MM:SS forms are accepted.
    let config = Config::default()
        .workday(Weekday::Mon, &[("9:00", "12:00:30")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(wh.is_working_time(dt(2026, 12, 14, 12, 0, 29)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 0, 30)));
    // Passing no ranges clears the day.
    let config = Config::default().workday(Weekday::Mon, &[]).unwrap();
    assert!(!WorkingHours::new(config).is_working_time(dt(2026, 12, 14, 10, 0, 0)));
}

#[test]
fn multiple_ranges_adjacent_ranges_and_sorting() {
    // Input out of order is sorted before validation.
    let config = Config::default()
        .workday(Weekday::Mon, &[("13:00", "17:00"), ("09:00", "12:00")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(wh.is_working_time(dt(2026, 12, 14, 9, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 30, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 14, 13, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 17, 0, 0)));
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 14, 17, 0, 0)),
        7 * 3600
    );

    // Adjacent ranges do not overlap.
    let config = Config::default()
        .workday(Weekday::Mon, &[("09:00", "12:00"), ("12:00", "17:00")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(wh.is_working_time(dt(2026, 12, 14, 12, 0, 0)));
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 14, 17, 0, 0)),
        28_800
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 11, 30, 0), 3600),
        Some(dt(2026, 12, 14, 12, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 12, 30, 0), 3600),
        Some(dt(2026, 12, 14, 11, 30, 0))
    );
}

#[test]
fn validation_errors() {
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("25:00", "26:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("09:60", "10:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("09:00:60", "10:00:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("abc", "10:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("", "10:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("9", "10:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("09:00:00:00", "10:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    // 24:00 is accepted only as an end time.
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("24:00", "24:00")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("24:01", "24:02")]),
        Err(WorkingHoursError::InvalidTime(_))
    ));
    // Invalid ranges.
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("17:00", "09:00")]),
        Err(WorkingHoursError::InvalidRange(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("09:00", "09:00")]),
        Err(WorkingHoursError::InvalidRange(_))
    ));
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("12:00", "11:59:59")]),
        Err(WorkingHoursError::InvalidRange(_))
    ));
    // Overlaps.
    assert!(matches!(
        Config::default().workday(Weekday::Mon, &[("09:00", "12:00"), ("11:30", "13:00")]),
        Err(WorkingHoursError::OverlappingRanges(_))
    ));
    assert!(matches!(
        Config::default().workday(
            Weekday::Mon,
            &[("09:00", "12:00"), ("13:00", "15:00"), ("14:59", "16:00")]
        ),
        Err(WorkingHoursError::OverlappingRanges(_))
    ));
    // A failed workday call does not mutate the original config (consumes self).
    let base = Config::default();
    let clone = base.clone();
    let _ = base.workday(Weekday::Mon, &[("bad", "10:00")]);
    assert_eq!(Config::new(), Config::default());
    assert_eq!(clone, Config::default());
}

#[test]
fn annual_holiday_validation_and_effect() {
    assert!(matches!(
        Config::default().annual_holiday(13, 1),
        Err(WorkingHoursError::InvalidHoliday(_))
    ));
    assert!(matches!(
        Config::default().annual_holiday(0, 1),
        Err(WorkingHoursError::InvalidHoliday(_))
    ));
    assert!(matches!(
        Config::default().annual_holiday(2, 30),
        Err(WorkingHoursError::InvalidHoliday(_))
    ));
    assert!(matches!(
        Config::default().annual_holiday(4, 31),
        Err(WorkingHoursError::InvalidHoliday(_))
    ));
    assert!(Config::default().annual_holiday(2, 29).is_ok());

    let config = Config::default()
        .annual_holiday(6, 15)
        .unwrap()
        .annual_holiday(2, 29)
        .unwrap();
    let wh = WorkingHours::new(config);
    // 2026-06-15 is a Monday; 2027-06-15 is a Tuesday.
    assert!(!wh.is_working_time(dt(2026, 6, 15, 10, 0, 0)));
    assert!(!wh.is_working_time(dt(2027, 6, 15, 10, 0, 0)));
    assert_eq!(
        wh.next_working_time(dt(2026, 6, 15, 10, 0, 0)),
        Some(dt(2026, 6, 16, 9, 0, 0))
    );
    assert!(wh.is_working_time(dt(2027, 6, 16, 10, 0, 0)));
    // 2028-02-29 is a Tuesday in a leap year.
    assert!(!wh.is_working_time(dt(2028, 2, 29, 10, 0, 0)));
    assert_eq!(
        wh.next_working_time(dt(2028, 2, 29, 10, 0, 0)),
        Some(dt(2028, 3, 1, 9, 0, 0))
    );
    // Non-leap years have no Feb 29, so nothing is removed on Feb 28 / Mar 1.
    assert!(wh.is_working_time(dt(2027, 3, 1, 10, 0, 0)));
}

#[test]
fn exact_holiday_removes_day() {
    let config = Config::default().holiday(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
    let wh = WorkingHours::new(config);
    assert!(!wh.is_working_time(dt(2026, 12, 15, 10, 0, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 16, 10, 0, 0)));
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 15, 8, 0, 0)),
        Some(dt(2026, 12, 16, 9, 0, 0))
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 16, 9, 0, 0)),
        28_800
    );
    // A holiday on a Saturday changes nothing.
    let config = Config::default().holiday(NaiveDate::from_ymd_opt(2026, 12, 19).unwrap());
    let wh = WorkingHours::new(config);
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 19, 10, 0, 0)),
        Some(dt(2026, 12, 21, 9, 0, 0))
    );
}

#[test]
fn next_working_time_cases() {
    let wh = default_wh();
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 8, 0, 0)),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 10, 0, 0)),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 12, 0, 0)),
        Some(dt(2026, 12, 14, 12, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 16, 59, 59)),
        Some(dt(2026, 12, 14, 16, 59, 59))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 17, 0, 0)),
        Some(dt(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 18, 18, 0, 0)),
        Some(dt(2026, 12, 21, 9, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 19, 10, 0, 0)),
        Some(dt(2026, 12, 21, 9, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 20, 23, 59, 59)),
        Some(dt(2026, 12, 21, 9, 0, 0))
    );
}

#[test]
fn lunch_break_schedule() {
    let config = Config::default()
        .workday(Weekday::Mon, &[("09:00", "12:00"), ("13:00", "17:00")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 0, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 30, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 12, 59, 59)));
    assert!(wh.is_working_time(dt(2026, 12, 14, 13, 0, 0)));
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 14, 12, 30, 0)),
        Some(dt(2026, 12, 14, 13, 0, 0))
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 14, 17, 0, 0)),
        7 * 3600
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 11, 30, 0), dt(2026, 12, 14, 13, 30, 0)),
        3600
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 12, 0, 0), dt(2026, 12, 14, 13, 0, 0)),
        0
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 11, 30, 0), 3600),
        Some(dt(2026, 12, 14, 13, 30, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 12, 30, 0), 1800),
        Some(dt(2026, 12, 14, 13, 30, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 11, 30, 0), 1800),
        Some(dt(2026, 12, 14, 12, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 11, 30, 0), 1801),
        Some(dt(2026, 12, 14, 13, 0, 1))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 13, 30, 0), 3600),
        Some(dt(2026, 12, 14, 11, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 12, 30, 0), 1800),
        Some(dt(2026, 12, 14, 11, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 13, 0, 0), 1800),
        Some(dt(2026, 12, 14, 11, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 13, 0, 0), 7200),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
}

#[test]
fn working_seconds_basic_and_reversed() {
    let wh = default_wh();
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 14, 17, 0, 0)),
        28_800
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 8, 0, 0), dt(2026, 12, 14, 18, 0, 0)),
        28_800
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 10, 0, 0), dt(2026, 12, 14, 11, 30, 0)),
        5400
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 17, 0, 0), dt(2026, 12, 14, 9, 0, 0)),
        0
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 10, 0, 0), dt(2026, 12, 14, 10, 0, 0)),
        0
    );
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 19, 0, 0, 0), dt(2026, 12, 20, 23, 59, 59)),
        0
    );
}

#[test]
fn working_seconds_across_days_weekends_holidays() {
    let wh = default_wh();
    // Friday 16:30 -> Monday 09:30 = 30m + 30m.
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 18, 16, 30, 0), dt(2026, 12, 21, 9, 30, 0)),
        3600
    );
    // Monday 09:00 -> next Monday 09:00 = five full days.
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 21, 9, 0, 0)),
        5 * 28_800
    );
    // With Tuesday as a holiday: Monday 09:00 -> Wednesday 09:00 = one day.
    let config = Config::default().holiday(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
    let wh = WorkingHours::new(config);
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 16, 9, 0, 0)),
        28_800
    );
    // Wednesday 10:00 -> Thursday 10:00 = 7h today + 1h tomorrow.
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 16, 10, 0, 0), dt(2026, 12, 17, 10, 0, 0)),
        28_800
    );
}

#[test]
fn working_minutes_and_hours() {
    let wh = default_wh();
    let start = dt(2026, 12, 14, 10, 0, 0);
    let end = dt(2026, 12, 14, 11, 30, 0);
    assert_eq!(wh.working_seconds_between(start, end), 5400);
    assert_eq!(wh.working_minutes_between(start, end), 90);
    assert_eq!(wh.working_hours_between(start, end), 1.5);
    let start = dt(2026, 12, 14, 10, 0, 0);
    let end = dt(2026, 12, 14, 10, 0, 59);
    assert_eq!(wh.working_minutes_between(start, end), 0);
    assert_eq!(
        wh.working_hours_between(dt(2026, 12, 14, 9, 0, 0), dt(2026, 12, 14, 17, 0, 0)),
        8.0
    );
    assert_eq!(
        wh.working_minutes_between(dt(2026, 12, 14, 17, 0, 0), dt(2026, 12, 14, 9, 0, 0)),
        0
    );
}

#[test]
fn add_basic_and_zero_normalization() {
    let wh = default_wh();
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 3600),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 10, 15, 30), 61),
        Some(dt(2026, 12, 14, 10, 16, 31))
    );
    // Zero seconds normalizes to the next working instant.
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 8, 0, 0), 0),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 10, 0, 0), 0),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 19, 10, 0, 0), 0),
        Some(dt(2026, 12, 21, 9, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 17, 0, 0), 0),
        Some(dt(2026, 12, 15, 9, 0, 0))
    );
}

#[test]
fn add_crossing_days_weekends_and_holidays() {
    let wh = default_wh();
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 16, 30, 0), 3600),
        Some(dt(2026, 12, 15, 9, 30, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 16, 30, 0), 3600),
        Some(dt(2026, 12, 21, 9, 30, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 19, 10, 0, 0), 1800),
        Some(dt(2026, 12, 21, 9, 30, 0))
    );
    // Crossing Monday into a holiday Tuesday.
    let config = Config::default().holiday(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
    let wh = WorkingHours::new(config);
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 16, 30, 0), 3600),
        Some(dt(2026, 12, 16, 9, 30, 0))
    );
    // Large multi-day span: 8h + 1 minute.
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 28_800 + 60),
        Some(dt(2026, 12, 16, 9, 1, 0))
    );
}

#[test]
fn add_exact_boundary_and_chaining() {
    let wh = default_wh();
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 14, 17, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 8 * 3600 + 1),
        Some(dt(2026, 12, 15, 9, 0, 1))
    );
    // Chained: once at 17:00, adding 1h normalizes through the night first.
    let at_end = wh
        .add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 8 * 3600)
        .unwrap();
    assert_eq!(at_end, dt(2026, 12, 14, 17, 0, 0));
    assert_eq!(
        wh.add_working_seconds(at_end, 3600),
        Some(dt(2026, 12, 15, 10, 0, 0))
    );
    // 16h straight: exactly two full days -> Wednesday 17:00.
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 16 * 3600),
        Some(dt(2026, 12, 15, 17, 0, 0))
    );
    // Friday exact end -> Monday.
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 9, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 18, 17, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 16, 0, 0), 2 * 3600),
        Some(dt(2026, 12, 21, 10, 0, 0))
    );
}

#[test]
fn add_negative_delegates_to_subtract() {
    let wh = default_wh();
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 10, 0, 0), -3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), -60),
        Some(dt(2026, 12, 11, 16, 59, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 14, 10, 0, 0), -0),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
}

#[test]
fn subtract_basic_and_boundaries() {
    let wh = default_wh();
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 10, 0, 0), 3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 9, 30, 0), 3600),
        Some(dt(2026, 12, 11, 16, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 9, 0, 0), 60),
        Some(dt(2026, 12, 11, 16, 59, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 15, 10, 0, 0), 9 * 3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    // Exact range start and exact previous end.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 15, 17, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 15, 9, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
}

#[test]
fn subtract_normalization_and_zero() {
    let wh = default_wh();
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 10, 0, 0), 0),
        Some(dt(2026, 12, 14, 10, 0, 0))
    );
    // After hours -> end of that day's range.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 18, 0, 0), 0),
        Some(dt(2026, 12, 14, 17, 0, 0))
    );
    // Before hours -> end of the previous working day.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 8, 0, 0), 0),
        Some(dt(2026, 12, 11, 17, 0, 0))
    );
    // Weekends -> Friday 17:00.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 19, 10, 0, 0), 0),
        Some(dt(2026, 12, 18, 17, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 20, 10, 0, 0), 0),
        Some(dt(2026, 12, 18, 17, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 18, 17, 0, 0), 3600),
        Some(dt(2026, 12, 18, 16, 0, 0))
    );
    // At 17:00, subtracting 8h lands on 09:00 the same day.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 17, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
}

#[test]
fn subtract_across_weekends_and_holidays() {
    let wh = default_wh();
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 21, 9, 30, 0), 3600),
        Some(dt(2026, 12, 18, 16, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 21, 9, 0, 0), 8 * 3600),
        Some(dt(2026, 12, 18, 9, 0, 0))
    );
    let config = Config::default().holiday(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
    let wh = WorkingHours::new(config);
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 16, 9, 30, 0), 3600),
        Some(dt(2026, 12, 14, 16, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 16, 10, 0, 0), 9 * 3600),
        Some(dt(2026, 12, 14, 9, 0, 0))
    );
    // After a holiday, normalization skips the holiday too.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 16, 8, 0, 0), 0),
        Some(dt(2026, 12, 14, 17, 0, 0))
    );
}

#[test]
fn subtract_negative_delegates_to_add() {
    let wh = default_wh();
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 10, 0, 0), -3600),
        Some(dt(2026, 12, 14, 11, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 14, 16, 30, 0), -3600),
        Some(dt(2026, 12, 15, 9, 30, 0))
    );
}

#[test]
fn no_working_time_returns_zero_or_none() {
    let mut config = Config::default();
    for day in [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
    ] {
        config = config.remove_workday(day);
    }
    let wh = WorkingHours::new(config);
    let at = dt(2026, 12, 14, 10, 0, 0);
    assert!(!wh.is_working_time(at));
    assert_eq!(wh.next_working_time(at), None);
    assert_eq!(wh.working_seconds_between(at, dt(2026, 12, 21, 9, 0, 0)), 0);
    assert_eq!(wh.working_minutes_between(at, dt(2026, 12, 21, 9, 0, 0)), 0);
    assert_eq!(wh.working_hours_between(at, dt(2026, 12, 21, 9, 0, 0)), 0.0);
    assert_eq!(wh.add_working_seconds(at, 60), None);
    assert_eq!(wh.add_working_seconds(at, 0), None);
    assert_eq!(wh.subtract_working_seconds(at, 60), None);
    assert_eq!(wh.subtract_working_seconds(at, 0), None);
    // Huge spans fail fast instead of scanning forever.
    let wh = default_wh();
    assert_eq!(wh.add_working_seconds(at, i64::MAX), None);
    assert_eq!(wh.subtract_working_seconds(at, i64::MAX), None);
    assert_eq!(wh.subtract_working_seconds(at, i64::MIN), None);
    assert_eq!(wh.add_working_seconds(at, i64::MIN), None);
}

#[test]
fn midnight_end_ranges() {
    let config = Config::default()
        .remove_workday(Weekday::Mon)
        .remove_workday(Weekday::Tue)
        .remove_workday(Weekday::Wed)
        .remove_workday(Weekday::Thu)
        .workday(Weekday::Fri, &[("20:00", "24:00")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(wh.is_working_time(dt(2026, 12, 18, 20, 0, 0)));
    assert!(wh.is_working_time(dt(2026, 12, 18, 23, 59, 59)));
    assert!(!wh.is_working_time(dt(2026, 12, 19, 0, 0, 0)));
    assert_eq!(
        wh.working_seconds_between(dt(2026, 12, 18, 20, 0, 0), dt(2026, 12, 19, 0, 0, 0)),
        14_400
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 23, 30, 0), 1800),
        Some(dt(2026, 12, 19, 0, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 23, 50, 0), 600),
        Some(dt(2026, 12, 19, 0, 0, 0))
    );
    // Past midnight the schedule waits for the next Friday (2026-12-25).
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 23, 50, 0), 601),
        Some(dt(2026, 12, 25, 20, 0, 1))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 23, 0, 0), 3600),
        Some(dt(2026, 12, 19, 0, 0, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 19, 1, 0, 0), 1800),
        Some(dt(2026, 12, 18, 23, 30, 0))
    );
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 19, 0, 0, 0), 14_400),
        Some(dt(2026, 12, 18, 20, 0, 0))
    );
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 18, 23, 0, 0)),
        Some(dt(2026, 12, 18, 23, 0, 0))
    );
    // The next working day is the following Friday (2026-12-25).
    assert_eq!(
        wh.next_working_time(dt(2026, 12, 19, 0, 0, 0)),
        Some(dt(2026, 12, 25, 20, 0, 0))
    );
    assert_eq!(
        wh.add_working_seconds(dt(2026, 12, 18, 20, 0, 0), 14_400 + 1),
        Some(dt(2026, 12, 25, 20, 0, 1))
    );
    // One second before the start of a Friday range is the previous Friday's end.
    assert_eq!(
        wh.subtract_working_seconds(dt(2026, 12, 18, 20, 0, 0), 1),
        Some(dt(2026, 12, 11, 23, 59, 59))
    );
}

#[test]
fn error_display_messages_include_the_bad_value() {
    let time = Config::default()
        .workday(Weekday::Mon, &[("25:00", "26:00")])
        .unwrap_err();
    assert!(matches!(time, WorkingHoursError::InvalidTime(_)));
    assert!(time.to_string().contains("25:00"));
    let range = Config::default()
        .workday(Weekday::Mon, &[("17:00", "09:00")])
        .unwrap_err();
    assert!(range.to_string().contains("invalid range"));
    let holiday = Config::default().annual_holiday(2, 30).unwrap_err();
    assert!(holiday.to_string().contains("02-30"));
}

#[test]
fn whitespace_in_times_is_trimmed_and_chrono_edges_do_not_panic() {
    let config = Config::default()
        .workday(Weekday::Mon, &[(" 9:00 ", " 10:00 ")])
        .unwrap();
    let wh = WorkingHours::new(config);
    assert!(wh.is_working_time(dt(2026, 12, 14, 9, 30, 0)));
    assert!(!wh.is_working_time(dt(2026, 12, 14, 10, 0, 0)));

    let min = NaiveDateTime::MIN;
    let max = NaiveDateTime::MAX;
    assert!(!wh.is_working_time(max));
    assert_eq!(wh.next_working_time(max), None);
    assert_eq!(wh.subtract_working_seconds(min, 0), None);
    assert!(wh.add_working_seconds(min, 0).is_some());
    assert_eq!(wh.working_seconds_between(max, min), 0);
}

#[test]
fn config_accessor_clone_and_default_impl() {
    let config = Config::new();
    assert_eq!(config, Config::default());
    let wh = WorkingHours::new(config.clone());
    assert_eq!(wh.config(), &config);
    let cloned = wh.clone();
    assert!(cloned.is_working_time(dt(2026, 12, 14, 10, 0, 0)));
    let debug = format!("{cloned:?}");
    assert!(debug.contains("WorkingHours"));
    let from_default = WorkingHours::default();
    assert_eq!(
        from_default.add_working_seconds(dt(2026, 12, 14, 9, 0, 0), 1800),
        Some(dt(2026, 12, 14, 9, 30, 0))
    );
}
