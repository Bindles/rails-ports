use std::sync::{Arc, Mutex};

use interactor::{Context, Error, Interactor, Organizer};
use serde_json::json;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FailMode {
    None,
    New(&'static str),
    Keyed(&'static str, &'static str),
}

struct Step {
    name: &'static str,
    log: Arc<Mutex<Vec<String>>>,
    fail_with: FailMode,
    set_key: Option<(&'static str, &'static str)>,
    rollback_observe: Option<&'static str>,
    rollback_fail: bool,
}

impl Step {
    fn new(name: &'static str, log: &Arc<Mutex<Vec<String>>>) -> Step {
        Step {
            name,
            log: Arc::clone(log),
            fail_with: FailMode::None,
            set_key: None,
            rollback_observe: None,
            rollback_fail: false,
        }
    }
}

impl Interactor for Step {
    fn call(&self, ctx: &mut Context) -> Result<(), Error> {
        self.log.lock().unwrap().push(format!("call:{}", self.name));
        if let Some((key, value)) = self.set_key {
            ctx.set(key, value);
        }
        match self.fail_with {
            FailMode::None => Ok(()),
            FailMode::New(message) => Err(Error::new(message)),
            FailMode::Keyed(key, message) => Err(ctx.fail(key, message)),
        }
    }

    fn rollback(&self, ctx: &mut Context) {
        self.log
            .lock()
            .unwrap()
            .push(format!("rollback:{}", self.name));
        if let Some(key) = self.rollback_observe {
            let observed = ctx.get_str(key).unwrap_or("<none>").to_string();
            self.log
                .lock()
                .unwrap()
                .push(format!("rollback-observe:{}={}", self.name, observed));
        }
        if self.rollback_fail {
            ctx.fail("rollback", "rollback failed");
        }
    }
}

struct NoRollbackStep;

impl Interactor for NoRollbackStep {
    fn call(&self, _ctx: &mut Context) -> Result<(), Error> {
        Ok(())
    }
}

#[test]
fn context_stores_reads_and_removes_typed_values() {
    let mut ctx = Context::new();
    assert!(!ctx.contains("name"));
    assert!(ctx.get("name").is_none());
    assert_eq!(ctx.get_str("name"), None);
    assert_eq!(ctx.get_i64("name"), None);
    assert_eq!(ctx.get_bool("name"), None);

    ctx.set("name", "Ada");
    ctx.set("count", 3_i64);
    ctx.set("active", true);
    ctx.set("ratio", 1.5_f64);
    ctx.set("tags", json!(["a", "b"]));

    assert!(ctx.contains("name"));
    assert_eq!(ctx.get_str("name"), Some("Ada"));
    assert_eq!(ctx.get_i64("count"), Some(3));
    assert_eq!(ctx.get_bool("active"), Some(true));
    assert_eq!(ctx.get("count"), Some(&json!(3)));
    assert_eq!(ctx.get("tags"), Some(&json!(["a", "b"])));

    // Type mismatches return None rather than coercing.
    assert_eq!(ctx.get_str("count"), None);
    assert_eq!(ctx.get_i64("name"), None);
    assert_eq!(ctx.get_bool("name"), None);
    assert_eq!(ctx.get_i64("ratio"), None);

    // Overwrite.
    ctx.set("name", "Grace");
    assert_eq!(ctx.get_str("name"), Some("Grace"));

    // Remove.
    assert_eq!(ctx.remove("name"), Some(json!("Grace")));
    assert!(!ctx.contains("name"));
    assert_eq!(ctx.remove("name"), None);

    assert!(!ctx.is_failure());
    assert_eq!(ctx.failure(), None);
}

#[test]
fn context_fail_records_and_returns_the_error() {
    let mut ctx = Context::new();
    let error = ctx.fail("email", "is invalid");
    assert_eq!(error.key(), Some("email"));
    assert_eq!(error.message(), "is invalid");
    assert_eq!(error.to_string(), "email: is invalid");
    assert!(ctx.is_failure());
    assert_eq!(ctx.failure(), Some(&error));

    // A later fail replaces the recorded failure.
    let second = ctx.fail("password", "is too short");
    assert_eq!(ctx.failure(), Some(&second));
    assert_eq!(second.to_string(), "password: is too short");
}

#[test]
fn error_constructors_and_trait_impls() {
    let plain = Error::new("something went wrong");
    assert_eq!(plain.key(), None);
    assert_eq!(plain.message(), "something went wrong");
    assert_eq!(plain.to_string(), "something went wrong");

    let keyed = Error::with_key("user", "missing");
    assert_eq!(keyed.key(), Some("user"));
    assert_eq!(keyed.message(), "missing");
    assert_eq!(keyed.to_string(), "user: missing");

    assert_eq!(plain, Error::new("something went wrong"));
    assert_ne!(plain, keyed);

    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<Error>();
    let _: &dyn std::error::Error = &keyed;
}

#[test]
fn organizer_runs_interactors_in_order_on_success() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut first = Step::new("validate", &log);
    first.set_key = Some(("user_id", "42"));
    let second = Step::new("charge", &log);
    let organizer = Organizer::new(vec![
        Box::new(first),
        Box::new(second),
        Box::new(Step::new("notify", &log)),
    ]);

    assert_eq!(organizer.len(), 3);
    assert!(!organizer.is_empty());

    let mut ctx = Context::new();
    assert_eq!(organizer.call(&mut ctx), Ok(()));
    assert_eq!(
        *log.lock().unwrap(),
        vec!["call:validate", "call:charge", "call:notify"]
    );
    assert_eq!(ctx.get_str("user_id"), Some("42"));
    assert!(!ctx.is_failure());
    assert_eq!(ctx.failure(), None);
}

