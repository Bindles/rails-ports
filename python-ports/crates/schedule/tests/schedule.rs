use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Datelike, Duration as ChronoDuration, NaiveTime, TimeZone, Utc};
use schedule::{JobId, JobInfo, ScheduleError, Scheduler, TimeUnit};

fn utc(y: i32, m: u32, d: u32, h: u32, min: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, min, s).unwrap()
}

fn fixed_scheduler(start: DateTime<Utc>) -> Scheduler {
    Scheduler::with_clock(move || start)
}

fn at(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn seconds_job_advances_and_runs_when_due() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_ref = Arc::clone(&recorded);

    let id = scheduler
        .every(10)
        .seconds()
        .do_run(move |info| recorded_ref.lock().unwrap().push(info.clone()))
        .unwrap();
    assert_eq!(id, 1);

    let jobs = scheduler.jobs();
    assert_eq!(jobs.len(), 1);
    let job = &jobs[0];
    assert_eq!(job.id, 1);
    assert_eq!(job.interval, 10);
    assert_eq!(job.unit, TimeUnit::Seconds);
    assert_eq!(job.at_time, None);
    assert_eq!(job.tag, None);
    assert_eq!(job.last_run, None);
    assert_eq!(job.next_run, utc(2026, 1, 5, 12, 0, 10));

    // Clock is 12:00:00, so nothing is due yet.
    assert!(scheduler.run_pending().is_empty());
    assert!(scheduler
        .run_pending_at(utc(2026, 1, 5, 12, 0, 9))
        .is_empty());
    assert!(recorded.lock().unwrap().is_empty());

    // Exactly at next_run counts as due.
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 0, 10)),
        vec![1]
    );
    assert_eq!(
        scheduler.jobs()[0].last_run,
        Some(utc(2026, 1, 5, 12, 0, 10))
    );
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 0, 20));

    {
        let snapshots = recorded.lock().unwrap();
        assert_eq!(snapshots.len(), 1);
        let info = &snapshots[0];
        assert_eq!(info.id, 1);
        assert_eq!(info.interval, 10);
        assert_eq!(info.unit, TimeUnit::Seconds);
        assert_eq!(info.at_time, None);
        assert_eq!(info.tag, None);
        assert_eq!(info.last_run, Some(utc(2026, 1, 5, 12, 0, 10)));
        assert_eq!(info.next_run, utc(2026, 1, 5, 12, 0, 20));
    }

    // One second before the next run: nothing happens.
    assert!(scheduler
        .run_pending_at(utc(2026, 1, 5, 12, 0, 19))
        .is_empty());

    // Running again at the next due time advances another step.
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 0, 20)),
        vec![1]
    );
    assert_eq!(recorded.lock().unwrap().len(), 2);
    assert_eq!(
        scheduler.jobs()[0].last_run,
        Some(utc(2026, 1, 5, 12, 0, 20))
    );
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 0, 30));
}

#[test]
fn run_pending_uses_injected_clock() {
    let clock = Arc::new(Mutex::new(utc(2026, 1, 5, 12, 0, 0)));
    let clock_ref = Arc::clone(&clock);
    let mut scheduler = Scheduler::with_clock(move || *clock_ref.lock().unwrap());
    let count = Arc::new(AtomicU32::new(0));
    let count_ref = Arc::clone(&count);

    scheduler
        .every(30)
        .seconds()
        .do_run(move |_| {
            count_ref.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 30)));
    assert_eq!(scheduler.idle_seconds(), Some(30.0));
    assert!(scheduler.run_pending().is_empty());

    *clock.lock().unwrap() = utc(2026, 1, 5, 12, 0, 25);
    assert_eq!(scheduler.idle_seconds(), Some(5.0));
    assert!(scheduler.run_pending().is_empty());
    assert_eq!(count.load(Ordering::SeqCst), 0);

    *clock.lock().unwrap() = utc(2026, 1, 5, 12, 0, 30);
    assert_eq!(scheduler.idle_seconds(), Some(0.0));
    assert_eq!(scheduler.run_pending(), vec![1]);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 1, 0));
    assert_eq!(scheduler.idle_seconds(), Some(30.0));
}

