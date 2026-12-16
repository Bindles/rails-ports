# fugit

Cron, duration and natural-language schedule parsing for Rust, shaped like
Ruby's [fugit](https://github.com/floraison/fugit) gem.

**Ports:** `fugit` (cron parsing and time queries, `Fugit::Duration`, and a
subset of `EtOrbi` natural-language phrases).

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports) and the
`rails-ports` workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
fugit = { path = "crates/fugit" }
chrono = "0.4"
```

## Quick start

```rust
use chrono::{TimeZone, Utc};
use fugit::{Cron, Duration, EtOrbi};

let cron = Cron::parse("*/15 9-17 * * 1-5").unwrap();
let after = Utc.with_ymd_and_hms(2026, 12, 18, 16, 50, 0).unwrap();
assert_eq!(
    cron.next_time(after).unwrap(),
    Utc.with_ymd_and_hms(2026, 12, 18, 17, 0, 0).unwrap()
);

assert_eq!(Duration::parse("1h30m").unwrap().seconds(), 5400.0);
assert_eq!(Duration::parse("90m").unwrap().to_string(), "1h30m");

let daily = EtOrbi::parse("every weekday at 9:00").unwrap();
assert!(daily.matches(Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap()));
```

## API

| Item | Purpose |
|---|---|
| `Cron::parse(&str) -> Result<Cron, FugitError>` | Parse 5-field or 6-field cron, or `@yearly`/`@annually`/`@monthly`/`@weekly`/`@daily`/`@midnight`/`@hourly` |
| `Cron::next_time(after)` | First matching instant strictly after `after` (UTC), `None` if impossible |
| `Cron::next_times(after, n)` | Up to `n` matching instants after `after` |
| `Cron::previous_time(before)` | Last matching instant strictly before `before` (UTC) |
| `Cron::matches(at)` | Whether `at` falls on a matching second/minute/hour/date |
| `Duration::parse(&str)` | Parse `1h30m`, `1.5h`, `2 days 3 hours`, `1mo`, `1y`, ...; rejects empty, signed, malformed and overflow values |
| `Duration::seconds()` | Duration in seconds as `f64` |
| `Duration: Display` | Compact canonical form (`90m` -> `1h30m`, `400d` -> `1y1mo5d`) |
| `EtOrbi::parse(&str) -> Result<Cron, FugitError>` | Natural-language phrases listed below |
| `FugitError` | `InvalidCron`, `InvalidField`, `InvalidDuration`, `InvalidNaturalLanguage` |

## Cron syntax

- **5 fields:** `minute hour day-of-month month day-of-week` (seconds are 0).
- **6 fields:** `second minute hour day-of-month month day-of-week`.
- Fields accept `*`, `?` (day-of-month and day-of-week only, same as `*`),
  lists (`1,15`), ranges (`9-17`), steps (`*/15`, `1-10/2`, `5/20`), month
  names (`JAN`-`DEC`) and weekday names (`SUN`-`SAT`), case-insensitive.
- Weekdays are `0..=7`, where 0 and 7 are Sunday.
- `L` in day-of-month means the last day of the month (`L`, `1,L`).
- `nL` in day-of-week means the last weekday `n` of the month (`5L` = last
  Friday, `FRIL` works too).
- `n#k` in day-of-week means the `k`-th weekday `n` of the month (`5#2` =
  second Friday, `0#1` = first Sunday; k is 1..=5).
- When **both** day-of-month and day-of-week are restricted (neither is `*` or
  `?`), a date matches when **either** matches, following Vixie cron
  (`0 0 13 * 5` = every Friday or the 13th). If one side is `*`/`?`, only the
  other constrains.

`next_time`/`previous_time` store field sets in bitmasks, jump over
disallowed dates and months, and select allowed times of day with bit scans.
Impossible schedules such as `0 0 30 2 *` return `None` after scanning at most
one 400-year Gregorian cycle (146,097 days).

Two expressions compare equal when they parse to the same field sets, so
`@daily == 0 0 * * *` and `0 0 * * 7 == 0 0 * * 0`.

## Duration

Units (case-insensitive, singular/plural/short forms):