#[test]
fn organizer_stops_at_first_failure_and_rolls_back_in_reverse() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut first = Step::new("a", &log);
    first.set_key = Some(("a_done", "yes"));
    let mut second = Step::new("b", &log);
    second.set_key = Some(("b_done", "yes"));
    let mut third = Step::new("c", &log);
    third.fail_with = FailMode::Keyed("payment", "declined");
    let fourth = Step::new("d", &log);

    let organizer = Organizer::new(vec![
        Box::new(first),
        Box::new(second),
        Box::new(third),
        Box::new(fourth),
    ]);
    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();

    // Only prior successful steps are rolled back, newest first.
    assert_eq!(
        *log.lock().unwrap(),
        vec!["call:a", "call:b", "call:c", "rollback:b", "rollback:a",]
    );
    assert_eq!(error, Error::with_key("payment", "declined"));
    assert_eq!(ctx.failure(), Some(&error));
    assert!(ctx.is_failure());
    assert_eq!(ctx.get_str("a_done"), Some("yes"));
    assert_eq!(ctx.get_str("b_done"), Some("yes"));
}

#[test]
fn error_without_ctx_fail_is_recorded_on_context() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut failing = Step::new("b", &log);
    failing.fail_with = FailMode::New("boom");
    let organizer = Organizer::new(vec![
        Box::new(Step::new("a", &log)),
        Box::new(failing),
        Box::new(Step::new("c", &log)),
    ]);

    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();
    assert_eq!(error, Error::new("boom"));
    assert_eq!(ctx.failure(), Some(&Error::new("boom")));
    assert_eq!(ctx.failure().unwrap().key(), None);
    assert_eq!(*log.lock().unwrap(), vec!["call:a", "call:b", "rollback:a"]);
}

#[test]
fn rollback_sees_shared_context() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut first = Step::new("reserve", &log);
    first.set_key = Some(("token", "abc"));
    first.rollback_observe = Some("token");
    let mut second = Step::new("charge", &log);
    second.set_key = Some(("charge_id", "ch_1"));
    second.rollback_observe = Some("token");
    let mut third = Step::new("ship", &log);
    third.fail_with = FailMode::Keyed("address", "missing");

    let organizer = Organizer::new(vec![Box::new(first), Box::new(second), Box::new(third)]);
    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();
    assert_eq!(error.key(), Some("address"));

    assert_eq!(
        *log.lock().unwrap(),
        vec![
            "call:reserve",
            "call:charge",
            "call:ship",
            "rollback:charge",
            "rollback-observe:charge=abc",
            "rollback:reserve",
            "rollback-observe:reserve=abc",
        ]
    );
}