#[test]
fn minutes_hours_days_weeks_without_at_use_fixed_intervals() {
    let start = utc(2026, 1, 5, 12, 3, 0); // Monday
    assert_eq!(start.weekday(), chrono::Weekday::Mon);
    let mut scheduler = fixed_scheduler(start);

    scheduler.every(5).minutes().do_run(|_| {}).unwrap();
    scheduler.every(2).hours().do_run(|_| {}).unwrap();
    scheduler.every(2).days().do_run(|_| {}).unwrap();
    scheduler.every(1).weeks().do_run(|_| {}).unwrap();
    scheduler.every(2).weeks().do_run(|_| {}).unwrap();

    let jobs = scheduler.jobs();
    assert_eq!(jobs.len(), 5);
    assert_eq!((jobs[0].interval, jobs[0].unit), (5, TimeUnit::Minutes));
    assert_eq!(jobs[0].next_run, utc(2026, 1, 5, 12, 8, 0));
    assert_eq!((jobs[1].interval, jobs[1].unit), (2, TimeUnit::Hours));
    assert_eq!(jobs[1].next_run, utc(2026, 1, 5, 14, 3, 0));
    assert_eq!((jobs[2].interval, jobs[2].unit), (2, TimeUnit::Days));
    assert_eq!(jobs[2].next_run, utc(2026, 1, 7, 12, 3, 0));
    assert_eq!((jobs[3].interval, jobs[3].unit), (1, TimeUnit::Weeks));
    assert_eq!(jobs[3].next_run, utc(2026, 1, 12, 12, 3, 0));
    assert_eq!((jobs[4].interval, jobs[4].unit), (2, TimeUnit::Weeks));
    assert_eq!(jobs[4].next_run, utc(2026, 1, 19, 12, 3, 0));

    // Every job reports no last_run and no at_time.
    for job in &jobs {
        assert_eq!(job.last_run, None);
        assert_eq!(job.at_time, None);
    }

    // The earliest next run is the minutes job.
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 8, 0)));
    assert_eq!(scheduler.idle_seconds(), Some(5.0 * 60.0));
}

#[test]
fn unit_defaults_to_seconds() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let id = scheduler.every(7).do_run(|_| {}).unwrap();
    assert_eq!(id, 1);
    let jobs = scheduler.jobs();
    assert_eq!(jobs[0].unit, TimeUnit::Seconds);
    assert_eq!(jobs[0].interval, 7);
    assert_eq!(jobs[0].next_run, utc(2026, 1, 5, 12, 0, 7));
}

#[test]
fn missed_second_runs_collapse_into_one_execution() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let count = Arc::new(AtomicU32::new(0));
    let count_ref = Arc::clone(&count);

    scheduler
        .every(10)
        .seconds()
        .do_run(move |_| {
            count_ref.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

    // Next run was 12:00:10. At 12:00:35 the job runs once and skips to
    // 12:00:40.
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 0, 35)),
        vec![1]
    );
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(
        scheduler.jobs()[0].last_run,
        Some(utc(2026, 1, 5, 12, 0, 35))
    );
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 0, 40));

    // Missed again by a long way: 12:01:05 is 25 s after 12:00:40, so the
    // next run becomes 12:01:10 without running the skipped occurrences.
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 5, 12, 1, 5)), vec![1]);
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(
        scheduler.jobs()[0].last_run,
        Some(utc(2026, 1, 5, 12, 1, 5))
    );
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 1, 10));
}

#[test]
fn missed_runs_with_subsecond_now_and_minute_jobs() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    scheduler.every(1).seconds().do_run(|_| {}).unwrap();

    // Next run was 12:00:01; now is 12:00:05.500 -> next is 12:00:06.
    let now = utc(2026, 1, 5, 12, 0, 5) + ChronoDuration::milliseconds(500);
    assert_eq!(scheduler.run_pending_at(now), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 0, 6));

    // Minute jobs: created at 12:03, next 12:08; at 12:26 (18 minutes after
    // 12:08, with a 5-minute step) the next run is 12:28.
    let start = utc(2026, 1, 5, 12, 3, 0);
    let mut scheduler = fixed_scheduler(start);
    scheduler.every(5).minutes().do_run(|_| {}).unwrap();
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 26, 0)),
        vec![1]
    );
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 12, 28, 0));
}

