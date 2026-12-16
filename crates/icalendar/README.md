# icalendar

iCalendar (RFC 5545) parsing and generation for Rust, shaped like the Ruby
[`icalendar`](https://github.com/icalendar/icalendar) gem.

**Ports:** `icalendar` gem.

Part of the rails-ports workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
icalendar = { path = "crates/icalendar" }
chrono = "0.4"
```

## Quick start

```rust
use chrono::{TimeZone, Utc};
use icalendar::{Calendar, DateTimeSpec, Event};

let mut calendar = Calendar::new();
let mut event = Event::new(
    "Sprint planning",
    DateTimeSpec::Utc(Utc.with_ymd_and_hms(2026, 12, 15, 9, 0, 0).single().unwrap()),
);
event.uid = Some("standup-1@example.com".into());
event.rrule = Some("FREQ=WEEKLY;BYDAY=MO,TU".into());
calendar.add_event(event);

let ics = calendar.to_ical(); // CRLF, folded at 75 octets
let parsed = Calendar::parse(&ics).unwrap();
assert_eq!(parsed.events[0].summary.as_deref(), Some("Sprint planning"));
```

## API

| Item | Purpose |
|---|---|
| `Calendar` | `new`, `parse`, `to_ical`, `add_event`, `add_todo`; public `prodid`, `version`, `calscale`, `method`, `events`, `todos`, `custom`. Implements `Display`, `FromStr`, `Default`. |
| `Event` | `Event::new(summary, start)` plus public fields for UID, summary, description, location, start/end, duration, dtstamp, created, last-modified, sequence, status, categories, url, rrule, exdates, alarms and custom properties. |
| `Todo` | Public fields for UID, summary, description, due, start, status, percent-complete, completed, priority, rrule, custom properties. |
| `Alarm` / `Trigger` | `VALARM` with `Relative(String)` (for example `-PT15M`) or `Absolute(DateTimeSpec)` trigger. |
| `DateTimeSpec` | `Utc`, `Floating`, `Date`, `Zoned { local, tzid }`; `to_utc()` resolves values to UTC with `chrono-tz`. |
| `Property` | Unknown property preserved verbatim (`name`, `params`, raw `value`). |
| `IcalError` | `MissingCalendar`, `MalformedLine`, `InvalidDateTime`, `MissingStart`, `MismatchedEnd`, `Unterminated`, `InvalidValue`. |

## Behaviour notes and divergences

- Parsing accepts CRLF or LF, folded lines (leading space or tab), quoted
  parameters (`TZID="Europe/Paris"`, `CN="Doe, John: Jr."`), and skips
  `VTIMEZONE`, `VJOURNAL` and any unknown component including nested lines.
- Property names and parameter keys are normalised to uppercase and quoted
  parameter values are unquoted. Unknown properties keep their property name,
  parameters and raw value (escapes included).
- `DTSTART` and `DTEND` serialize `Date` values with `VALUE=DATE`; zoned values
  carry `TZID=...`; UTC values end in `Z`; floating values have no suffix.
- `EXDATE` accepts comma-separated values and multiple lines. On output,
  consecutive values with the same kind (and same `TZID`) are grouped onto one
  `EXDATE` line.
- Text values (`SUMMARY`, `DESCRIPTION`, `LOCATION`, `CATEGORIES`, `UID`, alarm
  text, `PRODID`) are escaped/unescaped per RFC 5545 (`\\`, `\;`, `\,`, `\n`).
  Unknown properties keep their raw value, escapes included.
- Output folds every content line at 75 octets (continuation lines start with a
  space and are at most 75 octets) and never splits a UTF-8 character. Every
  line ends with CRLF.
- `Calendar::new()` uses `PRODID:-//rails-ports//icalendar 0.1//EN` and
  `VERSION:2.0`; a missing `VERSION`/`PRODID` in input keeps those defaults.
- `DateTimeSpec::to_utc()` treats `Floating` as UTC wall-clock time, `Date` as
  midnight UTC, and `Zoned` through `chrono-tz` (earliest instant for ambiguous
  DST times; `None` for unknown zones or nonexistent DST times).

## Limits

- `VTODO` has no alarm list in 0.1; a `VALARM` nested in a `VTODO` is ignored
  on parse and not produced on write.
- `RRULE`, `DURATION`, `URL`, `UID`, `BDAY` and `REV`-style values are kept as
  text; recurrence expansion and duration arithmetic are left to other crates.
- `TZID` values are not validated on parse; `VTIMEZONE` definitions are skipped
  rather than interpreted.
- Single-valued properties keep the first occurrence; duplicate lines are
  ignored. Multiple `VCALENDAR` roots keep the first calendar.
- All control characters in user-supplied raw property names, parameter
  names/values and raw values are replaced with spaces on output, so one value
  cannot inject another line or embed control bytes.

## Tests

```sh
cargo test -p icalendar --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/icalendar
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/icalendar
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/icalendar-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
