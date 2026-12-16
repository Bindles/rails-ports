//! iCalendar (RFC 5545) parsing and generation, shaped like the
//! [`icalendar`](https://github.com/icalendar/icalendar) Ruby gem.
//!
//! The crate covers the parts most Rails apps need: calendars, events, todos,
//! alarms, date/time value types, line folding, text escaping, and
//! round-trippable `RRULE`/`EXDATE`/`CATEGORIES` values.
//!
//! ```
//! use chrono::{TimeZone, Utc};
//! use icalendar::{Calendar, DateTimeSpec, Event};
//!
//! let start = DateTimeSpec::Utc(Utc.with_ymd_and_hms(2026, 12, 15, 9, 0, 0).single().unwrap());
//! let mut calendar = Calendar::new();
//! calendar.add_event(Event::new("Standup", start));
//!
//! let ics = calendar.to_ical();
//! assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
//! let parsed = Calendar::parse(&ics).unwrap();
//! assert_eq!(parsed.events.len(), 1);
//! assert_eq!(parsed.events[0].summary.as_deref(), Some("Standup"));
//! ```
//!
//! # What is supported
//!
//! - `VCALENDAR` properties: `VERSION`, `PRODID`, `CALSCALE`, `METHOD`, and
//!   unknown properties preserved in [`Calendar::custom`].
//! - `VEVENT` with UID, summary, description, location, DTSTART, DTEND,
//!   DURATION, DTSTAMP, CREATED, LAST-MODIFIED, SEQUENCE, STATUS, CATEGORIES,
//!   URL, RRULE, EXDATE, custom properties and nested `VALARM`s.
//! - `VTODO` with UID, summary, description, DTSTART, DUE, STATUS,
//!   PERCENT-COMPLETE, COMPLETED, PRIORITY, RRULE and custom properties.
//! - Date/time forms: UTC (`...Z`), floating local, all-day `DATE`, and
//!   `TZID=...` zoned local times (the zone id is kept as text, no VTIMEZONE
//!   expansion).
//! - Parsing accepts CRLF or LF, folded lines, quoted parameters, and skips
//!   `VTIMEZONE` and unknown components. Output always uses CRLF and folds
//!   lines at 75 octets without splitting UTF-8 characters.
//!
//! # Limits (documented divergences)
//!
//! - `VTODO` has no alarm list in this version; a `VALARM` nested in a `VTODO`
//!   is ignored on parse and cannot be produced on write.
//! - `RRULE` is preserved as text (use a recurrence crate if you need to expand
//!   it) and `DURATION` on events is preserved as text.
//! - Quoted parameters, nested components and `VTIMEZONE` are not interpreted
//!   beyond what the data model needs. `TZID` values are not validated against
//!   the IANA database on parse; [`DateTimeSpec::to_utc`] resolves known zones
//!   through `chrono-tz`.
//! - Properties with an escaped colon or semicolon in a raw custom value are
//!   preserved verbatim with their escape sequences intact.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod parser;
mod text;
mod writer;

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use thiserror::Error;

/// A date or date-time value in an iCalendar property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DateTimeSpec {
    /// `YYYYMMDDTHHMMSSZ` — a UTC instant.
    Utc(DateTime<Utc>),
    /// `YYYYMMDDTHHMMSS` — a local time with no zone (floating).
    Floating(NaiveDateTime),
    /// `YYYYMMDD` (normally with `VALUE=DATE`) — an all-day date.
    Date(NaiveDate),
    /// `YYYYMMDDTHHMMSS` with a `TZID=...` parameter.
    Zoned {
        /// Local wall-clock time in the named zone.
        local: NaiveDateTime,
        /// Zone identifier exactly as carried by the `TZID` parameter.
        tzid: String,
    },
}

