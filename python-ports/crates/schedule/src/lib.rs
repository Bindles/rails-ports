#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Human-friendly periodic job scheduling shaped like Python's `schedule`.
//!
//! Jobs run on a UTC clock. A [`Scheduler`] holds jobs, tells you when the
//! next one is due, and runs whatever is due when you call
//! [`Scheduler::run_pending`] or [`Scheduler::run_pending_at`]. You can inject
//! a fixed clock with [`Scheduler::with_clock`] so tests never depend on wall
//! time.
//!
//! ```
//! use std::sync::atomic::{AtomicU32, Ordering};
//! use std::sync::Arc;
//!
//! use chrono::{TimeZone, Utc};
//! use schedule::Scheduler;
//!
//! let start = Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 0).unwrap();
//! let mut scheduler = Scheduler::with_clock(move || start);
//! let runs = Arc::new(AtomicU32::new(0));
//! let runs_ref = Arc::clone(&runs);
//! let id = scheduler
//!     .every(10)
//!     .seconds()
//!     .tag("heartbeat")
//!     .do_run(move |_info| {
//!         runs_ref.fetch_add(1, Ordering::SeqCst);
//!     })
//!     .unwrap();
//! assert_eq!(id, 1);
//! assert!(scheduler.run_pending().is_empty());
//!
//! let due = Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 10).unwrap();
//! assert_eq!(scheduler.run_pending_at(due), vec![1]);
//! assert_eq!(runs.load(Ordering::SeqCst), 1);
//! assert_eq!(
//!     scheduler.jobs()[0].next_run,
//!     Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 20).unwrap()
//! );
//! ```
//!
//! # Rules
//!
//! - Intervals are `1..=u32::MAX` units; `every(0)` is accepted by the builder
//!   but `.at(..)` and `.do_run(..)` return [`ScheduleError::InvalidInterval`].
//! - Seconds, minutes, hours, days and weeks without an `at` time are fixed
//!   intervals: `next_run = reference + interval * unit`, where `reference` is
//!   the clock value when the job is created.
//! - Days and weeks with `.at("HH:MM")` are calendar jobs. The next run is the
//!   first datetime at that UTC time strictly after the reference whose day
//!   offset from the reference date is a multiple of the interval. Weeks use
//!   7-day steps, so the run falls on the same weekday as the reference date.
//!   Using `.at(..)` on a seconds, minutes or hours job returns
//!   [`ScheduleError::InvalidAtTime`] from `.do_run(..)`.
//! - [`Scheduler::run_pending_at`] runs every job with `next_run <= now`, in
//!   ascending job id order, and calls each closure once even when several
//!   runs were missed. Each closure receives a [`JobInfo`] snapshot whose
//!   `last_run` is `Some(now)` and whose `next_run` is already the following
//!   run. Fixed-interval jobs advance from their previous `next_run` until it
//!   is strictly after `now`; calendar `at` jobs recompute from `now`.
//!
//! # Limits
//!
//! - UTC only; there is no local time zone or DST handling.
//! - `.at(..)` accepts `H:MM` or `HH:MM` in 24-hour time and is supported for
//!   `days()` and `weeks()` jobs only.
//! - Job closures are `FnMut(&JobInfo) + 'static`: they cannot borrow the
//!   scheduler or any non-`'static` local. Use `Arc` for shared state.
//! - No cron syntax, no persistence across restarts, no async job support and
//!   no retry logic inside the scheduler.
//! - Dates beyond `chrono`'s range saturate at [`chrono::DateTime::<chrono::Utc>::MAX_UTC`].

use std::fmt;

use chrono::{DateTime, Duration, NaiveTime, Utc};

/// Identifier of a scheduled job. Ids start at 1 and are never reused.
pub type JobId = u64;