#[test]
fn daily_at_runs_same_day_when_time_is_still_ahead() {
    let start = utc(2026, 1, 5, 8, 0, 0); // Monday 08:00 UTC
    let mut scheduler = fixed_scheduler(start);
    let count = Arc::new(AtomicU32::new(0));
    let count_ref = Arc::clone(&count);

    scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(move |_| {
            count_ref.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

    // 09:00 is later today, so the first run is today at 09:00.
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 9, 0, 0));
    assert_eq!(scheduler.jobs()[0].at_time, Some(at(9, 0)));
    assert!(scheduler
        .run_pending_at(utc(2026, 1, 5, 8, 59, 59))
        .is_empty());

    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 5, 9, 0, 0)), vec![1]);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 6, 9, 0, 0));

    // Running a few seconds late still moves to the next day at 09:00.
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 6, 9, 0, 5)), vec![1]);
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(scheduler.jobs()[0].last_run, Some(utc(2026, 1, 6, 9, 0, 5)));
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 7, 9, 0, 0));
}

#[test]
fn daily_at_rolls_to_next_day_once_the_time_has_passed() {
    // Created after 09:00 -> first run tomorrow at 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 10, 0, 0));
    scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 6, 9, 0, 0));

    // Created exactly at 09:00:00 -> strictly after, so tomorrow at 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 9, 0, 0));
    scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 6, 9, 0, 0));

    // Created one second before 09:00 -> today at 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 8, 59, 59));
    scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 9, 0, 0));
}

#[test]
fn multi_day_at_jobs_align_to_the_interval_in_days() {
    // Created Monday 10:00 with every(3) days at 09:00 -> Thursday 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 10, 0, 0));
    scheduler
        .every(3)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 8, 9, 0, 0));

    // Created Monday 08:00 -> today at 09:00 (offset 0); after running at
    // exactly 09:00 the next run is three days later at 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 8, 0, 0));
    scheduler
        .every(3)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 9, 0, 0));
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 5, 9, 0, 0)), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 8, 9, 0, 0));

    // Missed run: at Friday Jan 9 10:00 the job runs once and reschedules
    // from now: +3 days at 09:00 -> Monday Jan 12 09:00.
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 9, 10, 0, 0)), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 12, 9, 0, 0));
    assert_eq!(scheduler.jobs()[0].next_run.weekday(), chrono::Weekday::Mon);
}

#[test]
fn weekly_at_jobs_align_to_the_reference_weekday() {
    // Monday 08:00, every week at 09:00 -> today at 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 8, 0, 0));
    scheduler
        .every(1)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 9, 0, 0));
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 5, 9, 0, 0)), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 12, 9, 0, 0));
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 12, 9, 0, 0)), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 19, 9, 0, 0));

    // Monday 10:00, every week at 09:00 -> next Monday.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 10, 0, 0));
    scheduler
        .every(1)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 12, 9, 0, 0));

    // Monday 10:00, every 2 weeks at 09:00 -> Monday in two weeks.
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 10, 0, 0));
    scheduler
        .every(2)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 19, 9, 0, 0));

    // Wednesday 10:00, every week at 09:00 -> next Wednesday.
    let wednesday = utc(2026, 1, 7, 10, 0, 0);
    assert_eq!(wednesday.weekday(), chrono::Weekday::Wed);
    let mut scheduler = fixed_scheduler(wednesday);
    scheduler
        .every(1)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 14, 9, 0, 0));
}

#[test]
fn weekly_missed_run_reschedules_from_now() {
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 8, 0, 0));
    scheduler
        .every(1)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 5, 9, 0, 0));

    // Tuesday Jan 20 10:00: the run from Jan 19 09:00 was missed. The job
    // runs once and reschedules from now (Tuesday), so the next run is
    // Tuesday Jan 27 09:00.
    let now = utc(2026, 1, 20, 10, 0, 0);
    assert_eq!(now.weekday(), chrono::Weekday::Tue);
    assert_eq!(scheduler.run_pending_at(now), vec![1]);
    assert_eq!(scheduler.jobs()[0].last_run, Some(now));
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 27, 9, 0, 0));
}

