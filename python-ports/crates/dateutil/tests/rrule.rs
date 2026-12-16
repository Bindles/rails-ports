use chrono::{NaiveDate, NaiveDateTime, Weekday};
use dateutil::{Frequency, RRule, RRuleError};

fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, mi, s)
        .unwrap()
}

fn rule(line: &str, start: NaiveDateTime) -> RRule {
    RRule::parse(line, start).unwrap_or_else(|e| panic!("parse({line:?}) failed: {e}"))
}

fn dates(values: &[NaiveDateTime]) -> Vec<String> {
    values
        .iter()
        .map(|v| v.format("%Y-%m-%d").to_string())
        .collect()
}

fn stamps(values: &[NaiveDateTime]) -> Vec<String> {
    values
        .iter()
        .map(|v| v.format("%Y-%m-%d %H:%M:%S").to_string())
        .collect()
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

#[test]
fn daily_basic_and_interval() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    let r = rule("FREQ=DAILY;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 09:00:00",
            "2024-01-02 09:00:00",
            "2024-01-03 09:00:00"
        ]
    );
    let r = rule("FREQ=DAILY;INTERVAL=2;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-01-03", "2024-01-05", "2024-01-07"]
    );
    // The limit argument also bounds the result.
    let r = rule("FREQ=DAILY", start);
    assert_eq!(r.occurrences(0), Vec::new());
    assert_eq!(r.occurrences(2).len(), 2);
    // The dtstart time is the default time of every occurrence.
    let r = RRule::new(dt(2024, 1, 1, 6, 7, 8))
        .frequency(Frequency::Daily)
        .count(2);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 06:07:08", "2024-01-02 06:07:08"]
    );
}

#[test]
fn weekly_defaults_to_dtstart_weekday() {
    // 2024-01-01 is a Monday.
    let start = dt(2024, 1, 1, 9, 0, 0);
    let r = rule("FREQ=WEEKLY;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(5)),
        ["2024-01-01", "2024-01-08", "2024-01-15"]
    );
    // Weekly with an interval.
    let r = rule("FREQ=WEEKLY;INTERVAL=2;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(5)),
        ["2024-01-01", "2024-01-15", "2024-01-29"]
    );
}

#[test]
fn weekly_byday_expansion() {
    let start = dt(2024, 1, 1, 9, 0, 0); // Monday
    let r = rule("FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=6", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        [
            "2024-01-01",
            "2024-01-03",
            "2024-01-05",
            "2024-01-08",
            "2024-01-10",
            "2024-01-12"
        ]
    );
    // The first candidate of period 0 (Jan 1) is dtstart itself.
    let r = rule("FREQ=WEEKLY;BYDAY=TU,TH;INTERVAL=2;COUNT=5", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        [
            "2024-01-02",
            "2024-01-04",
            "2024-01-16",
            "2024-01-18",
            "2024-01-30"
        ]
    );
    // Builder form produces the same order.
    let r = RRule::new(start)
        .frequency(Frequency::Weekly)
        .byweekday(Weekday::Mon)
        .byweekday(Weekday::Wed)
        .byweekday(Weekday::Fri)
        .count(6);
    assert_eq!(r.occurrences(10).len(), 6);
    assert_eq!(
        dates(&r.occurrences(3)),
        ["2024-01-01", "2024-01-03", "2024-01-05"]
    );
}

#[test]
fn monthly_31st_skips_short_months() {
    let start = dt(2024, 1, 31, 9, 0, 0);
    // Default day comes from dtstart; months without a 31st are skipped.
    let r = RRule::new(start).frequency(Frequency::Monthly);
    assert_eq!(
        dates(&r.occurrences(8)),
        [
            "2024-01-31",
            "2024-03-31",
            "2024-05-31",
            "2024-07-31",
            "2024-08-31",
            "2024-10-31",
            "2024-12-31",
            "2025-01-31"
        ]
    );
    // Explicit BYMONTHDAY=31 behaves the same.
    let r = rule("FREQ=MONTHLY;BYMONTHDAY=31;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-31", "2024-03-31", "2024-05-31", "2024-07-31"]
    );
    // Every occurrence keeps the dtstart time.
    assert_eq!(r.occurrences(1)[0], dt(2024, 1, 31, 9, 0, 0));
}

