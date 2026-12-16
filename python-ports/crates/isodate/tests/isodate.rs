use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, NaiveTime, TimeZone, Timelike};
use isodate::{
    date_isoformat, datetime_isoformat, duration_isoformat, interval_isoformat, parse_date,
    parse_datetime, parse_duration, parse_interval, parse_time, time_isoformat, Interval,
    IsoDuration, IsodateError,
};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn time(hour: u32, minute: u32, second: u32, nano: u32) -> NaiveTime {
    NaiveTime::from_hms_nano_opt(hour, minute, second, nano).unwrap()
}

#[allow(clippy::too_many_arguments)]
fn stamp(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    nano: u32,
    offset_seconds: i32,
) -> DateTime<FixedOffset> {
    let offset = FixedOffset::east_opt(offset_seconds).unwrap();
    offset
        .with_ymd_and_hms(year, month, day, hour, minute, second)
        .single()
        .unwrap()
        .with_nanosecond(nano)
        .unwrap()
}

fn assert_parser_error<T: std::fmt::Debug>(result: Result<T, IsodateError>) {
    match result {
        Err(IsodateError::ParserError(_)) => {}
        other => panic!("expected ParserError, got {other:?}"),
    }
}

fn assert_iso_error<T: std::fmt::Debug>(result: Result<T, IsodateError>) {
    match result {
        Err(IsodateError::ISO8601Error(_)) => {}
        other => panic!("expected ISO8601Error, got {other:?}"),
    }
}

#[test]
fn parse_dates_extended_and_basic() {
    assert_eq!(parse_date("2024-01-31").unwrap(), date(2024, 1, 31));
    assert_eq!(parse_date("20240131").unwrap(), date(2024, 1, 31));
    assert_eq!(parse_date("2024-02-29").unwrap(), date(2024, 2, 29));
    assert_eq!(parse_date("20240229").unwrap(), date(2024, 2, 29));
    assert_eq!(parse_date("0001-01-01").unwrap(), date(1, 1, 1));
    assert_eq!(parse_date("9999-12-31").unwrap(), date(9999, 12, 31));
    assert_eq!(parse_date("2024-12-01").unwrap(), date(2024, 12, 1));
}

#[test]
fn date_isoformat_extended() {
    assert_eq!(date_isoformat(&date(2024, 1, 31)), "2024-01-31");
    assert_eq!(date_isoformat(&date(2024, 2, 29)), "2024-02-29");
    assert_eq!(date_isoformat(&date(42, 3, 5)), "0042-03-05");
    assert_eq!(date_isoformat(&date(9999, 12, 31)), "9999-12-31");
    // Round trip through both accepted forms.
    for text in ["2024-01-31", "2024-02-29", "0001-01-01", "9999-12-31"] {
        let parsed = parse_date(text).unwrap();
        assert_eq!(date_isoformat(&parsed), text);
        let basic = text.replace('-', "");
        assert_eq!(parse_date(&basic).unwrap(), parsed);
    }
}

#[test]
fn parse_date_rejects_bad_syntax() {
    assert_parser_error(parse_date(""));
    assert_parser_error(parse_date("2024-1-1"));
    assert_parser_error(parse_date("2024-01-1"));
    assert_parser_error(parse_date("2024/01/01"));
    assert_parser_error(parse_date("2024-01"));
    assert_parser_error(parse_date("202401011"));
    assert_parser_error(parse_date("2024-01-01T00:00:00"));
    assert_parser_error(parse_date(" 2024-01-01"));
    assert_parser_error(parse_date("2024-01-01 "));
    assert_parser_error(parse_date("2024-0a-01"));
    assert_parser_error(parse_date("20２4-01-01"));
    assert_eq!(parse_date("20240101").unwrap(), date(2024, 1, 1));
}

#[test]
fn parse_date_rejects_impossible_calendar_dates() {
    assert_iso_error(parse_date("2023-02-29"));
    assert_iso_error(parse_date("20230229"));
    assert_iso_error(parse_date("2024-02-30"));
    assert_iso_error(parse_date("2024-13-01"));
    assert_iso_error(parse_date("2024-00-10"));
    assert_iso_error(parse_date("2024-01-00"));
    assert_iso_error(parse_date("2024-01-32"));
    assert_iso_error(parse_date("2024-04-31"));
    assert_iso_error(parse_date("1900-02-29"));
    assert_eq!(parse_date("2000-02-29").unwrap(), date(2000, 2, 29));
}

#[test]
fn date_isoformat_extreme_years_and_offset_seconds() {
    let old = NaiveDate::from_ymd_opt(-1, 12, 31).unwrap();
    assert_eq!(date_isoformat(&old), "-1-12-31");
    let far = date(10000, 1, 1);
    assert_eq!(date_isoformat(&far), "10000-01-01");
    // Years outside 0000..=9999 are not accepted by the four-digit parser.
    assert_parser_error(parse_date("-1-12-31"));

    // Formatting writes only hours and minutes for offsets with seconds.
    let offset = FixedOffset::east_opt(3_661).unwrap();
    let stamp = offset
        .with_ymd_and_hms(2024, 1, 31, 9, 30, 0)
        .single()
        .unwrap();
    assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:00+01:01");
}

