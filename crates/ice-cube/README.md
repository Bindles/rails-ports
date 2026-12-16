# ice-cube

Recurrence rules for Rust, shaped like the Ruby [`ice_cube`](https://github.com/ice-cube-ruby/ice_cube) gem.

A `Schedule` starts at a UTC instant and holds one or more `Rule`s (secondly
through yearly), optional date and time filters, `count` / `until` limits and
excluded dates. Occurrences are returned in ascending order.

**Ports:** `ice_cube` (schedules, rules, exceptions, RRULE).

Part of the rails-ports workspace (0.1.0). Not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
ice-cube = { path = "crates/ice-cube" }
chrono = "0.4"
```

## Quick start

```rust
use chrono::{TimeZone, Utc};
use ice_cube::{Rule, Schedule, Weekday};

let start = Utc.with_ymd_and_hms(2026, 1, 5, 9, 0, 0).unwrap(); // Monday
let schedule = Schedule::new(start)
    .rule(
        Rule::weekly()
            .day_of_week(Weekday::Mon)
            .day_of_week(Weekday::Wed)
            .day_of_week(Weekday::Fri)
            .count(5),
    )
    .unwrap();

let next = schedule.next_occurrence(start).unwrap();
assert_eq!(next, Utc.with_ymd_and_hms(2026, 1, 7, 9, 0, 0).unwrap());

let from_rrule =
    Schedule::from_rrule_line("FREQ=DAILY;BYHOUR=8,20;COUNT=4", start).unwrap();
assert_eq!(
    from_rrule.to_rrule_line().as_deref(),
    Some("FREQ=DAILY;BYHOUR=8,20;COUNT=4")
);
```

## API

| Item | What it does |
|---|---|
| `Weekday` | `Mon..Sun`, `from_chrono` / `to_chrono`, RRULE `code()` / `from_code()` |
| `Frequency` | `Secondly`, `Minutely`, `Hourly`, `Daily`, `Weekly`, `Monthly`, `Yearly` |
| `Rule::new(freq)` and `Rule::secondly()/minutely()/hourly()/daily()/weekly()/monthly()/yearly()` | Construct a rule with interval 1 |
| `Rule::interval(n)` | Period step (must be ≥ 1) |
| `Rule::day_of_week(day)` | Select (weekly) or expand/filter weekdays |
| `Rule::nth_day_of_week(ord, day)` | e.g. `2, Tue` = second Tuesday; `-1, Fri` = last Friday (monthly only) |
| `Rule::day_of_month(day)` | `1..=31` or negative from month end (`-1` = last day) |
| `Rule::day_of_year(day)` | `1..=366` (yearly only) |
| `Rule::month_of_year(month)` | `1..=12` filter (daily/weekly/monthly) or selected months (yearly) |
| `Rule::hour_of_day(h)` / `minute_of_hour(m)` / `second_of_minute(s)` | Expand times on date frequencies; limit instants on sub-daily frequencies |
| `Rule::count(n)` / `Rule::until(at)` | Limits; count is consumed from `start`, until is inclusive |
| `Rule::to_rrule()` | Serialize to a canonical RRULE line |
| `Rule::frequency()` / `Rule::interval_value()` | Read the frequency and period interval. |
| `Schedule::new(start)`, `.rule(rule)?`, `.add_rule(rule)?`, `.add_exception(at)` | Build a schedule (rules are normalized and validated) |
| `Schedule::start()` / `rules()` / `exceptions()` | Inspect the start instant, validated rules and sorted unique exceptions. |
| `Schedule::from_rrule_line(line, start)?`, `.to_rrule_line()` | Parse / serialize RRULE (Some only for exactly one rule) |
| `next_occurrence(after)` / `previous_occurrence(before)` | Strictly after / before; never before `start` |
| `occurrences(after, limit)` | Strictly after `after` |
| `occurring_between(after, before)` | Inclusive on both ends |
| `Schedule::validate()` | `Err(NoRules)` when the schedule has no rules |
| `IceCubeError` | Typed errors: `InvalidInterval(u32)`, `InvalidDayOfMonth(i32)`, `InvalidDayOfYear(u32)`, `InvalidMonth(u32)`, `InvalidHour(u32)`, `InvalidMinute(u32)`, `InvalidSecond(u32)`, `InvalidCount(u32)`, `InvalidOrdinal(i8)`, `UnsupportedModifier { frequency, modifier }`, `NoRules`, `InvalidRrule(String)`, `UnsupportedRruleKey(String)` |

## Behaviour notes

- **Times are UTC only.** Time zones and DST are not modelled; convert at the
  application edge. This is the main limit compared with the Ruby gem.
- **Start is an occurrence when it matches the rule.** For simple rules
  (daily, weekly on the start weekday, monthly on the start day, yearly on the
  start date) `start` itself matches; `count` includes it and
  `next_occurrence(start)` is strictly after it.
- **Builder normalisation.** Adding a rule to a schedule sorts and removes
  duplicate weekdays, ordinals, days, months and times before validation.
  `Rule::to_rrule()` applies the same normalisation.
- **Weekly** periods start on Monday. With `interval(2)` the active week is
  every second Monday-based week; days of the start's week before `start` are
  skipped.
- **Monthly** days that do not exist in a month are skipped (no clamping):
  `day_of_month(31)` skips February, April, June, September and November;
  `day_of_month(-1)` is the last day; `nth_day_of_week(5, Mon)` skips months
  with only four Mondays. When `day_of_month` and a weekday selector are both
  given, the weekday selector filters the chosen days (intersection).
- **Yearly** uses the listed `month_of_year` values (default: start's month)
  and listed days (default: start's day), or `day_of_year`. Invalid dates such
  as February 30 are skipped (and yield no occurrences). With only
  `day_of_week`, yearly expands to every matching weekday inside the chosen
  months.
- **Time sets** on date frequencies are the cartesian product of the allowed
  hours × minutes × seconds; an empty list inherits the corresponding field
  from `start`.
- **Count and until**: `count(n)` counts a rule's first `n` occurrences from
  `start` inclusive, even when you query with a later `after`. `until(t)` is
  inclusive. Exceptions are applied after count, so removing an occurrence does
  not add a replacement.
- **Multiple rules** are merged, sorted ascending and de-duplicated;
  exceptions remove exact instants from the merged set.
- **Bounded search**: checks are capped by the 400-year Gregorian cycle, so
  impossible rules return `None` quickly instead of looping (for example
  `day_of_month(30).month_of_year(2)` or a leap day under an interval that
  never lands on a leap year). Count-limited schedules are scanned from the
  start, O(count) per query step.
- **Sub-daily filters** (`hour_of_day`, etc.) are limits on the stepped
  instants. Date filters (`day_of_week`, `day_of_month`, `month_of_year`,
  `day_of_year`) are rejected on secondly/minutely/hourly rules with
  `UnsupportedModifier`.

## RRULE support

Supported keys: `FREQ`, `INTERVAL`, `COUNT`, `UNTIL` (`YYYYMMDD` or
`YYYYMMDDTHHMMSSZ`), `BYDAY` (plain or with an ordinal such as `+2TU`,
`-1FR`; both `+2TU` and `2TU` parse), `BYMONTHDAY` (negatives allowed),
`BYMONTH`, `BYHOUR`, `BYMINUTE`, `BYSECOND`, `WKST=MO` (accepted; any other
value is an error). `BYYEARDAY` is supported as an extension so that
`Rule::day_of_year` round-trips. A leading `RRULE:` prefix, lowercase keys and
values, and surrounding whitespace are accepted. Unknown keys, duplicate keys,
bad values and unsupported modifier combinations are errors.

Canonical output order: `FREQ`, `INTERVAL` (omitted when 1), `BYDAY`,
`BYMONTHDAY`, `BYMONTH`, `BYYEARDAY` (only when set), `BYHOUR`, `BYMINUTE`,
`BYSECOND`, `COUNT` (omitted when unset), `UNTIL` (omitted when unset).
Values are sorted and de-duplicated; positive ordinals print with `+`
(`+2TU`). A date-only `UNTIL=YYYYMMDD` means 23:59:59 UTC on that date, so the
whole day is included; it serializes as `YYYYMMDDT235959Z`.

## Limits

- UTC only; no timezone-aware expansion/DST handling.
- RRULE subset only (no `BYWEEKNO`, `BYSETPOS`, custom `WKST`, `RDATE`, or
  `EXDATE` serialization; exceptions live on the `Schedule`).
- `day_of_year` on yearly rules has no month/weekday expansion beyond simple
  filters.
- Deeply impossible search bounds: 146,097 daily periods, 20,871 weekly,
  4,800 monthly, 400 yearly; sub-daily time-filter scans stop after 86,400
  consecutive non-matching steps (a full daily cycle).

## Tests

```sh
cargo test -p ice-cube --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/ice-cube
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/ice-cube
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/ice-cube-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
