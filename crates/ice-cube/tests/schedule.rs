use chrono::{DateTime, Datelike, TimeZone, Utc};
use ice_cube::{Frequency, IceCubeError, Rule, Schedule, Weekday};

fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
        .unwrap()
}

fn build(start: DateTime<Utc>, rule: Rule) -> Result<Schedule, IceCubeError> {
    Schedule::new(start).rule(rule)
}

#[test]
fn weekday_round_trip_with_chrono() {
    let pairs = [
        (Weekday::Mon, chrono::Weekday::Mon),
        (Weekday::Tue, chrono::Weekday::Tue),
        (Weekday::Wed, chrono::Weekday::Wed),
        (Weekday::Thu, chrono::Weekday::Thu),
        (Weekday::Fri, chrono::Weekday::Fri),
        (Weekday::Sat, chrono::Weekday::Sat),
        (Weekday::Sun, chrono::Weekday::Sun),
    ];
    for (ours, theirs) in pairs {
        assert_eq!(Weekday::from_chrono(theirs), ours);
        assert_eq!(ours.to_chrono(), theirs);
    }
    assert_eq!(Weekday::Mon.code(), "MO");
    assert_eq!(Weekday::Sun.code(), "SU");
    assert_eq!(Weekday::from_code("we"), Some(Weekday::Wed));
    assert_eq!(Weekday::from_code("xx"), None);
    assert_eq!(Weekday::Fri.to_string(), "FR");
}

#[test]
fn frequency_display_tokens() {
    assert_eq!(Frequency::Secondly.to_string(), "SECONDLY");
    assert_eq!(Frequency::Minutely.to_string(), "MINUTELY");
    assert_eq!(Frequency::Hourly.to_string(), "HOURLY");
    assert_eq!(Frequency::Daily.to_string(), "DAILY");
    assert_eq!(Frequency::Weekly.to_string(), "WEEKLY");
    assert_eq!(Frequency::Monthly.to_string(), "MONTHLY");
    assert_eq!(Frequency::Yearly.to_string(), "YEARLY");
}

#[test]
fn daily_interval_one_and_windows() {
    let start = utc(2026, 1, 1, 8, 30, 0);
    let s = build(start, Rule::daily()).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 2, 8, 30, 0),
            utc(2026, 1, 3, 8, 30, 0),
            utc(2026, 1, 4, 8, 30, 0)
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 2, 8, 30, 0)));
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 3, 8, 30, 0)),
        Some(utc(2026, 1, 2, 8, 30, 0))
    );
    assert_eq!(s.previous_occurrence(start), None);
    assert_eq!(
        s.occurring_between(utc(2026, 1, 2, 0, 0, 0), utc(2026, 1, 4, 23, 0, 0)),
        vec![
            utc(2026, 1, 2, 8, 30, 0),
            utc(2026, 1, 3, 8, 30, 0),
            utc(2026, 1, 4, 8, 30, 0)
        ]
    );
}

#[test]
fn daily_interval_three() {
    let start = utc(2026, 1, 1, 8, 30, 0);
    let s = build(start, Rule::daily().interval(3)).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 4, 8, 30, 0),
            utc(2026, 1, 7, 8, 30, 0),
            utc(2026, 1, 10, 8, 30, 0)
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 5, 0, 0, 0)),
        Some(utc(2026, 1, 4, 8, 30, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 4, 8, 30, 0)),
        Some(start)
    );
    assert_eq!(s.previous_occurrence(start), None);
}

#[test]
fn daily_multiple_hours_expand_times() {
    let start = utc(2026, 1, 1, 8, 0, 0);
    let s = build(start, Rule::daily().hour_of_day(20).hour_of_day(8)).unwrap();
    assert_eq!(
        s.occurring_between(utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 2, 23, 59, 59)),
        vec![
            utc(2026, 1, 1, 8, 0, 0),
            utc(2026, 1, 1, 20, 0, 0),
            utc(2026, 1, 2, 8, 0, 0),
            utc(2026, 1, 2, 20, 0, 0)
        ]
    );
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 1, 20, 0, 0),
            utc(2026, 1, 2, 8, 0, 0),
            utc(2026, 1, 2, 20, 0, 0)
        ]
    );
    assert_eq!(
        s.next_occurrence(utc(2026, 1, 1, 20, 0, 0)),
        Some(utc(2026, 1, 2, 8, 0, 0))
    );
}

#[test]
fn daily_minute_and_second_expansion() {
    let start = utc(2026, 1, 1, 9, 15, 0);
    let rule = Rule::daily()
        .hour_of_day(9)
        .minute_of_hour(0)
        .minute_of_hour(30)
        .second_of_minute(15);
    let s = build(start, rule).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 1, 9, 30, 15),
            utc(2026, 1, 2, 9, 0, 15),
            utc(2026, 1, 2, 9, 30, 15)
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 1, 9, 30, 15)));
}

#[test]
fn daily_month_and_day_filters() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::daily().month_of_year(1).day_of_month(15)).unwrap();
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 15, 0, 0, 0)));
    assert_eq!(
        s.next_occurrence(utc(2026, 1, 15, 0, 0, 0)),
        Some(utc(2027, 1, 15, 0, 0, 0))
    );
    let feb_first = build(start, Rule::daily().day_of_month(1).month_of_year(2)).unwrap();
    assert_eq!(
        feb_first.next_occurrence(start),
        Some(utc(2026, 2, 1, 0, 0, 0))
    );
    assert_eq!(
        feb_first.previous_occurrence(utc(2026, 3, 1, 0, 0, 0)),
        Some(utc(2026, 2, 1, 0, 0, 0))
    );
}

#[test]
fn daily_weekday_filter() {
    let start = utc(2026, 1, 1, 0, 0, 0); // Thursday
    let s = build(start, Rule::daily().day_of_week(Weekday::Mon)).unwrap();
    assert_eq!(
        s.occurrences(start, 2),
        vec![utc(2026, 1, 5, 0, 0, 0), utc(2026, 1, 12, 0, 0, 0)]
    );
}

#[test]
fn impossible_daily_rule_returns_none() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::daily().day_of_month(30).month_of_year(2)).unwrap();
    assert_eq!(s.next_occurrence(start), None);
    assert_eq!(s.occurrences(start, 3), Vec::<DateTime<Utc>>::new());
    assert_eq!(s.previous_occurrence(utc(2030, 1, 1, 0, 0, 0)), None);
}