/// Unit of a job's interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    /// Interval is measured in seconds.
    Seconds,
    /// Interval is measured in minutes.
    Minutes,
    /// Interval is measured in hours.
    Hours,
    /// Interval is measured in days.
    Days,
    /// Interval is measured in weeks (7 days).
    Weeks,
}

impl fmt::Display for TimeUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            TimeUnit::Seconds => "seconds",
            TimeUnit::Minutes => "minutes",
            TimeUnit::Hours => "hours",
            TimeUnit::Days => "days",
            TimeUnit::Weeks => "weeks",
        };
        f.write_str(name)
    }
}

/// Snapshot of a job's public fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobInfo {
    /// Unique job id, starting at 1.
    pub id: JobId,
    /// Interval count (at least 1).
    pub interval: u32,
    /// Interval unit.
    pub unit: TimeUnit,
    /// `Some` when the job was created with `.at("HH:MM")`.
    pub at_time: Option<NaiveTime>,
    /// Optional tag for [`Scheduler::cancel_tag`].
    pub tag: Option<String>,
    /// When the job last ran, if it has run.
    pub last_run: Option<DateTime<Utc>>,
    /// When the job is next due.
    pub next_run: DateTime<Utc>,
}

/// Errors returned by scheduler and builder calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    /// The interval was zero.
    InvalidInterval,
    /// The `at` time was malformed, or `at()` was used with a unit other than
    /// days or weeks.
    InvalidAtTime(String),
    /// No job has the given id.
    UnknownJob(JobId),
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScheduleError::InvalidInterval => f.write_str("interval must be at least 1"),
            ScheduleError::InvalidAtTime(message) => write!(f, "invalid at time: {message}"),
            ScheduleError::UnknownJob(id) => write!(f, "unknown job id {id}"),
        }
    }
}

impl std::error::Error for ScheduleError {}

struct Job {
    info: JobInfo,
    action: Box<dyn FnMut(&JobInfo)>,
}

/// Clock-driven job scheduler.
///
/// `Scheduler::new()` reads the real UTC clock; `with_clock` accepts any
/// `Fn() -> DateTime<Utc> + Send + Sync + 'static` for deterministic tests.
pub struct Scheduler {
    clock: Box<dyn Fn() -> DateTime<Utc> + Send + Sync>,
    next_id: JobId,
    jobs: Vec<Job>,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    /// Create an empty scheduler that reads the current UTC time with
    /// [`Utc::now`].
    pub fn new() -> Scheduler {
        Scheduler {
            clock: Box::new(Utc::now),
            next_id: 1,
            jobs: Vec::new(),
        }
    }

    /// Create an empty scheduler backed by a custom clock.
    pub fn with_clock(clock: impl Fn() -> DateTime<Utc> + Send + Sync + 'static) -> Scheduler {
        Scheduler {
            clock: Box::new(clock),
            next_id: 1,
            jobs: Vec::new(),
        }
    }