#[test]
fn at_accepts_one_or_two_digit_hours_and_validates_time() {
    let start = utc(2026, 1, 5, 8, 0, 0);

    for (text, expected) in [
        ("9:00", at(9, 0)),
        ("09:00", at(9, 0)),
        ("0:00", at(0, 0)),
        ("00:00", at(0, 0)),
        ("23:59", at(23, 59)),
        ("9:05", at(9, 5)),
    ] {
        let mut scheduler = fixed_scheduler(start);
        scheduler
            .every(1)
            .days()
            .at(text)
            .unwrap()
            .do_run(|_| {})
            .unwrap();
        assert_eq!(
            scheduler.jobs()[0].at_time,
            Some(expected),
            "input {text:?}"
        );
    }

    for bad in [
        "24:00", "23:60", "9:5", "000:00", "-1:00", "12", "12:0a", "12:00:00", "", "noon", " 9:00",
        "9:00 ", "12:00:00",
    ] {
        let mut scheduler = fixed_scheduler(start);
        let err = scheduler.every(1).days().at(bad).unwrap_err();
        assert!(
            matches!(&err, ScheduleError::InvalidAtTime(message) if !message.is_empty()),
            "input {bad:?} gave {err:?}"
        );
        assert!(scheduler.jobs().is_empty(), "input {bad:?} added a job");
    }
}

#[test]
fn at_is_rejected_for_seconds_minutes_and_hours_jobs() {
    let start = utc(2026, 1, 5, 8, 0, 0);

    for unit in ["seconds", "minutes", "hours"] {
        let mut scheduler = fixed_scheduler(start);
        let builder = match unit {
            "seconds" => scheduler.every(5).seconds(),
            "minutes" => scheduler.every(5).minutes(),
            _ => scheduler.every(5).hours(),
        };
        // The builder accepts the at-time; the unit check happens when the
        // job is added.
        let builder = builder.at("09:00").unwrap();
        let err = builder.do_run(|_| {}).unwrap_err();
        assert!(
            matches!(&err, ScheduleError::InvalidAtTime(message) if message.contains("days")),
            "{unit}: {err:?}"
        );
        assert!(scheduler.jobs().is_empty(), "{unit} added a job");
        assert!(scheduler
            .run_pending_at(utc(2030, 1, 1, 0, 0, 0))
            .is_empty());
    }
}

#[test]
fn at_may_be_called_before_the_unit_method() {
    // 08:00 + 2 days at 09:00 -> Jan 7 09:00 (offset 2 with a still-future
    // time of day would be offset 0; start at 10:00 forces the first step).
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 10, 0, 0));
    let builder = scheduler.every(2).at("09:00").unwrap().days();
    let id = builder.do_run(|_| {}).unwrap();
    assert_eq!(id, 1);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 7, 9, 0, 0));
    assert_eq!(scheduler.jobs()[0].unit, TimeUnit::Days);
}

#[test]
fn zero_interval_is_reported_by_at_and_do_run() {
    let start = utc(2026, 1, 5, 12, 0, 0);

    let mut scheduler = fixed_scheduler(start);
    let err = scheduler.every(0).seconds().do_run(|_| {}).unwrap_err();
    assert_eq!(err, ScheduleError::InvalidInterval);

    let err = scheduler.every(0).do_run(|_| {}).unwrap_err();
    assert_eq!(err, ScheduleError::InvalidInterval);

    let err = scheduler.every(0).days().at("09:00").unwrap_err();
    assert_eq!(err, ScheduleError::InvalidInterval);

    // A bad time string with a zero interval still reports the interval
    // first.
    let err = scheduler.every(0).days().at("not-a-time").unwrap_err();
    assert_eq!(err, ScheduleError::InvalidInterval);

    assert!(scheduler.jobs().is_empty());
    assert_eq!(scheduler.next_run(), None);
    assert!(scheduler
        .run_pending_at(utc(2030, 1, 1, 0, 0, 0))
        .is_empty());

    // The next valid job still gets id 1 because failures do not consume ids.
    let id = scheduler.every(1).seconds().do_run(|_| {}).unwrap();
    assert_eq!(id, 1);
}

fn add_recording_job(
    scheduler: &mut Scheduler,
    interval: u32,
    tag: Option<&str>,
    log: &Arc<Mutex<Vec<JobId>>>,
) -> JobId {
    let log_ref = Arc::clone(log);
    let mut builder = scheduler.every(interval).seconds();
    if let Some(tag) = tag {
        builder = builder.tag(tag);
    }
    builder
        .do_run(move |info| log_ref.lock().unwrap().push(info.id))
        .unwrap()
}

