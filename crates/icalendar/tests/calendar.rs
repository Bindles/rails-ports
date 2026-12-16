use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use icalendar::{Alarm, Calendar, DateTimeSpec, Event, IcalError, Property, Todo, Trigger};

fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, s)
        .single()
        .expect("valid UTC time")
}

fn utc_spec(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTimeSpec {
    DateTimeSpec::Utc(utc(y, mo, d, h, mi, s))
}

fn naive(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, mo, d)
        .expect("valid date")
        .and_hms_opt(h, mi, s)
        .expect("valid time")
}

fn date(y: i32, mo: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, mo, d).expect("valid date")
}

fn assert_crlf_only(ics: &str) {
    assert!(!ics.is_empty());
    assert!(!ics.replace("\r\n", "").contains('\n'), "found a bare LF");
    assert!(!ics.replace("\r\n", "").contains('\r'), "found a bare CR");
    assert!(ics.ends_with("\r\n"), "output must end with CRLF");
}

fn sample_calendar_text() -> String {
    [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Example Corp//Calendar 1.0//EN",
        "CALSCALE:GREGORIAN",
        "METHOD:PUBLISH",
        "X-WR-CALNAME:Team Calendar",
        "BEGIN:VTIMEZONE",
        "TZID:Europe/Paris",
        "BEGIN:DAYLIGHT",
        "TZOFFSETFROM:+0100",
        "TZOFFSETTO:+0200",
        "TZNAME:CEST",
        "DTSTART:19700329T020000",
        "END:DAYLIGHT",
        "END:VTIMEZONE",
        "BEGIN:VEVENT",
        "UID:standup-1@example.com",
        "DTSTAMP:20261214T170000Z",
        "CREATED:20261210T090000Z",
        "LAST-MODIFIED:20261214T160000Z",
        "SEQUENCE:2",
        "DTSTART:20261215T090000Z",
        "DTEND:20261215T093000Z",
        "SUMMARY:Sprint planning",
        "DESCRIPTION:Line one\\nLine two\\, with comma\\; and semicolon",
        "LOCATION:Room 42\\, Second floor",
        "STATUS:CONFIRMED",
        "RRULE:FREQ=WEEKLY;BYDAY=MO,TU",
        "EXDATE:20261222T090000Z,20261229T090000Z",
        "CATEGORIES:Work,Team,Planning",
        "URL:https://example.com/events/1",
        "X-CUSTOM;X-FLAG=on:raw\\,value",
        "BEGIN:VALARM",
        "ACTION:DISPLAY",
        "TRIGGER:-PT15M",
        "DESCRIPTION:Reminder",
        "END:VALARM",
        "END:VEVENT",
        "BEGIN:VEVENT",
        "UID:holiday-1@example.com",
        "DTSTART;VALUE=DATE:20261225",
        "DTEND;VALUE=DATE:20261226",
        "SUMMARY:Winter holiday",
        "END:VEVENT",
        "BEGIN:VJOURNAL",
        "DTSTART:20261215T090000Z",
        "SUMMARY:Ignored journal",
        "END:VJOURNAL",
        "BEGIN:VTODO",
        "UID:todo-1@example.com",
        "DTSTART:20261215T090000Z",
        "DUE:20261216T170000Z",
        "SUMMARY:Write tests",
        "DESCRIPTION:Ship the port",
        "STATUS:IN-PROCESS",
        "PERCENT-COMPLETE:40",
        "PRIORITY:5",
        "COMPLETED:20261214T120000Z",
        "RRULE:FREQ=DAILY;COUNT=3",
        "X-TODO-PROP:keep me",
        "END:VTODO",
        "END:VCALENDAR",
    ]
    .into_iter()
    .map(|line| format!("{line}\r\n"))
    .collect()
}