    /// Start building a job that repeats every `interval` units.
    ///
    /// An interval of `0` is reported as [`ScheduleError::InvalidInterval`] by
    /// [`JobBuilder::at`] or [`JobBuilder::do_run`].
    pub fn every(&mut self, interval: u32) -> JobBuilder<'_> {
        JobBuilder {
            scheduler: self,
            interval,
            unit: TimeUnit::Seconds,
            at_time: None,
            tag: None,
        }
    }

    /// Run all jobs that are due at the clock's current time.
    ///
    /// Equivalent to `run_pending_at(clock())`.
    pub fn run_pending(&mut self) -> Vec<JobId> {
        let now = (self.clock)();
        self.run_pending_at(now)
    }

    /// Run all jobs due at `now` (`next_run <= now`) in ascending job id
    /// order, returning the ids of the jobs that ran.
    ///
    /// Each due job runs once, even after several missed periods. Its closure
    /// receives a [`JobInfo`] snapshot with `last_run = Some(now)` and the
    /// newly computed `next_run`; the stored job is updated to that snapshot.
    pub fn run_pending_at(&mut self, now: DateTime<Utc>) -> Vec<JobId> {
        let mut ran = Vec::new();
        for job in &mut self.jobs {
            if job.info.next_run <= now {
                let new_next = advance_next(&job.info, now);
                let snapshot = JobInfo {
                    last_run: Some(now),
                    next_run: new_next,
                    ..job.info.clone()
                };
                (job.action)(&snapshot);
                job.info = snapshot;
                ran.push(job.info.id);
            }
        }
        ran
    }

    /// The earliest `next_run` of all jobs, or `None` when there are no jobs.
    pub fn next_run(&self) -> Option<DateTime<Utc>> {
        self.jobs.iter().map(|job| job.info.next_run).min()
    }

    /// Remove a job by id.
    ///
    /// # Errors
    ///
    /// Returns [`ScheduleError::UnknownJob`] when no job has this id.
    pub fn cancel(&mut self, id: JobId) -> Result<(), ScheduleError> {
        match self.jobs.iter().position(|job| job.info.id == id) {
            Some(index) => {
                self.jobs.remove(index);
                Ok(())
            }
            None => Err(ScheduleError::UnknownJob(id)),
        }
    }

    /// Remove every job whose tag equals `tag` and return how many were
    /// removed.
    pub fn cancel_tag(&mut self, tag: &str) -> usize {
        let before = self.jobs.len();
        self.jobs.retain(|job| job.info.tag.as_deref() != Some(tag));
        before - self.jobs.len()
    }

    /// Remove all jobs. Job ids are not reused afterwards.
    pub fn clear(&mut self) {
        self.jobs.clear();
    }

    /// Snapshot of all jobs, sorted by id.
    pub fn jobs(&self) -> Vec<JobInfo> {
        let mut jobs: Vec<JobInfo> = self.jobs.iter().map(|job| job.info.clone()).collect();
        jobs.sort_by_key(|info| info.id);
        jobs
    }

    /// Seconds from the clock's current time until the earliest `next_run`.
    ///
    /// Returns `None` when there are no jobs and clamps negative differences
    /// (an overdue job) to `0.0`.
    pub fn idle_seconds(&self) -> Option<f64> {
        let next = self.next_run()?;
        let now = (self.clock)();
        let diff = next.signed_duration_since(now);
        if diff <= Duration::zero() {
            return Some(0.0);
        }
        Some(diff.num_seconds() as f64 + f64::from(diff.subsec_nanos()) / 1_000_000_000.0)
    }
}

/// Builder for one scheduled job, created by [`Scheduler::every`].
///
/// The unit defaults to seconds. The unit may be chosen before or after
/// [`JobBuilder::at`]; compatibility of `at` with the unit is checked when the
/// job is added by [`JobBuilder::do_run`].
pub struct JobBuilder<'a> {
    scheduler: &'a mut Scheduler,
    interval: u32,
    unit: TimeUnit,
    at_time: Option<NaiveTime>,
    tag: Option<String>,
}

impl fmt::Debug for JobBuilder<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobBuilder")
            .field("interval", &self.interval)
            .field("unit", &self.unit)
            .field("at_time", &self.at_time)
            .field("tag", &self.tag)
            .finish()
    }
}