#[test]
fn weekly_monday_wednesday_friday() {
    let start = utc(2026, 1, 5, 9, 0, 0); // Monday
    let rule = Rule::weekly()
        .day_of_week(Weekday::Wed)
        .day_of_week(Weekday::Mon)
        .day_of_week(Weekday::Fri);
    let s = build(start, rule).unwrap();
    assert_eq!(
        s.occurring_between(utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 31, 23, 0, 0)),
        vec![
            utc(2026, 1, 5, 9, 0, 0),
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 12, 9, 0, 0),
            utc(2026, 1, 14, 9, 0, 0),
            utc(2026, 1, 16, 9, 0, 0),
            utc(2026, 1, 19, 9, 0, 0),
            utc(2026, 1, 21, 9, 0, 0),
            utc(2026, 1, 23, 9, 0, 0),
            utc(2026, 1, 26, 9, 0, 0),
            utc(2026, 1, 28, 9, 0, 0),
            utc(2026, 1, 30, 9, 0, 0),
        ]
    );
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 12, 9, 0, 0)
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 12, 9, 0, 0)),
        Some(utc(2026, 1, 9, 9, 0, 0))
    );
    assert_eq!(s.previous_occurrence(start), None);
    assert_eq!(s.previous_occurrence(utc(2026, 1, 1, 0, 0, 0)), None);
}

#[test]
fn weekly_interval_two_skips_a_week() {
    let start = utc(2026, 1, 7, 9, 0, 0); // Wednesday
    let rule = Rule::weekly()
        .interval(2)
        .day_of_week(Weekday::Mon)
        .day_of_week(Weekday::Wed)
        .day_of_week(Weekday::Fri);
    let s = build(start, rule).unwrap();
    assert_eq!(
        s.occurring_between(utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 31, 23, 0, 0)),
        vec![
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 19, 9, 0, 0),
            utc(2026, 1, 21, 9, 0, 0),
            utc(2026, 1, 23, 9, 0, 0),
        ]
    );
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 19, 9, 0, 0),
            utc(2026, 1, 21, 9, 0, 0)
        ]
    );
}

#[test]
fn weekly_default_weekday_is_start_weekday() {
    let start = utc(2026, 1, 1, 10, 0, 0); // Thursday
    let s = build(start, Rule::weekly()).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 8, 10, 0, 0),
            utc(2026, 1, 15, 10, 0, 0),
            utc(2026, 1, 22, 10, 0, 0)
        ]
    );
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 15, 10, 0, 0)),
        vec![start, utc(2026, 1, 8, 10, 0, 0), utc(2026, 1, 15, 10, 0, 0)]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 15, 10, 0, 0)),
        Some(utc(2026, 1, 8, 10, 0, 0))
    );
}

#[test]
fn weekly_with_month_filter() {
    let start = utc(2026, 1, 1, 0, 0, 0); // Thursday
    let rule = Rule::weekly()
        .day_of_week(Weekday::Mon)
        .day_of_week(Weekday::Thu)
        .month_of_year(2);
    let s = build(start, rule).unwrap();
    assert_eq!(
        s.occurrences(start, 4),
        vec![
            utc(2026, 2, 2, 0, 0, 0),
            utc(2026, 2, 5, 0, 0, 0),
            utc(2026, 2, 9, 0, 0, 0),
            utc(2026, 2, 12, 0, 0, 0)
        ]
    );
}

#[test]
fn hourly_interval_two() {
    let start = utc(2026, 1, 1, 10, 15, 0);
    let s = build(start, Rule::hourly().interval(2)).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 1, 12, 15, 0),
            utc(2026, 1, 1, 14, 15, 0),
            utc(2026, 1, 1, 16, 15, 0)
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 1, 12, 15, 0)));
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 1, 13, 0, 0)),
        Some(utc(2026, 1, 1, 12, 15, 0))
    );
    assert_eq!(s.previous_occurrence(start), None);
}

#[test]
fn minutely_and_secondly() {
    let start = utc(2026, 1, 1, 10, 0, 0);
    let minutes = build(start, Rule::minutely().interval(15)).unwrap();
    assert_eq!(
        minutes.occurring_between(utc(2026, 1, 1, 10, 0, 0), utc(2026, 1, 1, 11, 0, 0)),
        vec![
            utc(2026, 1, 1, 10, 0, 0),
            utc(2026, 1, 1, 10, 15, 0),
            utc(2026, 1, 1, 10, 30, 0),
            utc(2026, 1, 1, 10, 45, 0),
            utc(2026, 1, 1, 11, 0, 0)
        ]
    );
    assert_eq!(
        minutes.next_occurrence(utc(2026, 1, 1, 10, 0, 10)),
        Some(utc(2026, 1, 1, 10, 15, 0))
    );
    assert_eq!(
        minutes.occurrences(start, 2),
        vec![utc(2026, 1, 1, 10, 15, 0), utc(2026, 1, 1, 10, 30, 0)]
    );

    let seconds = build(start, Rule::secondly().interval(30)).unwrap();
    assert_eq!(
        seconds.occurrences(start, 3),
        vec![
            utc(2026, 1, 1, 10, 0, 30),
            utc(2026, 1, 1, 10, 1, 0),
            utc(2026, 1, 1, 10, 1, 30)
        ]
    );
    assert_eq!(
        seconds.next_occurrence(utc(2026, 1, 1, 10, 0, 10)),
        Some(utc(2026, 1, 1, 10, 0, 30))
    );
    assert_eq!(
        seconds.previous_occurrence(utc(2026, 1, 1, 10, 0, 45)),
        Some(utc(2026, 1, 1, 10, 0, 30))
    );
    assert_eq!(seconds.previous_occurrence(start), None);
}