#[test]
fn parses_a_full_calendar() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    assert_eq!(cal.version, "2.0");
    assert_eq!(cal.prodid, "-//Example Corp//Calendar 1.0//EN");
    assert_eq!(cal.calscale.as_deref(), Some("GREGORIAN"));
    assert_eq!(cal.method.as_deref(), Some("PUBLISH"));
    assert_eq!(
        cal.custom,
        vec![Property {
            name: "X-WR-CALNAME".to_string(),
            params: vec![],
            value: "Team Calendar".to_string(),
        }]
    );
    assert_eq!(cal.events.len(), 2);
    assert_eq!(cal.todos.len(), 1);
}

#[test]
fn parses_event_fields_exactly() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    let event = &cal.events[0];

    assert_eq!(event.uid.as_deref(), Some("standup-1@example.com"));
    assert_eq!(event.summary.as_deref(), Some("Sprint planning"));
    assert_eq!(
        event.description.as_deref(),
        Some("Line one\nLine two, with comma; and semicolon")
    );
    assert_eq!(event.location.as_deref(), Some("Room 42, Second floor"));
    assert_eq!(event.start, utc_spec(2026, 12, 15, 9, 0, 0));
    assert_eq!(event.end, Some(utc_spec(2026, 12, 15, 9, 30, 0)));
    assert_eq!(event.dtstamp, Some(utc(2026, 12, 14, 17, 0, 0)));
    assert_eq!(event.created, Some(utc(2026, 12, 10, 9, 0, 0)));
    assert_eq!(event.last_modified, Some(utc(2026, 12, 14, 16, 0, 0)));
    assert_eq!(event.sequence, Some(2));
    assert_eq!(event.status.as_deref(), Some("CONFIRMED"));
    assert_eq!(event.url.as_deref(), Some("https://example.com/events/1"));
    assert_eq!(event.rrule.as_deref(), Some("FREQ=WEEKLY;BYDAY=MO,TU"));
    assert_eq!(
        event.exdates,
        vec![
            utc_spec(2026, 12, 22, 9, 0, 0),
            utc_spec(2026, 12, 29, 9, 0, 0),
        ]
    );
    assert_eq!(event.categories, vec!["Work", "Team", "Planning"]);
    assert_eq!(
        event.custom,
        vec![Property {
            name: "X-CUSTOM".to_string(),
            params: vec![("X-FLAG".to_string(), "on".to_string())],
            value: "raw\\,value".to_string(),
        }]
    );
    assert_eq!(
        event.alarms,
        vec![Alarm {
            action: "DISPLAY".to_string(),
            trigger: Trigger::Relative("-PT15M".to_string()),
            description: Some("Reminder".to_string()),
            summary: None,
        }]
    );
    assert_eq!(event.duration, None);
}

#[test]
fn parses_all_day_event_and_skips_vtimezone_and_vjournal() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    let event = &cal.events[1];
    assert_eq!(event.uid.as_deref(), Some("holiday-1@example.com"));
    assert_eq!(event.summary.as_deref(), Some("Winter holiday"));
    assert_eq!(event.start, DateTimeSpec::Date(date(2026, 12, 25)));
    assert_eq!(event.end, Some(DateTimeSpec::Date(date(2026, 12, 26))));
    assert_eq!(event.description, None);
    assert_eq!(event.alarms.len(), 0);
}

#[test]
fn parses_todo_fields_exactly() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    let todo = &cal.todos[0];
    assert_eq!(
        todo,
        &Todo {
            uid: Some("todo-1@example.com".to_string()),
            summary: Some("Write tests".to_string()),
            description: Some("Ship the port".to_string()),
            due: Some(utc_spec(2026, 12, 16, 17, 0, 0)),
            start: Some(utc_spec(2026, 12, 15, 9, 0, 0)),
            status: Some("IN-PROCESS".to_string()),
            percent_complete: Some(40),
            completed: Some(utc(2026, 12, 14, 12, 0, 0)),
            priority: Some(5),
            rrule: Some("FREQ=DAILY;COUNT=3".to_string()),
            custom: vec![Property {
                name: "X-TODO-PROP".to_string(),
                params: vec![],
                value: "keep me".to_string(),
            }],
        }
    );
}