#[test]
fn multiple_jobs_run_in_id_order_and_report_earliest_next_run() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let log = Arc::new(Mutex::new(Vec::new()));

    let id1 = add_recording_job(&mut scheduler, 30, None, &log);
    let id2 = add_recording_job(&mut scheduler, 10, None, &log);
    let id3 = add_recording_job(&mut scheduler, 20, Some("a"), &log);
    let id4 = add_recording_job(&mut scheduler, 15, Some("a"), &log);
    assert_eq!((id1, id2, id3, id4), (1, 2, 3, 4));

    let jobs = scheduler.jobs();
    assert_eq!(
        jobs.iter().map(|job| job.id).collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
    assert_eq!(jobs[0].next_run, utc(2026, 1, 5, 12, 0, 30));
    assert_eq!(jobs[1].next_run, utc(2026, 1, 5, 12, 0, 10));
    assert_eq!(jobs[2].next_run, utc(2026, 1, 5, 12, 0, 20));
    assert_eq!(jobs[3].next_run, utc(2026, 1, 5, 12, 0, 15));
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 10)));
    assert_eq!(scheduler.idle_seconds(), Some(10.0));

    // At 12:00:20 jobs 2, 3 and 4 are due. They run in ascending id order
    // even though job 4 became due before job 3.
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 0, 20)),
        vec![2, 3, 4]
    );
    assert_eq!(*log.lock().unwrap(), vec![2, 3, 4]);

    let jobs = scheduler.jobs();
    assert_eq!(jobs[0].next_run, utc(2026, 1, 5, 12, 0, 30)); // not yet run
    assert_eq!(jobs[0].last_run, None);
    assert_eq!(jobs[1].next_run, utc(2026, 1, 5, 12, 0, 30));
    assert_eq!(jobs[1].last_run, Some(utc(2026, 1, 5, 12, 0, 20)));
    assert_eq!(jobs[2].next_run, utc(2026, 1, 5, 12, 0, 40));
    assert_eq!(jobs[3].next_run, utc(2026, 1, 5, 12, 0, 30));
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 30)));

    // At 12:00:30 jobs 1, 2 and 4 are due, in id order 1, 2, 4.
    assert_eq!(
        scheduler.run_pending_at(utc(2026, 1, 5, 12, 0, 30)),
        vec![1, 2, 4]
    );
    assert_eq!(*log.lock().unwrap(), vec![2, 3, 4, 1, 2, 4]);

    let jobs = scheduler.jobs();
    assert_eq!(jobs[0].next_run, utc(2026, 1, 5, 12, 1, 0)); // +30 s
    assert_eq!(jobs[1].next_run, utc(2026, 1, 5, 12, 0, 40));
    assert_eq!(jobs[2].next_run, utc(2026, 1, 5, 12, 0, 40)); // not due at 30
    assert_eq!(jobs[3].next_run, utc(2026, 1, 5, 12, 0, 45));

    // Nothing is due between the listed instants.
    assert!(scheduler
        .run_pending_at(utc(2026, 1, 5, 12, 0, 39))
        .is_empty());
}

#[test]
fn closure_receives_updated_snapshot_with_all_fields() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_ref = Arc::clone(&recorded);

    scheduler
        .every(2)
        .days()
        .at("09:00")
        .unwrap()
        .tag("report")
        .do_run(move |info| recorded_ref.lock().unwrap().push(info.clone()))
        .unwrap();

    // Created Jan 5 at 12:00 with a 2-day interval: the 09:00 time has passed,
    // so the first run is Jan 7 at 09:00 (two days later).
    assert_eq!(scheduler.jobs()[0].next_run, utc(2026, 1, 7, 9, 0, 0));
    let due = utc(2026, 1, 7, 9, 0, 0);
    assert_eq!(scheduler.run_pending_at(due), vec![1]);

    let snapshots = recorded.lock().unwrap().clone();
    assert_eq!(snapshots.len(), 1);
    let info = &snapshots[0];
    assert_eq!(info.id, 1);
    assert_eq!(info.interval, 2);
    assert_eq!(info.unit, TimeUnit::Days);
    assert_eq!(info.at_time, Some(at(9, 0)));
    assert_eq!(info.tag.as_deref(), Some("report"));
    assert_eq!(info.last_run, Some(due));
    // Rescheduled from now = 09:00:00; 09:00 is not strictly after now, so
    // the next run is two days later.
    assert_eq!(info.next_run, utc(2026, 1, 9, 9, 0, 0));
    assert_eq!(scheduler.jobs()[0], *info);
}

