# working-hours

Working-hours arithmetic in Rust.

**Ports:** the [`working_hours`
gem](https://github.com/DefactoSoftware/working_hours).

Define a weekly schedule (per-day opening ranges) plus exact-date and annual
holidays, then ask for working time and move through it.

Part of the rails-ports workspace (0.1.0). Not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
working-hours = { path = "crates/working-hours" }
chrono = "0.4"
```

## Quick start

```rust
use chrono::{NaiveDate, Weekday};
use working_hours::{Config, WorkingHours};

let config = Config::default()
    .workday(Weekday::Mon, &[("09:00", "12:00"), ("13:00", "17:00")])
    .unwrap()
    .holiday(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap()); // Tuesday off
let wh = WorkingHours::new(config);

let monday_1130 = NaiveDate::from_ymd_opt(2026, 12, 14)
    .unwrap()
    .and_hms_opt(11, 30, 0)
    .unwrap();
// 30m before lunch + 30m after lunch.
assert_eq!(
    wh.add_working_seconds(monday_1130, 3600),
    Some(NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(13, 30, 0).unwrap())
);
```

## API

| Item | Purpose |
|---|---|
| `Config::default()` / `Config::new()` | Mon-Fri 09:00-17:00, no holidays |
| `Config::workday(day, &[("09:00", "17:00"), ...])` | Replace one weekday's ranges; validates times, order and overlaps |
| `Config::remove_workday(day)` | Clear one weekday |
| `Config::holiday(NaiveDate)` | Add an exact-date holiday |
| `Config::annual_holiday(month, day)` | Add an every-year holiday (Feb 29 allowed) |
| `WorkingHours::new(config)` / `WorkingHours::default()` | Build the calculator |
| `is_working_time(at)` | Is this local instant inside a half-open working range? |
| `next_working_time(at)` | `at` if working, else next range start (400-year horizon) |
| `working_seconds_between(start, end)` | Overlap of `[start, end)` with working time; 0 if `end <= start` |
| `working_minutes_between` / `working_hours_between` | Same span in minutes / hours |
| `add_working_seconds(start, seconds)` | Advance through working time; negative delegates to subtract |
| `subtract_working_seconds(start, seconds)` | Move back through working time; negative delegates to add |
| `WorkingHoursError` | `InvalidTime`, `InvalidRange`, `OverlappingRanges`, `InvalidHoliday` |

## Behaviour notes and divergences

- Local wall-clock `chrono::NaiveDateTime` only. Time zones and DST are out of
  scope; convert at the edges.
- Times accept `"HH:MM"`, `"HH:MM:SS"` and one-digit hours (`"9:00"`), with
  surrounding whitespace trimmed; `"24:00"` / `"24:00:00"` is accepted only as
  an end time.
- `Config` builder methods consume the value and return a new `Config` (or
  `Result<Config, WorkingHoursError>`). On an error, the partially built value
  is dropped; clone first if you need to keep the original configuration.
- Ranges are sorted, half-open `[start, end)`, non-overlapping; adjacent ranges
  are allowed.
- All searches and arithmetic are bounded by the 400-year Gregorian cycle:
  `next_working_time` and `previous_range_end` search at most 146,097 days, and
  `add_working_seconds` / `subtract_working_seconds` return `None` for spans
  over 400 years of seconds (`12_648_960_000`).
- Zero-length arithmetic normalizes first: `add_working_seconds(at, 0)` is
  `next_working_time(at)`; `subtract_working_seconds(at, 0)` is `at` when
  working, else the end of the previous working range.
- Exhausting a span exactly at a range end (add) or range start (subtract)
  returns that boundary instant.
- `add_working_seconds(at, n)` and `subtract_working_seconds(at, n)` accept
  negative `n` and delegate to the other operation; `i64::MIN` returns `None`.

## Limits

- No per-date custom hours, overnight ranges that cross midnight, time zones,
  or DST. A range ending at `24:00` ends at the next midnight.
- No global/mutable configuration.
- `working_seconds_between` iterates day by day across the requested span; a
  span of many centuries is proportional to its day count.

## Tests

```sh
cargo test -p working-hours --all-features --locked --offline
```

The suite covers default and custom schedules, multi-range days, validation
errors, exact and annual holidays, boundaries, add/subtract normalization and
weekend/weekday crossings, midnight-ending ranges, the no-schedule horizon,
chrono range edges and error messages.

## License

MIT.

[port-repo]: https://github.com/Bindles/working-hours
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/working-hours
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/working-hours-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