#[test]
fn monthly_last_day_and_interval() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    let r = rule("FREQ=MONTHLY;BYMONTHDAY=-1;COUNT=6", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        [
            "2024-01-31",
            "2024-02-29",
            "2024-03-31",
            "2024-04-30",
            "2024-05-31",
            "2024-06-30"
        ]
    );
    let r = RRule::new(start)
        .frequency(Frequency::Monthly)
        .bymonthday(-1)
        .count(3);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-31", "2024-02-29", "2024-03-31"]
    );
    // Interval 2 months, default day 15.
    let start = dt(2024, 1, 15, 9, 0, 0);
    let r = rule("FREQ=MONTHLY;INTERVAL=2;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-15", "2024-03-15", "2024-05-15"]
    );
    // A month filter applies to monthly rules.
    let r = rule("FREQ=MONTHLY;BYMONTH=2;COUNT=2", dt(2024, 1, 10, 0, 0, 0));
    assert_eq!(dates(&r.occurrences(10)), ["2024-02-10", "2025-02-10"]);
}

#[test]
fn monthly_ordinal_byday() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    // Second Tuesday of each month.
    let r = RRule::new(start)
        .frequency(Frequency::Monthly)
        .byweekday_ord(2, Weekday::Tue);
    assert_eq!(
        dates(&r.occurrences(4)),
        ["2024-01-09", "2024-02-13", "2024-03-12", "2024-04-09"]
    );
    // Last Friday of each month.
    let r = RRule::new(start)
        .frequency(Frequency::Monthly)
        .byweekday_ord(-1, Weekday::Fri);
    assert_eq!(
        dates(&r.occurrences(5)),
        [
            "2024-01-26",
            "2024-02-23",
            "2024-03-29",
            "2024-04-26",
            "2024-05-31"
        ]
    );
    // Parse form with signed ordinals.
    let r = rule("FREQ=MONTHLY;BYDAY=+2TU,-1FR;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-09", "2024-01-26", "2024-02-13", "2024-02-23"]
    );
    // Plain weekdays only.
    let r = rule("FREQ=MONTHLY;BYDAY=MO;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-01-08", "2024-01-15", "2024-01-22"]
    );
    // Friday the 13th: BYMONTHDAY and BYDAY intersect.
    let r = rule("FREQ=MONTHLY;BYMONTHDAY=13;BYDAY=FR;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-09-13", "2024-12-13", "2025-06-13"]
    );
    // An ordinal of 0 in the builder is treated as a plain weekday.
    let r = RRule::new(start)
        .frequency(Frequency::Monthly)
        .byweekday_ord(0, Weekday::Mon);
    assert_eq!(dates(&r.occurrences(2)), ["2024-01-01", "2024-01-08"]);
}

#[test]
fn monthly_bysetpos() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    // First and last Monday of each month.
    let r = rule("FREQ=MONTHLY;BYDAY=MO;BYSETPOS=1,-1;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-01-29", "2024-02-05", "2024-02-26"]
    );
    // Last weekday (Monday to Friday) of each month.
    let r = rule(
        "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1;COUNT=4",
        start,
    );
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-31", "2024-02-29", "2024-03-29", "2024-04-30"]
    );
    // BYSETPOS runs before candidates before dtstart are dropped: the second
    // Monday of January (Jan 8) is selected, then dropped, so the next result
    // is the second Monday of February.
    let start = dt(2024, 1, 10, 0, 0, 0);
    let r = rule("FREQ=MONTHLY;BYDAY=MO;BYSETPOS=2", start);
    assert_eq!(dates(&r.occurrences(2)), ["2024-02-12", "2024-03-11"]);
    // A selected candidate equal to dtstart is kept.
    let start = dt(2024, 1, 29, 0, 0, 0);
    let r = rule("FREQ=MONTHLY;BYDAY=MO;BYSETPOS=-1", start);
    assert_eq!(dates(&r.occurrences(2)), ["2024-01-29", "2024-02-26"]);
    // Out-of-range positions are skipped without error.
    let r = rule("FREQ=MONTHLY;BYDAY=MO;BYSETPOS=10,-10;COUNT=1", start);
    assert_eq!(r.occurrences(3), Vec::new());
}

