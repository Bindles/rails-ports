use interactor::{invoke, Context, Failure, Interactor, Next, Organizer};

#[derive(Default)]
struct State {
    value: i32,
    log: Vec<String>,
}

fn note(ctx: &mut Context<State>, text: &str) {
    ctx.state_mut().log.push(text.to_string());
}

struct Add {
    name: &'static str,
    rollback_name: &'static str,
    amount: i32,
}

impl Interactor for Add {
    type State = State;

    fn call(&self, ctx: &mut Context<State>) -> Result<(), Failure> {
        ctx.state_mut().value += self.amount;
        note(ctx, self.name);
        Ok(())
    }

    fn rollback(&self, ctx: &mut Context<State>) {
        ctx.state_mut().value -= self.amount;
        note(ctx, self.rollback_name);
    }
}

struct Failing;

impl Interactor for Failing {
    type State = State;

    fn call(&self, ctx: &mut Context<State>) -> Result<(), Failure> {
        note(ctx, "failing");
        Err(ctx.fail(Failure::error("boom").with_message("nothing was charged")))
    }

    fn after(&self, ctx: &mut Context<State>) {
        note(ctx, "after-failing");
    }

    fn rollback(&self, ctx: &mut Context<State>) {
        note(ctx, "rollback-failing");
    }
}

struct Hooked;

impl Interactor for Hooked {
    type State = State;

    fn call(&self, ctx: &mut Context<State>) -> Result<(), Failure> {
        note(ctx, "call");
        Ok(())
    }

    fn before(&self, ctx: &mut Context<State>) {
        note(ctx, "before");
    }

    fn after(&self, ctx: &mut Context<State>) {
        note(ctx, "after");
    }

    fn around(&self, ctx: &mut Context<State>, next: &mut Next<'_, State>) -> Result<(), Failure> {
        note(ctx, "around-before");
        let result = next(ctx);
        note(ctx, "around-after");
        result
    }
}

struct PlainFailure;

impl Interactor for PlainFailure {
    type State = State;

    fn call(&self, _ctx: &mut Context<State>) -> Result<(), Failure> {
        Err(Failure::message("plain"))
    }
}

struct Refusing;

impl Interactor for Refusing {
    type State = State;

    fn call(&self, ctx: &mut Context<State>) -> Result<(), Failure> {
        Err(ctx.fail("refused"))
    }
}

#[test]
fn invoke_returns_success_and_state() {
    let step = Add {
        name: "add",
        rollback_name: "undo-add",
        amount: 2,
    };
    let ctx = invoke(&step, State::default());
    assert!(ctx.success());
    assert!(ctx.failure().is_none());
    assert_eq!(ctx.state().value, 2);
    assert_eq!(ctx.into_state().log, vec!["add".to_string()]);
}

#[test]
fn invoke_records_a_context_failure() {
    let ctx = invoke(&Failing, State::default());
    assert!(!ctx.success());
    let failure = ctx.failure().expect("failure");
    assert_eq!(failure.error.as_deref(), Some("boom"));
    assert_eq!(failure.message.as_deref(), Some("nothing was charged"));
}

#[test]
fn a_string_failure_sets_the_error_key() {
    let ctx = invoke(&Refusing, State::default());
    let failure = ctx.failure().expect("failure");
    assert_eq!(failure.error.as_deref(), Some("refused"));
    assert!(failure.message.is_none());
}

#[test]
fn hooks_run_around_call() {
    let ctx = invoke(&Hooked, State::default());
    let log: Vec<&str> = ctx.state().log.iter().map(String::as_str).collect();
    let expected = ["around-before", "before", "call", "after", "around-after"];
    assert_eq!(log, expected);
}

#[test]
fn organizer_runs_steps_in_order() {
    let organizer = Organizer::new()
        .with(Add {
            name: "first",
            rollback_name: "rollback-first",
            amount: 2,
        })
        .with(Add {
            name: "second",
            rollback_name: "rollback-second",
            amount: 3,
        });
    assert_eq!(organizer.len(), 2);
    assert!(!organizer.is_empty());
    let ctx = organizer.call(Context::new(State::default()));
    assert!(ctx.success());
    assert_eq!(ctx.state().value, 5);
}

#[test]
fn empty_organizer_succeeds() {
    let organizer: Organizer<State> = Organizer::default();
    assert!(organizer.is_empty());
    assert_eq!(organizer.len(), 0);
    let ctx = organizer.call(Context::new(State::default()));
    assert!(ctx.success());
}

#[test]
fn organizer_stops_and_rolls_back_completed_steps_in_reverse() {
    let organizer = Organizer::new()
        .with(Add {
            name: "first",
            rollback_name: "rollback-first",
            amount: 2,
        })
        .with(Add {
            name: "second",
            rollback_name: "rollback-second",
            amount: 3,
        })
        .with(Failing)
        .with(Add {
            name: "never",
            rollback_name: "rollback-never",
            amount: 100,
        });
    let ctx = organizer.call(Context::new(State::default()));
    assert!(!ctx.success());
    assert_eq!(
        ctx.failure().and_then(|failure| failure.error.as_deref()),
        Some("boom")
    );
    assert_eq!(ctx.state().value, 0);
    let log: Vec<&str> = ctx.state().log.iter().map(String::as_str).collect();
    let expected = [
        "first",
        "second",
        "failing",
        "rollback-second",
        "rollback-first",
    ];
    assert_eq!(log, expected);
}

#[test]
fn organizer_records_a_returned_failure_in_the_context() {
    let organizer = Organizer::new().with(PlainFailure);
    let ctx = organizer.call(Context::new(State::default()));
    assert!(!ctx.success());
    assert_eq!(
        ctx.failure().and_then(|failure| failure.message.as_deref()),
        Some("plain")
    );
}