impl JobBuilder<'_> {
    /// Use seconds as the interval unit (the default).
    pub fn seconds(mut self) -> Self {
        self.unit = TimeUnit::Seconds;
        self
    }

    /// Use minutes as the interval unit.
    pub fn minutes(mut self) -> Self {
        self.unit = TimeUnit::Minutes;
        self
    }

    /// Use hours as the interval unit.
    pub fn hours(mut self) -> Self {
        self.unit = TimeUnit::Hours;
        self
    }

    /// Use days as the interval unit.
    pub fn days(mut self) -> Self {
        self.unit = TimeUnit::Days;
        self
    }

    /// Use weeks (7 days) as the interval unit.
    pub fn weeks(mut self) -> Self {
        self.unit = TimeUnit::Weeks;
        self
    }

    /// Set a UTC time of day (`"H:MM"` or `"HH:MM"`, 24-hour clock) for the
    /// job.
    ///
    /// Supported for [`TimeUnit::Days`] and [`TimeUnit::Weeks`] jobs only;
    /// other units are rejected with [`ScheduleError::InvalidAtTime`] when
    /// [`JobBuilder::do_run`] is called.
    ///
    /// # Errors
    ///
    /// Returns [`ScheduleError::InvalidInterval`] when the interval is zero,
    /// and [`ScheduleError::InvalidAtTime`] when the text is not a valid
    /// `H:MM` / `HH:MM` time in `00:00..=23:59`.
    pub fn at(mut self, time: &str) -> Result<Self, ScheduleError> {
        if self.interval == 0 {
            return Err(ScheduleError::InvalidInterval);
        }
        self.at_time = Some(parse_at_time(time)?);
        Ok(self)
    }

    /// Attach a tag for later [`Scheduler::cancel_tag`]. Calling it again
    /// replaces the tag.
    pub fn tag(mut self, tag: &str) -> Self {
        self.tag = Some(tag.to_owned());
        self
    }

    /// Register the job and its action with the scheduler, returning the new
    /// job id.
    ///
    /// The first run is computed from the scheduler's clock at the moment of
    /// this call.
    ///
    /// # Errors
    ///
    /// - [`ScheduleError::InvalidInterval`] when the interval is zero.
    /// - [`ScheduleError::InvalidAtTime`] when `.at(..)` was set on a job
    ///   whose unit is not days or weeks.
    pub fn do_run<F>(self, action: F) -> Result<JobId, ScheduleError>
    where
        F: FnMut(&JobInfo) + 'static,
    {
        let JobBuilder {
            scheduler,
            interval,
            unit,
            at_time,
            tag,
        } = self;

        if interval == 0 {
            return Err(ScheduleError::InvalidInterval);
        }
        if at_time.is_some() && !matches!(unit, TimeUnit::Days | TimeUnit::Weeks) {
            return Err(ScheduleError::InvalidAtTime(format!(
                "at() is only supported for days() and weeks() jobs, got {unit}"
            )));
        }

        let reference = (scheduler.clock)();
        let next_run = initial_next_run(reference, interval, unit, at_time);
        let id = scheduler.next_id;
        scheduler.next_id = scheduler.next_id.saturating_add(1);
        let info = JobInfo {
            id,
            interval,
            unit,
            at_time,
            tag,
            last_run: None,
            next_run,
        };
        scheduler.jobs.push(Job {
            info,
            action: Box::new(action),
        });
        Ok(id)
    }
}

/// Parse `"H:MM"` or `"HH:MM"` (24-hour) into a [`NaiveTime`].
fn parse_at_time(input: &str) -> Result<NaiveTime, ScheduleError> {
    let Some((hour_text, minute_text)) = input.split_once(':') else {
        return Err(ScheduleError::InvalidAtTime(format!(
            "expected HH:MM, got {input:?}"
        )));
    };
    let hour_ok =
        (1..=2).contains(&hour_text.len()) && hour_text.bytes().all(|byte| byte.is_ascii_digit());
    let minute_ok = minute_text.len() == 2 && minute_text.bytes().all(|byte| byte.is_ascii_digit());
    if !hour_ok || !minute_ok {
        return Err(ScheduleError::InvalidAtTime(format!(
            "expected HH:MM, got {input:?}"
        )));
    }
    let (Ok(hour), Ok(minute)) = (hour_text.parse::<u32>(), minute_text.parse::<u32>()) else {
        return Err(ScheduleError::InvalidAtTime(format!(
            "expected HH:MM, got {input:?}"
        )));
    };
    if hour > 23 || minute > 59 {
        return Err(ScheduleError::InvalidAtTime(format!(
            "time out of range (expected 00:00..=23:59), got {input:?}"
        )));
    }
    NaiveTime::from_hms_opt(hour, minute, 0)
        .ok_or_else(|| ScheduleError::InvalidAtTime(format!("expected HH:MM, got {input:?}")))
}