#[test]
fn yearly_feb_29_leap_years() {
    let start = dt(2020, 2, 29, 0, 0, 0);
    let r = RRule::new(start).frequency(Frequency::Yearly).count(4);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2020-02-29", "2024-02-29", "2028-02-29", "2032-02-29"]
    );
    let r = rule("FREQ=YEARLY", dt(2024, 2, 29, 0, 0, 0));
    assert_eq!(
        dates(&r.occurrences(3)),
        ["2024-02-29", "2028-02-29", "2032-02-29"]
    );
}

#[test]
fn yearly_bymonth_bymonthday_and_interval() {
    let start = dt(2024, 1, 1, 8, 30, 0);
    let r = rule("FREQ=YEARLY;BYMONTH=3,9;BYMONTHDAY=15;COUNT=4", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-03-15 08:30:00",
            "2024-09-15 08:30:00",
            "2025-03-15 08:30:00",
            "2025-09-15 08:30:00"
        ]
    );
    let r = rule("FREQ=YEARLY;INTERVAL=2;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2026-01-01", "2028-01-01"]
    );
    // The day defaults to dtstart's day; months without it are skipped.
    let r = rule("FREQ=YEARLY;BYMONTH=2,3;COUNT=4", dt(2024, 1, 31, 0, 0, 0));
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-03-31", "2025-03-31", "2026-03-31", "2027-03-31"]
    );
    // Explicit negative month day.
    let r = rule(
        "FREQ=YEARLY;BYMONTH=1,2;BYMONTHDAY=-1;COUNT=4",
        dt(2024, 1, 1, 0, 0, 0),
    );
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-31", "2024-02-29", "2025-01-31", "2025-02-28"]
    );
}

#[test]
fn yearly_byyearday() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    let r = rule("FREQ=YEARLY;BYYEARDAY=100,-1;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-04-09", "2024-12-31", "2025-04-10", "2025-12-31"]
    );
    // Day 366 exists only in leap years.
    let r = rule("FREQ=YEARLY;BYYEARDAY=366;COUNT=3", dt(2024, 1, 1, 0, 0, 0));
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-12-31", "2028-12-31", "2032-12-31"]
    );
    // Builder form.
    let r = RRule::new(start)
        .frequency(Frequency::Yearly)
        .byyearday(1)
        .count(2);
    assert_eq!(dates(&r.occurrences(5)), ["2024-01-01", "2025-01-01"]);
    // BYYEARDAY with a month filter.
    let r = rule(
        "FREQ=YEARLY;BYYEARDAY=60;BYMONTH=3;COUNT=2",
        dt(2024, 1, 1, 0, 0, 0),
    );
    assert_eq!(dates(&r.occurrences(10)), ["2025-03-01", "2026-03-01"]);
}

#[test]
fn yearly_ordinal_byday_contexts() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    // Without BYMONTH, ordinals count within the year.
    let r = rule("FREQ=YEARLY;BYDAY=1MO,-1FR;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-12-27", "2025-01-06", "2025-12-26"]
    );
    // With BYMONTH, ordinals count within the month.
    let r = rule("FREQ=YEARLY;BYMONTH=1;BYDAY=2TU;COUNT=3", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-09", "2025-01-14", "2026-01-13"]
    );
}