#[test]
fn cancel_removes_a_job_and_fails_for_unknown_ids() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    let count = Arc::new(AtomicU32::new(0));

    let count1 = Arc::clone(&count);
    let id1 = scheduler
        .every(10)
        .seconds()
        .do_run(move |_| {
            count1.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
    let count2 = Arc::clone(&count);
    let id2 = scheduler
        .every(20)
        .seconds()
        .do_run(move |_| {
            count2.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
    assert_eq!((id1, id2), (1, 2));

    assert_eq!(scheduler.cancel(id1), Ok(()));
    assert_eq!(
        scheduler
            .jobs()
            .iter()
            .map(|job| job.id)
            .collect::<Vec<_>>(),
        vec![2]
    );
    assert_eq!(scheduler.cancel(id1), Err(ScheduleError::UnknownJob(1)));
    assert_eq!(scheduler.cancel(999), Err(ScheduleError::UnknownJob(999)));

    // Only job 2 still runs.
    assert_eq!(scheduler.run_pending_at(utc(2026, 1, 5, 12, 1, 0)), vec![2]);
    assert_eq!(count.load(Ordering::SeqCst), 1);

    // Cancelling on an empty scheduler reports UnknownJob.
    scheduler.clear();
    assert_eq!(scheduler.cancel(1), Err(ScheduleError::UnknownJob(1)));
}

#[test]
fn cancel_tag_and_clear() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);

    let a = scheduler
        .every(10)
        .seconds()
        .tag("a")
        .do_run(|_| {})
        .unwrap();
    let b = scheduler
        .every(20)
        .seconds()
        .tag("b")
        .do_run(|_| {})
        .unwrap();
    let c = scheduler
        .every(30)
        .seconds()
        .tag("a")
        .do_run(|_| {})
        .unwrap();
    let d = scheduler.every(40).seconds().do_run(|_| {}).unwrap();
    let e = scheduler
        .every(50)
        .seconds()
        .tag("")
        .do_run(|_| {})
        .unwrap();
    let f = scheduler
        .every(60)
        .seconds()
        .tag("temp")
        .tag("last")
        .do_run(|_| {})
        .unwrap();
    assert_eq!((a, b, c, d, e, f), (1, 2, 3, 4, 5, 6));

    let jobs = scheduler.jobs();
    assert_eq!(jobs[0].tag.as_deref(), Some("a"));
    assert_eq!(jobs[1].tag.as_deref(), Some("b"));
    assert_eq!(jobs[2].tag.as_deref(), Some("a"));
    assert_eq!(jobs[3].tag, None);
    assert_eq!(jobs[4].tag.as_deref(), Some(""));
    // The last `.tag(..)` call wins.
    assert_eq!(jobs[5].tag.as_deref(), Some("last"));

    assert_eq!(scheduler.cancel_tag("a"), 2);
    assert_eq!(scheduler.cancel_tag("a"), 0);
    assert_eq!(
        scheduler
            .jobs()
            .iter()
            .map(|job| job.id)
            .collect::<Vec<_>>(),
        vec![2, 4, 5, 6]
    );

    assert_eq!(scheduler.cancel_tag(""), 1);
    assert_eq!(scheduler.cancel_tag("temp"), 0);
    assert_eq!(scheduler.cancel_tag("missing"), 0);
    assert_eq!(
        scheduler
            .jobs()
            .iter()
            .map(|job| job.id)
            .collect::<Vec<_>>(),
        vec![2, 4, 6]
    );

    scheduler.clear();
    assert!(scheduler.jobs().is_empty());
    assert_eq!(scheduler.next_run(), None);
    assert_eq!(scheduler.idle_seconds(), None);
    assert_eq!(scheduler.cancel_tag("last"), 0);
    assert!(scheduler
        .run_pending_at(utc(2030, 1, 1, 0, 0, 0))
        .is_empty());

    // Ids are never reused, even after clearing.
    let g = scheduler.every(1).seconds().do_run(|_| {}).unwrap();
    assert_eq!(g, 7);
    assert_eq!(scheduler.jobs()[0].id, 7);
}

#[test]
fn idle_seconds_clamps_overdue_jobs_and_handles_fractions() {
    let clock = Arc::new(Mutex::new(utc(2026, 1, 5, 12, 0, 0)));
    let clock_ref = Arc::clone(&clock);
    let mut scheduler = Scheduler::with_clock(move || *clock_ref.lock().unwrap());
    scheduler.every(1).seconds().do_run(|_| {}).unwrap();

    assert_eq!(scheduler.idle_seconds(), Some(1.0));
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 1)));

    *clock.lock().unwrap() = utc(2026, 1, 5, 12, 0, 0) + ChronoDuration::milliseconds(250);
    let idle = scheduler.idle_seconds().unwrap();
    assert!((idle - 0.75).abs() < 1e-9, "idle = {idle}");

    // Clock moves past next_run without running the job: idle is clamped to
    // zero, but next_run stays in the past until the job is run.
    *clock.lock().unwrap() = utc(2026, 1, 5, 12, 0, 5);
    assert_eq!(scheduler.idle_seconds(), Some(0.0));
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 1)));

    // run_pending at 12:00:05 runs the job once and moves next_run to
    // 12:00:06 (strictly after now).
    assert_eq!(scheduler.run_pending(), vec![1]);
    assert_eq!(scheduler.next_run(), Some(utc(2026, 1, 5, 12, 0, 6)));
    assert_eq!(scheduler.idle_seconds(), Some(1.0));
    assert!(scheduler.jobs()[0].last_run.is_some());
}