#[test]
fn parses_quoted_params_folded_lines_and_zoned_times() {
    let text = concat!(
        "BEGIN:VCALENDAR\n",
        "VERSION:2.0\n",
        "PRODID:-//Fold//EN\n",
        "BEGIN:VEVENT\n",
        "UID:folded-1\n",
        "DTSTART;TZID=\"Europe/Paris\":20261215T090000\n",
        "DTEND;TZID=Europe/Paris:20261215T103000\n",
        "SUMMARY:A very long summary that is\n",
        "  folded across lines\n",
        "X-PARAM;CN=\"Doe, John: Jr.\":value\n",
        "EXDATE;TZID=Europe/Paris:20261220T090000,20261227T090000\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    let cal = Calendar::parse(text).expect("calendar parses");
    let event = &cal.events[0];
    assert_eq!(
        event.summary.as_deref(),
        Some("A very long summary that is folded across lines")
    );
    assert_eq!(
        event.start,
        DateTimeSpec::Zoned {
            local: naive(2026, 12, 15, 9, 0, 0),
            tzid: "Europe/Paris".to_string(),
        }
    );
    assert_eq!(
        event.end,
        Some(DateTimeSpec::Zoned {
            local: naive(2026, 12, 15, 10, 30, 0),
            tzid: "Europe/Paris".to_string(),
        })
    );
    assert_eq!(
        event.exdates,
        vec![
            DateTimeSpec::Zoned {
                local: naive(2026, 12, 20, 9, 0, 0),
                tzid: "Europe/Paris".to_string(),
            },
            DateTimeSpec::Zoned {
                local: naive(2026, 12, 27, 9, 0, 0),
                tzid: "Europe/Paris".to_string(),
            },
        ]
    );
    assert_eq!(
        event.custom,
        vec![Property {
            name: "X-PARAM".to_string(),
            params: vec![("CN".to_string(), "Doe, John: Jr.".to_string())],
            value: "value".to_string(),
        }]
    );

    // Round trip keeps the quoted parameter, the folded summary and the zones.
    let serialized = cal.to_ical();
    assert_crlf_only(&serialized);
    assert!(serialized.contains("X-PARAM;CN=\"Doe, John: Jr.\":value"));
    let again = Calendar::parse(&serialized).expect("round trip parses");
    assert_eq!(again, cal);
}

#[test]
fn parses_floating_and_date_only_values() {
    let text = concat!(
        "BEGIN:VCALENDAR\n",
        "VERSION:2.0\n",
        "PRODID:-//Floating//EN\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261215T090000\n",
        "DTEND:20261215T100000\n",
        "SUMMARY:Floating event\n",
        "END:VEVENT\n",
        "BEGIN:VEVENT\n",
        "DTSTART;VALUE=DATE:20270101\n",
        "EXDATE;VALUE=DATE:20270102,20270103\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    let cal = Calendar::parse(text).expect("calendar parses");
    let floating = &cal.events[0];
    assert_eq!(
        floating.start,
        DateTimeSpec::Floating(naive(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        floating.end,
        Some(DateTimeSpec::Floating(naive(2026, 12, 15, 10, 0, 0)))
    );

    let all_day = &cal.events[1];
    assert_eq!(all_day.start, DateTimeSpec::Date(date(2027, 1, 1)));
    assert_eq!(all_day.summary, None);
    assert_eq!(
        all_day.exdates,
        vec![
            DateTimeSpec::Date(date(2027, 1, 2)),
            DateTimeSpec::Date(date(2027, 1, 3)),
        ]
    );

    let serialized = cal.to_ical();
    assert!(serialized.contains("DTSTART:20261215T090000\r\n"));
    assert!(serialized.contains("DTSTART;VALUE=DATE:20270101\r\n"));
    assert!(serialized.contains("EXDATE;VALUE=DATE:20270102,20270103\r\n"));
    let again = Calendar::parse(&serialized).expect("round trip parses");
    assert_eq!(again, cal);
}

#[test]
fn sample_calendar_round_trips_through_serialization() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    let ics = cal.to_ical();
    assert_crlf_only(&ics);
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
    assert!(ics.ends_with("END:VCALENDAR\r\n"));
    assert!(ics.contains("BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\n"));

    let again = Calendar::parse(&ics).expect("round trip parses");
    assert_eq!(again, cal);
}

#[test]
fn empty_calendar_defaults_and_round_trip() {
    let cal = Calendar::new();
    assert_eq!(cal.prodid, "-//rails-ports//icalendar 0.1//EN");
    assert_eq!(cal.version, "2.0");
    assert_eq!(
        cal.to_ical(),
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//rails-ports//icalendar 0.1//EN\r\nEND:VCALENDAR\r\n"
    );
    let parsed = Calendar::parse(&cal.to_ical()).expect("round trip parses");
    assert_eq!(parsed, cal);
    assert_eq!(Calendar::default(), cal);
}

#[test]
fn build_events_and_todos_programmatically() {
    let mut cal = Calendar::new();
    cal.calscale = Some("GREGORIAN".to_string());
    cal.method = Some("REQUEST".to_string());

    let mut event = Event::new("Design review", utc_spec(2026, 12, 15, 14, 0, 0));
    event.uid = Some("review-1@example.com".to_string());
    event.end = Some(utc_spec(2026, 12, 15, 15, 0, 0));
    event.dtstamp = Some(utc(2026, 12, 14, 8, 0, 0));
    event.sequence = Some(1);
    event.status = Some("TENTATIVE".to_string());
    event.categories = vec!["Work".to_string(), "Design, Reviews".to_string()];
    event.alarms.push(Alarm {
        action: "DISPLAY".to_string(),
        trigger: Trigger::Absolute(utc_spec(2026, 12, 15, 13, 45, 0)),
        description: None,
        summary: Some("Starts soon".to_string()),
    });
    event.custom.push(Property {
        name: "X-ROOM".to_string(),
        params: vec![("X-NOTE".to_string(), "floor 2; room 7".to_string())],
        value: "blue".to_string(),
    });
    cal.add_event(event);

    cal.add_todo(Todo {
        uid: Some("todo-2@example.com".to_string()),
        summary: Some("Send notes".to_string()),
        description: None,
        due: Some(DateTimeSpec::Date(date(2026, 12, 16))),
        start: None,
        status: Some("NEEDS-ACTION".to_string()),
        percent_complete: Some(0),
        completed: None,
        priority: Some(9),
        rrule: None,
        custom: vec![],
    });
    cal.custom.push(Property {
        name: "X-WR-TIMEZONE".to_string(),
        params: vec![],
        value: "Europe/Paris".to_string(),
    });

    let ics = cal.to_ical();
    assert_crlf_only(&ics);
    assert!(ics.contains("CATEGORIES:Work,Design\\, Reviews\r\n"));
    assert!(ics.contains("TRIGGER:20261215T134500Z\r\n"));
    assert!(ics.contains("X-ROOM;X-NOTE=\"floor 2; room 7\":blue\r\n"));
    assert!(ics.contains("PERCENT-COMPLETE:0\r\n"));
    assert!(ics.contains("DUE;VALUE=DATE:20261216\r\n"));
    assert!(ics.contains("X-WR-TIMEZONE:Europe/Paris\r\n"));

    let again = Calendar::parse(&ics).expect("round trip parses");
    assert_eq!(again, cal);
}

#[test]
fn text_escaping_and_unescaping_round_trip() {
    let summary = "semi;comma,back\\slash\nnewline";
    let mut event = Event::new(summary, utc_spec(2026, 12, 15, 9, 0, 0));
    event.description = Some("One\r\nTwo\rThree".to_string());
    let mut cal = Calendar::new();
    cal.add_event(event);

    let ics = cal.to_ical();
    assert!(ics.contains("SUMMARY:semi\\;comma\\,back\\\\slash\\nnewline\r\n"));
    assert!(ics.contains("DESCRIPTION:One\\nTwo\\nThree\r\n"));
    let parsed = Calendar::parse(&ics).expect("round trip parses");
    assert_eq!(
        parsed.events[0].summary.as_deref(),
        Some("semi;comma,back\\slash\nnewline")
    );
    assert_eq!(
        parsed.events[0].description.as_deref(),
        Some("One\nTwo\nThree")
    );
}

#[test]
fn folds_long_lines_at_75_octets_without_splitting_utf8() {
    let summary = "予定".repeat(60) + &"é".repeat(40);
    let mut event = Event::new(summary.clone(), utc_spec(2026, 12, 15, 9, 0, 0));
    event.uid = Some("fold-1@example.com".to_string());
    event.description = Some("word ".repeat(80));
    let mut cal = Calendar::new();
    cal.add_event(event);

    let ics = cal.to_ical();
    assert_crlf_only(&ics);
    let physical: Vec<&str> = ics.split("\r\n").filter(|line| !line.is_empty()).collect();
    assert!(physical.len() > 4);
    for line in &physical {
        assert!(
            line.len() <= 75,
            "physical line is {} bytes: {line:?}",
            line.len()
        );
    }
    // Every following physical line of the folded SUMMARY starts with a space.
    let summary_start = physical
        .iter()
        .position(|line| line.starts_with("SUMMARY:"))
        .expect("SUMMARY line present");
    let mut collected = String::new();
    for (offset, line) in physical[summary_start..].iter().enumerate() {
        if offset == 0 {
            collected.push_str(&line["SUMMARY:".len()..]);
        } else if let Some(rest) = line.strip_prefix(' ') {
            collected.push_str(rest);
        } else {
            break;
        }
    }
    assert_eq!(collected, summary);

    let parsed = Calendar::parse(&ics).expect("round trip parses");
    assert_eq!(parsed.events[0].summary.as_deref(), Some(summary.as_str()));
    assert_eq!(
        parsed.events[0].description.as_deref(),
        Some("word ".repeat(80).as_str())
    );
    assert_eq!(parsed, cal);
}

#[test]
fn parses_multiple_exdate_lines_and_categories_lines() {
    let text = concat!(
        "BEGIN:VCALENDAR\n",
        "VERSION:2.0\n",
        "PRODID:-//Exdates//EN\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261215T090000Z\n",
        "EXDATE:20261222T090000Z\n",
        "EXDATE;VALUE=DATE:20261225\n",
        "EXDATE;TZID=Europe/Paris:20261229T090000\n",
        "CATEGORIES:One,Two\\,With\\,Commas\n",
        "CATEGORIES:Three\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    let cal = Calendar::parse(text).expect("calendar parses");
    let event = &cal.events[0];
    assert_eq!(
        event.exdates,
        vec![
            utc_spec(2026, 12, 22, 9, 0, 0),
            DateTimeSpec::Date(date(2026, 12, 25)),
            DateTimeSpec::Zoned {
                local: naive(2026, 12, 29, 9, 0, 0),
                tzid: "Europe/Paris".to_string(),
            },
        ]
    );
    assert_eq!(event.categories, vec!["One", "Two,With,Commas", "Three"]);
    let again = Calendar::parse(&cal.to_ical()).expect("round trip parses");
    assert_eq!(again, cal);
}

#[test]
fn to_utc_resolves_each_datetime_kind() {
    assert_eq!(
        utc_spec(2026, 12, 15, 9, 0, 0).to_utc(),
        Some(utc(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        DateTimeSpec::Floating(naive(2026, 12, 15, 9, 0, 0)).to_utc(),
        Some(utc(2026, 12, 15, 9, 0, 0))
    );
    assert_eq!(
        DateTimeSpec::Date(date(2026, 12, 15)).to_utc(),
        Some(utc(2026, 12, 15, 0, 0, 0))
    );
    // Paris is UTC+1 in January.
    assert_eq!(
        DateTimeSpec::Zoned {
            local: naive(2026, 1, 15, 9, 0, 0),
            tzid: "Europe/Paris".to_string(),
        }
        .to_utc(),
        Some(utc(2026, 1, 15, 8, 0, 0))
    );
    // Unknown zone id.
    assert_eq!(
        DateTimeSpec::Zoned {
            local: naive(2026, 1, 15, 9, 0, 0),
            tzid: "Mars/Olympus".to_string(),
        }
        .to_utc(),
        None
    );
    // Spring-forward gap (2026-03-29 02:30 does not exist in Paris).
    assert_eq!(
        DateTimeSpec::Zoned {
            local: naive(2026, 3, 29, 2, 30, 0),
            tzid: "Europe/Paris".to_string(),
        }
        .to_utc(),
        None
    );
    // Ambiguous fall-back time picks the earliest instant (CEST, UTC+2).
    assert_eq!(
        DateTimeSpec::Zoned {
            local: naive(2026, 10, 25, 2, 30, 0),
            tzid: "Europe/Paris".to_string(),
        }
        .to_utc(),
        Some(utc(2026, 10, 25, 0, 30, 0))
    );
}

#[test]
fn serde_style_helpers_display_and_from_str() {
    let cal = Calendar::parse(&sample_calendar_text()).expect("calendar parses");
    let ics = cal.to_ical();
    assert_eq!(format!("{cal}"), ics);
    assert_eq!(
        format!("{}", DateTimeSpec::Date(date(2026, 12, 15))),
        "20261215"
    );
    assert_eq!(
        format!("{}", DateTimeSpec::Utc(utc(2026, 12, 15, 9, 0, 0))),
        "20261215T090000Z"
    );
    assert_eq!(
        format!("{}", DateTimeSpec::Floating(naive(2026, 12, 15, 9, 0, 0))),
        "20261215T090000"
    );
    let parsed: Calendar = ics.parse().expect("FromStr works");
    assert_eq!(parsed, cal);
}

#[test]
fn error_missing_calendar() {
    assert_eq!(Calendar::parse(""), Err(IcalError::MissingCalendar));
    assert_eq!(Calendar::parse("  \n\t\n"), Err(IcalError::MissingCalendar));
    let only_event = "BEGIN:VEVENT\nDTSTART:20261215T090000Z\nEND:VEVENT\n";
    assert_eq!(Calendar::parse(only_event), Err(IcalError::MissingCalendar));
}

#[test]
fn error_missing_start() {
    let text = concat!(
        "BEGIN:VCALENDAR\n",
        "VERSION:2.0\n",
        "BEGIN:VEVENT\n",
        "SUMMARY:No start\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    assert_eq!(Calendar::parse(text), Err(IcalError::MissingStart));
}

#[test]
fn error_mismatched_and_unterminated_components() {
    let mismatched = concat!(
        "BEGIN:VCALENDAR\n",
        "VERSION:2.0\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261215T090000Z\n",
        "END:VTODO\n"
    );
    assert_eq!(
        Calendar::parse(mismatched),
        Err(IcalError::MismatchedEnd("VTODO".to_string()))
    );
    assert_eq!(
        Calendar::parse("END:VCALENDAR\n"),
        Err(IcalError::MismatchedEnd("VCALENDAR".to_string()))
    );
    let unterminated = "BEGIN:VCALENDAR\nVERSION:2.0\n";
    assert_eq!(
        Calendar::parse(unterminated),
        Err(IcalError::Unterminated("VCALENDAR".to_string()))
    );
}

#[test]
fn error_malformed_lines() {
    assert!(matches!(
        Calendar::parse("BEGIN:VCALENDAR\nTHIS IS NOT A PROPERTY\nEND:VCALENDAR\n"),
        Err(IcalError::MalformedLine(_))
    ));
    assert!(matches!(
        Calendar::parse("X-OUTSIDE:value\n"),
        Err(IcalError::MalformedLine(_))
    ));
    assert!(matches!(
        Calendar::parse(" folded first\n"),
        Err(IcalError::MalformedLine(_))
    ));
    let missing_trigger = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261215T090000Z\n",
        "BEGIN:VALARM\n",
        "ACTION:DISPLAY\n",
        "DESCRIPTION:No trigger\n",
        "END:VALARM\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    assert!(matches!(
        Calendar::parse(missing_trigger),
        Err(IcalError::MalformedLine(_))
    ));
}

#[test]
fn error_bad_dates_and_values() {
    let bad_date = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261340T090000Z\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    assert_eq!(
        Calendar::parse(bad_date),
        Err(IcalError::InvalidDateTime("20261340T090000Z".to_string()))
    );

    let tzid_with_z = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VEVENT\n",
        "DTSTART;TZID=Europe/Paris:20261215T090000Z\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    assert!(matches!(
        Calendar::parse(tzid_with_z),
        Err(IcalError::InvalidDateTime(_))
    ));

    let bad_sequence = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VEVENT\n",
        "DTSTART:20261215T090000Z\n",
        "SEQUENCE:abc\n",
        "END:VEVENT\n",
        "END:VCALENDAR\n"
    );
    assert_eq!(
        Calendar::parse(bad_sequence),
        Err(IcalError::InvalidValue("SEQUENCE: abc".to_string()))
    );

    let bad_percent = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VTODO\n",
        "PERCENT-COMPLETE:101\n",
        "END:VTODO\n",
        "END:VCALENDAR\n"
    );
    assert_eq!(
        Calendar::parse(bad_percent),
        Err(IcalError::InvalidValue("PERCENT-COMPLETE: 101".to_string()))
    );

    let bad_priority = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VTODO\n",
        "PRIORITY:10\n",
        "END:VTODO\n",
        "END:VCALENDAR\n"
    );
    assert_eq!(
        Calendar::parse(bad_priority),
        Err(IcalError::InvalidValue("PRIORITY: 10".to_string()))
    );
}