#[test]
fn byhour_byminute_bysecond_expansion() {
    let start = dt(2024, 1, 1, 8, 15, 30);
    let r = rule("FREQ=DAILY;BYHOUR=9,17;BYMINUTE=0,30;COUNT=5", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 09:00:30",
            "2024-01-01 09:30:30",
            "2024-01-01 17:00:30",
            "2024-01-01 17:30:30",
            "2024-01-02 09:00:30"
        ]
    );
    // Explicit seconds override the dtstart second.
    let r = rule("FREQ=DAILY;BYHOUR=9;BYSECOND=0,15;COUNT=4", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 09:15:00",
            "2024-01-01 09:15:15",
            "2024-01-02 09:15:00",
            "2024-01-02 09:15:15"
        ]
    );
    // Builder form.
    let r = RRule::new(start)
        .frequency(Frequency::Daily)
        .byhour(10)
        .byminute(5)
        .count(2);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 10:05:30", "2024-01-02 10:05:30"]
    );
    // Candidates before dtstart in the first period are dropped.
    let start = dt(2024, 1, 1, 10, 0, 0);
    let r = rule("FREQ=DAILY;BYHOUR=9,17;COUNT=2", start);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 17:00:00", "2024-01-02 09:00:00"]
    );
}

#[test]
fn weekly_wkst_changes_period_grouping() {
    // 2024-01-07 is a Sunday.
    let start = dt(2024, 1, 7, 9, 0, 0);
    let sunday_start = rule("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,SU;WKST=SU;COUNT=5", start);
    assert_eq!(
        dates(&sunday_start.occurrences(10)),
        [
            "2024-01-07",
            "2024-01-08",
            "2024-01-21",
            "2024-01-22",
            "2024-02-04"
        ]
    );
    let monday_start = rule("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,SU;COUNT=5", start);
    assert_eq!(
        dates(&monday_start.occurrences(10)),
        [
            "2024-01-07",
            "2024-01-15",
            "2024-01-21",
            "2024-01-29",
            "2024-02-04"
        ]
    );
    // Builder form for WKST=SU.
    let r = RRule::new(start)
        .frequency(Frequency::Weekly)
        .interval(2)
        .byweekday(Weekday::Mon)
        .byweekday(Weekday::Sun)
        .wkst(Weekday::Sun)
        .count(5);
    assert_eq!(
        dates(&r.occurrences(10)),
        dates(&sunday_start.occurrences(10))
    );
    // All weekdays with WKST.
    let start = dt(2024, 1, 1, 0, 0, 0); // Monday
    let r = rule("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR,SA,SU;COUNT=7", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        [
            "2024-01-01",
            "2024-01-02",
            "2024-01-03",
            "2024-01-04",
            "2024-01-05",
            "2024-01-06",
            "2024-01-07"
        ]
    );
}

#[test]
fn hourly_minutely_secondly() {
    let start = dt(2024, 1, 1, 10, 30, 15);
    let r = rule("FREQ=HOURLY;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 11:30:15",
            "2024-01-01 12:30:15"
        ]
    );
    let r = rule("FREQ=HOURLY;INTERVAL=2;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 12:30:15",
            "2024-01-01 14:30:15"
        ]
    );
    let r = rule("FREQ=HOURLY;BYMINUTE=0,30;COUNT=4", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 11:00:15",
            "2024-01-01 11:30:15",
            "2024-01-01 12:00:15"
        ]
    );
    // BYHOUR filters hourly rules.
    let r = rule("FREQ=HOURLY;BYHOUR=10,12;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 12:30:15",
            "2024-01-02 10:30:15"
        ]
    );
    let r = rule("FREQ=MINUTELY;INTERVAL=15;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 10:45:15",
            "2024-01-01 11:00:15"
        ]
    );
    let r = rule("FREQ=SECONDLY;INTERVAL=10;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:15",
            "2024-01-01 10:30:25",
            "2024-01-01 10:30:35"
        ]
    );
    let r = rule("FREQ=SECONDLY;BYSECOND=0,30;COUNT=3", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 10:30:30",
            "2024-01-01 10:31:00",
            "2024-01-01 10:31:30"
        ]
    );
    // Builder forms.
    let r = RRule::new(start).frequency(Frequency::Hourly).count(2);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 10:30:15", "2024-01-01 11:30:15"]
    );
    let r = RRule::new(start).frequency(Frequency::Minutely).count(2);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 10:30:15", "2024-01-01 10:31:15"]
    );
    let r = RRule::new(start).frequency(Frequency::Secondly).count(2);
    assert_eq!(
        stamps(&r.occurrences(5)),
        ["2024-01-01 10:30:15", "2024-01-01 10:30:16"]
    );
}