#[test]
fn parse_time_extended_forms() {
    assert_eq!(parse_time("12:30:45").unwrap(), time(12, 30, 45, 0));
    assert_eq!(parse_time("12:30").unwrap(), time(12, 30, 0, 0));
    assert_eq!(parse_time("12").unwrap(), time(12, 0, 0, 0));
    assert_eq!(parse_time("00").unwrap(), time(0, 0, 0, 0));
    assert_eq!(parse_time("23:59:59").unwrap(), time(23, 59, 59, 0));
    assert_eq!(parse_time("09:05:07").unwrap(), time(9, 5, 7, 0));
}

#[test]
fn parse_time_basic_forms() {
    assert_eq!(parse_time("123045").unwrap(), time(12, 30, 45, 0));
    assert_eq!(parse_time("000000").unwrap(), time(0, 0, 0, 0));
    assert_eq!(parse_time("235959").unwrap(), time(23, 59, 59, 0));
    assert_eq!(
        parse_time("123045.5").unwrap(),
        time(12, 30, 45, 500_000_000)
    );
    assert_eq!(
        parse_time("093015.25").unwrap(),
        time(9, 30, 15, 250_000_000)
    );
}

#[test]
fn parse_time_fractional_seconds() {
    assert_eq!(
        parse_time("12:30:45.5").unwrap(),
        time(12, 30, 45, 500_000_000)
    );
    assert_eq!(
        parse_time("12:30:45.123").unwrap(),
        time(12, 30, 45, 123_000_000)
    );
    assert_eq!(
        parse_time("12:30:45.123456").unwrap(),
        time(12, 30, 45, 123_456_000)
    );
    assert_eq!(
        parse_time("12:30:45.000000001").unwrap(),
        time(12, 30, 45, 1)
    );
    assert_eq!(
        parse_time("12:30:45.500").unwrap(),
        time(12, 30, 45, 500_000_000)
    );
    assert_eq!(
        parse_time("23:59:59.999999999").unwrap(),
        time(23, 59, 59, 999_999_999)
    );
    assert_eq!(
        parse_time("12:30:45.123456789").unwrap(),
        time(12, 30, 45, 123_456_789)
    );
}

#[test]
fn parse_time_rejects_bad_syntax_and_ranges() {
    assert_parser_error(parse_time(""));
    assert_parser_error(parse_time("1230"));
    assert_parser_error(parse_time("12:3:45"));
    assert_parser_error(parse_time("1:30:45"));
    assert_parser_error(parse_time("12:30:45:00"));
    assert_parser_error(parse_time("ab:cd"));
    assert_parser_error(parse_time("12:30:45."));
    assert_parser_error(parse_time("12:30:45.1234567890"));
    assert_parser_error(parse_time("12:30.5"));
    assert_parser_error(parse_time("12.5"));
    assert_parser_error(parse_time("12:30:45,5"));
    assert_parser_error(parse_time("12:30:45Z"));
    assert_parser_error(parse_time(" 12:30:45"));
    assert_parser_error(parse_time("12:30:45 "));
    assert_parser_error(parse_time("12:30:45.5.6"));

    assert_iso_error(parse_time("24:00"));
    assert_iso_error(parse_time("24:00:00"));
    assert_iso_error(parse_time("240000"));
    assert_iso_error(parse_time("25:00:00"));
    assert_iso_error(parse_time("12:60"));
    assert_iso_error(parse_time("12:60:00"));
    assert_iso_error(parse_time("12:30:60"));
    assert_iso_error(parse_time("12:30:61"));
    assert_iso_error(parse_time("23:59:60"));
}

#[test]
fn time_isoformat_trims_and_formats() {
    assert_eq!(time_isoformat(&time(12, 30, 0, 0)), "12:30:00");
    assert_eq!(time_isoformat(&time(9, 5, 7, 0)), "09:05:07");
    assert_eq!(time_isoformat(&time(0, 0, 0, 0)), "00:00:00");
    assert_eq!(time_isoformat(&time(12, 30, 45, 500_000_000)), "12:30:45.5");
    assert_eq!(
        time_isoformat(&time(12, 30, 45, 123_000_000)),
        "12:30:45.123"
    );
    assert_eq!(
        time_isoformat(&time(12, 30, 45, 123_456_000)),
        "12:30:45.123456"
    );
    assert_eq!(time_isoformat(&time(12, 30, 45, 1)), "12:30:45.000000001");
    assert_eq!(
        time_isoformat(&time(23, 59, 59, 999_999_999)),
        "23:59:59.999999999"
    );
}

#[test]
fn time_round_trips() {
    for text in [
        "00:00:00",
        "09:05:07",
        "12:30",
        "12:30:45",
        "12:30:45.5",
        "12:30:45.123456",
        "23:59:59.999999999",
        "093015.25",
    ] {
        let parsed = parse_time(text).unwrap();
        let formatted = time_isoformat(&parsed);
        assert_eq!(parse_time(&formatted).unwrap(), parsed, "text={text}");
    }
}