#[test]
fn absolute_alarm_trigger_and_todo_alarm_limit() {
    let mut event = Event::new("Alarm host", utc_spec(2026, 12, 15, 9, 0, 0));
    event.alarms.push(Alarm {
        action: "DISPLAY".to_string(),
        trigger: Trigger::Absolute(utc_spec(2026, 12, 15, 8, 45, 0)),
        description: Some("At 8:45".to_string()),
        summary: None,
    });
    let mut cal = Calendar::new();
    cal.add_event(event);
    let ics = cal.to_ical();
    assert!(ics.contains("TRIGGER:20261215T084500Z\r\n"));
    let parsed = Calendar::parse(&ics).expect("parses");
    assert_eq!(
        parsed.events[0].alarms[0].trigger,
        Trigger::Absolute(utc_spec(2026, 12, 15, 8, 45, 0))
    );
    assert_eq!(parsed, cal);

    // A VALARM inside a VTODO is tolerated and ignored (Todo has no alarms).
    let todo_alarm = concat!(
        "BEGIN:VCALENDAR\n",
        "BEGIN:VTODO\n",
        "SUMMARY:With alarm\n",
        "BEGIN:VALARM\n",
        "ACTION:DISPLAY\n",
        "TRIGGER:-PT5M\n",
        "END:VALARM\n",
        "END:VTODO\n",
        "END:VCALENDAR\n"
    );
    let parsed = Calendar::parse(todo_alarm).expect("parses");
    assert_eq!(parsed.todos.len(), 1);
    assert_eq!(parsed.todos[0].summary.as_deref(), Some("With alarm"));
}

#[test]
fn custom_properties_sanitize_all_control_characters() {
    let mut cal = Calendar::new();
    cal.custom.push(Property {
        name: "X-TEST\nINJECT".to_string(),
        params: vec![("X-P".to_string(), "a\tb\0c".to_string())],
        value: "one\u{1f}two\u{7f}three\r\nBEGIN:VEVENT".to_string(),
    });
    let ics = cal.to_ical();
    for line in ics.split("\r\n") {
        assert!(
            !line.chars().any(char::is_control),
            "control character survived in {line:?}"
        );
    }
    assert!(
        ics.contains("X-TEST INJECT;X-P=\"a b c\":one two three  BEGIN:VEVENT"),
        "unexpected output: {ics:?}"
    );
    let parsed = Calendar::parse(&ics).expect("sanitized output parses");
    assert!(parsed.events.is_empty());
    assert_eq!(parsed.custom.len(), 1);
    assert_eq!(parsed.custom[0].name, "X-TEST INJECT");
    assert_eq!(parsed.custom[0].params[0].1, "a b c");
    assert_eq!(parsed.custom[0].value, "one two three  BEGIN:VEVENT");
}