#[test]
fn daily_byday_filter() {
    let start = dt(2024, 1, 1, 9, 0, 0); // Monday
    let r = rule("FREQ=DAILY;BYDAY=MO,WE,FR;COUNT=4", start);
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-01-03", "2024-01-05", "2024-01-08"]
    );
    // Sub-daily date filters pick days in a month.
    let r = rule("FREQ=HOURLY;BYMONTHDAY=1;BYHOUR=0;COUNT=2", start);
    assert_eq!(
        stamps(&r.occurrences(10)),
        ["2024-02-01 00:00:00", "2024-03-01 00:00:00"]
    );
}

#[test]
fn count_and_until() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    // COUNT limits the number of results.
    let r = rule("FREQ=DAILY;COUNT=3", start);
    assert_eq!(r.occurrences(100).len(), 3);
    // COUNT=0 yields nothing.
    let r = rule("FREQ=DAILY;COUNT=0", start);
    assert_eq!(r.occurrences(5), Vec::new());
    // UNTIL as a date includes the whole final day.
    let r = rule("FREQ=DAILY;UNTIL=20240103", dt(2024, 1, 1, 9, 0, 0));
    assert_eq!(
        stamps(&r.occurrences(10)),
        [
            "2024-01-01 09:00:00",
            "2024-01-02 09:00:00",
            "2024-01-03 09:00:00"
        ]
    );
    // UNTIL as a UTC date-time is inclusive.
    let r = rule("FREQ=DAILY;UNTIL=20240103T090000Z", start);
    assert_eq!(r.occurrences(10).len(), 3);
    let r = rule("FREQ=DAILY;UNTIL=20240103T080000Z", start);
    assert_eq!(dates(&r.occurrences(10)), ["2024-01-01", "2024-01-02"]);
    // Both limits apply together.
    let r = rule("FREQ=DAILY;COUNT=2;UNTIL=20240110", start);
    assert_eq!(r.occurrences(10).len(), 2);
    // Builder until.
    let r = RRule::new(start)
        .frequency(Frequency::Daily)
        .until(dt(2024, 1, 2, 9, 0, 0));
    assert_eq!(r.occurrences(10).len(), 2);
    // UNTIL before dtstart yields nothing.
    let r = rule("FREQ=DAILY;UNTIL=20230101", start);
    assert_eq!(r.occurrences(10), Vec::new());
    let _ = date(2024, 1, 1);
}

#[test]
fn exdate_removes_matches_but_counts_toward_count() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    let r = rule("FREQ=DAILY;COUNT=4", start).exdate(dt(2024, 1, 2, 9, 0, 0));
    // Four instances are generated (Jan 1..4); Jan 2 is removed from output.
    assert_eq!(
        dates(&r.occurrences(10)),
        ["2024-01-01", "2024-01-03", "2024-01-04"]
    );
    // An exdate with a different time does not match.
    let r = rule("FREQ=DAILY;COUNT=2", start).exdate(dt(2024, 1, 2, 10, 0, 0));
    assert_eq!(dates(&r.occurrences(10)), ["2024-01-01", "2024-01-02"]);
    // Builder exdate with no count.
    let r = RRule::new(start)
        .frequency(Frequency::Daily)
        .exdate(start)
        .exdate(dt(2024, 1, 3, 9, 0, 0));
    assert_eq!(
        dates(&r.occurrences(3)),
        ["2024-01-02", "2024-01-04", "2024-01-05"]
    );
}

