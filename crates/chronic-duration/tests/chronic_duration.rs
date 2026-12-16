use chronic_duration::{format_clock, format_long, format_short, parse, DurationError};

fn approx(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn parses_every_unit_singular_plural_and_abbreviation() {
    // seconds
    assert_eq!(parse("1s").unwrap(), 1.0);
    assert_eq!(parse("1 sec").unwrap(), 1.0);
    assert_eq!(parse("2 secs").unwrap(), 2.0);
    assert_eq!(parse("1 second").unwrap(), 1.0);
    assert_eq!(parse("3 seconds").unwrap(), 3.0);
    // minutes
    assert_eq!(parse("1m").unwrap(), 60.0);
    assert_eq!(parse("1 min").unwrap(), 60.0);
    assert_eq!(parse("5 mins").unwrap(), 300.0);
    assert_eq!(parse("1 minute").unwrap(), 60.0);
    assert_eq!(parse("2 minutes").unwrap(), 120.0);
    // hours
    assert_eq!(parse("1h").unwrap(), 3600.0);
    assert_eq!(parse("1 hr").unwrap(), 3600.0);
    assert_eq!(parse("2 hrs").unwrap(), 7200.0);
    assert_eq!(parse("1 hour").unwrap(), 3600.0);
    assert_eq!(parse("3 hours").unwrap(), 10800.0);
    // days
    assert_eq!(parse("1d").unwrap(), 86400.0);
    assert_eq!(parse("1 day").unwrap(), 86400.0);
    assert_eq!(parse("2 days").unwrap(), 172800.0);
    // weeks
    assert_eq!(parse("1w").unwrap(), 604800.0);
    assert_eq!(parse("1 wk").unwrap(), 604800.0);
    assert_eq!(parse("2 wks").unwrap(), 1209600.0);
    assert_eq!(parse("1 week").unwrap(), 604800.0);
    assert_eq!(parse("2 weeks").unwrap(), 1209600.0);
    // months (30 days)
    assert_eq!(parse("1mo").unwrap(), 2592000.0);
    assert_eq!(parse("1 month").unwrap(), 2592000.0);
    assert_eq!(parse("2 months").unwrap(), 5184000.0);
    // years (365 days)
    assert_eq!(parse("1y").unwrap(), 31536000.0);
    assert_eq!(parse("1 yr").unwrap(), 31536000.0);
    assert_eq!(parse("2 yrs").unwrap(), 63072000.0);
    assert_eq!(parse("1 year").unwrap(), 31536000.0);
    assert_eq!(parse("2 years").unwrap(), 63072000.0);
    // Case-insensitive units.
    assert_eq!(parse("1 HOUR 30 Min").unwrap(), 5400.0);
    assert_eq!(parse("2 DAYS").unwrap(), 172800.0);
    // Whitespace trimmed.
    assert_eq!(parse("  2h  ").unwrap(), 7200.0);
}

#[test]
fn parses_decimals_and_compact_forms() {
    assert_eq!(parse("1.5h").unwrap(), 5400.0);
    assert_eq!(parse("0.5m").unwrap(), 30.0);
    assert_eq!(parse("2.25d").unwrap(), 194400.0);
    assert_eq!(parse("0.1s").unwrap(), 0.1);
    approx(parse("1.25m").unwrap(), 75.0);
    assert_eq!(parse("1h30m").unwrap(), 5400.0);
    assert_eq!(parse("1d2h3m4s").unwrap(), 93784.0);
    assert_eq!(parse("1h 30m").unwrap(), 5400.0);
    assert_eq!(parse("2h30m15s").unwrap(), 9015.0);
    assert_eq!(parse("1.5h30m").unwrap(), 7200.0);
    assert_eq!(parse("3.5 mins").unwrap(), 210.0);
    // A decimal with no digits after the dot is treated as a whole number.
    assert_eq!(parse("1.h").unwrap(), 3600.0);
}

#[test]
fn parses_separators_commas_and_and() {
    assert_eq!(parse("1 hour, 30 minutes").unwrap(), 5400.0);
    assert_eq!(parse("1 hour and 30 minutes").unwrap(), 5400.0);
    assert_eq!(parse("1 hour, and 30 minutes").unwrap(), 5400.0);
    assert_eq!(parse("1h,30m").unwrap(), 5400.0);
    assert_eq!(
        parse("1 day 2 hours, 3 minutes and 4 seconds").unwrap(),
        93784.0
    );
    assert_eq!(parse("1h AND 30m").unwrap(), 5400.0);
    // Repeated units sum.
    assert_eq!(parse("1h 30m 15m").unwrap(), 6300.0);
    // The word "and" inside a unit is not a separator.
    assert_eq!(parse("10 android").ok(), None);
    assert!(matches!(
        parse("5 and"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("and 5h"),
        Err(DurationError::InvalidFormat(_))
    ));
}

#[test]
fn parses_signs() {
    assert_eq!(parse("-1h 30m").unwrap(), -5400.0);
    assert_eq!(parse("-1.5h").unwrap(), -5400.0);
    assert_eq!(parse("+2h").unwrap(), 7200.0);
    assert_eq!(parse("- 2h").unwrap(), -7200.0);
    assert_eq!(parse("-1:30:00").unwrap(), -5400.0);
    assert_eq!(parse("+1:30").unwrap(), 90.0);
    // No negative zero.
    assert!(parse("-0h").unwrap().is_sign_positive());
    assert_eq!(parse("-0h").unwrap(), 0.0);
}

#[test]
fn parses_clock_forms() {
    assert_eq!(parse("1:30:00").unwrap(), 5400.0);
    assert_eq!(parse("1:30").unwrap(), 90.0);
    assert_eq!(parse("90:00").unwrap(), 5400.0);
    assert_eq!(parse("0:00:59").unwrap(), 59.0);
    assert_eq!(parse("25:01:01").unwrap(), 90061.0);
    assert_eq!(parse("100:00:00").unwrap(), 360000.0);
    assert_eq!(parse("00:00").unwrap(), 0.0);
    assert_eq!(parse("0:00:00").unwrap(), 0.0);
}

#[test]
fn rejects_empty_and_malformed_input() {
    assert!(matches!(parse(""), Err(DurationError::Empty)));
    assert!(matches!(parse("   \t "), Err(DurationError::Empty)));
    assert!(matches!(parse("-"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(parse("+"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(parse(","), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(parse("5"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(
        parse("1h 30"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1 2h"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(parse("h"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(
        parse("hello"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1h garbage"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(parse("1h, ,"), Ok(3600.0)));
}

#[test]
fn rejects_unknown_units_and_invalid_numbers() {
    assert_eq!(
        parse("5 parsecs"),
        Err(DurationError::UnknownUnit("parsecs".to_string()))
    );
    assert_eq!(
        parse("1h 2fortnights"),
        Err(DurationError::UnknownUnit("fortnights".to_string()))
    );
    assert!(matches!(
        parse("1.2.3h"),
        Err(DurationError::InvalidNumber(_))
    ));
    assert!(matches!(
        parse("1..5h"),
        Err(DurationError::InvalidNumber(_))
    ));
}

#[test]
fn rejects_invalid_clock_forms() {
    assert!(matches!(
        parse("1:60"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1:60:00"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1:00:60"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1:2:3:4"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1:xx"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(parse(":30"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(parse("1:"), Err(DurationError::InvalidFormat(_))));
    assert!(matches!(
        parse("1.5:00"),
        Err(DurationError::InvalidFormat(_))
    ));
    assert!(matches!(
        parse("1 : 30"),
        Err(DurationError::InvalidFormat(_))
    ));
}

#[test]
fn format_short_exact_values() {
    assert_eq!(format_short(0.0), "0s");
    assert_eq!(format_short(1.0), "1s");
    assert_eq!(format_short(59.0), "59s");
    assert_eq!(format_short(60.0), "1m");
    assert_eq!(format_short(90.0), "1m 30s");
    assert_eq!(format_short(3600.0), "1h");
    assert_eq!(format_short(5400.0), "1h 30m");
    assert_eq!(format_short(86400.0), "1d");
    assert_eq!(format_short(90061.0), "1d 1h 1m 1s");
    assert_eq!(format_short(-5400.0), "-1h 30m");
    assert_eq!(format_short(-90061.0), "-1d 1h 1m 1s");
    assert_eq!(format_short(1.5), "1.5s");
    assert_eq!(format_short(0.25), "0.25s");
    assert_eq!(format_short(0.125), "0.125s");
    assert_eq!(format_short(1.005), "1.005s");
    assert_eq!(format_short(61.005), "1m 1.005s");
    assert_eq!(format_short(90061.5), "1d 1h 1m 1.5s");
    // Rounded to milliseconds; tiny values become zero.
    assert_eq!(format_short(0.0004), "0s");
    assert_eq!(format_short(-0.0004), "0s");
    assert_eq!(format_short(59.9996), "1m");
    assert_eq!(format_short(3600.0 * 24.0 * 400.0), "400d");
}

#[test]
fn format_long_exact_values() {
    assert_eq!(format_long(0.0), "0 seconds");
    assert_eq!(format_long(1.0), "1 second");
    assert_eq!(format_long(2.0), "2 seconds");
    assert_eq!(format_long(60.0), "1 minute");
    assert_eq!(format_long(61.0), "1 minute, 1 second");
    assert_eq!(format_long(120.0), "2 minutes");
    assert_eq!(format_long(1800.0), "30 minutes");
    assert_eq!(format_long(3600.0), "1 hour");
    assert_eq!(format_long(5400.0), "1 hour, 30 minutes");
    assert_eq!(format_long(86400.0), "1 day");
    assert_eq!(format_long(90061.0), "1 day, 1 hour, 1 minute, 1 second");
    assert_eq!(format_long(-3661.0), "-1 hour, 1 minute, 1 second");
    assert_eq!(format_long(1.5), "1.5 seconds");
    assert_eq!(format_long(0.5), "0.5 seconds");
    assert_eq!(format_long(-1.5), "-1.5 seconds");
    assert_eq!(format_long(86700.0), "1 day, 5 minutes");
    assert_eq!(format_long(0.0004), "0 seconds");
}

#[test]
fn format_clock_exact_values() {
    assert_eq!(format_clock(0), "0:00:00");
    assert_eq!(format_clock(59), "0:00:59");
    assert_eq!(format_clock(60), "0:01:00");
    assert_eq!(format_clock(90), "0:01:30");
    assert_eq!(format_clock(3599), "0:59:59");
    assert_eq!(format_clock(3600), "1:00:00");
    assert_eq!(format_clock(5400), "1:30:00");
    assert_eq!(format_clock(90061), "25:01:01");
    assert_eq!(format_clock(-5400), "-1:30:00");
    assert_eq!(format_clock(-59), "-0:00:59");
    // Never panics on the extremes.
    let _ = format_clock(i64::MIN);
    let _ = format_clock(i64::MAX);
}

#[test]
fn format_then_parse_roundtrips() {
    for seconds in [
        0.0,
        1.0,
        59.0,
        60.0,
        90.0,
        3600.0,
        5400.0,
        90061.0,
        172800.0,
        1_000_000.0,
    ] {
        assert_eq!(parse(&format_long(seconds)).unwrap(), seconds);
        assert_eq!(parse(&format_short(seconds)).unwrap(), seconds);
    }
    for seconds in [0i64, 1, 59, 60, 90, 3599, 3600, 5400, 90061, 360_000] {
        assert_eq!(parse(&format_clock(seconds)).unwrap(), seconds as f64);
    }
    // Fractional seconds round-trip through short/long (to millisecond precision).
    for seconds in [0.5, 1.25, 61.005, 90061.123] {
        assert_eq!(parse(&format_short(seconds)).unwrap(), seconds);
        assert_eq!(parse(&format_long(seconds)).unwrap(), seconds);
    }
    // Negative round-trip.
    for seconds in [-1.0, -59.0, -3661.0, -90061.5] {
        assert_eq!(parse(&format_short(seconds)).unwrap(), seconds);
        assert_eq!(parse(&format_long(seconds)).unwrap(), seconds);
    }
}

#[test]
fn non_finite_and_huge_inputs_do_not_panic() {
    assert_eq!(format_short(f64::NAN), "NaN");
    assert_eq!(format_long(f64::INFINITY), "inf");
    assert_eq!(format_short(f64::NEG_INFINITY), "-inf");
    // Huge finite values stay finite-format strings instead of panicking.
    let huge = format_short(1e30);
    assert!(huge.contains('d'));
    assert!(huge.chars().next().is_some_and(|ch| ch.is_ascii_digit()));
    let huge_long = format_long(1e30);
    assert!(huge_long.contains("days"));
    // Numeric overflow in parse yields an error, never a panic.
    assert!(parse("999999999999999999999999999999999999999999s").is_ok());
    assert!(parse("1:99999999999999999999999999999").is_err());
}

#[test]
fn rounding_carries_to_the_next_unit() {
    assert_eq!(format_short(59.9996), "1m");
    assert_eq!(format_long(59.9996), "1 minute");
    assert_eq!(format_short(-59.9996), "-1m");
    assert_eq!(format_long(-59.9996), "-1 minute");
    assert_eq!(format_short(3599.9996), "1h");
    assert_eq!(format_long(3599.9996), "1 hour");
    assert_eq!(format_short(0.0004), "0s");
    assert_eq!(format_long(0.0004), "0 seconds");
    assert_eq!(format_short(f64::NEG_INFINITY), "-inf");
}