#[test]
fn subdaily_time_filters_are_limits() {
    let start = utc(2026, 1, 1, 9, 0, 0);
    let s = build(start, Rule::hourly().hour_of_day(17).hour_of_day(9)).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 1, 17, 0, 0),
            utc(2026, 1, 2, 9, 0, 0),
            utc(2026, 1, 2, 17, 0, 0)
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 2, 12, 0, 0)),
        Some(utc(2026, 1, 2, 9, 0, 0))
    );

    let six_hourly = build(
        utc(2026, 1, 1, 0, 0, 0),
        Rule::hourly().interval(6).hour_of_day(0).hour_of_day(12),
    )
    .unwrap();
    assert_eq!(
        six_hourly.occurrences(utc(2026, 1, 1, 0, 0, 0), 3),
        vec![
            utc(2026, 1, 1, 12, 0, 0),
            utc(2026, 1, 2, 0, 0, 0),
            utc(2026, 1, 2, 12, 0, 0)
        ]
    );
}

#[test]
fn subdaily_filter_that_never_matches_returns_none() {
    let start = utc(2026, 1, 1, 10, 0, 30);
    let s = build(start, Rule::minutely().second_of_minute(0)).unwrap();
    assert_eq!(s.next_occurrence(start), None);
    assert_eq!(s.occurrences(start, 5), Vec::<DateTime<Utc>>::new());
    assert_eq!(s.previous_occurrence(utc(2026, 1, 2, 0, 0, 0)), None);
}

#[test]
fn monthly_day_31_skips_short_months() {
    let start = utc(2026, 1, 31, 12, 0, 0);
    let s = build(start, Rule::monthly().day_of_month(31)).unwrap();
    assert_eq!(
        s.occurrences(start, 6),
        vec![
            utc(2026, 3, 31, 12, 0, 0),
            utc(2026, 5, 31, 12, 0, 0),
            utc(2026, 7, 31, 12, 0, 0),
            utc(2026, 8, 31, 12, 0, 0),
            utc(2026, 10, 31, 12, 0, 0),
            utc(2026, 12, 31, 12, 0, 0),
        ]
    );
    assert_eq!(
        s.occurring_between(utc(2026, 1, 1, 0, 0, 0), utc(2026, 12, 31, 23, 0, 0)),
        vec![
            utc(2026, 1, 31, 12, 0, 0),
            utc(2026, 3, 31, 12, 0, 0),
            utc(2026, 5, 31, 12, 0, 0),
            utc(2026, 7, 31, 12, 0, 0),
            utc(2026, 8, 31, 12, 0, 0),
            utc(2026, 10, 31, 12, 0, 0),
            utc(2026, 12, 31, 12, 0, 0),
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 7, 1, 0, 0, 0)),
        Some(utc(2026, 5, 31, 12, 0, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 3, 31, 12, 0, 0)),
        Some(utc(2026, 1, 31, 12, 0, 0))
    );
}

#[test]
fn monthly_last_day() {
    let start = utc(2026, 1, 15, 0, 0, 0);
    let s = build(start, Rule::monthly().day_of_month(-1)).unwrap();
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 31, 0, 0, 0)));
    assert_eq!(
        s.occurrences(start, 4),
        vec![
            utc(2026, 1, 31, 0, 0, 0),
            utc(2026, 2, 28, 0, 0, 0),
            utc(2026, 3, 31, 0, 0, 0),
            utc(2026, 4, 30, 0, 0, 0),
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 3, 1, 0, 0, 0)),
        Some(utc(2026, 2, 28, 0, 0, 0))
    );
}

#[test]
fn monthly_start_day_default_and_interval() {
    let start = utc(2026, 1, 20, 0, 0, 0);
    let every_two = build(start, Rule::monthly().interval(2)).unwrap();
    assert_eq!(
        every_two.occurrences(start, 3),
        vec![
            utc(2026, 3, 20, 0, 0, 0),
            utc(2026, 5, 20, 0, 0, 0),
            utc(2026, 7, 20, 0, 0, 0)
        ]
    );
    let day_fifteen = build(start, Rule::monthly().day_of_month(15)).unwrap();
    assert_eq!(
        day_fifteen.next_occurrence(start),
        Some(utc(2026, 2, 15, 0, 0, 0))
    );
    assert_eq!(
        day_fifteen.occurrences(start, 2),
        vec![utc(2026, 2, 15, 0, 0, 0), utc(2026, 3, 15, 0, 0, 0)]
    );

    let with_time = build(utc(2026, 1, 1, 9, 30, 45), Rule::monthly().day_of_month(15)).unwrap();
    assert_eq!(
        with_time.occurrences(utc(2026, 1, 1, 9, 30, 45), 2),
        vec![utc(2026, 1, 15, 9, 30, 45), utc(2026, 2, 15, 9, 30, 45)]
    );
}

#[test]
fn monthly_nth_second_tuesday() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::monthly().nth_day_of_week(2, Weekday::Tue)).unwrap();
    assert_eq!(
        s.occurrences(start, 4),
        vec![
            utc(2026, 1, 13, 0, 0, 0),
            utc(2026, 2, 10, 0, 0, 0),
            utc(2026, 3, 10, 0, 0, 0),
            utc(2026, 4, 14, 0, 0, 0),
        ]
    );
}

#[test]
fn monthly_last_friday() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::monthly().nth_day_of_week(-1, Weekday::Fri)).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 1, 30, 0, 0, 0),
            utc(2026, 2, 27, 0, 0, 0),
            utc(2026, 3, 27, 0, 0, 0),
        ]
    );
}

#[test]
fn monthly_fifth_monday_skips_months_without_one() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::monthly().nth_day_of_week(5, Weekday::Mon)).unwrap();
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 3, 30, 0, 0, 0)));
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 3, 30, 0, 0, 0),
            utc(2026, 6, 29, 0, 0, 0),
            utc(2026, 8, 31, 0, 0, 0),
        ]
    );
}

#[test]
fn monthly_plain_weekday_expands_all_mondays() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::monthly().day_of_week(Weekday::Mon)).unwrap();
    assert_eq!(
        s.occurrences(start, 5),
        vec![
            utc(2026, 1, 5, 0, 0, 0),
            utc(2026, 1, 12, 0, 0, 0),
            utc(2026, 1, 19, 0, 0, 0),
            utc(2026, 1, 26, 0, 0, 0),
            utc(2026, 2, 2, 0, 0, 0),
        ]
    );
}