#[test]
fn between_is_inclusive_and_respects_limits() {
    let start = dt(2024, 1, 1, 9, 0, 0);
    let r = rule("FREQ=DAILY;COUNT=10", start);
    assert_eq!(
        stamps(&r.between(dt(2024, 1, 3, 0, 0, 0), dt(2024, 1, 5, 9, 0, 0))),
        [
            "2024-01-03 09:00:00",
            "2024-01-04 09:00:00",
            "2024-01-05 09:00:00"
        ]
    );
    assert_eq!(
        dates(&r.between(dt(2024, 1, 3, 9, 0, 0), dt(2024, 1, 4, 9, 0, 0))),
        ["2024-01-03", "2024-01-04"]
    );
    // Empty when the window is inverted or before the rule starts.
    assert_eq!(
        r.between(dt(2024, 1, 5, 0, 0, 0), dt(2024, 1, 4, 0, 0, 0)),
        Vec::new()
    );
    assert_eq!(
        r.between(dt(2023, 1, 1, 0, 0, 0), dt(2023, 12, 31, 0, 0, 0)),
        Vec::new()
    );
    // COUNT still bounds the recurrence set.
    assert_eq!(
        dates(&r.between(dt(2024, 1, 8, 0, 0, 0), dt(2024, 1, 31, 0, 0, 0))),
        ["2024-01-08", "2024-01-09", "2024-01-10"]
    );
    // UNTIL still bounds the recurrence set.
    let r = rule("FREQ=DAILY;UNTIL=20240103", start);
    assert_eq!(
        dates(&r.between(dt(2024, 1, 1, 0, 0, 0), dt(2024, 1, 31, 0, 0, 0))),
        ["2024-01-01", "2024-01-02", "2024-01-03"]
    );
}

#[test]
fn serialization_order_and_defaults() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    let r = rule(
        "FREQ=YEARLY;INTERVAL=2;COUNT=5;UNTIL=20241231T235959Z;WKST=SU;BYMONTH=3;BYMONTHDAY=15;BYDAY=2TU,-1FR;BYHOUR=9,17;BYMINUTE=30;BYSECOND=0;BYSETPOS=-1",
        start,
    );
    assert_eq!(
        r.to_string(),
        "RRULE:FREQ=YEARLY;INTERVAL=2;COUNT=5;UNTIL=20241231T235959Z;WKST=SU;BYMONTH=3;BYMONTHDAY=15;BYDAY=-1FR,+2TU;BYHOUR=9,17;BYMINUTE=30;BYSECOND=0;BYSETPOS=-1"
    );
    // Round trip through parse and serialization.
    let again = rule(&r.to_string(), start);
    assert_eq!(again, r);
    // Lists are sorted and deduplicated, both in parse and in builders.
    let r = rule(
        "FREQ=DAILY;BYHOUR=17,9,9;BYMINUTE=30,0;BYDAY=FR,MO,FR",
        start,
    );
    assert_eq!(
        r.to_string(),
        "RRULE:FREQ=DAILY;BYDAY=MO,FR;BYHOUR=9,17;BYMINUTE=0,30"
    );
    let built = RRule::new(start)
        .frequency(Frequency::Daily)
        .byhour(17)
        .byhour(9)
        .byhour(9)
        .byweekday(Weekday::Fri)
        .byweekday(Weekday::Mon)
        .byweekday(Weekday::Fri);
    assert_eq!(built, rule("FREQ=DAILY;BYHOUR=9,17;BYDAY=MO,FR", start));
    // Defaults are omitted.
    let r = rule("FREQ=DAILY;INTERVAL=1;WKST=MO;BYSECOND=0", start);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;BYSECOND=0");
    // Date-only UNTIL stays date-only; datetime UNTIL stays datetime.
    let r = rule("FREQ=DAILY;UNTIL=20240131", start);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;UNTIL=20240131");
    let r = rule("FREQ=DAILY;UNTIL=20240131T120000Z", start);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;UNTIL=20240131T120000Z");
    // Builder until serializes as a UTC date-time.
    let r = RRule::new(start)
        .frequency(Frequency::Daily)
        .until(dt(2024, 1, 31, 23, 59, 59));
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;UNTIL=20240131T235959Z");
    // Builder form matches parser form.
    let built = RRule::new(start)
        .frequency(Frequency::Monthly)
        .count(3)
        .bymonthday(-1);
    assert_eq!(
        built.to_string(),
        rule("FREQ=MONTHLY;COUNT=3;BYMONTHDAY=-1", start).to_string()
    );
    // Byte-yearday is serialized between BYMONTHDAY and BYDAY.
    let r = RRule::new(start)
        .frequency(Frequency::Yearly)
        .byyearday(100)
        .byweekday(Weekday::Mon)
        .bysetpos(-1)
        .interval(3)
        .wkst(Weekday::Sun);
    assert_eq!(
        r.to_string(),
        "RRULE:FREQ=YEARLY;INTERVAL=3;WKST=SU;BYYEARDAY=100;BYDAY=MO;BYSETPOS=-1"
    );
    // An empty builder has no FREQ and yields no occurrences.
    let empty = RRule::new(start);
    assert_eq!(empty.to_string(), "RRULE:");
    assert_eq!(empty.occurrences(5), Vec::new());
    assert_eq!(empty.dtstart(), start);
    // Interval 0 from the builder is raised to 1.
    let r = RRule::new(start)
        .frequency(Frequency::Daily)
        .interval(0)
        .count(2);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;COUNT=2");
    assert_eq!(dates(&r.occurrences(5)), ["2024-01-01", "2024-01-02"]);
}