#[test]
fn parse_datetime_utc_forms() {
    let expected = stamp(2024, 1, 31, 9, 30, 0, 0, 0);
    assert_eq!(parse_datetime("2024-01-31T09:30:00Z").unwrap(), expected);
    assert_eq!(parse_datetime("2024-01-31T09:30:00z").unwrap(), expected);
    assert_eq!(parse_datetime("2024-01-31T09:30:00").unwrap(), expected);
    assert_eq!(
        parse_datetime("2024-01-31T09:30:00+00:00").unwrap(),
        expected
    );
    assert_eq!(
        parse_datetime("2024-01-31T09:30:00-00:00").unwrap(),
        expected
    );
    assert_eq!(
        parse_datetime("2024-01-31T09:30:00+0000").unwrap(),
        expected
    );
    assert_eq!(parse_datetime("20240131T093000Z").unwrap(), expected);
    assert_eq!(parse_datetime("20240131T093000").unwrap(), expected);
    assert_eq!(parse_datetime("2024-01-31T09:30Z").unwrap(), expected);
    let nine_oclock = stamp(2024, 1, 31, 9, 0, 0, 0, 0);
    assert_eq!(parse_datetime("2024-01-31T09Z").unwrap(), nine_oclock);
    assert_eq!(parse_datetime("2024-01-31T09").unwrap(), nine_oclock);
    assert_eq!(datetime_isoformat(&expected), "2024-01-31T09:30:00+00:00");
    assert_eq!(
        datetime_isoformat(&nine_oclock),
        "2024-01-31T09:00:00+00:00"
    );
}

#[test]
fn parse_datetime_offsets() {
    let plus_two = parse_datetime("2024-07-01T12:00:00+02:00").unwrap();
    assert_eq!(plus_two.offset().local_minus_utc(), 7_200);
    assert_eq!(plus_two.hour(), 12);
    assert_eq!(datetime_isoformat(&plus_two), "2024-07-01T12:00:00+02:00");
    assert_eq!(
        plus_two.naive_local(),
        stamp(2024, 7, 1, 12, 0, 0, 0, 0).naive_local()
    );

    let compact = parse_datetime("2024-07-01T12:00:00+0530").unwrap();
    assert_eq!(compact.offset().local_minus_utc(), 19_800);
    assert_eq!(datetime_isoformat(&compact), "2024-07-01T12:00:00+05:30");

    let negative = parse_datetime("2024-07-01T12:00:00-05:30").unwrap();
    assert_eq!(negative.offset().local_minus_utc(), -19_800);
    assert_eq!(datetime_isoformat(&negative), "2024-07-01T12:00:00-05:30");

    let negative_compact = parse_datetime("20240701T120000-0330").unwrap();
    assert_eq!(negative_compact.offset().local_minus_utc(), -12_600);
    assert_eq!(
        datetime_isoformat(&negative_compact),
        "2024-07-01T12:00:00-03:30"
    );

    let max_positive = parse_datetime("2024-01-01T00:00:00+23:59").unwrap();
    assert_eq!(max_positive.offset().local_minus_utc(), 86_340);
    assert_eq!(
        datetime_isoformat(&max_positive),
        "2024-01-01T00:00:00+23:59"
    );

    let max_negative = parse_datetime("2024-01-01T00:00:00-23:59").unwrap();
    assert_eq!(max_negative.offset().local_minus_utc(), -86_340);
    assert_eq!(
        datetime_isoformat(&max_negative),
        "2024-01-01T00:00:00-23:59"
    );
}

#[test]
fn parse_datetime_fractional_seconds() {
    let parsed = parse_datetime("2024-01-31T09:30:00.5Z").unwrap();
    assert_eq!(parsed.nanosecond(), 500_000_000);
    assert_eq!(datetime_isoformat(&parsed), "2024-01-31T09:30:00.5+00:00");

    let parsed = parse_datetime("20240131T093000.250+0100").unwrap();
    assert_eq!(parsed.nanosecond(), 250_000_000);
    assert_eq!(datetime_isoformat(&parsed), "2024-01-31T09:30:00.25+01:00");

    let parsed = parse_datetime("2024-02-29T23:59:59.123456789-08:00").unwrap();
    assert_eq!(parsed.nanosecond(), 123_456_789);
    assert_eq!(
        datetime_isoformat(&parsed),
        "2024-02-29T23:59:59.123456789-08:00"
    );
}