#[test]
fn monthly_month_filter_and_day_of_month_intersect() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(
        start,
        Rule::monthly()
            .day_of_week(Weekday::Mon)
            .day_of_month(15)
            .month_of_year(6),
    )
    .unwrap();
    // Only June 15 that is a Monday; 2026-06-15 is a Monday.
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 6, 15, 0, 0, 0)));
    // Next one is 2032-06-15? Let's assert the first two decades via occurrences.
    let next = s.next_occurrence(utc(2026, 6, 15, 0, 0, 0)).unwrap();
    assert_eq!(next.weekday(), chrono::Weekday::Mon);
    assert_eq!(next.month(), 6);
    assert_eq!(next.day(), 15);
    assert!(next.year() > 2026);
}

#[test]
fn yearly_feb_29_leap_years() {
    let start = utc(2024, 2, 29, 8, 0, 0);
    let s = build(start, Rule::yearly()).unwrap();
    assert_eq!(s.occurring_between(start, start), vec![start]);
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2028, 2, 29, 8, 0, 0),
            utc(2032, 2, 29, 8, 0, 0),
            utc(2036, 2, 29, 8, 0, 0),
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2028, 2, 29, 8, 0, 0)));
    assert_eq!(
        s.previous_occurrence(utc(2030, 1, 1, 0, 0, 0)),
        Some(utc(2028, 2, 29, 8, 0, 0))
    );
    assert_eq!(s.previous_occurrence(start), None);
    assert_eq!(
        s.previous_occurrence(utc(2028, 2, 29, 8, 0, 0)),
        Some(start)
    );
}

#[test]
fn yearly_feb_29_from_non_leap_start() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::yearly().month_of_year(2).day_of_month(29)).unwrap();
    assert_eq!(s.next_occurrence(start), Some(utc(2028, 2, 29, 0, 0, 0)));
    assert_eq!(
        s.occurrences(start, 2),
        vec![utc(2028, 2, 29, 0, 0, 0), utc(2032, 2, 29, 0, 0, 0)]
    );
}

#[test]
fn yearly_default_anniversary() {
    let start = utc(2026, 7, 4, 12, 0, 0);
    let s = build(start, Rule::yearly()).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2027, 7, 4, 12, 0, 0),
            utc(2028, 7, 4, 12, 0, 0),
            utc(2029, 7, 4, 12, 0, 0),
        ]
    );
    assert_eq!(
        s.occurring_between(start, utc(2030, 12, 31, 23, 59, 59)),
        vec![
            utc(2026, 7, 4, 12, 0, 0),
            utc(2027, 7, 4, 12, 0, 0),
            utc(2028, 7, 4, 12, 0, 0),
            utc(2029, 7, 4, 12, 0, 0),
            utc(2030, 7, 4, 12, 0, 0),
        ]
    );
    assert_eq!(
        s.previous_occurrence(utc(2029, 1, 1, 0, 0, 0)),
        Some(utc(2028, 7, 4, 12, 0, 0))
    );
}

#[test]
fn yearly_month_list_uses_start_day() {
    let start = utc(2026, 3, 15, 0, 0, 0);
    let s = build(start, Rule::yearly().month_of_year(1).month_of_year(7)).unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 7, 15, 0, 0, 0),
            utc(2027, 1, 15, 0, 0, 0),
            utc(2027, 7, 15, 0, 0, 0),
        ]
    );
}

#[test]
fn yearly_day_of_year() {
    let start = utc(2026, 3, 1, 0, 0, 0);
    let s = build(start, Rule::yearly().day_of_year(1)).unwrap();
    assert_eq!(
        s.occurrences(start, 2),
        vec![utc(2027, 1, 1, 0, 0, 0), utc(2028, 1, 1, 0, 0, 0)]
    );

    let leap_start = utc(2024, 1, 1, 0, 0, 0);
    let last_day = build(leap_start, Rule::yearly().day_of_year(366)).unwrap();
    assert_eq!(
        last_day.next_occurrence(leap_start),
        Some(utc(2024, 12, 31, 0, 0, 0))
    );
    assert_eq!(
        last_day.next_occurrence(utc(2024, 12, 31, 0, 0, 0)),
        Some(utc(2028, 12, 31, 0, 0, 0))
    );
    assert_eq!(
        last_day.occurring_between(leap_start, utc(2028, 12, 31, 23, 59, 59)),
        vec![utc(2024, 12, 31, 0, 0, 0), utc(2028, 12, 31, 0, 0, 0)]
    );
}

#[test]
fn yearly_weekday_within_month() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(
        start,
        Rule::yearly().month_of_year(11).day_of_week(Weekday::Thu),
    )
    .unwrap();
    assert_eq!(
        s.occurrences(start, 4),
        vec![
            utc(2026, 11, 5, 0, 0, 0),
            utc(2026, 11, 12, 0, 0, 0),
            utc(2026, 11, 19, 0, 0, 0),
            utc(2026, 11, 26, 0, 0, 0),
        ]
    );
    assert_eq!(
        s.next_occurrence(utc(2026, 11, 26, 0, 0, 0)),
        Some(utc(2027, 11, 4, 0, 0, 0))
    );
}

#[test]
fn count_is_consumed_from_start() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::daily().count(3)).unwrap();
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![
            utc(2026, 1, 1, 0, 0, 0),
            utc(2026, 1, 2, 0, 0, 0),
            utc(2026, 1, 3, 0, 0, 0),
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 2, 0, 0, 0)));
    assert_eq!(
        s.next_occurrence(utc(2026, 1, 2, 0, 0, 0)),
        Some(utc(2026, 1, 3, 0, 0, 0))
    );
    assert_eq!(s.next_occurrence(utc(2026, 1, 3, 0, 0, 0)), None);
    assert_eq!(s.next_occurrence(utc(2026, 1, 10, 0, 0, 0)), None);
    assert_eq!(
        s.occurrences(utc(2026, 1, 1, 0, 0, 0), 10),
        vec![utc(2026, 1, 2, 0, 0, 0), utc(2026, 1, 3, 0, 0, 0)]
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 10, 0, 0, 0)),
        Some(utc(2026, 1, 3, 0, 0, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 3, 0, 0, 0)),
        Some(utc(2026, 1, 2, 0, 0, 0))
    );
}