#[test]
fn parsing_is_tolerant_and_reports_errors() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    // Prefix, lowercase and surrounding whitespace are accepted.
    let r = rule("  rrule:freq=daily;count=2  ", start);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;COUNT=2");
    let r = rule("FREQ=daily; byday=mo,we", start);
    assert_eq!(r.to_string(), "RRULE:FREQ=DAILY;BYDAY=MO,WE");
    // Part order does not matter.
    let a = rule("FREQ=DAILY;COUNT=2", start);
    let b = rule("COUNT=2;FREQ=DAILY", start);
    assert_eq!(a, b);

    let invalid_cases = [
        "",
        "   ",
        "RRULE:",
        "FREQ=",
        "FREQ=DAILY;",
        ";FREQ=DAILY",
        "FREQ=DAILY;;COUNT=2",
        "COUNT=2",
        "FREQ=SOMETIMES",
        "FREQ=DAILY;FOO=1",
        "FREQ=DAILY;FREQ=WEEKLY",
        "FREQ=DAILY;COUNT",
        "FREQ=DAILY;=2",
        "FREQ=DAILY;INTERVAL=0",
        "FREQ=DAILY;INTERVAL=-1",
        "FREQ=DAILY;INTERVAL=abc",
        "FREQ=DAILY;COUNT=-1",
        "FREQ=DAILY;COUNT=1.5",
        "FREQ=DAILY;UNTIL=",
        "FREQ=DAILY;UNTIL=20240101T000000",
        "FREQ=DAILY;UNTIL=20240230",
        "FREQ=DAILY;UNTIL=20240101T250000Z",
        "FREQ=DAILY;UNTIL=2024-01-01",
        "FREQ=DAILY;WKST=XX",
        "FREQ=DAILY;WKST=MONDAY",
        "FREQ=DAILY;BYDAY=",
        "FREQ=DAILY;BYDAY=XX",
        "FREQ=DAILY;BYDAY=MO,",
        "FREQ=DAILY;BYDAY=0MO",
        "FREQ=DAILY;BYDAY=54MO",
        "FREQ=DAILY;BYDAY=+MO",
        "FREQ=DAILY;BYMONTH=0",
        "FREQ=DAILY;BYMONTH=13",
        "FREQ=DAILY;BYMONTH=JAN",
        "FREQ=DAILY;BYMONTHDAY=0",
        "FREQ=DAILY;BYMONTHDAY=32",
        "FREQ=DAILY;BYMONTHDAY=-32",
        "FREQ=DAILY;BYMONTHDAY=1,",
        "FREQ=DAILY;BYYEARDAY=0",
        "FREQ=DAILY;BYYEARDAY=367",
        "FREQ=DAILY;BYHOUR=24",
        "FREQ=DAILY;BYHOUR=-1",
        "FREQ=DAILY;BYMINUTE=60",
        "FREQ=DAILY;BYSECOND=60",
        "FREQ=DAILY;BYSETPOS=0",
        "FREQ=DAILY;BYSETPOS=367",
        "FREQ=DAILY;BYSETPOS=-367",
    ];
    for line in invalid_cases {
        let result = RRule::parse(line, start);
        assert!(
            matches!(result, Err(RRuleError::Invalid(_))),
            "expected Invalid for {line:?}, got {result:?}"
        );
    }
    // BYWEEKNO is a valid RFC 5545 part but is not supported here.
    let result = RRule::parse("FREQ=YEARLY;BYWEEKNO=1", start);
    assert!(matches!(result, Err(RRuleError::Unsupported(_))));
    assert!(result.unwrap_err().to_string().contains("BYWEEKNO"));
    let error = RRule::parse("FREQ=NOPE", start).unwrap_err();
    assert!(error.to_string().contains("invalid recurrence rule"));
}

