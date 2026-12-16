# schedule

Human-friendly periodic job scheduling shaped like Python's `schedule`:
intervals in seconds through weeks, daily/weekly `at("HH:MM")` jobs, tags,
`run_pending`, and an injectable clock for deterministic tests.

**Ports:** schedule (PyPI: `schedule`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
schedule = { path = "../python-ports/crates/schedule" }
```

Dependencies: `chrono`.

## Quick start

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use chrono::{TimeZone, Utc};
use schedule::Scheduler;

fn main() {
    let start = Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 0).unwrap();
    let mut scheduler = Scheduler::with_clock(move || start);

    let runs = Arc::new(AtomicU32::new(0));
    let runs_ref = Arc::clone(&runs);
    let id = scheduler
        .every(10)
        .seconds()
        .tag("heartbeat")
        .do_run(move |_info| {
            runs_ref.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

    assert_eq!(id, 1);
    assert!(scheduler.run_pending().is_empty());

    let due = Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 10).unwrap();
    assert_eq!(scheduler.run_pending_at(due), vec![1]);
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    assert_eq!(
        scheduler.jobs()[0].next_run,
        Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 20).unwrap()
    );

    // Daily job at 09:00 UTC, created at 12:00 UTC -> first run tomorrow.
    let id = scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .tag("daily")
        .do_run(|_info| {})
        .unwrap();
    assert_eq!(id, 2);
    assert_eq!(
        scheduler.jobs()[1].next_run,
        Utc.with_ymd_and_hms(2026, 1, 6, 9, 0, 0).unwrap()
    );
}
```

## API

| Item | Description |
|---|---|
| `JobId` | `u64` id, starting at 1, never reused. |
| `TimeUnit` | `Seconds`, `Minutes`, `Hours`, `Days`, `Weeks` (`Display` gives lowercase names). |
| `JobInfo` | Public snapshot: `id`, `interval`, `unit`, `at_time`, `tag`, `last_run`, `next_run`. |
| `ScheduleError` | `InvalidInterval`, `InvalidAtTime(String)`, `UnknownJob(JobId)` (`Display` + `Error`). |
| `Scheduler::new()` | Empty scheduler using `Utc::now` (`Default` is the same). |
| `Scheduler::with_clock(clock)` | Empty scheduler using `Fn() -> DateTime<Utc> + Send + Sync + 'static`. |
| `.every(interval)` | Start a `JobBuilder` (unit defaults to seconds). |
| `.seconds() .minutes() .hours() .days() .weeks()` | Choose the interval unit. |
| `.at("HH:MM")` | Set a UTC time of day; returns `Result<JobBuilder, ScheduleError>`. Valid for days/weeks jobs. |
| `.tag(&str)` | Attach a tag (last call wins). |
| `.do_run(closure)` | Register `FnMut(&JobInfo) + 'static`, return `Result<JobId, ScheduleError>`. |
| `.run_pending()` | Run jobs due at `clock()`; returns ran ids. |
| `.run_pending_at(now)` | Run jobs with `next_run <= now` in id order; returns ran ids. |
| `.next_run()` | Earliest `next_run` (even when overdue), or `None`. |
| `.cancel(id)` | Remove one job; `UnknownJob` if missing. |
| `.cancel_tag(tag)` | Remove matching jobs; returns the count. |
| `.clear()` | Remove all jobs. |
| `.jobs()` | All `JobInfo` snapshots sorted by id. |
| `.idle_seconds()` | Seconds until the earliest run, clamped to `0.0`; `None` when empty. |

## Behaviour

### First run

The reference time is the scheduler's clock when `do_run` is called.

- **Seconds, minutes, hours** (fixed): `next_run = reference + interval * unit`.
  `at_time` is rejected for these units.
- **Days and weeks without `at`** (fixed):
  `next_run = reference + interval days`
  (weeks use `7 * interval` days).
- **Days with `at("HH:MM")`**: the first datetime at that UTC time strictly
  after the reference whose day offset from the reference date is a multiple of
  the interval. Offset 0 is allowed when the at-time is still ahead of the
  reference time of day. Example: created Monday 08:00 with
  `every(1).days().at("09:00")`
  runs Monday 09:00; created Monday 10:00 it runs Tuesday 09:00; created
  Monday 10:00 with `every(3).days().at("09:00")` it runs Thursday 09:00.
  Calendar arithmetic uses UTC calendar days, so month ends, year ends and
  leap days roll over normally (`28 Feb 2028 10:00` -> `29 Feb 2028 09:00`).
- **Weeks with `at("HH:MM")`**: the same rule with 7-day steps, so runs fall on
  the same weekday as the reference date at the at-time. Offset 0 applies when
  the at-time is still ahead today. Created Monday 10:00 with
  `every(2).weeks().at("09:00")` runs Monday two weeks later at 09:00.

### Running

`run_pending_at(now)` visits jobs in ascending id order. A job is due when
`next_run <= now` (equality counts). Each due job runs **once**, even if
several periods were missed, and its closure receives a `JobInfo` snapshot with
`last_run = Some(now)` and the already updated `next_run`. The stored job is
then updated to that snapshot. `run_pending()` calls `run_pending_at` with the
scheduler's clock.

Rescheduling after a run:

- **Fixed intervals**: advance from the previous `next_run` by whole
  `interval * unit` steps until the result is strictly greater than `now`.
  Example: 10-second job with `next_run = 12:00:10` run at 12:00:35 runs once
  and moves to 12:00:40.
- **Calendar `at` jobs**: recompute from `now` with the first-run rule, so the
  next run is strictly after `now`. A daily job that ran late still moves to
  the next day at the at-time; a weekly job's weekday follows `now`, so a
  missed weekly run on Tuesday reschedules to a later Tuesday.

### Builder rules and errors

- `every(0)` is accepted by `every()`; `.at(..)` and `.do_run(..)` then return
  `ScheduleError::InvalidInterval`. Failed calls do not add jobs or consume ids.
- `.at(text)` accepts `H:MM` or `HH:MM` on a 24-hour clock (`0:00` through
  `23:59`); hours have one or two digits, minutes must have exactly two.
  Anything else (leading/trailing spaces, seconds, `24:00`, `9:5`, ...) returns
  `ScheduleError::InvalidAtTime`.
- `.at(..)` may be called before or after choosing the unit, but a job whose
  unit is not `Days` or `Weeks` returns `ScheduleError::InvalidAtTime` from
  `do_run`.
- Tags may be any string, including empty. `None` and `Some("")` are different
  tags; there is no tag validation error.
- Job closures are `FnMut(&JobInfo) + 'static`. They cannot borrow the
  scheduler or non-`'static` locals; share state with `Arc` (for example
  `Arc<AtomicU32>` or `Arc<Mutex<Vec<_>>>`).
- `idle_seconds()` is the earliest `next_run` minus the clock in seconds
  (fractional), clamped to `0.0` when the job is overdue, and `None` when there
  are no jobs.

## Divergences and limits

- UTC only. There is no local time zone, DST handling or `pytz`-style zone
  support.
- `at("HH:MM")` is supported only for days and weeks jobs. Python `schedule`
  also accepts `.at("HH:MM:SS")` and at-times on other units; here those return
  `ScheduleError::InvalidAtTime`.
- Interval alignment for minutes/hours is relative to creation time
  (`reference + interval`), not to clock boundaries.
- Closures receive only a `JobInfo` snapshot. There is no job argument,
  decorator, `until`, `to` or pending-runs introspection.
- Calendar `at` jobs reschedule from `now` when they run, so a late run moves
  the anchor (see above).
- The clock closure must be `Send + Sync + 'static`, and job closures must be
  `'static`. No async execution; call `run_pending_at` from your runtime.
- No persistence, no cron syntax and no retry logic inside the scheduler.
- Overflowing dates (for example `every(u32::MAX).days()`) saturate at
  `chrono::DateTime::<Utc>::MAX_UTC` instead of panicking; such a job never
  becomes due unless `now` is also `MAX_UTC`.
- Clock time is sampled when the job is created and for `run_pending()` /
  `idle_seconds()`. `run_pending_at(now)` never reads the clock.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/schedule cargo test -p schedule --all-features --locked --offline
```

The suite uses fixed and shared clocks and covers all five units, at-time
alignment for days and weeks, strict-future boundaries, month/year/leap-day
rollovers, missed-run collapsing, id-order execution across multiple jobs,
closure snapshots, cancel / cancel_tag / clear, id reuse rules, `next_run` /
`idle_seconds`, invalid intervals and at-times, at-time unit rejection, and
huge-interval saturation.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/schedule
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/schedule
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/schedule-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