#[test]
fn until_is_inclusive() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(start, Rule::daily().until(utc(2026, 1, 3, 0, 0, 0))).unwrap();
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![
            utc(2026, 1, 1, 0, 0, 0),
            utc(2026, 1, 2, 0, 0, 0),
            utc(2026, 1, 3, 0, 0, 0),
        ]
    );
    assert_eq!(s.next_occurrence(utc(2026, 1, 3, 0, 0, 0)), None);
    assert_eq!(
        s.previous_occurrence(utc(2026, 2, 1, 0, 0, 0)),
        Some(utc(2026, 1, 3, 0, 0, 0))
    );

    let mid_day = build(start, Rule::daily().until(utc(2026, 1, 2, 12, 0, 0))).unwrap();
    assert_eq!(
        mid_day.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 2, 0, 0, 0)]
    );
}

#[test]
fn count_and_until_both_limit() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(
        start,
        Rule::daily().count(10).until(utc(2026, 1, 2, 0, 0, 0)),
    )
    .unwrap();
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 2, 0, 0, 0)]
    );
}

#[test]
fn exceptions_remove_instants() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let mut s = build(start, Rule::daily()).unwrap();
    s.add_exception(utc(2026, 1, 2, 0, 0, 0));
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 4, 0, 0, 0)),
        vec![
            utc(2026, 1, 1, 0, 0, 0),
            utc(2026, 1, 3, 0, 0, 0),
            utc(2026, 1, 4, 0, 0, 0),
        ]
    );
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 3, 0, 0, 0)));
    assert_eq!(
        s.next_occurrence(utc(2026, 1, 2, 0, 0, 0)),
        Some(utc(2026, 1, 3, 0, 0, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 4, 0, 0, 0)),
        Some(utc(2026, 1, 3, 0, 0, 0))
    );
}

#[test]
fn exception_does_not_extend_count() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let mut s = build(start, Rule::daily().count(2)).unwrap();
    s.add_exception(utc(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        s.occurrences(utc(2025, 12, 31, 0, 0, 0), 10),
        vec![utc(2026, 1, 2, 0, 0, 0)]
    );
    assert_eq!(s.next_occurrence(utc(2026, 1, 2, 0, 0, 0)), None);
}

#[test]
fn multiple_rules_merge_dedupe_and_sort() {
    let start = utc(2026, 1, 5, 9, 0, 0); // Monday
    let s = build(start, Rule::daily())
        .unwrap()
        .rule(Rule::weekly())
        .unwrap();
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 12, 9, 0, 0)),
        vec![
            utc(2026, 1, 5, 9, 0, 0),
            utc(2026, 1, 6, 9, 0, 0),
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 8, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 10, 9, 0, 0),
            utc(2026, 1, 11, 9, 0, 0),
            utc(2026, 1, 12, 9, 0, 0),
        ]
    );
    assert_eq!(
        s.occurrences(utc(2026, 1, 12, 9, 0, 0), 2),
        vec![utc(2026, 1, 13, 9, 0, 0), utc(2026, 1, 14, 9, 0, 0)]
    );

    let staggered = build(start, Rule::daily())
        .unwrap()
        .rule(Rule::weekly().day_of_week(Weekday::Fri).hour_of_day(10))
        .unwrap();
    assert_eq!(
        staggered.occurring_between(utc(2026, 1, 5, 0, 0, 0), utc(2026, 1, 9, 23, 59, 59)),
        vec![
            utc(2026, 1, 5, 9, 0, 0),
            utc(2026, 1, 6, 9, 0, 0),
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 8, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 9, 10, 0, 0),
        ]
    );
}

#[test]
fn next_and_previous_are_strict_and_range_is_inclusive() {
    let start = utc(2026, 1, 1, 12, 0, 0);
    let s = build(start, Rule::daily()).unwrap();
    assert_eq!(s.next_occurrence(start), Some(utc(2026, 1, 2, 12, 0, 0)));
    assert_eq!(s.next_occurrence(utc(2026, 1, 1, 11, 59, 59)), Some(start));
    assert_eq!(
        s.previous_occurrence(utc(2026, 1, 2, 12, 0, 0)),
        Some(start)
    );
    assert_eq!(s.previous_occurrence(start), None);
    assert_eq!(
        s.occurring_between(utc(2026, 1, 2, 12, 0, 0), utc(2026, 1, 4, 12, 0, 0)),
        vec![
            utc(2026, 1, 2, 12, 0, 0),
            utc(2026, 1, 3, 12, 0, 0),
            utc(2026, 1, 4, 12, 0, 0),
        ]
    );
    assert_eq!(
        s.occurring_between(utc(2026, 1, 4, 12, 0, 0), utc(2026, 1, 2, 12, 0, 0)),
        Vec::<DateTime<Utc>>::new()
    );
    assert_eq!(s.occurrences(start, 0), Vec::<DateTime<Utc>>::new());
}

#[test]
fn rrule_roundtrip_weekly() {
    let start = utc(2026, 1, 5, 9, 0, 0); // Monday
    let line = "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=5";
    let s = Schedule::from_rrule_line(line, start).unwrap();
    assert_eq!(s.to_rrule_line().as_deref(), Some(line));
    // The start (Monday Jan 5) is occurrence #1 of the count of 5.
    assert_eq!(
        s.occurrences(start, 10),
        vec![
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 19, 9, 0, 0),
            utc(2026, 1, 21, 9, 0, 0),
        ]
    );
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 31, 0, 0, 0)),
        vec![
            start,
            utc(2026, 1, 7, 9, 0, 0),
            utc(2026, 1, 9, 9, 0, 0),
            utc(2026, 1, 19, 9, 0, 0),
            utc(2026, 1, 21, 9, 0, 0),
        ]
    );

    let lower = Schedule::from_rrule_line("RRULE:freq=weekly;byday=mo;count=2", start).unwrap();
    assert_eq!(
        lower.next_occurrence(start),
        Some(utc(2026, 1, 12, 9, 0, 0))
    );
    assert_eq!(
        lower.to_rrule_line().as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;COUNT=2")
    );
}

