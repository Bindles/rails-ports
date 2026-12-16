# croniter

Cron expression parsing and next/previous iteration shaped like Python's
`croniter`, with seconds last in 6-field expressions and the year last in
7-field expressions.

**Ports:** croniter (PyPI: `croniter`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
croniter = { path = "../python-ports/crates/croniter" }
chrono = "0.4"
```

Dependencies: `chrono` and `thiserror`.

## Quick start

```rust
use chrono::NaiveDate;
use croniter::Croniter;

fn main() {
    let start = NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(10, 30, 15)
        .unwrap();

    // Macros work like croniter's.
    let mut hourly = Croniter::new("@hourly", start).unwrap();
    assert_eq!(
        hourly.get_next().unwrap(),
        NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(11, 0, 0)
            .unwrap()
    );

    // 6 fields: seconds come last.
    let mut at_second_30 = Croniter::new("* * * * * 30", start).unwrap();
    assert_eq!(
        at_second_30.get_next().unwrap(),
        NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(10, 30, 30)
            .unwrap()
    );

    // Lists, ranges, steps and names.
    let mut weekdays = Croniter::new("0 9 * * MON-FRI", start).unwrap();
    let next = weekdays.get_next().unwrap();
    assert_eq!(next.to_string(), "2026-01-02 09:00:00");

    // Day-of-month / day-of-week special forms.
    let last_day = Croniter::new("0 0 L * *", start).unwrap();
    assert_eq!(last_day.next_times(2)[0].to_string(), "2026-01-31 00:00:00");
    let mut last_friday = Croniter::new("0 0 * * 5L", start).unwrap();
    assert_eq!(
        last_friday.get_next().unwrap().to_string(),
        "2026-01-30 00:00:00"
    );
}
```

## API

| Item | Description |
|---|---|
| `Croniter::new(expr, start)` | Parse `expr` and set the cursor to `start` (`chrono::NaiveDateTime`). |
| `Croniter::is_valid(expr)` | `true` when `expr` parses as a valid expression or macro. |
| `get_next(&mut self)` | Earliest match strictly after the cursor; moves the cursor. `None` after 400 years with no match. |
| `get_prev(&mut self)` | Latest match strictly before the cursor; moves the cursor. `None` after 400 years with no match. |
| `next_times(&self, n)` | Up to `n` matches following the cursor; the cursor does not move. |
| `matches(&self, at)` | Whether `at` matches every field (Vixie OR for day-of-month / day-of-week). |
| `CroniterError::InvalidExpression(String)` | Malformed expression: wrong field count, bad value syntax, bad step, unknown name or macro, `@reboot`. |
| `CroniterError::OutOfRange(String)` | Numeric value outside its field's range. |

`Croniter` implements `Debug` and `Clone`; `CroniterError` implements
`std::error::Error`, `Display`, `Clone` and `PartialEq`.

## Expression syntax

| Fields | Order |
|---:|---|
| 5 | `minute hour day-of-month month day-of-week` (seconds are fixed at `0`) |
| 6 | `minute hour day-of-month month day-of-week second` |
| 7 | `minute hour day-of-month month day-of-week second year` |

Field values:

| Field | Range |
|---|---|
| second | `0-59` |
| minute | `0-59` |
| hour | `0-23` |
| day-of-month | `1-31`, plus `L` (last day of the month) |
| month | `1-12` or `JAN`..`DEC` |
| day-of-week | `0-7` or `SUN`..`SAT` (`0` and `7` are Sunday), plus `nL` and `n#k` |
| year | `1970-2099` (7-field expressions only) |

- **Lists:** `a,b,c`.
- **Ranges:** `a-b`. A range whose start is greater than its end wraps around:
  `FRI-MON` is Friday, Saturday, Sunday, Monday; `22-2` in hours is 22, 23,
  0, 1, 2; `25-3` in day-of-month is 25..31 then 1..3.
- **Steps:** `*/n` selects every `n`-th value of the full field; `a-b/n`
  selects every `n`-th value of the range sequence; `a/n` runs from `a` to the
  end of the field and selects every `n`-th value. The step must be positive.
- **Day-of-week folding:** raw value `7` is Sunday (`0`). A day-of-week range
  is folded to the canonical weekdays `0..=6` and deduplicated before a step
  is applied, so `FRI-MON/2` steps over `[Fri, Sat, Sun, Mon]` and selects
  Friday and Sunday. `0-7` covers all seven weekdays.
- **`?`:** accepted only as the whole day-of-month or day-of-week field and
  means the same as `*`.
- **`L` (day-of-month):** standalone or as a list item, for example `1,L`.
  Forms such as `L-3` or `1L` are rejected.
- **`nL` (day-of-week):** the last weekday `n` of the month, for example `5L`
  (last Friday) or `0L`/`7L` (last Sunday). A weekday name may precede `L`
  (`FRIL`).
- **`n#k` (day-of-week):** the `k`-th weekday `n` of the month, with `k` in
  `1..=5` (for example `5#3` is the third Friday). A fifth occurrence only
  matches in months that have one.
- **Names:** the three-letter English abbreviations, case-insensitive
  (`JAN`..`DEC`, `SUN`..`SAT`). Full names and arbitrary prefixes are rejected.
  Weekday values may be numeric or names in ranges, lists, `a/n`, `nL` and
  `n#k`.

### Macros

| Macro | Equivalent |
|---|---|
| `@yearly`, `@annually` | `0 0 1 1 *` |
| `@monthly` | `0 0 1 * *` |
| `@weekly` | `0 0 * * 0` |
| `@daily`, `@midnight` | `0 0 * * *` |
| `@hourly` | `0 * * * *` |

Macros are case-insensitive and must be the whole expression. `@reboot` and
unknown macros are `InvalidExpression`.

## Behaviour

- **Cursor.** `new` sets the cursor to `start`; `get_next` and
  `get_prev` are strict (a cursor that matches is skipped) and move the cursor
  to the returned value. `next_times` works on a copy, so it never moves the
  cursor. When `get_next` or `get_prev` returns `None`, the cursor stays where
  it was.
- **Leap years.** Calendar checks use the proleptic Gregorian rule: years
divisible by 4 are leap years except centuries not divisible by 400, so 1900
and 2100 are skipped while 2000 and 2400 are leap years.
- **Search.** Fields are stored as bitmasks. The search jumps over disallowed
  months and years, then selects allowed times of day in order. It gives up
  after 400 years from the cursor's date. Impossible dates such as `0 0 31 2 *`
  and `0 0 30 2 *` therefore return `None` for both directions quickly.
- **Day-of-month / day-of-week OR (Vixie cron).** When both fields are
  restricted (anything other than a plain `*` or `?`), a date matches when
  *either* field matches. For example `0 0 1 * MON` fires on the 1st of every
  month and on every Monday. When one field is `*`/`?`, only the other field
  constrains the date. Month, year, hour, minute and second always constrain.
- **Five-field expressions** only match at second `0`. **Six-field expressions**
  add seconds last (`* * * * * 30` fires at second 30 of every minute).
- **Seven-field expressions** add the year last and only match years
  `1970..=2099`, even when the year field is `*`. Without a year field, the
  year is unrestricted (dates before 1970 and after 2099 match).
- **`matches`** checks the year, month, day rule, hour, minute and second.
  Instants with a non-zero nanosecond never match.
- **Month lengths and leap years** use the proleptic Gregorian calendar
  (`2100`, `2200`, `2300` are not leap years; `2000` and `2400` are).
- **`nL` and `n#k`** are evaluated against the real calendar month, so a
  "fifth Friday" exists only in months with five Fridays, and `L` handles
  February in leap and non-leap years.

Pinned examples (all covered by tests):

| Expression | Start | Next |
|---|---|---|
| `@hourly` | 2026-01-01 10:30:15 | 2026-01-01 11:00:00 |
| `* * * * * 30` | 2026-01-01 10:30:00 | 2026-01-01 10:30:30, then 10:31:30 |
| `0 9 * * MON-FRI` | 2026-01-09 10:00:00 (Fri) | 2026-01-12 09:00:00 (Mon) |
| `0 22-2 * * *` | 2026-01-01 23:30:00 | 2026-01-02 00:00:00 |
| `0 0 L * *` | 2026-01-15 00:00:00 | 2026-01-31, 2026-02-28, 2026-03-31 |
| `0 0 * * 5L` | 2026-01-01 00:00:00 | 2026-01-30, 2026-02-27, 2026-03-27 |
| `0 0 * * 5#3` | 2026-01-01 00:00:00 | 2026-01-16, 2026-02-20, 2026-03-20 |
| `0 0 1 * MON` | 2026-01-01 00:00:00 | 2026-01-05, 01-12, 01-19, 01-26, 02-01, 02-02 |
| `0 0 29 2 *` | 2026-01-01 00:00:00 | 2028-02-29, 2032-02-29, 2036-02-29 |
| `0 0 1 1 * 0 2030` | 2026-01-01 00:00:00 | 2030-01-01 00:00:00, then `None` |

## Divergences from the Python package and limits

- **Naive time only.** Times are `chrono::NaiveDateTime`; there is no timezone
  or DST handling. Croniter's timezone-aware schedules and DST gap/fold
  adjustments are not ported.
- **Field layout is fixed.** Seconds are always the 6th field and years the
  7th; the `second_at_beginning` option is not provided.
- **Day rule is always OR.** Croniter's `day_or=False` option is not provided.
- **Not implemented:** `L-3`-style day offsets, `W` (nearest weekday), `H`
  hashed fields, random/hash expressions, `ret_type`, and alternate return
  types (`float`, `datetime.date`, etc.).
- **Names** are the three-letter abbreviations only; croniter also accepts
  some longer forms, which are rejected here.
- **`?`** is only accepted as the whole day-of-month or day-of-week field;
  croniter accepts `?` more freely.
- **Year field.** A 7-field expression with `*` as the year only matches
  `1970..=2099`, and year values outside `1970..=2099` are `OutOfRange`.
  Expressions without a year field are not limited to that window.
- **Search horizon** is 400 years for both directions; croniter's internal
  search limits and `max_years_between_matches` are not exposed.
- **Error type.** Croniter raises `CroniterBadCronError` and related
  exceptions for invalid expressions and missing matches; this port returns
  `CroniterError` from `new`/`is_valid` and `Option` from iteration.
- **Performance:** bitmask checks and month/year jumps avoid walking every
  calendar date, and time selection scans allowed values directly. This is
  fast for ordinary schedules and impossible dates, but very dense
  second-level schedules over very long spans still take time proportional to
  the number of matching instants visited.
- **Lenient extensions:** weekday names may precede `L` and `#` (`FRIL`,
  `FRI#3`), following the same folding rules as bare weekday names.

## Examples

```rust
use chrono::NaiveDate;
use croniter::Croniter;

let start = NaiveDate::from_ymd_opt(2097, 1, 1)
    .unwrap()
    .and_hms_opt(0, 0, 0)
    .unwrap();
let mut leap = Croniter::new("0 0 29 2 *", start).unwrap();
let next = leap.get_next().unwrap();
assert_eq!(next.format("%Y-%m-%d").to_string(), "2104-02-29"); // 2100 is not leap
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/croniter cargo test -p croniter --all-features --locked --offline
```

The suite has 29 integration tests (several hundred assertions) plus a
doctest. It covers every field kind, all macros, seconds-last ordering, names
in upper and lower case, lists, ranges, wrapped ranges, steps, `?`, `L`,
`nL`, `n#k`, Vixie OR semantics (including with unrestricted sides), leap
days including century rules (1900/2100 skipped, 2000 kept), month/year
boundaries, strict `get_next`/`get_prev`, cursor stability on failure,
`next_times` (including a zero limit), `matches`, the 7-field year window,
impossible dates and malformed/out-of-range expressions.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/croniter
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/croniter
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/croniter-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