| Unit | Seconds |
|---|---|
| `s`, `sec`, `second`, `seconds` | 1 |
| `m`, `min`, `minute`, `minutes` | 60 |
| `h`, `hr`, `hour`, `hours` | 3,600 |
| `d`, `day`, `days` | 86,400 |
| `w`, `wk`, `week`, `weeks` | 604,800 |
| `mo`, `month`, `months` | 2,592,000 (30 days) |
| `y`, `yr`, `year`, `years` | 31,536,000 (365 days) |

Decimal values and combined segments are accepted (`1.5h`, `1d12h30m`,
`1h 30m`). Negative and signed durations are rejected. Display decomposes into
years, months, weeks, days, hours, minutes and seconds, largest first, drops
zero units and rounds to one microsecond of precision.

## EtOrbi subset

Case-insensitive; whitespace is collapsed. `HH:MM` accepts one- or two-digit
hours and minutes.

| Phrase | Cron |
|---|---|
| `every second`, `every N seconds`, `every Ns` (N 1..=59) | 6-field seconds step |
| `every minute`, `every N minutes`, `every Nm` (N 1..=59) | minutes step at second 0 |
| `every hour`, `every N hours`, `every Nh` (N 1..=23) | hours step at minute 0 |
| `every day at noon` / `midnight` | `0 12 * * *` / `0 0 * * *` |
| `every day at HH:MM`, `daily at HH:MM`, `at HH:MM` | daily at the time |
| `every weekday at HH:MM` | Monday-Friday at the time |
| `every <weekday> at HH:MM` | `monday`..`sunday`, `mon`..`sun` |
| `every month on the Nth at HH:MM` | ordinal day `1st`..`31st` |

Anything else is rejected with `InvalidNaturalLanguage`, whose message names
the input.

## Limits and divergences

- **UTC only.** Timezone- and DST-aware scheduling is not implemented;
  `next_time`, `previous_time` and `matches` use `DateTime<Utc>`.
- Month and year durations use fixed 30-day and 365-day lengths, as in the
  gem; they are not calendar arithmetic.
- Duration Display uses a single canonical decomposition (`y`, `mo`, `w`, `d`,
  `h`, `m`, `s`) with microsecond precision; the gem's `to_s` options are not
  ported.
- EtOrbi supports only the phrase table above; natural-language dates, times
  such as `5pm`, and arbitrary phrases are out of scope.
- `Cron::parse` rejects wrap-around ranges (`FRI-MON`); ranges must be
  ascending. `?` is accepted only as the whole day-of-month or day-of-week
  field.
- `Cron` does not expose field inspection or `Display`; equality is defined by
  the parsed field sets.
- No seconds-level subsecond schedules: cron ticks happen on whole seconds;
  subsecond components of `after`/`before` are handled for strict ordering and
  ignored by `matches`.
- `Duration::parse` rejects non-finite totals: a large finite number
  multiplied by a unit (for example `1` followed by 308 zeros and `y`) or
  finite segments that sum to infinity return `InvalidDuration`. A duration
  cannot be negative or signed.
- `EtOrbi` normalizes runs of whitespace and ASCII case before matching; only
  the exact phrases in the table above are accepted, with no extra words or
  trailing text.

## Errors

`FugitError` implements `Display + Error` with the raw input preserved in the
message:

```rust
use fugit::{Duration, EtOrbi, FugitError};

assert!(matches!(Duration::parse("1x"), Err(FugitError::InvalidDuration { .. })));
assert!(matches!(EtOrbi::parse("sometimes"), Err(FugitError::InvalidNaturalLanguage { .. })));
let cron_err = fugit::Cron::parse("not a cron").unwrap_err();
assert!(matches!(cron_err, FugitError::InvalidCron(_) | FugitError::InvalidField { .. }));
```

- `InvalidCron(String)` — wrong field count, empty expression, unknown macro.
- `InvalidField { field, value, reason }` — one cron field is malformed, out of
  range, or uses `?` outside day fields.
- `InvalidDuration { input, reason }` — bad number/unit, signed value, or
  non-finite total.
- `InvalidNaturalLanguage { input, reason }` — phrase outside the supported
  EtOrbi subset or an invalid time/ordinal/count.

## Tests

```sh
cargo test -p fugit --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/fugit
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fugit
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fugit-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
