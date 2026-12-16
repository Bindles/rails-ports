# dateutil

Relative date arithmetic, flexible date parsing and RFC 5545 recurrence rules,
shaped like the core of Python's `python-dateutil`.

**Ports:** python-dateutil (PyPI: `python-dateutil`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
dateutil = { path = "../python-ports/crates/dateutil" }
```

Dependencies: `chrono` and `thiserror`.

## Quick start

```rust
use chrono::{Datelike, NaiveDate, Weekday};
use dateutil::{parse, Frequency, RRule, Relativedelta};

fn main() {
    // Calendar-aware offsets with end-of-month preservation.
    let jan31 = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
    let feb29 = Relativedelta::new().months(1).apply_date(jan31);
    assert_eq!(feb29, NaiveDate::from_ymd_opt(2024, 2, 29));

    let tue = NaiveDate::from_ymd_opt(2024, 1, 2).unwrap();
    assert_eq!(
        Relativedelta::new().weekday(-1, Weekday::Mon).apply_date(tue),
        NaiveDate::from_ymd_opt(2024, 1, 1)
    );

    // Flexible parsing; missing offsets mean UTC.
    let parsed = parse("December 15, 2026 9:30 PM").unwrap();
    assert_eq!(parsed.to_rfc3339(), "2026-12-15T21:30:00+00:00");
    let parsed = parse("2024-01-31T09:30:00+02:00").unwrap();
    assert_eq!(parsed.offset().local_minus_utc(), 2 * 3600);

    // Recurrence rules.
    let dtstart = NaiveDate::from_ymd_opt(2024, 1, 1)
        .unwrap()
        .and_hms_opt(9, 0, 0)
        .unwrap();
    let rule = RRule::parse("FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=4", dtstart).unwrap();
    let days: Vec<u32> = rule.occurrences(10).iter().map(|dt| dt.day()).collect();
    assert_eq!(days, [1, 3, 5, 8]);
    assert_eq!(
        rule.to_string(),
        "RRULE:FREQ=WEEKLY;COUNT=4;BYDAY=MO,WE,FR"
    );

    let monthly = RRule::new(dtstart).frequency(Frequency::Monthly).bymonthday(-1);
    let first = monthly.occurrences(1)[0];
    assert_eq!(first.format("%Y-%m-%d").to_string(), "2024-01-31");
}
```

## API

The three modules are public and their main types are re-exported at the crate
root (`dateutil::Relativedelta`, `dateutil::parse`, `dateutil::RRule`, ...).

### `relativedelta`

| Item | Description |
|---|---|
| `Relativedelta::new()` | Zero delta (`Default` also works). |
| `.years(n)`, `.months(n)`, `.weeks(n)`, `.days(n)`, `.hours(n)`, `.minutes(n)`, `.seconds(n)` | Signed field setters; the last call per field wins. |
| `.weekday(ord, day)` | Weekday rule: positive `ord` counts forward with today as 1, negative counts backward with today as -1, `0` is ignored. |
| `.apply(&NaiveDateTime) -> Option<NaiveDateTime>` | Applies the full delta; `None` on overflow. |
| `.apply_date(&NaiveDate) -> Option<NaiveDate>` | Applies the date part only; time fields are ignored. |

### `parser`

| Item | Description |
|---|---|
| `parse(&str) -> Result<DateTime<FixedOffset>, DateutilError>` | Parses ISO 8601, `YYYY/MM/DD`, RFC 2822-style and month-name dates. |
| `DateutilError::Empty` | Input was empty or whitespace only. |
| `DateutilError::Invalid(String)` | Input did not match a supported shape or had out-of-range values. |

Accepted shapes:

- ISO 8601: `2024-01-31`, `2024-01-31T09:30:00`, `2024-01-31 09:30:00`,
  `2024-01-31T09:30` (seconds default to 0), fractional seconds with `.` or
  `,`, and offsets `Z`, `+02:00`, `-0500`, `+02`. `T`/`t` and `Z`/`z` are
  case-insensitive.
- Slash dates: `2024/01/31`, optionally followed by a time and offset.
- RFC 2822-style: `Wed, 15 Dec 2026 09:30:00 +0000`; the weekday and the time
  are optional, and the only accepted zone names are `UTC` and `GMT`
  (case-insensitive).
- Month-name forms: `15 Dec 2026`, `Dec 15, 2026`, `15 December 2026 21:15`,
  `December 15, 2026 9:30 PM`; optional offset or `UTC`/`GMT` suffix, optional
  `AM`/`PM` (case-insensitive, 12-hour clock rules).
- Time tokens in every accepted form may include fractional seconds with `.`
  or `,`, for example `09:30:00.25` or `9:30:00,5 PM`.

### `rrule`

| Item | Description |
|---|---|
| `Frequency` | `Yearly`, `Monthly`, `Weekly`, `Daily`, `Hourly`, `Minutely`, `Secondly`. |
| `RRule::new(dtstart)` | Empty rule anchored at `dtstart` (no frequency, `INTERVAL=1`, `WKST=MO`). |
| `.frequency(f)`, `.interval(n)`, `.count(n)`, `.until(dt)` | Basic limits; `interval(0)` is raised to 1. |
| `.byweekday(day)`, `.byweekday_ord(ord, day)` | Plain and ordinal `BYDAY` entries; ordinal `0` acts as plain. |
| `.bymonthday(d)`, `.byyearday(d)`, `.bymonth(m)`, `.byhour(h)`, `.byminute(m)`, `.bysecond(s)`, `.bysetpos(p)` | Rule parts; lists are sorted and deduplicated. |
| `.wkst(day)`, `.exdate(dt)`, `.dtstart()` | Week start, excluded date-times, anchor accessor. |
| `RRule::parse(line, dtstart) -> Result<RRule, RRuleError>` | Parses an `RRULE:` line or value. |
| `.to_string()` (via `Display`) | Serializes to canonical `RRULE:...` text. |
| `.occurrences(limit) -> Vec<NaiveDateTime>` | First `limit` occurrences from `dtstart` inclusive. |
| `.between(after, before) -> Vec<NaiveDateTime>` | Occurrences in `[after, before]` inclusive. |
| `RRuleError::Invalid(String)` | Malformed rule, unknown key, duplicate key, missing `FREQ`, bad value. |
| `RRuleError::Unsupported(String)` | Valid RFC 5545 part that is not supported (`BYWEEKNO`). |

## Behaviour

### Relativedelta

1. Years and months are added first. The target day is clamped to the target
   month length, and if the input date is the last day of its month the result
   is the last day of the target month: `2024-01-31 + 1 month = 2024-02-29`,
   `2024-02-29 + 1 month = 2024-03-31`, `2024-04-30 + 1 month = 2024-05-31`,
   `2024-02-29 + 1 year = 2025-02-28`.
2. Weeks (7 days each) and days are added.
3. The weekday rule runs: `weekday(1, Fri)` from Tuesday is the coming Friday;
   `weekday(1, Tue)` from Tuesday is the same day; `weekday(-1, Mon)` from
   Tuesday is the previous Monday; `weekday(-1, Tue)` from Tuesday is the same
   day.
4. Hours, minutes and seconds are added by `.apply` (with nanosecond
   preservation); `.apply_date` stops after step 3.

Builder calls may be made in any order; the apply order above is fixed.

### Parser

- Input is trimmed; empty or whitespace-only input gives `DateutilError::Empty`.
- Missing time zones default to UTC (`+00:00`); missing times default to
  `00:00:00`.
- Time-only input, `MM/DD/YYYY` slash dates, two-digit years, compact
  `YYYYMMDD`, unpadded ISO fields such as `2024-1-5`, and zone names other
  than `UTC`/`GMT` are rejected with `Invalid`.
- Time tokens in ISO, slash, RFC-style and month-name forms accept fractional
  seconds with `.` or `,`; `parse` preserves nanoseconds and returns the
  timezone offset as given.
- A leading weekday in RFC-style input is validated as a weekday name but is
  not checked against the date.
- Invalid calendar dates (`2023-02-29`, `February 30, 2024`) and out-of-range
  clock or offset values are rejected.
- `AM`/`PM` require an hour in `1..=12`; `12 AM` is hour 0 and `12 PM` is
  hour 12.

### RRule

**Parsing.** The optional `RRULE:` prefix, lowercase text and spaces around
parts are accepted. Keys may appear in any order; duplicate keys, unknown keys,
missing `FREQ`, empty parts and invalid values are `Invalid`. `BYWEEKNO` is
`Unsupported`. Supported keys: `FREQ`, `INTERVAL`, `COUNT`, `UNTIL`, `WKST`,
`BYMONTH`, `BYMONTHDAY`, `BYYEARDAY`, `BYDAY`, `BYHOUR`, `BYMINUTE`,
`BYSECOND`, `BYSETPOS`. `UNTIL` accepts `YYYYMMDD` or `YYYYMMDDTHHMMSSZ`
(UTC).

**Expansion.** Periods are anchored at `dtstart` and advance by `INTERVAL`:

- `YEARLY`: one calendar year per period. With no `BY*` day rule, month and
  day come from `dtstart` (so `FREQ=YEARLY` on February 29 fires only in leap
  years). `BYMONTH` limits months; `BYYEARDAY`, `BYMONTHDAY` and `BYDAY`
  select days. When `BYMONTH` is absent, ordinal `BYDAY` entries count within
  the year (`1MO` is the first Monday of the year, `-1FR` the last Friday);
  when `BYMONTH` is present they count within each month.
- `MONTHLY`: one calendar month per period. `BYMONTH` filters months. With no
  `BYMONTHDAY`/`BYDAY`, the day comes from `dtstart` and months without that
  day are skipped (the 31st fires only in 31-day months). Ordinal `BYDAY`
  entries count within the month (`2TU` is the second Tuesday, `-1FR` the last
  Friday). When both `BYMONTHDAY` and `BYDAY` are given, a date must satisfy
  both (Friday the 13th).
- `WEEKLY`: seven-day periods starting on `WKST` (default Monday). `BYDAY`
  selects weekdays; without `BYDAY` the weekday of `dtstart` is used. Ordinal
  `BYDAY` entries act as plain weekdays.
- `DAILY`: one day per period. Date filters (`BYMONTH`, `BYMONTHDAY`,
  `BYYEARDAY`, `BYDAY`) filter days; ordinal `BYDAY` entries act as plain
  weekdays.
- `HOURLY`, `MINUTELY`, `SECONDLY`: periods advance by the interval in
  hours/minutes/seconds from `dtstart` (floored to the unit). Smaller time
  fields expand from `BYMINUTE`/`BYSECOND`, larger ones filter, and date
  filters apply to the period date.

**Times.** For date frequencies, hours, minutes and seconds come from
`BYHOUR`, `BYMINUTE`, `BYSECOND` when present, otherwise from `dtstart`. The
cartesian product is sorted. Fractional seconds of `dtstart` are ignored: the
anchor is truncated to whole seconds when the rule is created, so a matching
occurrence at the same second is not dropped.

**BYSETPOS.** Applied to the sorted, deduplicated candidate set of each
period, before candidates earlier than `dtstart` are dropped. Positions are
1-based; negative positions count from the end; out-of-range positions are
skipped.

**Limits and filtering.** Values before `dtstart` are dropped. `COUNT` counts
generated instances (from `dtstart` inclusive, before `EXDATE` removal);
`UNTIL` is inclusive (`UNTIL=YYYYMMDD` includes the whole day). `EXDATE`
matches exact date-times and removes them from the output without freeing a
`COUNT` slot. If `COUNT` and `UNTIL` are both present, both apply. If no
`FREQ` is set, no occurrences are generated.

**Serialization.** Canonical part order is `FREQ`, `INTERVAL`, `COUNT`,
`UNTIL`, `WKST`, `BYMONTH`, `BYMONTHDAY`, `BYYEARDAY`, `BYDAY`, `BYHOUR`,
`BYMINUTE`, `BYSECOND`, `BYSETPOS`. Defaults are omitted (`INTERVAL=1`,
`WKST=MO`). Lists are sorted and deduplicated. Positive `BYDAY` ordinals carry
a `+` sign (`+2TU`, `-1FR`). `UNTIL` keeps its parsed form: `YYYYMMDD` when
parsed as date-only, otherwise `YYYYMMDDTHHMMSSZ`; the builder's `.until(dt)`
serializes as `YYYYMMDDTHHMMSSZ`.

**Safety bounds.** Searches stop after 400 years, after 1,000,000 periods for
sub-daily frequencies, or after 2,000,000 generated candidate date-times.
Rules that cannot match (for example February 30) return an empty list
instead of looping. `occurrences` and `between` always terminate.

## Divergences and limits

- Fixed offsets only: there is no IANA time-zone database, no `TZID`
  handling and no daylight-saving logic. `dateutil.tz` is not ported.
- `Relativedelta` preserves the last day of the month when adding years or
  months; `apply_date` ignores time fields; weekday rules run before time
  fields.
- For `YEARLY` rules with a `BY*` day rule but no `BYMONTH`, all months are
  searched (RFC 5545 expansion, for example `FREQ=YEARLY;BYDAY=MO` gives
  every Monday of the year and `FREQ=YEARLY;BYMONTHDAY=10` gives the 10th of
  every month). Month and day default to `dtstart` only when no day rule is
  present.
- `UNTIL` date-times must carry a `Z` suffix when parsed; time-zone offsets in
  `UNTIL` are rejected.
- `COUNT` and `UNTIL` may appear together (both limits apply).
- `BYSETPOS` is applied per period before the `dtstart` filter.
- `EXDATE` matches exact date-times; it does not remove by date only.
- Not implemented: `dateutil.tz`, `dateutil.easter`, `BYEASTER`, `BYWEEKNO`,
  `rruleset`/`rrule.rrulestr` with multiple rule lines, `DTSTART`/`EXDATE`
  lines inside `parse`, `cache` options, and `byweekday` weekday objects with
  `n` outside `-53..=53` (the parser rejects ordinals outside that range and
  `0`).
- Precision is one second; sub-second parts are ignored in recurrences.
- The parser does not accept `MM/DD/YYYY`, time-only strings, two-digit years,
  or zone abbreviations other than `UTC`/`GMT`.

## Examples

```rust
use chrono::NaiveDate;
use dateutil::{parse, Frequency, RRule};

let parsed = parse("December 15, 2026 9:30:00.5 PM +02:00").unwrap();
assert_eq!(parsed.to_rfc3339(), "2026-12-15T21:30:00.500+02:00");
assert_eq!(
    parsed.naive_utc().format("%H:%M:%S").to_string(),
    "19:30:00"
);

// Recurrences ignore fractional seconds on dtstart.
let start = NaiveDate::from_ymd_opt(2024, 1, 1)
    .unwrap()
    .and_hms_nano_opt(9, 0, 0, 500_000_000)
    .unwrap();
let rule = RRule::new(start).frequency(Frequency::Daily).count(2);
assert_eq!(
    rule.occurrences(2)[0]
        .format("%Y-%m-%d %H:%M:%S")
        .to_string(),
    "2024-01-01 09:00:00"
);
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/dateutil cargo test -p dateutil --all-features --locked --offline
```

The suite has three test files (`relativedelta.rs`, `parser.rs`, `rrule.rs`)
with 50 integration tests and 8 doctests. It covers month-end and leap-year
semantics, every parser shape and error class (including fractional seconds
in named forms and offset boundaries), every frequency and `BY*` rule,
`BYSETPOS`, `WKST`, `EXDATE`, `COUNT`/`UNTIL` boundaries, `between`,
fractional `dtstart` truncation, parse/serialize round trips, malformed rules
and bounded searches.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/dateutil
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dateutil
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dateutil-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
