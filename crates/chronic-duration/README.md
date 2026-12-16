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
| `DurationError` display | Implements `Display + Error`; messages include the bad input or unit |

## Errors

`parse` returns a typed `DurationError` and never panics:

- `Empty` — input is empty or only whitespace.
- `InvalidNumber(String)` — malformed number (for example `1.2.3h`) or numeric overflow.
- `UnknownUnit(String)` — unit word is not in the table above (the lowercased word is kept).
- `InvalidFormat(String)` — bare numbers, a missing unit, a trailing/leading
  `and`, an out-of-range clock field, or other malformed input.

```rust
use chronic_duration::{parse, DurationError};

assert_eq!(parse("  "), Err(DurationError::Empty));
assert!(matches!(parse("5"), Err(DurationError::InvalidFormat(_))));
assert_eq!(parse("5 parsecs"), Err(DurationError::UnknownUnit("parsecs".into())));
assert!(matches!(parse("1.2.3h"), Err(DurationError::InvalidNumber(_))));
```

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
  days/hours/minutes/seconds only (weeks, months and years are absorbed into
  days), and omit zero components. Fractional seconds drop trailing zeros
  (`0.5s`, `1.25 seconds`). Zero is `"0s"` / `"0 seconds"`. Rounding can carry
  into the next unit: `59.9996` formats as `"1m"` / `"1 minute"`.
- `format_clock` takes whole seconds; hours are unbounded and minutes/seconds
  are zero-padded to two digits. Negative values keep a single leading `-`
  (`format_clock(-59)` is `"-0:00:59"`).
- Non-finite inputs to the formatters return the float's string form
  (`"NaN"`, `"inf"`, `"-inf"`) instead of panicking. `parse` rejects totals
  that become non-finite.
- `parse` accepts a leading `+` or `-` (and whitespace after it), normalizes
  negative zero to positive zero, and treats a decimal with no digits after
  the dot (`1.h`) as a whole number.

## Limits

- Formatted output only uses days, hours, minutes and seconds. Weeks, months
  and years are never printed; a parsed `1mo` (30 days) displays as `"30d"`.
- Bare numbers without a unit are rejected (`"5"` is an error); use `"5s"`.
- `parse` maps `mo` to 30 days and `y` to 365 days. These are fixed lengths,
  not calendar months or years, and formatting back only goes through days.
- Colon forms accept only ASCII digits and whole seconds; decimals and signs
  in individual components are rejected. Very large clock components can
  overflow the parsed `u64` and return `InvalidNumber`.
- Values are rounded to the nearest millisecond before formatting, so inputs
  within half a millisecond of zero format as zero (even when negative).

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