#[test]
fn rollback_failure_does_not_replace_original_error() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut first = Step::new("a", &log);
    first.rollback_fail = true;
    let mut second = Step::new("b", &log);
    second.fail_with = FailMode::Keyed("db", "down");

    let organizer = Organizer::new(vec![Box::new(first), Box::new(second)]);
    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();

    assert_eq!(error, Error::with_key("db", "down"));
    assert_eq!(ctx.failure(), Some(&Error::with_key("db", "down")));
    assert_eq!(ctx.failure().unwrap().key(), Some("db"));
    assert_eq!(*log.lock().unwrap(), vec!["call:a", "call:b", "rollback:a"]);
}

#[test]
fn organizer_clears_previous_failure_at_start() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let organizer = Organizer::new(vec![Box::new(Step::new("ok", &log))]);
    let mut ctx = Context::new();
    ctx.fail("old", "stale");
    assert!(ctx.is_failure());

    assert_eq!(organizer.call(&mut ctx), Ok(()));
    assert_eq!(ctx.failure(), None);
    assert!(!ctx.is_failure());
}

#[test]
fn organizer_with_prior_failure_then_failing_step_records_new_error() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut failing = Step::new("fail", &log);
    failing.fail_with = FailMode::Keyed("new", "problem");
    let organizer = Organizer::new(vec![Box::new(failing)]);

    let mut ctx = Context::new();
    ctx.fail("old", "stale");
    let error = organizer.call(&mut ctx).unwrap_err();
    assert_eq!(error, Error::with_key("new", "problem"));
    assert_eq!(ctx.failure(), Some(&Error::with_key("new", "problem")));
}

#[test]
fn default_rollback_is_a_noop() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut failing = Step::new("fails", &log);
    failing.fail_with = FailMode::Keyed("x", "bad");
    let organizer = Organizer::new(vec![Box::new(NoRollbackStep), Box::new(failing)]);

    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();
    assert_eq!(error.key(), Some("x"));
    assert_eq!(ctx.failure(), Some(&error));
}

#[test]
fn empty_organizer_succeeds_and_clears_previous_failure() {
    let organizer = Organizer::new(Vec::new());
    assert!(organizer.is_empty());
    assert_eq!(organizer.len(), 0);

    let mut ctx = Context::new();
    ctx.set("kept", "yes");
    ctx.fail("old", "stale");
    assert_eq!(organizer.call(&mut ctx), Ok(()));
    assert_eq!(ctx.failure(), None);
    assert_eq!(ctx.get_str("kept"), Some("yes"));
}

#[test]
fn organizer_can_be_reused_with_fresh_contexts() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut a = Step::new("a", &log);
    a.set_key = Some(("step", "a"));
    let organizer = Organizer::new(vec![Box::new(a), Box::new(Step::new("b", &log))]);

    let mut first = Context::new();
    let mut second = Context::new();
    assert_eq!(organizer.call(&mut first), Ok(()));
    assert_eq!(organizer.call(&mut second), Ok(()));

    assert_eq!(first.get_str("step"), Some("a"));
    assert_eq!(second.get_str("step"), Some("a"));
    assert_eq!(
        *log.lock().unwrap(),
        vec!["call:a", "call:b", "call:a", "call:b"]
    );
}

#[test]
fn rollback_can_mutate_context_without_replacing_error() {
    struct Reserve;
    impl Interactor for Reserve {
        fn call(&self, ctx: &mut Context) -> Result<(), Error> {
            ctx.set("reserved", true);
            Ok(())
        }
        fn rollback(&self, ctx: &mut Context) {
            ctx.remove("reserved");
            ctx.fail("rollback", "ignored");
        }
    }
    struct Fail;
    impl Interactor for Fail {
        fn call(&self, ctx: &mut Context) -> Result<(), Error> {
            Err(ctx.fail("stock", "empty"))
        }
    }

    let organizer = Organizer::new(vec![Box::new(Reserve), Box::new(Fail)]);
    let mut ctx = Context::new();
    let error = organizer.call(&mut ctx).unwrap_err();
    assert_eq!(error, Error::with_key("stock", "empty"));
    assert_eq!(ctx.failure(), Some(&error));
    assert_eq!(ctx.get("reserved"), None);
    assert!(!ctx.contains("reserved"));
}