impl DateTimeSpec {
    /// Interpret this value as a UTC instant.
    ///
    /// - `Utc` returns itself.
    /// - `Floating` is treated as UTC wall-clock time.
    /// - `Date` becomes midnight UTC on that date.
    /// - `Zoned` is resolved with `chrono-tz`; an unknown zone id, or a local
    ///   time that is ambiguous/nonexistent because of DST, returns `None`.
    ///   When a local time is ambiguous the earliest instant is used.
    pub fn to_utc(&self) -> Option<DateTime<Utc>> {
        match self {
            DateTimeSpec::Utc(dt) => Some(*dt),
            DateTimeSpec::Floating(local) => Some(Utc.from_utc_datetime(local)),
            DateTimeSpec::Date(date) => date
                .and_hms_opt(0, 0, 0)
                .map(|local| Utc.from_utc_datetime(&local)),
            DateTimeSpec::Zoned { local, tzid } => {
                let tz: Tz = tzid.parse().ok()?;
                tz.from_local_datetime(local)
                    .earliest()
                    .map(|dt| dt.with_timezone(&Utc))
            }
        }
    }
}

impl fmt::Display for DateTimeSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DateTimeSpec::Utc(dt) => write!(f, "{}", dt.format("%Y%m%dT%H%M%SZ")),
            DateTimeSpec::Floating(local) => write!(f, "{}", local.format("%Y%m%dT%H%M%S")),
            DateTimeSpec::Date(date) => write!(f, "{}", date.format("%Y%m%d")),
            DateTimeSpec::Zoned { local, .. } => write!(f, "{}", local.format("%Y%m%dT%H%M%S")),
        }
    }
}

/// A property preserved verbatim (name, params, raw value).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    /// Uppercase property name, e.g. `X-WR-CALNAME`.
    pub name: String,
    /// Parameters as `(KEY, value)` pairs with uppercase keys and unquoted values.
    pub params: Vec<(String, String)>,
    /// Raw property value (escape sequences are kept as parsed).
    pub value: String,
}

/// When a `VALARM` fires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trigger {
    /// An iCalendar duration relative to the start (or end) such as `-PT15M`.
    Relative(String),
    /// An absolute date or date-time.
    Absolute(DateTimeSpec),
}

/// A `VALARM` component nested inside an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm {
    /// `ACTION` value, e.g. `DISPLAY`.
    pub action: String,
    /// Trigger value.
    pub trigger: Trigger,
    /// Optional `DESCRIPTION` (text value, unescaped).
    pub description: Option<String>,
    /// Optional `SUMMARY` (text value, unescaped).
    pub summary: Option<String>,
}

/// A `VEVENT` component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// `UID` (text value, unescaped).
    pub uid: Option<String>,
    /// `SUMMARY` (text value, unescaped).
    pub summary: Option<String>,
    /// `DESCRIPTION` (text value, unescaped).
    pub description: Option<String>,
    /// `LOCATION` (text value, unescaped).
    pub location: Option<String>,
    /// `DTSTART` (required).
    pub start: DateTimeSpec,
    /// `DTEND`, when present.
    pub end: Option<DateTimeSpec>,
    /// `DURATION` raw value, e.g. `PT1H`.
    pub duration: Option<String>,
    /// `DTSTAMP`.
    pub dtstamp: Option<DateTime<Utc>>,
    /// `CREATED`.
    pub created: Option<DateTime<Utc>>,
    /// `LAST-MODIFIED`.
    pub last_modified: Option<DateTime<Utc>>,
    /// `SEQUENCE`.
    pub sequence: Option<u32>,
    /// `STATUS`.
    pub status: Option<String>,
    /// `CATEGORIES` (text values, unescaped).
    pub categories: Vec<String>,
    /// `URL` (raw URI text).
    pub url: Option<String>,
    /// `RRULE` raw value, e.g. `FREQ=WEEKLY;BYDAY=MO,WE`.
    pub rrule: Option<String>,
    /// `EXDATE` values from one or more lines.
    pub exdates: Vec<DateTimeSpec>,
    /// Nested `VALARM` components.
    pub alarms: Vec<Alarm>,
    /// Unknown properties preserved in order.
    pub custom: Vec<Property>,
}

impl Event {
    /// Create an event with `summary` and `start`; every other field is empty.
    pub fn new(summary: impl Into<String>, start: DateTimeSpec) -> Event {
        Event {
            uid: None,
            summary: Some(summary.into()),
            description: None,
            location: None,
            start,
            end: None,
            duration: None,
            dtstamp: None,
            created: None,
            last_modified: None,
            sequence: None,
            status: None,
            categories: Vec::new(),
            url: None,
            rrule: None,
            exdates: Vec::new(),
            alarms: Vec::new(),
            custom: Vec::new(),
        }
    }
}