#[test]
fn rrule_roundtrip_monthly_nth() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let line = "FREQ=MONTHLY;BYDAY=+2TU,-1FR";
    let s = Schedule::from_rrule_line(line, start).unwrap();
    assert_eq!(s.to_rrule_line().as_deref(), Some(line));
    assert_eq!(
        s.occurrences(start, 4),
        vec![
            utc(2026, 1, 13, 0, 0, 0),
            utc(2026, 1, 30, 0, 0, 0),
            utc(2026, 2, 10, 0, 0, 0),
            utc(2026, 2, 27, 0, 0, 0),
        ]
    );

    let last_day =
        Schedule::from_rrule_line("FREQ=MONTHLY;BYMONTHDAY=-1", utc(2026, 1, 15, 0, 0, 0)).unwrap();
    assert_eq!(
        last_day.to_rrule_line().as_deref(),
        Some("FREQ=MONTHLY;BYMONTHDAY=-1")
    );
    assert_eq!(
        last_day.occurrences(utc(2026, 1, 15, 0, 0, 0), 3),
        vec![
            utc(2026, 1, 31, 0, 0, 0),
            utc(2026, 2, 28, 0, 0, 0),
            utc(2026, 3, 31, 0, 0, 0),
        ]
    );
}

#[test]
fn rrule_roundtrip_daily_with_hours_and_until() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let line = "FREQ=DAILY;BYHOUR=8,20;UNTIL=20260103T120000Z";
    let s = Schedule::from_rrule_line(line, start).unwrap();
    assert_eq!(s.to_rrule_line().as_deref(), Some(line));
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![
            utc(2026, 1, 1, 8, 0, 0),
            utc(2026, 1, 1, 20, 0, 0),
            utc(2026, 1, 2, 8, 0, 0),
            utc(2026, 1, 2, 20, 0, 0),
            utc(2026, 1, 3, 8, 0, 0),
        ]
    );

    let times = "FREQ=DAILY;BYHOUR=9;BYMINUTE=30;BYSECOND=15";
    let parsed = Schedule::from_rrule_line(times, start).unwrap();
    assert_eq!(parsed.to_rrule_line().as_deref(), Some(times));
    assert_eq!(
        parsed.next_occurrence(start),
        Some(utc(2026, 1, 1, 9, 30, 15))
    );
}

#[test]
fn rrule_until_date_only_includes_the_whole_day() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = Schedule::from_rrule_line("FREQ=DAILY;UNTIL=20260103", start).unwrap();
    assert_eq!(
        s.to_rrule_line().as_deref(),
        Some("FREQ=DAILY;UNTIL=20260103T235959Z")
    );
    assert_eq!(
        s.occurring_between(start, utc(2026, 1, 10, 0, 0, 0)),
        vec![
            utc(2026, 1, 1, 0, 0, 0),
            utc(2026, 1, 2, 0, 0, 0),
            utc(2026, 1, 3, 0, 0, 0),
        ]
    );

    let noon_start = utc(2026, 1, 1, 12, 0, 0);
    let noon = Schedule::from_rrule_line("FREQ=DAILY;UNTIL=20260103", noon_start).unwrap();
    assert_eq!(
        noon.occurrences(noon_start, 10),
        vec![utc(2026, 1, 2, 12, 0, 0), utc(2026, 1, 3, 12, 0, 0),]
    );
}

#[test]
fn rrule_byyearday_and_yearly_month_day() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let line = "FREQ=YEARLY;BYYEARDAY=100;COUNT=2";
    let s = Schedule::from_rrule_line(line, start).unwrap();
    assert_eq!(s.to_rrule_line().as_deref(), Some(line));
    assert_eq!(
        s.occurrences(start, 2),
        vec![utc(2026, 4, 10, 0, 0, 0), utc(2027, 4, 10, 0, 0, 0)]
    );

    let leap = Schedule::from_rrule_line("FREQ=YEARLY;BYMONTHDAY=29;BYMONTH=2", start).unwrap();
    assert_eq!(
        leap.to_rrule_line().as_deref(),
        Some("FREQ=YEARLY;BYMONTHDAY=29;BYMONTH=2")
    );
    assert_eq!(
        leap.occurrences(start, 2),
        vec![utc(2028, 2, 29, 0, 0, 0), utc(2032, 2, 29, 0, 0, 0)]
    );

    let wkst = Schedule::from_rrule_line("FREQ=WEEKLY;WKST=MO;BYDAY=MO", start).unwrap();
    assert_eq!(
        wkst.to_rrule_line().as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO")
    );
}

#[test]
fn to_rrule_from_builder_is_canonical() {
    assert_eq!(
        Rule::weekly()
            .interval(2)
            .day_of_week(Weekday::Fri)
            .day_of_week(Weekday::Mon)
            .count(5)
            .to_rrule(),
        "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,FR;COUNT=5"
    );
    assert_eq!(
        Rule::monthly()
            .nth_day_of_week(2, Weekday::Tue)
            .day_of_month(-1)
            .month_of_year(12)
            .month_of_year(1)
            .hour_of_day(9)
            .minute_of_hour(30)
            .second_of_minute(0)
            .until(utc(2027, 1, 1, 0, 0, 0))
            .to_rrule(),
        "FREQ=MONTHLY;BYDAY=+2TU;BYMONTHDAY=-1;BYMONTH=1,12;BYHOUR=9;BYMINUTE=30;BYSECOND=0;UNTIL=20270101T000000Z"
    );
    assert_eq!(
        Rule::secondly().interval(5).to_rrule(),
        "FREQ=SECONDLY;INTERVAL=5"
    );
    assert_eq!(Rule::minutely().to_rrule(), "FREQ=MINUTELY");
    assert_eq!(Rule::yearly().to_rrule(), "FREQ=YEARLY");
    assert_eq!(
        Rule::daily()
            .day_of_week(Weekday::Wed)
            .day_of_week(Weekday::Mon)
            .to_rrule(),
        "FREQ=DAILY;BYDAY=MO,WE"
    );
}

