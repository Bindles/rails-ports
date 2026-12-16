use chrono::{Datelike, FixedOffset, NaiveDate, NaiveDateTime, Timelike};
use dateutil::{parse, DateutilError};

fn expect(input: &str) -> (NaiveDateTime, i32) {
    let parsed = parse(input).unwrap_or_else(|e| panic!("parse({input:?}) failed: {e}"));
    (parsed.naive_utc(), parsed.offset().local_minus_utc())
}

fn utc(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, mi, s)
        .unwrap()
}

#[test]
fn iso_dates() {
    assert_eq!(expect("2024-01-31"), (utc(2024, 1, 31, 0, 0, 0), 0));
    assert_eq!(expect("2024-02-29"), (utc(2024, 2, 29, 0, 0, 0), 0));
    assert_eq!(expect("1999-12-31"), (utc(1999, 12, 31, 0, 0, 0), 0));
    assert_eq!(expect("2024-01-31"), (utc(2024, 1, 31, 0, 0, 0), 0));
    // Surrounding whitespace is trimmed.
    assert_eq!(expect("  2024-01-31  "), (utc(2024, 1, 31, 0, 0, 0), 0));
}

#[test]
fn iso_datetimes_without_offset() {
    assert_eq!(
        expect("2024-01-31T09:30:00"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("2024-01-31t09:30:00"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("2024-01-31 09:30:00"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    assert_eq!(expect("2024-01-31T09:30"), (utc(2024, 1, 31, 9, 30, 0), 0));
    assert_eq!(expect("2024-01-31 09:30"), (utc(2024, 1, 31, 9, 30, 0), 0));
    assert_eq!(
        expect("2024-01-31T00:00:00"),
        (utc(2024, 1, 31, 0, 0, 0), 0)
    );
    assert_eq!(
        expect("2024-01-31T23:59:59"),
        (utc(2024, 1, 31, 23, 59, 59), 0)
    );
}

#[test]
fn iso_offsets() {
    // Z / z mean UTC.
    assert_eq!(
        expect("2024-01-31T09:30:00Z"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("2024-01-31T09:30:00z"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    // +02:00: local 09:30 is 07:30 UTC.
    assert_eq!(
        expect("2024-01-31T09:30:00+02:00"),
        (utc(2024, 1, 31, 7, 30, 0), 7200)
    );
    // -0500: local 09:30 is 14:30 UTC.
    assert_eq!(
        expect("2024-01-31T09:30:00-0500"),
        (utc(2024, 1, 31, 14, 30, 0), -18000)
    );
    assert_eq!(
        expect("2024-01-31T09:30:00+02"),
        (utc(2024, 1, 31, 7, 30, 0), 7200)
    );
    assert_eq!(
        expect("2024-01-31T09:30:00+0530"),
        (utc(2024, 1, 31, 4, 0, 0), 19800)
    );
    assert_eq!(
        expect("2024-01-31T09:30:00-05:30"),
        (utc(2024, 1, 31, 15, 0, 0), -19800)
    );
    assert_eq!(
        expect("2024-01-31T00:00:00+14:00"),
        (utc(2024, 1, 30, 10, 0, 0), 50400)
    );
    // The original offset is kept, not converted to UTC.
    let parsed = parse("2024-01-31T09:30:00+02:00").unwrap();
    assert_eq!(parsed.to_rfc3339(), "2024-01-31T09:30:00+02:00");
    assert_eq!(parsed.offset().local_minus_utc(), 7200);
    assert_eq!(parsed.year(), 2024);
    assert_eq!(parsed.hour(), 9);
    // Offset with minutes beyond a whole hour.
    assert_eq!(
        expect("2024-01-31T09:30:00-03:45"),
        (utc(2024, 1, 31, 13, 15, 0), -13500)
    );
}

#[test]
fn fractional_seconds() {
    let parsed = parse("2024-01-31T09:30:00.123456Z").unwrap();
    assert_eq!(
        parsed.naive_utc().with_nanosecond(0),
        Some(utc(2024, 1, 31, 9, 30, 0))
    );
    assert_eq!(parsed.nanosecond(), 123_456_000);
    let parsed = parse("2024-01-31T09:30:00.5Z").unwrap();
    assert_eq!(parsed.nanosecond(), 500_000_000);
    let parsed = parse("2024-01-31T09:30:00.000000001+02:00").unwrap();
    assert_eq!(parsed.nanosecond(), 1);
    let parsed = parse("2024-01-31T09:30:00.123456789").unwrap();
    assert_eq!(parsed.nanosecond(), 123_456_789);
    // Comma fraction is accepted in ISO forms.
    let parsed = parse("2024-01-31T09:30:00,25Z").unwrap();
    assert_eq!(parsed.nanosecond(), 250_000_000);
    assert_eq!(parsed.second(), 0);
    assert_eq!(parsed.minute(), 30);
}

#[test]
fn slash_dates() {
    assert_eq!(expect("2024/01/31"), (utc(2024, 1, 31, 0, 0, 0), 0));
    assert_eq!(
        expect("2024/01/31 09:30:00"),
        (utc(2024, 1, 31, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("2024/01/31T09:30:00+02:00"),
        (utc(2024, 1, 31, 7, 30, 0), 7200)
    );
}

#[test]
fn rfc2822_style_dates() {
    assert_eq!(
        expect("Wed, 15 Dec 2026 09:30:00 +0000"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("Tue, 15 Dec 2026 09:30:00 +0530"),
        (utc(2026, 12, 15, 4, 0, 0), 19800)
    );
    assert_eq!(
        expect("Wed, 15 Dec 2026 09:30:00 -0500"),
        (utc(2026, 12, 15, 14, 30, 0), -18000)
    );
    // Optional weekday and comma.
    assert_eq!(
        expect("15 Dec 2026 09:30:00 +0000"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("Wed 15 Dec 2026 09:30:00 +0000"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    // Optional time.
    assert_eq!(expect("Wed, 15 Dec 2026"), (utc(2026, 12, 15, 0, 0, 0), 0));
    assert_eq!(
        expect("Wed, 15 Dec 2026 +0000"),
        (utc(2026, 12, 15, 0, 0, 0), 0)
    );
    // Named zones: UTC and GMT only.
    assert_eq!(
        expect("Wed, 15 Dec 2026 09:30:00 GMT"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("Wed, 15 Dec 2026 09:30:00 UTC"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    // Lowercase and full weekday names.
    assert_eq!(
        expect("wednesday, 15 dec 2026 09:30:00 gmt"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    // The weekday is validated as a name but not checked against the date.
    assert_eq!(
        expect("Mon, 15 Dec 2026 09:30:00 +0000"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    // Offset without minutes in the RFC shape.
    assert_eq!(
        expect("Wed, 15 Dec 2026 09:30 +02:00"),
        (utc(2026, 12, 15, 7, 30, 0), 7200)
    );
}

#[test]
fn month_name_dates() {
    assert_eq!(expect("15 Dec 2026"), (utc(2026, 12, 15, 0, 0, 0), 0));
    assert_eq!(expect("Dec 15, 2026"), (utc(2026, 12, 15, 0, 0, 0), 0));
    assert_eq!(expect("Dec 15 2026"), (utc(2026, 12, 15, 0, 0, 0), 0));
    assert_eq!(
        expect("15 December 2026 21:15"),
        (utc(2026, 12, 15, 21, 15, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 9:30 PM"),
        (utc(2026, 12, 15, 21, 30, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 9:30:15 AM"),
        (utc(2026, 12, 15, 9, 30, 15), 0)
    );
    assert_eq!(
        expect("15 Dec 2026 09:30:45 GMT"),
        (utc(2026, 12, 15, 9, 30, 45), 0)
    );
    assert_eq!(
        expect("15 Dec 2026 09:30 UTC"),
        (utc(2026, 12, 15, 9, 30, 0), 0)
    );
    assert_eq!(
        expect("15 Dec 2026 09:30 +02:00"),
        (utc(2026, 12, 15, 7, 30, 0), 7200)
    );
    assert_eq!(
        expect("dec 15 2026 9:30 pm"),
        (utc(2026, 12, 15, 21, 30, 0), 0)
    );
    assert_eq!(
        expect("JANUARY 5, 2024 12:00 AM"),
        (utc(2024, 1, 5, 0, 0, 0), 0)
    );
    // Full and abbreviated month names are case-insensitive.
    for text in [
        "5 Sep 2024",
        "5 September 2024",
        "Sep 5, 2024",
        "SEPT 5 2024",
    ] {
        assert_eq!(expect(text), (utc(2024, 9, 5, 0, 0, 0), 0), "{text}");
    }
    for (name, month) in [
        ("Jan", 1),
        ("Feb", 2),
        ("Mar", 3),
        ("Apr", 4),
        ("May", 5),
        ("Jun", 6),
        ("Jul", 7),
        ("Aug", 8),
        ("Sep", 9),
        ("Oct", 10),
        ("Nov", 11),
        ("Dec", 12),
    ] {
        let text = format!("{name} 10, 2024 08:00");
        let (naive, offset) = expect(&text);
        assert_eq!(offset, 0);
        assert_eq!(naive, utc(2024, month, 10, 8, 0, 0), "{text}");
    }
}

#[test]
fn meridiem_boundaries() {
    assert_eq!(
        expect("December 15, 2026 12:00 AM"),
        (utc(2026, 12, 15, 0, 0, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 12:00 PM"),
        (utc(2026, 12, 15, 12, 0, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 12:30 PM"),
        (utc(2026, 12, 15, 12, 30, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 12:30 AM"),
        (utc(2026, 12, 15, 0, 30, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 11:59 PM"),
        (utc(2026, 12, 15, 23, 59, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 1:00 PM"),
        (utc(2026, 12, 15, 13, 0, 0), 0)
    );
    assert_eq!(
        expect("December 15, 2026 1:00 AM"),
        (utc(2026, 12, 15, 1, 0, 0), 0)
    );
}

#[test]
fn utc_default_offset_object() {
    let parsed = parse("2024-01-31").unwrap();
    assert_eq!(*parsed.offset(), FixedOffset::east_opt(0).unwrap());
    assert_eq!(parsed.to_rfc3339(), "2024-01-31T00:00:00+00:00");
    let parsed = parse("2024-01-31T09:30:00.5+02:00").unwrap();
    assert_eq!(*parsed.offset(), FixedOffset::east_opt(7200).unwrap());
    assert_eq!(
        parsed.timestamp(),
        utc(2024, 1, 31, 7, 30, 0).and_utc().timestamp()
    );
    assert_eq!(parsed.timestamp_subsec_nanos(), 500_000_000);
}

#[test]
fn empty_input_is_empty_error() {
    assert_eq!(parse(""), Err(DateutilError::Empty));
    assert_eq!(parse("   "), Err(DateutilError::Empty));
    assert_eq!(parse("\t\n"), Err(DateutilError::Empty));
    assert_eq!(DateutilError::Empty.to_string(), "empty date string");
    let message = DateutilError::Invalid("x".to_owned()).to_string();
    assert!(message.contains("invalid date"), "{message}");
}

#[test]
fn time_only_input_is_rejected() {
    assert!(matches!(parse("09:30"), Err(DateutilError::Invalid(_))));
    assert!(matches!(parse("09:30:00"), Err(DateutilError::Invalid(_))));
    assert!(matches!(parse("9:30 PM"), Err(DateutilError::Invalid(_))));
}

#[test]
fn unsupported_shapes_are_rejected() {
    // MM/DD/YYYY slash dates are not interpreted.
    assert!(matches!(
        parse("12/31/2024"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("31/12/2024"),
        Err(DateutilError::Invalid(_))
    ));
    // Two-digit years are not accepted in named forms.
    assert!(matches!(parse("15 Dec 26"), Err(DateutilError::Invalid(_))));
    // Non-UTC/GMT zone names are rejected.
    assert!(matches!(
        parse("2024-01-31T09:30:00 EST"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("Wed, 15 Dec 2026 09:30:00 EST"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("Wed, 15 Dec 2026 09:30:00 PST"),
        Err(DateutilError::Invalid(_))
    ));
    // Compact dates and unpadded ISO fields are rejected.
    assert!(matches!(parse("20240131"), Err(DateutilError::Invalid(_))));
    assert!(matches!(parse("2024-1-5"), Err(DateutilError::Invalid(_))));
    assert!(matches!(parse("2024-01-3"), Err(DateutilError::Invalid(_))));
    // Trailing garbage.
    assert!(matches!(
        parse("2024-01-31T09:30:00 extra"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("15 Dec 2026 09:30 PM PM"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("not a date"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(parse("Jan 2024"), Err(DateutilError::Invalid(_))));
    assert!(matches!(parse("2024-01"), Err(DateutilError::Invalid(_))));
    assert!(matches!(
        parse("2024-01-31T"),
        Err(DateutilError::Invalid(_))
    ));
}

#[test]
fn out_of_range_components_are_rejected() {
    // Invalid calendar dates.
    assert!(matches!(
        parse("2023-02-29"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-02-30"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-13-01"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-00-10"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("February 30, 2024"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("31 Apr 2024"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("0 Jan 2024"),
        Err(DateutilError::Invalid(_))
    ));
    // Invalid clock values.
    assert!(matches!(
        parse("2024-01-31T24:00:00"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T25:00:00"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:60:00"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:60"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:00.1234567890"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:00."),
        Err(DateutilError::Invalid(_))
    ));
    // 12-hour clock bounds.
    assert!(matches!(
        parse("December 15, 2026 13:00 PM"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("December 15, 2026 0:30 AM"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("December 15, 2026 12:60 AM"),
        Err(DateutilError::Invalid(_))
    ));
    // Invalid offsets.
    assert!(matches!(
        parse("2024-01-31T09:30:00+25:00"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:00+02:60"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:00+2"),
        Err(DateutilError::Invalid(_))
    ));
    assert!(matches!(
        parse("2024-01-31T09:30:00++02:00"),
        Err(DateutilError::Invalid(_))
    ));
}

#[test]
fn named_forms_accept_fractional_seconds() {
    let parsed = parse("15 Dec 2026 09:30:00.25").unwrap();
    assert_eq!(parsed.nanosecond(), 250_000_000);
    assert_eq!(parsed.offset().local_minus_utc(), 0);

    let parsed = parse("December 15, 2026 9:30:00,5 PM +02:00").unwrap();
    assert_eq!(parsed.nanosecond(), 500_000_000);
    assert_eq!(parsed.offset().local_minus_utc(), 7200);
    assert_eq!(
        parsed.naive_utc().with_nanosecond(0),
        Some(utc(2026, 12, 15, 19, 30, 0))
    );

    let parsed = parse("Wed, 15 Dec 2026 09:30:00.123 +0000").unwrap();
    assert_eq!(parsed.nanosecond(), 123_000_000);

    // Other commas still separate fields.
    let parsed = parse("Dec,15,2026 09:30,UTC").unwrap();
    assert_eq!(parsed.to_rfc3339(), "2026-12-15T09:30:00+00:00");
}

#[test]
fn offset_boundaries_and_negative_zero() {
    let parsed = parse("2024-01-31T09:30:00+23:59").unwrap();
    assert_eq!(parsed.offset().local_minus_utc(), 23 * 3600 + 59 * 60);
    let parsed = parse("2024-01-31T09:30:00-00:00").unwrap();
    assert_eq!(parsed.offset().local_minus_utc(), 0);
    assert_eq!(parsed.to_rfc3339(), "2024-01-31T09:30:00+00:00");
}
