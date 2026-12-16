# chronic-duration

Human duration parsing and formatting in Rust.

**Ports:** the
[`chronic_duration` gem](https://github.com/henrypoydar/chronic_duration).

Part of the rails-ports workspace (0.1.0). Not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
chronic-duration = { path = "crates/chronic-duration" }
```

## Quick start

```rust
use chronic_duration::{format_clock, format_long, format_short, parse};

assert_eq!(parse("1 hour and 30 minutes").unwrap(), 5400.0);
assert_eq!(parse("1h30m").unwrap(), 5400.0);
assert_eq!(parse("1:30:00").unwrap(), 5400.0);
assert_eq!(format_short(5400.0), "1h 30m");
assert_eq!(format_long(5400.0), "1 hour, 30 minutes");
assert_eq!(format_clock(5400), "1:30:00");
```

## API

| Item | Purpose |
|---|---|
| `parse(input) -> Result<f64, DurationError>` | Parse a human duration into seconds |
| `format_short(seconds) -> String` | Compact units: `"1h 30m"`, `"1d 1h 1m 1s"`, `"0s"` |
| `format_long(seconds) -> String` | Pluralized words: `"1 hour, 30 minutes"`, `"0 seconds"` |
| `format_clock(seconds: i64) -> String` | Clock form: `"1:30:00"`, `"25:01:01"`, `"-1:30:00"` |
| `DurationError` | `Empty`, `InvalidNumber`, `UnknownUnit`, `InvalidFormat` |

## Behaviour notes

- Units are case-insensitive: `s/sec/secs/second/seconds`,
  `m/min/mins/minute/minutes`, `h/hr/hrs/hour/hours`, `d/day/days`,
  `w/wk/wks/week/weeks`, `mo/month/months` (30 days), `y/yr/yrs/year/years`
  (365 days).
- Terms can be compact (`1d2h3m4s`), space-separated (`1 hour 30 minutes`), or
  separated by commas and `and`. Decimals are allowed (`1.5h` = 5400). Repeated
  units sum. A leading `-` negates the whole value; `+` is accepted.
- Clock forms: `H:MM:SS` (minutes and seconds 0..=59) and `MM:SS` (`1:30` is
  90 seconds). Clock components must be ASCII digits.
- `format_short` and `format_long` round to the nearest millisecond, print
  days/hours/minutes/seconds only (weeks and years are absorbed into days), and
  omit zero components. Fractional seconds drop trailing zeros (`0.5s`,
  `1.25 seconds`). Zero is `"0s"` / `"0 seconds"`.
- `format_clock` takes whole seconds; hours are unbounded and minutes/seconds
  are zero-padded to two digits.
- Non-finite inputs to the formatters return the float's string form
  (`"NaN"`, `"inf"`) instead of panicking.

## Limits

- No months/years/weeks in formatted output.
- Bare numbers without a unit are rejected (`"5"` is an error); use `"5s"`.
- `format_short`/`format_long` treat a month as 30 days and a year as 365 days
  when parsing, and as 30/365 days when converting back through days.
- Colon forms do not accept decimals.

## Tests

```sh
cargo test -p chronic-duration --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/chronic-duration
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/chronic-duration
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/chronic-duration-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