#[test]
fn impossible_rules_terminate_empty() {
    let start = dt(2024, 1, 1, 0, 0, 0);
    // February 30 never exists.
    let r = rule("FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=30", start);
    assert_eq!(r.occurrences(5), Vec::new());
    let r = rule("FREQ=MONTHLY;BYMONTH=2;BYMONTHDAY=31", start);
    assert_eq!(r.occurrences(5), Vec::new());
    // A fifth Friday in February exists in some years, but a sixth never does.
    let impossible = rule("FREQ=YEARLY;BYMONTH=2;BYDAY=6FR", start);
    assert_eq!(impossible.occurrences(5), Vec::new());
    // Between on an impossible rule is empty.
    assert_eq!(
        impossible.between(dt(2024, 1, 1, 0, 0, 0), dt(2030, 1, 1, 0, 0, 0)),
        Vec::new()
    );
    // Yearly rule with no count is bounded by the 400-year horizon.
    let r = rule("FREQ=YEARLY", start);
    assert_eq!(r.occurrences(10_000).len(), 401);
    // Weekly rule with a month filter only fires in that month, bounded.
    let r = rule("FREQ=WEEKLY;BYMONTH=2", start);
    let february = r.occurrences(100);
    assert!(!february.is_empty());
    assert!(february.iter().all(|v| v.format("%m").to_string() == "02"));
}

#[test]
fn fractional_dtstart_is_truncated_before_filtering() {
    let start = NaiveDate::from_ymd_opt(2024, 1, 1)
        .unwrap()
        .and_hms_nano_opt(9, 0, 0, 500_000_000)
        .unwrap();

    let daily = RRule::new(start).frequency(Frequency::Daily).count(2);
    assert_eq!(daily.dtstart(), dt(2024, 1, 1, 9, 0, 0));
    assert_eq!(
        daily.occurrences(5),
        vec![dt(2024, 1, 1, 9, 0, 0), dt(2024, 1, 2, 9, 0, 0)]
    );

    let weekly = RRule::new(start).frequency(Frequency::Weekly).count(1);
    assert_eq!(weekly.occurrences(5), vec![dt(2024, 1, 1, 9, 0, 0)]);

    let hourly = RRule::new(start).frequency(Frequency::Hourly).count(1);
    assert_eq!(hourly.occurrences(5), vec![dt(2024, 1, 1, 9, 0, 0)]);

    let minutely = RRule::new(start).frequency(Frequency::Minutely).count(1);
    assert_eq!(minutely.occurrences(5), vec![dt(2024, 1, 1, 9, 0, 0)]);

    let secondly = RRule::new(start).frequency(Frequency::Secondly).count(1);
    assert_eq!(secondly.occurrences(5), vec![dt(2024, 1, 1, 9, 0, 0)]);

    let parsed = rule("FREQ=DAILY;COUNT=1", start);
    assert_eq!(parsed.occurrences(5), vec![dt(2024, 1, 1, 9, 0, 0)]);
}