#[test]
fn empty_scheduler_and_default_constructor() {
    let mut scheduler = Scheduler::default();
    assert!(scheduler.jobs().is_empty());
    assert_eq!(scheduler.next_run(), None);
    assert_eq!(scheduler.idle_seconds(), None);
    assert!(scheduler.run_pending().is_empty());
    assert_eq!(scheduler.cancel(1), Err(ScheduleError::UnknownJob(1)));
    assert_eq!(scheduler.cancel_tag("x"), 0);

    // Adding a job with the real clock works and yields a future next_run.
    let before = Utc::now();
    let id = scheduler.every(1).hours().do_run(|_| {}).unwrap();
    assert_eq!(id, 1);
    let next = scheduler.next_run().unwrap();
    assert!(next >= before + ChronoDuration::minutes(59));
    assert!(scheduler.idle_seconds().unwrap() > 0.0);
    assert_eq!(scheduler.cancel(id), Ok(()));
    assert_eq!(scheduler.next_run(), None);

    // Scheduler::new() is the same as default().
    let empty = Scheduler::new();
    assert_eq!(empty.next_run(), None);
    assert!(empty.jobs().is_empty());
}

#[test]
fn huge_intervals_saturate_instead_of_panicking() {
    let start = utc(2026, 1, 5, 12, 0, 0);

    // u32::MAX days is far beyond chrono's date range: next_run saturates.
    let mut scheduler = fixed_scheduler(start);
    let id = scheduler.every(u32::MAX).days().do_run(|_| {}).unwrap();
    assert_eq!(id, 1);
    assert_eq!(scheduler.jobs()[0].next_run, DateTime::<Utc>::MAX_UTC);
    assert!(scheduler.run_pending_at(start).is_empty());

    // u32::MAX weeks with an at-time also saturates.
    let mut scheduler = fixed_scheduler(start);
    let id = scheduler
        .every(u32::MAX)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(id, 1);
    assert_eq!(scheduler.jobs()[0].next_run, DateTime::<Utc>::MAX_UTC);

    // u32::MAX seconds is about 136 years and is representable.
    let mut scheduler = fixed_scheduler(start);
    scheduler.every(u32::MAX).seconds().do_run(|_| {}).unwrap();
    let max_secs = i64::from(u32::MAX);
    let expected = start + ChronoDuration::seconds(max_secs);
    assert_eq!(scheduler.jobs()[0].next_run, expected);
    assert_eq!(scheduler.run_pending_at(expected), vec![1]);
    assert_eq!(
        scheduler.jobs()[0].next_run,
        start + ChronoDuration::seconds(2 * max_secs)
    );
}