/// A `VTODO` component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Todo {
    /// `UID` (text value, unescaped).
    pub uid: Option<String>,
    /// `SUMMARY` (text value, unescaped).
    pub summary: Option<String>,
    /// `DESCRIPTION` (text value, unescaped).
    pub description: Option<String>,
    /// `DUE`.
    pub due: Option<DateTimeSpec>,
    /// `DTSTART`.
    pub start: Option<DateTimeSpec>,
    /// `STATUS`.
    pub status: Option<String>,
    /// `PERCENT-COMPLETE` (0..=100).
    pub percent_complete: Option<u8>,
    /// `COMPLETED`.
    pub completed: Option<DateTime<Utc>>,
    /// `PRIORITY` (0..=9).
    pub priority: Option<u8>,
    /// `RRULE` raw value.
    pub rrule: Option<String>,
    /// Unknown properties preserved in order.
    pub custom: Vec<Property>,
}

/// A `VCALENDAR` component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calendar {
    /// `PRODID` (text value, unescaped).
    pub prodid: String,
    /// `VERSION`, normally `2.0`.
    pub version: String,
    /// `CALSCALE`, when present.
    pub calscale: Option<String>,
    /// `METHOD`, when present.
    pub method: Option<String>,
    /// `VEVENT` components in document order.
    pub events: Vec<Event>,
    /// `VTODO` components in document order.
    pub todos: Vec<Todo>,
    /// Unknown calendar properties preserved in order.
    pub custom: Vec<Property>,
}

impl Default for Calendar {
    fn default() -> Calendar {
        Calendar::new()
    }
}

impl Calendar {
    /// Create an empty calendar with the crate's default `PRODID` and
    /// `VERSION:2.0`.
    pub fn new() -> Calendar {
        Calendar {
            prodid: "-//rails-ports//icalendar 0.1//EN".to_string(),
            version: "2.0".to_string(),
            calscale: None,
            method: None,
            events: Vec::new(),
            todos: Vec::new(),
            custom: Vec::new(),
        }
    }

    /// Append an event.
    pub fn add_event(&mut self, event: Event) {
        self.events.push(event);
    }

    /// Append a todo.
    pub fn add_todo(&mut self, todo: Todo) {
        self.todos.push(todo);
    }

    /// Parse an iCalendar document into a [`Calendar`].
    ///
    /// Accepts CRLF or LF line endings, folded lines, and skips `VTIMEZONE`
    /// and unknown components. Errors are described by [`IcalError`].
    pub fn parse(input: &str) -> Result<Calendar, IcalError> {
        parser::parse_calendar(input)
    }

    /// Serialize to iCalendar text with CRLF line endings and 75-octet folding.
    pub fn to_ical(&self) -> String {
        writer::write_calendar(self)
    }
}

impl fmt::Display for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_ical())
    }
}

impl FromStr for Calendar {
    type Err = IcalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Calendar::parse(s)
    }
}

/// Errors from parsing iCalendar text.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IcalError {
    /// No `BEGIN:VCALENDAR` component was found.
    #[error("missing BEGIN:VCALENDAR")]
    MissingCalendar,
    /// A content line was not valid, or a property appeared outside a component.
    #[error("malformed line: {0}")]
    MalformedLine(String),
    /// A date or date-time value could not be parsed.
    #[error("invalid date-time: {0}")]
    InvalidDateTime(String),
    /// A `VEVENT` had no `DTSTART`.
    #[error("VEVENT is missing DTSTART")]
    MissingStart,
    /// An `END` did not match the open component.
    #[error("mismatched END: {0}")]
    MismatchedEnd(String),
    /// A component was still open at the end of input.
    #[error("unterminated component: {0}")]
    Unterminated(String),
    /// A known property had an invalid value (for example a non-numeric SEQUENCE).
    #[error("invalid property value: {0}")]
    InvalidValue(String),
}
