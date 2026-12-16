# isodate

ISO 8601 dates, times, datetimes, durations and intervals on top of `chrono`,
shaped like the Python `isodate` package.

**Ports:** isodate (PyPI: `isodate`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
isodate = { path = "../python-ports/crates/isodate" }
```

Dependencies: `chrono` and `thiserror`.

## Quick start

```rust
use isodate::{
    date_isoformat, datetime_isoformat, duration_isoformat, interval_isoformat, parse_date,
    parse_datetime, parse_duration, parse_interval, parse_time, time_isoformat,
};

fn main() {
    let date = parse_date("20240131").unwrap();
    assert_eq!(date_isoformat(&date), "2024-01-31");

    let time = parse_time("09:30:15.5").unwrap();
    assert_eq!(time_isoformat(&time), "09:30:15.5");

    let stamp = parse_datetime("2024-01-31T09:30:15Z").unwrap();
    assert_eq!(datetime_isoformat(&stamp), "2024-01-31T09:30:15+00:00");

    let duration = parse_duration("P1Y2M3DT4H5M6,5S").unwrap();
    assert_eq!(duration_isoformat(&duration), "P1Y2M3DT4H5M6.5S");
    assert_eq!(duration.years, 1);
    assert_eq!(duration.seconds, 6.5);

    // Calendar-aware interval resolution with month-end clamping.
    let interval = parse_interval("2024-01-31T00:00:00Z/P1M").unwrap();
    assert_eq!(
        datetime_isoformat(&interval.end.unwrap()),
        "2024-02-29T00:00:00+00:00"
    );
    assert_eq!(
        interval_isoformat(&interval),
        "2024-01-31T00:00:00+00:00/P1M"
    );
}
```

## API

| Item | Description |
|---|---|
| `IsodateError` | `ParserError(String)` (bad syntax) or `ISO8601Error(String)` (out-of-range value or interval overflow) |
| `IsoDuration` | Public fields `negative`, `years`, `months`, `weeks`, `days`, `hours`, `minutes`, `seconds` |
| `IsoDuration::new()` / `is_zero()` | Zero duration; zero check ignoring the sign |
| `IsoDuration::to_chrono_duration()` | Convert with 1 year = 365 days, 1 month = 30 days; `None` if non-finite or out of range |
| `Interval` | Public fields `start`, `end` (`Option<DateTime<FixedOffset>>`), `duration` (`Option<IsoDuration>`) |
| `parse_date(&str)` / `date_isoformat(&NaiveDate)` | `YYYY-MM-DD` or `YYYYMMDD` |
| `parse_time(&str)` / `time_isoformat(&NaiveTime)` | `HH`, `HH:MM`, `HH:MM:SS[.f]`, `HHMMSS[.f]` |
| `parse_datetime(&str)` / `datetime_isoformat(&DateTime<FixedOffset>)` | Date, `T`, time, optional offset; default UTC |
| `parse_duration(&str)` / `duration_isoformat(&IsoDuration)` | `[-]P...` with optional `T` time part |
| `parse_interval(&str)` / `interval_isoformat(&Interval)` | `start/end`, `start/duration`, `duration/end` |

## Behaviour

- **Dates.** Extended `YYYY-MM-DD` and basic `YYYYMMDD`, four-digit years.
  Month and day must exist in the calendar (`2023-02-29` is an error;
  `2024-02-29` is valid). `date_isoformat` writes `YYYY-MM-DD`.
- **Times.** `HH`, `HH:MM`, `HH:MM:SS`, basic `HHMMSS`; fractional seconds
  (1 to 9 digits after `.`) are allowed only on the forms that include
  seconds. Hours are `00..=23`, minutes and seconds `00..=59`; `24:00` and
  leap seconds are rejected. `time_isoformat` writes `HH:MM:SS` and appends
  `.` plus the nanosecond fraction with trailing zeros removed (`09:30:15.5`,
  `12:30:45.123456789`).
- **Datetimes.** A date, an uppercase `T`, a time, and an optional offset: `Z`,
  `z`, `±HH:MM` or `±HHMM`. Without an offset the value is UTC. Basic and
  extended date/time forms may be mixed (for example
  `20240131T093000.25+0100`). Fractional seconds work on all forms with
  seconds. `datetime_isoformat` writes `YYYY-MM-DDTHH:MM:SS[.f]±HH:MM`; UTC is
  written `+00:00`.
- **Durations.** Optional leading `-` sets `negative`. After `P`, date
  components `nY`, `nM` (months), `nW`, `nD` may appear in that order, then an
  optional `T` followed by `nH`, `nM` (minutes), `nS` in that order. Each
  component appears at most once and must be an unsigned integer; only seconds
  may have a fractional part, with `.` or `,` as the decimal separator.
  At least one component is required. `duration_isoformat` is canonical: zero
  becomes `P0D`, non-zero fields are printed in `Y M W D T H M S` order with
  zero fields omitted, seconds without trailing zeros (`PT0.5S`, `PT1S`), and
  a leading `-` when `negative` is set.
- **`to_chrono_duration`.** Uses fixed factors: 1 year = 365 days, 1 month = 30
  days, 1 week = 7 days. Fields are summed as signed values and then negated
  when `negative` is set; fractional seconds are rounded to nanoseconds.
  Returns `None` for non-finite seconds or results outside `chrono::Duration`.
- **Intervals.** `parse_interval` accepts exactly three shapes with one `/`:
  `start/end`, `start/duration` and `duration/end`. An endpoint is a datetime
  or a date-only value (read as midnight UTC). A side is a duration when it
  starts with `P` or `-P`. Open intervals (empty side) and two durations are
  `ParserError`. `start/end` keeps both endpoints as given (inverted ranges are
  not rejected) and leaves `duration` as `None`. With a duration, the missing
  side is computed and all three fields are filled.
- **Calendar arithmetic in intervals.** Years and months are combined into one
  month shift on the local naive datetime: the day is clamped to the end of
  the target month and the offset is preserved. For example,
  `2024-01-31 + P1M = 2024-02-29` and `2024-02-29 + P1Y = 2025-02-28`.
  Because years and months shift together, `2024-02-29 + P1Y2M = 2025-04-29`.
  Weeks, days, hours, minutes and seconds are then added or subtracted as a
  time span. A negative duration flips the direction (a negative duration
  after the start moves the end backwards; before the end moves the start
  forwards). Overflow is `ISO8601Error`.
- **`interval_isoformat`.** Emits `start/end` when `duration` is `None`;
  otherwise `start/duration` when `start` is present, else `duration/end`.
  Parsed intervals always have both endpoints filled, so output is complete;
  an interval parsed from `duration/end` is normalized to `start/duration`
  (for example `P1M/2024-03-31T00:00:00Z` prints as
  `2024-02-29T00:00:00+00:00/P1M`). The computed values are unchanged.

### Errors

- `ParserError`: the text does not match the accepted shape (wrong length,
  bad separators, missing `T`, out-of-order or duplicate duration components,
  a fraction on a non-seconds duration component, malformed offset, more than
  9 fractional digits, open interval or two durations).
- `ISO8601Error`: the shape matched but a value is out of range (month 13,
  February 30, hour 24, minute 60, offset beyond `±23:59`, `i64` overflow,
  non-finite seconds) or interval arithmetic overflowed.

## Divergences and limits

- Only the syntax listed above is accepted. Week dates (`2024-W05-1`), ordinal
  dates (`2024-031`), reduced precision (`2024-01`), expanded or negative
  years, and fractional hours/minutes (`12.5`, `12:30.5`) are rejected.
- Datetimes require an uppercase `T`; a space between date and time is
  rejected. Time zone names and offsets with seconds are rejected.
- `datetime_isoformat` always uses a numeric offset (`+00:00`, never `Z`) and
  prints offsets as `±HH:MM`; a `FixedOffset` constructed manually with a
  non-zero seconds part loses those seconds when formatted.
- Date-only interval endpoints (`2024-01-01/P1D`) are an extension: the strict
  `isodate` datetime type has no date-only endpoints. They are returned as
  midnight UTC.
- `interval_isoformat` on manually built open or incomplete intervals is
  best-effort: `start/`, `/end`, a bare duration, or an empty string. Parsing
  never produces open intervals.
- Years outside `0000..=9999` cannot be parsed (four digits only), although
  `chrono::NaiveDate` can hold them; formatting prints their full signed year
  number with no extra padding (`-1-12-31`, `10000-01-01`). A parsed interval
  endpoint can therefore land after year 9999 (for example
  `9999-12-31T23:59:59Z/PT1H`) and format as `10000-01-01T00:59:59+00:00`.
- `parse_datetime` accepts fractional seconds up to 9 digits (nanoseconds);
  digits beyond that are rejected rather than rounded.
- Duration components are `i64` (seconds `f64`). Values that do not fit are
  `ISO8601Error`; very large finite second values parse but convert to `None`
  in `to_chrono_duration` and fail interval arithmetic.
- `IsoDuration` fields are public and signed. Parsed durations are always
  non-negative with the sign in `negative`; manual negative components are
  summed as signed values in arithmetic, while `duration_isoformat` prints
  magnitudes and takes the sign from `negative`. Non-finite seconds are
  formatted with Rust's `Display` (they are outside the ISO model).
- Leap seconds are rejected by the parsers. `time_isoformat` still prints
  `:60` for a `NaiveTime` constructed with a leap-second nanosecond value.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/isodate cargo test -p isodate --all-features --locked --offline
```

The suite covers every accepted date/time/datetime/duration form, all offset
shapes, fractional seconds and durations, negative durations, all interval
shapes, calendar month-end clamping, overflow, invalid inputs, extreme
formatted years, offsets with non-zero second parts and round trips, plus the
crate-level doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/isodate
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/isodate
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/isodate-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