#[test]
fn error_and_unit_display_and_traits() {
    assert_error_trait::<ScheduleError>();

    assert_eq!(
        ScheduleError::InvalidInterval.to_string(),
        "interval must be at least 1"
    );
    let at_err = ScheduleError::InvalidAtTime("bad time".to_owned());
    assert!(at_err.to_string().contains("bad time"));
    assert_eq!(ScheduleError::UnknownJob(7).to_string(), "unknown job id 7");
    assert_eq!(
        ScheduleError::InvalidInterval,
        ScheduleError::InvalidInterval
    );
    assert_ne!(ScheduleError::UnknownJob(1), ScheduleError::UnknownJob(2));

    assert_eq!(TimeUnit::Seconds.to_string(), "seconds");
    assert_eq!(TimeUnit::Minutes.to_string(), "minutes");
    assert_eq!(TimeUnit::Hours.to_string(), "hours");
    assert_eq!(TimeUnit::Days.to_string(), "days");
    assert_eq!(TimeUnit::Weeks.to_string(), "weeks");

    // JobBuilder implements Debug (used by unwrap_err in tests).
    let mut scheduler = fixed_scheduler(utc(2026, 1, 5, 12, 0, 0));
    let builder = scheduler.every(5).days().tag("x");
    let text = format!("{builder:?}");
    assert!(text.contains("JobBuilder"));
    assert!(text.contains("Days"));
    assert!(text.contains("interval: 5"));
}

#[test]
fn job_info_snapshot_is_plain_data_and_jobs_sorted_by_id() {
    let start = utc(2026, 1, 5, 12, 0, 0);
    let mut scheduler = fixed_scheduler(start);
    scheduler
        .every(1)
        .seconds()
        .tag("first")
        .do_run(|_| {})
        .unwrap();
    scheduler.every(2).minutes().do_run(|_| {}).unwrap();
    scheduler
        .every(3)
        .days()
        .at("06:30")
        .unwrap()
        .tag("daily")
        .do_run(|_| {})
        .unwrap();

    let jobs: Vec<JobInfo> = scheduler.jobs();
    assert_eq!(jobs.len(), 3);
    assert!(jobs.windows(2).all(|pair| pair[0].id < pair[1].id));
    assert_eq!(jobs[0].tag.as_deref(), Some("first"));
    assert_eq!(jobs[1].unit, TimeUnit::Minutes);
    assert_eq!(jobs[2].unit, TimeUnit::Days);
    assert_eq!(jobs[2].at_time, Some(at(6, 30)));
    assert_eq!(jobs[2].tag.as_deref(), Some("daily"));
    assert_eq!(jobs[2].next_run, utc(2026, 1, 8, 6, 30, 0));

    // The snapshot clones independently of the scheduler.
    let mut copy = jobs[0].clone();
    copy.interval = 999;
    assert_eq!(scheduler.jobs()[0].interval, 1);
}

#[test]
fn calendar_at_jobs_cross_month_year_and_leap_day_boundaries() {
    // New Year boundary: 31 Dec 2026 10:00 -> 1 Jan 2027 09:00.
    let mut scheduler = fixed_scheduler(utc(2026, 12, 31, 10, 0, 0));
    scheduler
        .every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(scheduler.jobs()[0].next_run, utc(2027, 1, 1, 9, 0, 0));
    assert_eq!(scheduler.run_pending_at(utc(2027, 1, 1, 9, 0, 0)), vec![1]);
    assert_eq!(scheduler.jobs()[0].next_run, utc(2027, 1, 2, 9, 0, 0));

    // Leap day: 28 Feb 2028 10:00 -> 29 Feb 2028 09:00 -> 1 Mar 2028 09:00.
    let mut leap = fixed_scheduler(utc(2028, 2, 28, 10, 0, 0));
    leap.every(1)
        .days()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(leap.jobs()[0].next_run, utc(2028, 2, 29, 9, 0, 0));
    assert_eq!(leap.run_pending_at(utc(2028, 2, 29, 9, 0, 0)), vec![1]);
    assert_eq!(leap.jobs()[0].next_run, utc(2028, 3, 1, 9, 0, 0));

    // Weekly job crosses the year: Monday 28 Dec 2026 -> Monday 4 Jan 2027.
    let mut weekly = fixed_scheduler(utc(2026, 12, 28, 10, 0, 0));
    weekly
        .every(1)
        .weeks()
        .at("09:00")
        .unwrap()
        .do_run(|_| {})
        .unwrap();
    assert_eq!(weekly.jobs()[0].next_run, utc(2027, 1, 4, 9, 0, 0));
}