#[test]
fn schedule_validate_and_accessors() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let empty = Schedule::new(start);
    assert_eq!(empty.validate(), Err(IceCubeError::NoRules));
    assert_eq!(empty.next_occurrence(start), None);
    assert_eq!(empty.previous_occurrence(utc(2026, 2, 1, 0, 0, 0)), None);
    assert_eq!(empty.occurrences(start, 3), Vec::<DateTime<Utc>>::new());
    assert_eq!(
        empty.occurring_between(start, utc(2026, 2, 1, 0, 0, 0)),
        Vec::<DateTime<Utc>>::new()
    );
    assert_eq!(empty.to_rrule_line(), None);
    assert_eq!(empty.start(), start);
    assert!(empty.rules().is_empty());

    let mut s = build(start, Rule::daily().interval(2)).unwrap();
    assert_eq!(s.validate(), Ok(()));
    assert_eq!(s.rules().len(), 1);
    assert_eq!(s.rules()[0].frequency(), Frequency::Daily);
    assert_eq!(s.rules()[0].interval_value(), 2);

    s.add_exception(utc(2026, 1, 3, 0, 0, 0));
    s.add_exception(utc(2026, 1, 3, 0, 0, 0));
    s.add_exception(utc(2026, 1, 1, 0, 0, 0));
    assert_eq!(
        s.exceptions(),
        &[utc(2026, 1, 1, 0, 0, 0), utc(2026, 1, 3, 0, 0, 0)]
    );

    let two = s.rule(Rule::weekly()).unwrap();
    assert_eq!(two.rules().len(), 2);
    assert_eq!(two.to_rrule_line(), None);
}

#[test]
fn rule_validation_errors() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    assert_eq!(
        build(start, Rule::daily().interval(0)),
        Err(IceCubeError::InvalidInterval(0))
    );
    assert_eq!(
        build(start, Rule::daily().day_of_month(0)),
        Err(IceCubeError::InvalidDayOfMonth(0))
    );
    assert_eq!(
        build(start, Rule::daily().day_of_month(32)),
        Err(IceCubeError::InvalidDayOfMonth(32))
    );
    assert_eq!(
        build(start, Rule::daily().day_of_month(-32)),
        Err(IceCubeError::InvalidDayOfMonth(-32))
    );
    assert_eq!(
        build(start, Rule::yearly().day_of_year(0)),
        Err(IceCubeError::InvalidDayOfYear(0))
    );
    assert_eq!(
        build(start, Rule::yearly().day_of_year(367)),
        Err(IceCubeError::InvalidDayOfYear(367))
    );
    assert_eq!(
        build(start, Rule::daily().month_of_year(0)),
        Err(IceCubeError::InvalidMonth(0))
    );
    assert_eq!(
        build(start, Rule::daily().month_of_year(13)),
        Err(IceCubeError::InvalidMonth(13))
    );
    assert_eq!(
        build(start, Rule::daily().hour_of_day(24)),
        Err(IceCubeError::InvalidHour(24))
    );
    assert_eq!(
        build(start, Rule::daily().minute_of_hour(60)),
        Err(IceCubeError::InvalidMinute(60))
    );
    assert_eq!(
        build(start, Rule::daily().second_of_minute(60)),
        Err(IceCubeError::InvalidSecond(60))
    );
    assert_eq!(
        build(start, Rule::daily().count(0)),
        Err(IceCubeError::InvalidCount(0))
    );
    assert_eq!(
        build(start, Rule::monthly().nth_day_of_week(0, Weekday::Mon)),
        Err(IceCubeError::InvalidOrdinal(0))
    );
    assert_eq!(
        build(start, Rule::monthly().nth_day_of_week(6, Weekday::Mon)),
        Err(IceCubeError::InvalidOrdinal(6))
    );
    assert_eq!(
        build(start, Rule::monthly().nth_day_of_week(-6, Weekday::Mon)),
        Err(IceCubeError::InvalidOrdinal(-6))
    );
}

#[test]
fn unsupported_modifier_combinations_are_rejected() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let cases = [
        (
            Rule::weekly().nth_day_of_week(2, Weekday::Tue),
            Frequency::Weekly,
            "nth_day_of_week",
        ),
        (
            Rule::daily().nth_day_of_week(1, Weekday::Mon),
            Frequency::Daily,
            "nth_day_of_week",
        ),
        (
            Rule::yearly().nth_day_of_week(1, Weekday::Mon),
            Frequency::Yearly,
            "nth_day_of_week",
        ),
        (
            Rule::monthly().day_of_year(1),
            Frequency::Monthly,
            "day_of_year",
        ),
        (
            Rule::weekly().day_of_year(1),
            Frequency::Weekly,
            "day_of_year",
        ),
        (
            Rule::daily().day_of_year(1),
            Frequency::Daily,
            "day_of_year",
        ),
        (
            Rule::secondly().day_of_week(Weekday::Mon),
            Frequency::Secondly,
            "day_of_week",
        ),
        (
            Rule::minutely().day_of_month(1),
            Frequency::Minutely,
            "day_of_month",
        ),
        (
            Rule::hourly().month_of_year(1),
            Frequency::Hourly,
            "month_of_year",
        ),
    ];
    for (rule, frequency, modifier) in cases {
        assert_eq!(
            build(start, rule),
            Err(IceCubeError::UnsupportedModifier {
                frequency,
                modifier
            })
        );
    }
}

#[test]
fn boundary_values_are_accepted() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    assert!(build(start, Rule::daily().day_of_month(-31)).is_ok());
    assert!(build(start, Rule::daily().day_of_month(31)).is_ok());
    assert!(build(start, Rule::yearly().day_of_year(366)).is_ok());
    assert!(build(start, Rule::daily().month_of_year(12)).is_ok());
    assert!(build(start, Rule::daily().hour_of_day(23)).is_ok());
    assert!(build(start, Rule::daily().minute_of_hour(59)).is_ok());
    assert!(build(start, Rule::daily().second_of_minute(59)).is_ok());
    assert!(build(start, Rule::daily().count(1)).is_ok());
    assert!(build(start, Rule::monthly().nth_day_of_week(5, Weekday::Sun)).is_ok());
    assert!(build(start, Rule::monthly().nth_day_of_week(-5, Weekday::Sun)).is_ok());
    assert!(build(start, Rule::daily().interval(1)).is_ok());
}