#[test]
fn parse_datetime_rejects_bad_input() {
    assert_parser_error(parse_datetime(""));
    assert_parser_error(parse_datetime("2024-01-31"));
    assert_parser_error(parse_datetime("2024-01-31 09:30:00"));
    assert_parser_error(parse_datetime("2024-01-31T"));
    assert_parser_error(parse_datetime("T09:30:00Z"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+2:00"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+02:0"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+020"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+02:00:00"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+02:00Z"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00ZZ"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00+"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00-"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00 Z"));
    assert_parser_error(parse_datetime("2024-01-31t09:30:00Z"));
    assert_parser_error(parse_datetime("2024-01-31T09:30:00Z "));
    assert_parser_error(parse_datetime("2024-01-31TT09:30:00Z"));

    assert_iso_error(parse_datetime("2024-01-31T25:00:00Z"));
    assert_iso_error(parse_datetime("2024-01-31T24:00:00Z"));
    assert_iso_error(parse_datetime("2024-01-31T09:60:00Z"));
    assert_iso_error(parse_datetime("2024-01-31T09:30:61Z"));
    assert_iso_error(parse_datetime("2024-01-31T09:30:00+24:00"));
    assert_iso_error(parse_datetime("2024-01-31T09:30:00-24:00"));
    assert_iso_error(parse_datetime("2024-01-31T09:30:00+02:60"));
    assert_iso_error(parse_datetime("2023-02-29T00:00:00Z"));
    assert_iso_error(parse_datetime("2024-13-01T00:00:00Z"));
}

#[test]
fn datetime_isoformat_formatting() {
    assert_eq!(
        datetime_isoformat(&stamp(2024, 1, 31, 9, 30, 0, 0, 0)),
        "2024-01-31T09:30:00+00:00"
    );
    assert_eq!(
        datetime_isoformat(&stamp(2024, 1, 31, 9, 30, 15, 500_000_000, 7200)),
        "2024-01-31T09:30:15.5+02:00"
    );
    assert_eq!(
        datetime_isoformat(&stamp(42, 3, 5, 7, 8, 9, 0, -19_800)),
        "0042-03-05T07:08:09-05:30"
    );
    assert_eq!(
        datetime_isoformat(&stamp(2024, 12, 31, 23, 59, 59, 0, 86_340)),
        "2024-12-31T23:59:59+23:59"
    );
}

#[test]
fn datetime_round_trips() {
    for text in [
        "2024-01-31T09:30:00+00:00",
        "2024-01-31T09:30:00+02:00",
        "2024-01-31T09:30:00-05:30",
        "2024-01-31T09:30:00.5+00:00",
        "2024-02-29T23:59:59.123456789-08:00",
        "2024-12-31T23:59:59+23:59",
    ] {
        let parsed = parse_datetime(text).unwrap();
        let formatted = datetime_isoformat(&parsed);
        assert_eq!(formatted, text);
        assert_eq!(parse_datetime(&formatted).unwrap(), parsed);
    }
}

#[test]
fn parse_duration_full_and_parts() {
    let full = parse_duration("P1Y2M3W4DT5H6M7S").unwrap();
    assert_eq!(full.years, 1);
    assert_eq!(full.months, 2);
    assert_eq!(full.weeks, 3);
    assert_eq!(full.days, 4);
    assert_eq!(full.hours, 5);
    assert_eq!(full.minutes, 6);
    assert_eq!(full.seconds, 7.0);
    assert!(!full.negative);

    let years = parse_duration("P1Y").unwrap();
    assert_eq!((years.years, years.months, years.days), (1, 0, 0));
    let months = parse_duration("P2M").unwrap();
    assert_eq!((months.months, months.minutes), (2, 0));
    let weeks = parse_duration("P3W").unwrap();
    assert_eq!(weeks.weeks, 3);
    let days = parse_duration("P4D").unwrap();
    assert_eq!(days.days, 4);
    let hours = parse_duration("PT5H").unwrap();
    assert_eq!((hours.hours, hours.days), (5, 0));
    let minutes = parse_duration("PT6M").unwrap();
    assert_eq!((minutes.minutes, minutes.months), (6, 0));
    let seconds = parse_duration("PT7S").unwrap();
    assert_eq!(seconds.seconds, 7.0);
    let month_then_minute = parse_duration("P1MT1M").unwrap();
    assert_eq!(month_then_minute.months, 1);
    assert_eq!(month_then_minute.minutes, 1);
}

#[test]
fn parse_duration_sign_and_zero() {
    let negative = parse_duration("-P1D").unwrap();
    assert!(negative.negative);
    assert_eq!(negative.days, 1);
    assert!(!negative.is_zero());

    let negative_time = parse_duration("-PT0.5S").unwrap();
    assert!(negative_time.negative);
    assert_eq!(negative_time.seconds, 0.5);

    let zero = parse_duration("P0D").unwrap();
    assert!(zero.is_zero());
    assert_eq!(zero, IsoDuration::new());

    assert!(parse_duration("PT0S").unwrap().is_zero());
    assert!(parse_duration("P0Y0M0W0DT0H0M0S").unwrap().is_zero());
    assert!(parse_duration("-P0D").unwrap().is_zero());
    assert!(parse_duration("-P0D").unwrap().negative);
}

#[test]
fn parse_duration_fractional_seconds() {
    assert_eq!(parse_duration("PT1.5S").unwrap().seconds, 1.5);
    assert_eq!(parse_duration("PT1,5S").unwrap().seconds, 1.5);
    assert_eq!(parse_duration("PT0.001S").unwrap().seconds, 0.001);
    assert_eq!(parse_duration("PT1.250S").unwrap().seconds, 1.25);
    assert_eq!(parse_duration("P1DT12.5S").unwrap().seconds, 12.5);
    assert_eq!(parse_duration("PT0,5S").unwrap().seconds, 0.5);
    assert_eq!(parse_duration("PT0S").unwrap().seconds, 0.0);
}

#[test]
fn parse_duration_rejects_fractions_on_other_components() {
    assert_parser_error(parse_duration("P0.5D"));
    assert_parser_error(parse_duration("P1.5Y"));
    assert_parser_error(parse_duration("P1,5M"));
    assert_parser_error(parse_duration("P1.5W"));
    assert_parser_error(parse_duration("PT1.5H"));
    assert_parser_error(parse_duration("PT1.5M"));
    // Seconds are only valid after T.
    assert_parser_error(parse_duration("P1.5S"));
}

#[test]
fn parse_duration_rejects_bad_syntax() {
    for bad in [
        "",
        "P",
        "PT",
        "-P",
        "-PT",
        "-",
        "1D",
        "+P1D",
        "p1d",
        "P1d",
        "Pt1H",
        "P1X",
        "P1DT",
        "P1D2Y",
        "P1M1Y",
        "P1D1D",
        "PT1S2M",
        "PT1H1H",
        "P1W2W",
        "PT1.5",
        "PT.5S",
        "PT1.S",
        "PT1,,5S",
        "P1DT2HT3M",
        "PT1D",
        "P1H",
        "P1S",
        "PT1Y",
        "PT1W",
        "PT1D5H",
        "P 1D",
        " P1D",
        "P1D ",
        "P1DT 2H",
        "--P1D",
        "P-1D",
        "TP1D",
        "P1Y2M3W4DT5H6M7S8",
    ] {
        assert_parser_error(parse_duration(bad));
    }
}

#[test]
fn parse_duration_rejects_overflow_and_non_finite_seconds() {
    assert_iso_error(parse_duration("P9223372036854775808D"));
    assert_iso_error(parse_duration("PT9223372036854775808H"));
    let huge_seconds = format!("PT{}S", "9".repeat(400));
    assert_iso_error(parse_duration(&huge_seconds));
    let huge_with_fraction = format!("PT{}.5S", "9".repeat(400));
    assert_iso_error(parse_duration(&huge_with_fraction));
    // i64::MAX itself fits; conversion to chrono::Duration later returns None.
    let max_days = parse_duration("P9223372036854775807D").unwrap();
    assert_eq!(max_days.days, i64::MAX);
    assert_eq!(max_days.to_chrono_duration(), None);
    assert_eq!(duration_isoformat(&max_days), "P9223372036854775807D");
}

#[test]
fn duration_isoformat_is_canonical() {
    let check = |text: &str, expected: &str| {
        let parsed = parse_duration(text).unwrap();
        assert_eq!(duration_isoformat(&parsed), expected, "input={text}");
    };
    check("P1Y2M3W4DT5H6M7S", "P1Y2M3W4DT5H6M7S");
    check("P1Y", "P1Y");
    check("P2M", "P2M");
    check("P3W", "P3W");
    check("P4D", "P4D");
    check("PT5H", "PT5H");
    check("PT6M", "PT6M");
    check("PT7S", "PT7S");
    check("PT1.50S", "PT1.5S");
    check("PT1,5S", "PT1.5S");
    check("PT1.0S", "PT1S");
    check("PT0.500S", "PT0.5S");
    check("P1DT0H30M", "P1DT30M");
    check("P0Y0M0W0DT1H0M0.5S", "PT1H0.5S");
    check("-P2DT3H", "-P2DT3H");
    check("-PT0.5S", "-PT0.5S");
    check("P0D", "P0D");
    check("-P0D", "P0D");
    check("PT0S", "P0D");
}

#[test]
fn duration_isoformat_from_manual_values() {
    let zero = IsoDuration::new();
    assert_eq!(duration_isoformat(&zero), "P0D");

    let negative_zero = IsoDuration {
        negative: true,
        ..IsoDuration::new()
    };
    assert_eq!(duration_isoformat(&negative_zero), "P0D");

    let parts = IsoDuration {
        negative: false,
        years: 0,
        months: 0,
        weeks: 0,
        days: 1,
        hours: 0,
        minutes: 30,
        seconds: 2.25,
    };
    assert_eq!(duration_isoformat(&parts), "P1DT30M2.25S");

    let seconds_only = IsoDuration {
        seconds: 1.0,
        ..IsoDuration::new()
    };
    assert_eq!(duration_isoformat(&seconds_only), "PT1S");

    let negative = IsoDuration {
        negative: true,
        weeks: 1,
        seconds: 0.5,
        ..IsoDuration::new()
    };
    assert_eq!(duration_isoformat(&negative), "-P1WT0.5S");
}

#[test]
fn duration_is_zero_rules() {
    assert!(IsoDuration::new().is_zero());
    assert!(IsoDuration::default().is_zero());
    assert!(IsoDuration {
        negative: true,
        ..IsoDuration::new()
    }
    .is_zero());
    assert!(!IsoDuration {
        seconds: 0.000_001,
        ..IsoDuration::new()
    }
    .is_zero());
    assert!(!IsoDuration {
        days: 1,
        ..IsoDuration::new()
    }
    .is_zero());
    assert!(!IsoDuration {
        weeks: -1,
        ..IsoDuration::new()
    }
    .is_zero());
}

#[test]
fn duration_to_chrono_conversion() {
    let none = IsoDuration::new();
    assert_eq!(none.to_chrono_duration(), Some(chrono::Duration::zero()));

    assert_eq!(
        parse_duration("P1D")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        86_400
    );
    assert_eq!(
        parse_duration("P1Y")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        365 * 86_400
    );
    assert_eq!(
        parse_duration("P1M")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        30 * 86_400
    );
    assert_eq!(
        parse_duration("P1W")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        7 * 86_400
    );
    assert_eq!(
        parse_duration("P1Y1M1W1D")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        (365 + 30 + 7 + 1) * 86_400
    );
    assert_eq!(
        parse_duration("PT1H2M3.5S")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_milliseconds(),
        3_723_500
    );
    assert_eq!(
        parse_duration("-P2D")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_seconds(),
        -2 * 86_400
    );
    assert_eq!(
        parse_duration("-PT1.5S")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_milliseconds(),
        -1_500
    );
    assert_eq!(
        parse_duration("PT0.000000001S")
            .unwrap()
            .to_chrono_duration()
            .unwrap()
            .num_nanoseconds(),
        Some(1)
    );
    // Manual signed fields are summed before the negative flag is applied.
    let mixed = IsoDuration {
        negative: true,
        days: 1,
        hours: -1,
        ..IsoDuration::new()
    };
    assert_eq!(
        mixed.to_chrono_duration().unwrap().num_seconds(),
        -23 * 3_600
    );
}

#[test]
fn duration_to_chrono_out_of_range() {
    assert_eq!(
        IsoDuration {
            years: i64::MAX,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
    assert_eq!(
        IsoDuration {
            days: i64::MAX,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
    assert_eq!(
        IsoDuration {
            seconds: f64::INFINITY,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
    assert_eq!(
        IsoDuration {
            seconds: f64::NEG_INFINITY,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
    assert_eq!(
        IsoDuration {
            seconds: f64::NAN,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
    assert_eq!(
        IsoDuration {
            seconds: 1e300,
            ..IsoDuration::new()
        }
        .to_chrono_duration(),
        None
    );
}

#[test]
fn parse_interval_start_end() {
    let interval = parse_interval("2024-01-01T00:00:00Z/2024-01-02T00:00:00Z").unwrap();
    assert_eq!(interval.start, Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)));
    assert_eq!(interval.end, Some(stamp(2024, 1, 2, 0, 0, 0, 0, 0)));
    assert_eq!(interval.duration, None);
    assert_eq!(
        interval_isoformat(&interval),
        "2024-01-01T00:00:00+00:00/2024-01-02T00:00:00+00:00"
    );

    let offset = parse_interval("2024-01-01T10:00:00+02:00/2024-01-01T12:00:00+02:00").unwrap();
    assert_eq!(offset.start.unwrap().offset().local_minus_utc(), 7_200);
    assert_eq!(
        interval_isoformat(&offset),
        "2024-01-01T10:00:00+02:00/2024-01-01T12:00:00+02:00"
    );

    let same = parse_interval("2024-05-05T05:05:05Z/2024-05-05T05:05:05Z").unwrap();
    assert_eq!(same.start, same.end);
    assert_eq!(same.duration, None);

    // Inverted start/end is kept as given.
    let inverted = parse_interval("2024-01-02T00:00:00Z/2024-01-01T00:00:00Z").unwrap();
    assert!(inverted.start.unwrap() > inverted.end.unwrap());
    assert_eq!(inverted.duration, None);
    assert_eq!(
        interval_isoformat(&inverted),
        "2024-01-02T00:00:00+00:00/2024-01-01T00:00:00+00:00"
    );
}

#[test]
fn parse_interval_start_and_duration() {
    let interval = parse_interval("2024-01-01T00:00:00Z/P1DT12H").unwrap();
    assert_eq!(interval.start, Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)));
    assert_eq!(interval.end, Some(stamp(2024, 1, 2, 12, 0, 0, 0, 0)));
    assert_eq!(interval.duration, Some(parse_duration("P1DT12H").unwrap()));
    assert_eq!(
        interval_isoformat(&interval),
        "2024-01-01T00:00:00+00:00/P1DT12H"
    );

    let hours = parse_interval("2024-01-01T23:30:00Z/PT1H").unwrap();
    assert_eq!(hours.end, Some(stamp(2024, 1, 2, 0, 30, 0, 0, 0)));
    assert_eq!(interval_isoformat(&hours), "2024-01-01T23:30:00+00:00/PT1H");

    let minutes = parse_interval("2024-01-01T00:00:00Z/PT90M").unwrap();
    assert_eq!(minutes.end, Some(stamp(2024, 1, 1, 1, 30, 0, 0, 0)));

    let fractional = parse_interval("2024-01-01T00:00:00Z/PT1.5S").unwrap();
    assert_eq!(
        fractional.end,
        Some(stamp(2024, 1, 1, 0, 0, 1, 500_000_000, 0))
    );
    assert_eq!(
        interval_isoformat(&fractional),
        "2024-01-01T00:00:00+00:00/PT1.5S"
    );

    let offset = parse_interval("2024-01-01T10:00:00+02:00/PT2H").unwrap();
    let end = offset.end.unwrap();
    assert_eq!(end.offset().local_minus_utc(), 7_200);
    assert_eq!(end.hour(), 12);
    assert_eq!(
        interval_isoformat(&offset),
        "2024-01-01T10:00:00+02:00/PT2H"
    );

    let empty = parse_interval("2024-01-01T00:00:00Z/PT0S").unwrap();
    assert_eq!(empty.end, empty.start);
    // A zero duration formats canonically as P0D.
    assert_eq!(interval_isoformat(&empty), "2024-01-01T00:00:00+00:00/P0D");
}

#[test]
fn parse_interval_duration_and_end() {
    let interval = parse_interval("P1DT2H/2024-03-01T05:00:00Z").unwrap();
    assert_eq!(interval.start, Some(stamp(2024, 2, 29, 3, 0, 0, 0, 0)));
    assert_eq!(interval.end, Some(stamp(2024, 3, 1, 5, 0, 0, 0, 0)));
    assert_eq!(interval.duration, Some(parse_duration("P1DT2H").unwrap()));
    // Both endpoints are now filled, so formatting normalizes to
    // start/duration.
    assert_eq!(
        interval_isoformat(&interval),
        "2024-02-29T03:00:00+00:00/P1DT2H"
    );

    let hours = parse_interval("PT90M/2024-01-01T02:00:00Z").unwrap();
    assert_eq!(hours.start, Some(stamp(2024, 1, 1, 0, 30, 0, 0, 0)));
    assert_eq!(
        interval_isoformat(&hours),
        "2024-01-01T00:30:00+00:00/PT90M"
    );

    let offset = parse_interval("PT2H/2024-01-01T12:00:00+02:00").unwrap();
    let start = offset.start.unwrap();
    assert_eq!(start.offset().local_minus_utc(), 7_200);
    assert_eq!(start.hour(), 10);
    assert_eq!(
        interval_isoformat(&offset),
        "2024-01-01T10:00:00+02:00/PT2H"
    );

    let fractional = parse_interval("PT1.5S/2024-01-01T00:00:10Z").unwrap();
    assert_eq!(
        fractional.start,
        Some(stamp(2024, 1, 1, 0, 0, 8, 500_000_000, 0))
    );
}

#[test]
fn parse_interval_calendar_month_end_clamping() {
    let forward = parse_interval("2024-01-31T00:00:00Z/P1M").unwrap();
    assert_eq!(
        datetime_isoformat(&forward.end.unwrap()),
        "2024-02-29T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&forward),
        "2024-01-31T00:00:00+00:00/P1M"
    );

    let non_leap = parse_interval("2023-01-31T00:00:00Z/P1M").unwrap();
    assert_eq!(
        datetime_isoformat(&non_leap.end.unwrap()),
        "2023-02-28T00:00:00+00:00"
    );

    let leap_year = parse_interval("2024-02-29T00:00:00Z/P1Y").unwrap();
    assert_eq!(
        datetime_isoformat(&leap_year.end.unwrap()),
        "2025-02-28T00:00:00+00:00"
    );

    let plus_day = parse_interval("2024-01-31T00:00:00Z/P1M1D").unwrap();
    assert_eq!(
        datetime_isoformat(&plus_day.end.unwrap()),
        "2024-03-01T00:00:00+00:00"
    );

    let plus_time = parse_interval("2024-01-31T12:30:00+02:00/P1MT2H").unwrap();
    assert_eq!(
        datetime_isoformat(&plus_time.end.unwrap()),
        "2024-02-29T14:30:00+02:00"
    );

    let backward = parse_interval("P1M/2024-03-31T00:00:00Z").unwrap();
    assert_eq!(
        datetime_isoformat(&backward.start.unwrap()),
        "2024-02-29T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&backward),
        "2024-02-29T00:00:00+00:00/P1M"
    );

    let backward_non_leap = parse_interval("P1M/2023-03-31T00:00:00Z").unwrap();
    assert_eq!(
        datetime_isoformat(&backward_non_leap.start.unwrap()),
        "2023-02-28T00:00:00+00:00"
    );

    let backward_years = parse_interval("P1Y/2024-02-29T00:00:00Z").unwrap();
    assert_eq!(
        datetime_isoformat(&backward_years.start.unwrap()),
        "2023-02-28T00:00:00+00:00"
    );

    let year_and_days = parse_interval("P1Y2M3W4DT5H6M7.5S/2025-06-15T12:00:00Z").unwrap();
    // 2025-06-15 minus 1 year 2 months -> 2024-04-15; minus 3 weeks 4 days
    // (25 days) -> 2024-03-21; minus 5h6m7.5s -> 2024-03-21T06:53:52.5Z.
    assert_eq!(
        datetime_isoformat(&year_and_days.start.unwrap()),
        "2024-03-21T06:53:52.5+00:00"
    );
}

#[test]
fn parse_interval_negative_durations() {
    // A negative duration after the start moves the end backwards.
    let backwards = parse_interval("2024-01-31T00:00:00Z/-P1M").unwrap();
    assert_eq!(
        datetime_isoformat(&backwards.end.unwrap()),
        "2023-12-31T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&backwards),
        "2024-01-31T00:00:00+00:00/-P1M"
    );

    // A negative duration before the end moves the start forwards.
    let forwards = parse_interval("-P1M/2024-01-31T00:00:00Z").unwrap();
    assert_eq!(
        datetime_isoformat(&forwards.start.unwrap()),
        "2024-02-29T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&forwards),
        "2024-02-29T00:00:00+00:00/-P1M"
    );

    let minus_day_start = parse_interval("-P1D/2024-01-02T00:00:00Z").unwrap();
    assert_eq!(
        datetime_isoformat(&minus_day_start.start.unwrap()),
        "2024-01-03T00:00:00+00:00"
    );
    let minus_time = parse_interval("2024-01-01T00:00:00Z/-PT1H").unwrap();
    assert_eq!(
        datetime_isoformat(&minus_time.end.unwrap()),
        "2023-12-31T23:00:00+00:00"
    );
}

#[test]
fn parse_interval_date_only_endpoints() {
    let dates = parse_interval("2024-01-01/2024-01-02").unwrap();
    assert_eq!(dates.start, Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)));
    assert_eq!(dates.end, Some(stamp(2024, 1, 2, 0, 0, 0, 0, 0)));
    assert_eq!(dates.duration, None);
    assert_eq!(
        interval_isoformat(&dates),
        "2024-01-01T00:00:00+00:00/2024-01-02T00:00:00+00:00"
    );

    let basic = parse_interval("20240101/20240102").unwrap();
    assert_eq!(basic.start, dates.start);
    assert_eq!(basic.end, dates.end);

    let date_and_duration = parse_interval("2024-01-31/P1M").unwrap();
    assert_eq!(
        datetime_isoformat(&date_and_duration.end.unwrap()),
        "2024-02-29T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&date_and_duration),
        "2024-01-31T00:00:00+00:00/P1M"
    );

    let duration_and_date = parse_interval("P1D/2024-01-02").unwrap();
    assert_eq!(
        datetime_isoformat(&duration_and_date.start.unwrap()),
        "2024-01-01T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&duration_and_date),
        "2024-01-01T00:00:00+00:00/P1D"
    );
}

#[test]
fn parse_interval_rejects_bad_shapes_and_errors() {
    for bad in [
        "",
        "/",
        "/2024-01-01T00:00:00Z",
        "2024-01-01T00:00:00Z/",
        "2024-01-01T00:00:00Z",
        "P1D",
        "P1D/P2D",
        "-P1D/PT1H",
        "2024-01-01T00:00:00Z/P1D/extra",
        "P1D/2024-01-01T00:00:00Z/",
        "2024-01-01T00:00:00Z/P",
        "garbage",
        "foo/2024-01-01T00:00:00Z",
        "2024-01-01T00:00:00Z/not-a-duration",
        "2024-01-01T00:00:00Z/",
        "2024-01-01T00:00:00/P1X",
        "2024-01-01T00:00:00Z/P1D ",
    ] {
        let result = parse_interval(bad);
        assert!(
            matches!(result, Err(IsodateError::ParserError(_))),
            "expected ParserError for {bad:?}, got {result:?}"
        );
    }

    // Invalid calendar/time values in endpoints and durations propagate their
    // ISO8601Error.
    assert_iso_error(parse_interval("2023-02-29T00:00:00Z/P1D"));
    assert_iso_error(parse_interval("P1D/2024-01-01T24:00:00Z"));
    assert_iso_error(parse_interval("P9223372036854775808D/2024-01-01T00:00:00Z"));
    assert_iso_error(parse_interval("2024-13-01T00:00:00Z/2024-13-02T00:00:00Z"));
}

#[test]
fn parse_interval_arithmetic_overflow_is_iso_error() {
    assert_iso_error(parse_interval("2024-01-01T00:00:00Z/P99999999Y"));
    assert_iso_error(parse_interval("P99999999Y/2024-01-01T00:00:00Z"));
    assert_iso_error(parse_interval("2024-01-01T00:00:00Z/P9223372036854775807D"));
    assert_iso_error(parse_interval("P9223372036854775807D/2024-01-01T00:00:00Z"));
    assert_iso_error(parse_interval("9999-12-31T23:59:59Z/P300000Y"));
    // Month overflow backwards as well.
    assert_iso_error(parse_interval("P99999999M/2024-01-01T00:00:00Z"));
}

#[test]
fn interval_isoformat_manual_intervals() {
    let empty = Interval::default();
    assert_eq!(interval_isoformat(&empty), "");

    let duration_only = Interval {
        duration: Some(parse_duration("PT5M").unwrap()),
        ..Interval::default()
    };
    assert_eq!(interval_isoformat(&duration_only), "PT5M");

    let open_start = Interval {
        end: Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)),
        ..Interval::default()
    };
    assert_eq!(
        interval_isoformat(&open_start),
        "/2024-01-01T00:00:00+00:00"
    );

    let open_end = Interval {
        start: Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)),
        ..Interval::default()
    };
    assert_eq!(interval_isoformat(&open_end), "2024-01-01T00:00:00+00:00/");

    // With a duration, start wins over end for the output shape.
    let both_with_duration = Interval {
        start: Some(stamp(2024, 1, 1, 0, 0, 0, 0, 0)),
        end: Some(stamp(2024, 1, 2, 0, 0, 0, 0, 0)),
        duration: Some(parse_duration("P1D").unwrap()),
    };
    assert_eq!(
        interval_isoformat(&both_with_duration),
        "2024-01-01T00:00:00+00:00/P1D"
    );
}

#[test]
fn error_display_and_traits() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<IsodateError>();

    let parser = IsodateError::ParserError("bad input".to_owned());
    assert_eq!(parser.to_string(), "parser error: bad input");
    let iso = IsodateError::ISO8601Error("out of range".to_owned());
    assert_eq!(iso.to_string(), "ISO 8601 error: out of range");
    assert_ne!(parser, iso);
    assert_eq!(parser.clone(), parser);
    assert!(matches!(parser, IsodateError::ParserError(_)));
}

#[test]
fn whole_pipeline_round_trips() {
    let text = "P1Y2M3W4DT5H6M7.5S";
    let duration = parse_duration(text).unwrap();
    assert_eq!(duration_isoformat(&duration), text);

    let interval = parse_interval("2024-02-29T12:00:00+02:00/P1Y2M").unwrap();
    let printed = interval_isoformat(&interval);
    assert_eq!(printed, "2024-02-29T12:00:00+02:00/P1Y2M");
    let reparsed = parse_interval(&printed).unwrap();
    assert_eq!(reparsed, interval);
    assert_eq!(
        datetime_isoformat(&reparsed.end.unwrap()),
        "2025-04-29T12:00:00+02:00"
    );
    assert_eq!(reparsed.end.unwrap().year(), 2025);
}