/// Length of one fixed interval.
fn fixed_delta(interval: u32, unit: TimeUnit) -> Duration {
    let n = i64::from(interval);
    match unit {
        TimeUnit::Seconds => Duration::seconds(n),
        TimeUnit::Minutes => Duration::minutes(n),
        TimeUnit::Hours => Duration::hours(n),
        TimeUnit::Days => Duration::days(n),
        TimeUnit::Weeks => Duration::days(n.saturating_mul(7)),
    }
}

/// Add a duration, saturating at `DateTime::<Utc>::MAX_UTC` on overflow.
fn add_clamped(base: DateTime<Utc>, delta: Duration) -> DateTime<Utc> {
    base.checked_add_signed(delta)
        .unwrap_or(DateTime::<Utc>::MAX_UTC)
}

/// First run for a new job.
fn initial_next_run(
    reference: DateTime<Utc>,
    interval: u32,
    unit: TimeUnit,
    at_time: Option<NaiveTime>,
) -> DateTime<Utc> {
    match at_time {
        Some(at) => next_calendar(reference, interval, unit, at),
        None => add_clamped(reference, fixed_delta(interval, unit)),
    }
}

/// First datetime at `at` (UTC) strictly after `reference` whose day offset
/// from `reference`'s date is a multiple of the step (interval days, or
/// `7 * interval` days for weeks).
fn next_calendar(
    reference: DateTime<Utc>,
    interval: u32,
    unit: TimeUnit,
    at: NaiveTime,
) -> DateTime<Utc> {
    let step_days: i64 = match unit {
        TimeUnit::Days => i64::from(interval),
        TimeUnit::Weeks => i64::from(interval).saturating_mul(7),
        // `at` is rejected for other units; keep a safe fallback anyway.
        _ => return add_clamped(reference, fixed_delta(interval, unit)),
    };

    // Offset 0 is allowed only when the at-time is still strictly in the
    // future relative to the reference time of day.
    let offset_days = if at > reference.time() { 0 } else { step_days };
    let Some(target_date) = reference
        .date_naive()
        .checked_add_signed(Duration::days(offset_days))
    else {
        return DateTime::<Utc>::MAX_UTC;
    };
    DateTime::<Utc>::from_naive_utc_and_offset(target_date.and_time(at), Utc)
}

/// Compute the next run after a job ran at `now`.
fn advance_next(info: &JobInfo, now: DateTime<Utc>) -> DateTime<Utc> {
    if let Some(at) = info.at_time {
        return next_calendar(now, info.interval, info.unit, at);
    }

    let delta = fixed_delta(info.interval, info.unit);
    let delta_secs = delta.num_seconds();
    if delta_secs <= 0 {
        // Jobs are always created with interval >= 1; this guard only keeps
        // the function total.
        return add_clamped(info.next_run, Duration::seconds(1));
    }

    // The job is due, so `now` is at or after `next_run`. Find the smallest
    // number of whole steps that moves `next_run` strictly past `now`.
    let elapsed = now.signed_duration_since(info.next_run);
    let elapsed_secs = if elapsed <= Duration::zero() {
        0
    } else {
        elapsed.num_seconds()
    };
    let steps = elapsed_secs / delta_secs + 1;
    let Some(total_secs) = steps.checked_mul(delta_secs) else {
        return DateTime::<Utc>::MAX_UTC;
    };
    let Some(total) = Duration::try_seconds(total_secs) else {
        return DateTime::<Utc>::MAX_UTC;
    };
    match info.next_run.checked_add_signed(total) {
        Some(next) => next,
        None => DateTime::<Utc>::MAX_UTC,
    }
}