#[test]
fn rrule_parse_errors() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let invalid = [
        "",
        "RRULE:",
        "INTERVAL=2",
        "FREQ=SOMETIMES",
        "FREQ=WEEKLY;WKST=SU",
        "FREQ=DAILY;UNTIL=notadate",
        "FREQ=DAILY;UNTIL=20261340",
        "FREQ=DAILY;UNTIL=20260101T120000",
        "FREQ=DAILY;BYDAY=XX",
        "FREQ=DAILY;BYDAY=+2",
        "FREQ=DAILY;FREQ=WEEKLY",
        "FREQ=DAILY;INTERVAL=abc",
        "FREQ=DAILY;NOEQUALSSIGN",
        "FREQ=DAILY;;COUNT=2",
        "FREQ=DAILY=1",
        "FREQ=DAILY;BYMONTH=",
        "ééééééé",
    ];
    for line in invalid {
        let result = Schedule::from_rrule_line(line, start);
        assert!(
            matches!(result, Err(IceCubeError::InvalidRrule(_))),
            "expected InvalidRrule for {line:?}, got {result:?}"
        );
    }
    assert_eq!(
        Schedule::from_rrule_line("FREQ=DAILY;BYWEEKNO=1", start),
        Err(IceCubeError::UnsupportedRruleKey("BYWEEKNO".to_string()))
    );
    assert_eq!(
        Schedule::from_rrule_line("FREQ=DAILY;COUNT=0", start),
        Err(IceCubeError::InvalidCount(0))
    );
    assert_eq!(
        Schedule::from_rrule_line("FREQ=DAILY;BYHOUR=24", start),
        Err(IceCubeError::InvalidHour(24))
    );
    assert_eq!(
        Schedule::from_rrule_line("FREQ=DAILY;BYMONTHDAY=0", start),
        Err(IceCubeError::InvalidDayOfMonth(0))
    );
    assert_eq!(
        Schedule::from_rrule_line("FREQ=WEEKLY;BYDAY=+2TU", start),
        Err(IceCubeError::UnsupportedModifier {
            frequency: Frequency::Weekly,
            modifier: "nth_day_of_week"
        })
    );
    assert_eq!(
        Schedule::from_rrule_line("FREQ=MONTHLY;BYYEARDAY=5", start),
        Err(IceCubeError::UnsupportedModifier {
            frequency: Frequency::Monthly,
            modifier: "day_of_year"
        })
    );
}

#[test]
fn impossible_yearly_and_weekly_rules_return_none() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let feb_30 = build(start, Rule::yearly().month_of_year(2).day_of_month(30)).unwrap();
    assert_eq!(feb_30.next_occurrence(start), None);
    assert_eq!(feb_30.occurrences(start, 2), Vec::<DateTime<Utc>>::new());

    let never_leap = build(
        utc(2001, 1, 1, 0, 0, 0),
        Rule::yearly()
            .interval(100)
            .month_of_year(2)
            .day_of_month(29),
    )
    .unwrap();
    assert_eq!(never_leap.next_occurrence(utc(2001, 1, 1, 0, 0, 0)), None);

    let weekly_feb_30 = build(
        start,
        Rule::weekly()
            .day_of_week(Weekday::Mon)
            .month_of_year(2)
            .day_of_month(30),
    )
    .unwrap();
    assert_eq!(weekly_feb_30.next_occurrence(start), None);
    assert_eq!(
        weekly_feb_30.previous_occurrence(utc(2030, 1, 1, 0, 0, 0)),
        None
    );
}

#[test]
fn monthly_previous_across_year_boundary() {
    let start = utc(2026, 11, 30, 12, 0, 0);
    let s = build(start, Rule::monthly().day_of_month(-1)).unwrap();
    assert_eq!(
        s.previous_occurrence(utc(2027, 2, 1, 0, 0, 0)),
        Some(utc(2027, 1, 31, 12, 0, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2027, 1, 1, 0, 0, 0)),
        Some(utc(2026, 12, 31, 12, 0, 0))
    );
    assert_eq!(
        s.previous_occurrence(utc(2026, 12, 31, 12, 0, 0)),
        Some(start)
    );
    assert_eq!(s.previous_occurrence(start), None);
}

#[test]
fn yearly_interval_two_with_month_and_day() {
    let start = utc(2026, 1, 1, 0, 0, 0);
    let s = build(
        start,
        Rule::yearly().interval(2).month_of_year(5).day_of_month(17),
    )
    .unwrap();
    assert_eq!(
        s.occurrences(start, 3),
        vec![
            utc(2026, 5, 17, 0, 0, 0),
            utc(2028, 5, 17, 0, 0, 0),
            utc(2030, 5, 17, 0, 0, 0),
        ]
    );
}

#[test]
fn rrule_parse_trims_spaces_and_handles_lowercase() {
    let start = utc(2026, 1, 5, 9, 0, 0);
    let s = Schedule::from_rrule_line(
        "  RRULE: freq = weekly ; byday = mo , we ; interval = 1 ; count = 3  ",
        start,
    )
    .unwrap();
    assert_eq!(
        s.to_rrule_line().as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO,WE;COUNT=3")
    );
    // Start (Monday Jan 5) is occurrence #1 of count=3.
    assert_eq!(
        s.occurrences(start, 5),
        vec![utc(2026, 1, 7, 9, 0, 0), utc(2026, 1, 12, 9, 0, 0)]
    );
}

#[test]
fn builder_normalizes_duplicates_and_range_edges() {
    let start = utc(2026, 1, 5, 9, 0, 0);
    let rule = Rule::weekly()
        .day_of_week(Weekday::Fri)
        .day_of_week(Weekday::Mon)
        .day_of_week(Weekday::Mon)
        .hour_of_day(20)
        .hour_of_day(8)
        .hour_of_day(8);
    assert_eq!(rule.to_rrule(), "FREQ=WEEKLY;BYDAY=MO,FR;BYHOUR=8,20");
    let s = build(start, rule).unwrap();
    assert_eq!(
        s.rules()[0].to_rrule(),
        "FREQ=WEEKLY;BYDAY=MO,FR;BYHOUR=8,20"
    );

    let daily = build(start, Rule::daily()).unwrap();
    assert!(daily.occurrences(start, 0).is_empty());
    assert_eq!(daily.occurring_between(start, start), vec![start]);
    assert!(daily
        .occurring_between(utc(2026, 1, 6, 0, 0, 0), start)
        .is_empty());

    let until = build(start, Rule::daily().until(utc(2026, 1, 8, 9, 0, 0))).unwrap();
    assert_eq!(
        until.previous_occurrence(utc(2026, 1, 10, 0, 0, 0)),
        Some(utc(2026, 1, 8, 9, 0, 0))
    );
    assert_eq!(until.next_occurrence(utc(2026, 1, 8, 9, 0, 0)), None);
}
