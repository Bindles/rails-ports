use std::sync::{Arc, Mutex};

use state_machine::{StateMachine, StateMachineError, TransitionRecord};

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn push(&self, entry: impl Into<String>) {
        self.0.lock().unwrap().push(entry.into());
    }

    fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

#[derive(Debug, Clone, Copy)]
struct Ctx {
    allow: bool,
}

#[test]
fn builder_registers_states_and_events_in_order() {
    let machine = StateMachine::<()>::builder("draft")
        .state("published")
        .state("archived")
        .state("draft") // duplicate is ignored
        .event("publish", &["draft"], "published")
        .event("archive", &["published"], "archived")
        .build()
        .unwrap();

    assert_eq!(machine.initial_state(), "draft");
    assert_eq!(
        machine.states(),
        &[
            "draft".to_string(),
            "published".to_string(),
            "archived".to_string()
        ]
    );
    assert_eq!(machine.events(), vec!["publish", "archive"]);

    let instance = machine.instance();
    assert_eq!(instance.state(), "draft");
    assert!(instance.history().is_empty());
}

#[test]
fn fire_changes_state_and_records_history() {
    let machine = StateMachine::<()>::builder("draft")
        .state("published")
        .state("archived")
        .event("publish", &["draft"], "published")
        .event("archive", &["published"], "archived")
        .build()
        .unwrap();
    let mut post = machine.instance();

    let first = post.fire("publish", &()).unwrap();
    assert_eq!(
        first,
        &TransitionRecord {
            event: "publish".to_string(),
            from: "draft".to_string(),
            to: "published".to_string(),
        }
    );
    assert_eq!(post.state(), "published");

    let second = post.fire("archive", &()).unwrap();
    assert_eq!(
        second,
        &TransitionRecord {
            event: "archive".to_string(),
            from: "published".to_string(),
            to: "archived".to_string(),
        }
    );
    assert_eq!(post.state(), "archived");
    assert_eq!(
        post.history(),
        &[
            TransitionRecord {
                event: "publish".to_string(),
                from: "draft".to_string(),
                to: "published".to_string(),
            },
            TransitionRecord {
                event: "archive".to_string(),
                from: "published".to_string(),
                to: "archived".to_string(),
            },
        ]
    );
}

#[test]
fn unknown_event_invalid_transition_and_guard_failed() {
    let machine = StateMachine::<Ctx>::builder("draft")
        .state("published")
        .state("archived")
        .state("rejected")
        .event("archive", &["published"], "archived")
        .guarded_event("publish", "draft", "published", |ctx: &Ctx| ctx.allow)
        .event("reject", &["draft"], "rejected")
        .build()
        .unwrap();
    let mut post = machine.instance();

    assert_eq!(
        post.fire("nope", &Ctx { allow: true }),
        Err(StateMachineError::UnknownEvent("nope".to_string()))
    );
    assert_eq!(
        post.fire("archive", &Ctx { allow: true }),
        Err(StateMachineError::InvalidTransition {
            event: "archive".to_string(),
            state: "draft".to_string(),
        })
    );
    assert_eq!(
        post.fire("publish", &Ctx { allow: false }),
        Err(StateMachineError::GuardFailed {
            event: "publish".to_string(),
            state: "draft".to_string(),
        })
    );
    assert_eq!(post.state(), "draft");
    assert!(post.history().is_empty());

    post.fire("publish", &Ctx { allow: true }).unwrap();
    assert_eq!(post.state(), "published");
    assert_eq!(post.history().len(), 1);
}

#[test]
fn may_and_available_events_respect_guards_and_state() {
    let machine = StateMachine::<Ctx>::builder("draft")
        .state("published")
        .state("archived")
        .state("rejected")
        .event("archive", &["published"], "archived")
        .guarded_event("publish", "draft", "published", |ctx: &Ctx| ctx.allow)
        .event("reject", &["draft"], "rejected")
        .build()
        .unwrap();
    let post = machine.instance();

    assert!(!post.may("nope", &Ctx { allow: true }));
    assert!(!post.may("archive", &Ctx { allow: true }));
    assert!(!post.may("publish", &Ctx { allow: false }));
    assert!(post.may("publish", &Ctx { allow: true }));
    assert_eq!(post.available_events(&Ctx { allow: false }), vec!["reject"]);
    assert_eq!(
        post.available_events(&Ctx { allow: true }),
        vec!["publish", "reject"]
    );
}

#[test]
fn first_enabled_transition_wins() {
    let machine = StateMachine::<Ctx>::builder("draft")
        .state("review")
        .state("published")
        .state("archived")
        .guarded_event("submit", "draft", "review", |ctx: &Ctx| ctx.allow)
        .guarded_event("submit", "draft", "published", |_| true)
        .event("submit", &["draft"], "archived")
        .build()
        .unwrap();

    let mut first = machine.instance();
    first.fire("submit", &Ctx { allow: true }).unwrap();
    assert_eq!(first.state(), "review");

    let mut second = machine.instance();
    second.fire("submit", &Ctx { allow: false }).unwrap();
    assert_eq!(second.state(), "published");

    let machine_unguarded_last = StateMachine::<Ctx>::builder("draft")
        .state("review")
        .state("archived")
        .guarded_event("submit", "draft", "review", |ctx: &Ctx| ctx.allow)
        .event("submit", &["draft"], "archived")
        .build()
        .unwrap();
    let mut third = machine_unguarded_last.instance();
    third.fire("submit", &Ctx { allow: false }).unwrap();
    assert_eq!(third.state(), "archived");
}

#[test]
fn guards_short_circuit_after_first_true() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let calls_one = Arc::clone(&calls);
    let calls_two = Arc::clone(&calls);
    let machine = StateMachine::<()>::builder("a")
        .state("b")
        .state("c")
        .guarded_event("go", "a", "b", move |_| {
            calls_one.lock().unwrap().push("first");
            true
        })
        .guarded_event("go", "a", "c", move |_| {
            calls_two.lock().unwrap().push("second");
            true
        })
        .build()
        .unwrap();

    let mut instance = machine.instance();
    instance.fire("go", &()).unwrap();
    assert_eq!(instance.state(), "b");
    assert_eq!(*calls.lock().unwrap(), vec!["first"]);
}

#[test]
fn callbacks_run_in_contract_order() {
    let log = Log::default();
    let machine = {
        let before_all = log.clone();
        let after_all = log.clone();
        let before_publish = log.clone();
        let after_publish = log.clone();
        let exit_draft = log.clone();
        let enter_published = log.clone();
        let before_archive = log.clone();
        let exit_published = log.clone();
        let enter_archived = log.clone();
        let after_archive = log.clone();
        StateMachine::<()>::builder("draft")
            .state("published")
            .state("archived")
            .event("publish", &["draft"], "published")
            .event("archive", &["published"], "archived")
            .before_all(move |_, record| before_all.push(format!("before_all:{}", record.event)))
            .before("publish", move |_, _| before_publish.push("before:publish"))
            .on_exit("draft", move |_, record| {
                exit_draft.push(format!("exit:{}", record.from))
            })
            .on_enter("published", move |_, record| {
                enter_published.push(format!("enter:{}", record.to))
            })
            .after("publish", move |_, _| after_publish.push("after:publish"))
            .before("archive", move |_, _| before_archive.push("before:archive"))
            .on_exit("published", move |_, _| {
                exit_published.push("exit:published")
            })
            .on_enter("archived", move |_, _| {
                enter_archived.push("enter:archived")
            })
            .after("archive", move |_, _| after_archive.push("after:archive"))
            .after_all(move |_, record| after_all.push(format!("after_all:{}", record.event)))
            .build()
            .unwrap()
    };

    let mut post = machine.instance();
    post.fire("publish", &()).unwrap();
    assert_eq!(
        log.entries(),
        vec![
            "before_all:publish",
            "before:publish",
            "exit:draft",
            "enter:published",
            "after:publish",
            "after_all:publish",
        ]
    );

    log.0.lock().unwrap().clear();
    post.fire("archive", &()).unwrap();
    assert_eq!(
        log.entries(),
        vec![
            "before_all:archive",
            "before:archive",
            "exit:published",
            "enter:archived",
            "after:archive",
            "after_all:archive",
        ]
    );
}

#[test]
fn multiple_callbacks_of_same_kind_run_in_registration_order() {
    let log = Log::default();
    let machine = {
        let first = log.clone();
        let second = log.clone();
        let first_exit = log.clone();
        let second_exit = log.clone();
        let first_all = log.clone();
        let second_all = log.clone();
        StateMachine::<()>::builder("draft")
            .state("published")
            .event("publish", &["draft"], "published")
            .before("publish", move |_, _| first.push("before-1"))
            .before("publish", move |_, _| second.push("before-2"))
            .on_exit("draft", move |_, _| first_exit.push("exit-1"))
            .on_exit("draft", move |_, _| second_exit.push("exit-2"))
            .after_all(move |_, _| first_all.push("after_all-1"))
            .after_all(move |_, _| second_all.push("after_all-2"))
            .build()
            .unwrap()
    };

    let mut post = machine.instance();
    post.fire("publish", &()).unwrap();
    assert_eq!(
        log.entries(),
        vec![
            "before-1",
            "before-2",
            "exit-1",
            "exit-2",
            "after_all-1",
            "after_all-2",
        ]
    );
}

#[test]
fn callbacks_receive_context_and_full_record() {
    #[derive(Default)]
    struct Seen(Mutex<Vec<String>>);

    let machine = StateMachine::<Seen>::builder("draft")
        .state("published")
        .event("publish", &["draft"], "published")
        .before("publish", |ctx: &Seen, record| {
            ctx.0.lock().unwrap().push(format!(
                "before:{}:{}->{}",
                record.event, record.from, record.to
            ));
        })
        .on_enter("published", |ctx: &Seen, record| {
            ctx.0.lock().unwrap().push(format!(
                "enter:{}:{}->{}",
                record.event, record.from, record.to
            ));
        })
        .build()
        .unwrap();

    let ctx = Seen::default();
    let mut post = machine.instance();
    post.fire("publish", &ctx).unwrap();
    assert_eq!(
        *ctx.0.lock().unwrap(),
        vec![
            "before:publish:draft->published",
            "enter:publish:draft->published"
        ]
    );
}

#[test]
fn callbacks_for_uninvolved_states_do_not_run() {
    let log = Log::default();
    let machine = {
        let enter_review = log.clone();
        let exit_archived = log.clone();
        let before_archive = log.clone();
        let after_publish = log.clone();
        StateMachine::<()>::builder("draft")
            .state("published")
            .state("review")
            .state("archived")
            .event("publish", &["draft"], "published")
            .event("archive", &["published"], "archived")
            .on_enter("review", move |_, _| enter_review.push("enter:review"))
            .on_exit("archived", move |_, _| exit_archived.push("exit:archived"))
            .before("archive", move |_, _| before_archive.push("before:archive"))
            .after("publish", move |_, _| after_publish.push("after:publish"))
            .build()
            .unwrap()
    };

    let mut post = machine.instance();
    post.fire("publish", &()).unwrap();
    assert_eq!(log.entries(), vec!["after:publish"]);
}

#[test]
fn failed_fire_runs_no_callbacks_and_changes_nothing() {
    let log = Log::default();
    let machine = {
        let l = log.clone();
        StateMachine::<Ctx>::builder("draft")
            .state("published")
            .guarded_event("publish", "draft", "published", |ctx: &Ctx| ctx.allow)
            .before_all(move |_, record| l.push(format!("before:{}", record.event)))
            .build()
            .unwrap()
    };

    let mut post = machine.instance();
    let err = post.fire("publish", &Ctx { allow: false }).unwrap_err();
    assert_eq!(
        err,
        StateMachineError::GuardFailed {
            event: "publish".to_string(),
            state: "draft".to_string(),
        }
    );
    assert_eq!(post.state(), "draft");
    assert!(post.history().is_empty());
    assert!(log.entries().is_empty());
}

#[test]
fn self_transition_runs_exit_and_enter_and_records_history() {
    let log = Log::default();
    let machine = {
        let exit = log.clone();
        let enter = log.clone();
        StateMachine::<()>::builder("open")
            .event("touch", &["open"], "open")
            .on_exit("open", move |_, _| exit.push("exit"))
            .on_enter("open", move |_, _| enter.push("enter"))
            .build()
            .unwrap()
    };

    let mut door = machine.instance();
    door.fire("touch", &()).unwrap();
    assert_eq!(door.state(), "open");
    assert_eq!(
        door.history(),
        &[TransitionRecord {
            event: "touch".to_string(),
            from: "open".to_string(),
            to: "open".to_string(),
        }]
    );
    assert_eq!(log.entries(), vec!["exit", "enter"]);
}

#[test]
fn instances_are_independent() {
    let machine = StateMachine::<()>::builder("draft")
        .state("published")
        .event("publish", &["draft"], "published")
        .build()
        .unwrap();

    let mut first = machine.instance();
    let second = machine.instance();
    first.fire("publish", &()).unwrap();

    assert_eq!(first.state(), "published");
    assert_eq!(first.history().len(), 1);
    assert_eq!(second.state(), "draft");
    assert!(second.history().is_empty());
}

#[test]
fn repeated_event_declarations_append_transitions() {
    let machine = StateMachine::<()>::builder("a")
        .state("b")
        .state("c")
        .state("d")
        .event("go", &["a", "b"], "c") // adds a->c and b->c
        .event("go", &["a"], "d") // appends a->d after a->c
        .build()
        .unwrap();

    assert_eq!(machine.events(), vec!["go"]);

    let mut from_a = machine.instance();
    from_a.fire("go", &()).unwrap();
    assert_eq!(from_a.state(), "c");

    // Reach b, then fire the same event: its transition is b -> c.
    let machine_to_b = StateMachine::<()>::builder("a")
        .state("b")
        .state("c")
        .state("d")
        .event("to_b", &["a"], "b")
        .event("go", &["a", "b"], "c")
        .event("go", &["a"], "d")
        .build()
        .unwrap();
    let mut instance = machine_to_b.instance();
    instance.fire("to_b", &()).unwrap();
    instance.fire("go", &()).unwrap();
    assert_eq!(instance.state(), "c");
}

#[test]
fn guarded_then_unconditional_transition_falls_through_to_unconditional() {
    let machine = StateMachine::<Ctx>::builder("draft")
        .state("review")
        .state("published")
        .guarded_event("publish", "draft", "review", |ctx: &Ctx| ctx.allow)
        .event("publish", &["draft"], "published")
        .build()
        .unwrap();

    let mut post = machine.instance();
    assert!(post.may("publish", &Ctx { allow: false }));
    post.fire("publish", &Ctx { allow: false }).unwrap();
    assert_eq!(post.state(), "published");
}

#[test]
fn builder_validation_rejects_unknown_references_and_empty_names() {
    fn builder_error(machine: Result<StateMachine<()>, StateMachineError>) -> String {
        match machine {
            Err(StateMachineError::Builder(message)) => message,
            Err(other) => panic!("expected Builder error, got error: {other}"),
            Ok(_) => panic!("expected Builder error, got Ok machine"),
        }
    }

    let unknown_from = StateMachine::<()>::builder("draft")
        .event("go", &["missing"], "draft")
        .build();
    assert!(builder_error(unknown_from).contains("missing"));

    let unknown_to = StateMachine::<()>::builder("draft")
        .event("go", &["draft"], "missing")
        .build();
    assert!(builder_error(unknown_to).contains("missing"));

    let guarded_unknown = StateMachine::<()>::builder("draft")
        .guarded_event("go", "missing", "draft", |_| true)
        .build();
    assert!(builder_error(guarded_unknown).contains("missing"));

    let empty_event = StateMachine::<()>::builder("draft")
        .event("", &["draft"], "draft")
        .build();
    assert!(builder_error(empty_event).contains("event name"));

    let empty_state = StateMachine::<()>::builder("draft").state("").build();
    assert!(builder_error(empty_state).contains("state name"));

    let empty_from = StateMachine::<()>::builder("draft")
        .event("go", &[], "draft")
        .build();
    assert!(builder_error(empty_from).contains("no transitions"));

    let unknown_before_event = StateMachine::<()>::builder("draft")
        .event("go", &["draft"], "draft")
        .before("ghost", |_, _| {})
        .build();
    assert!(builder_error(unknown_before_event).contains("ghost"));

    let unknown_after_event = StateMachine::<()>::builder("draft")
        .event("go", &["draft"], "draft")
        .after("ghost", |_, _| {})
        .build();
    assert!(builder_error(unknown_after_event).contains("ghost"));

    let unknown_enter = StateMachine::<()>::builder("draft")
        .on_enter("ghost", |_, _| {})
        .build();
    assert!(builder_error(unknown_enter).contains("ghost"));

    let unknown_exit = StateMachine::<()>::builder("draft")
        .on_exit("ghost", |_, _| {})
        .build();
    assert!(builder_error(unknown_exit).contains("ghost"));
}

#[test]
fn build_accepts_empty_machine_without_events() {
    let machine = StateMachine::<()>::builder("only").build().unwrap();
    assert_eq!(machine.initial_state(), "only");
    assert_eq!(machine.states(), &["only".to_string()]);
    assert!(machine.events().is_empty());
    let instance = machine.instance();
    assert_eq!(instance.available_events(&()), Vec::<&str>::new());
    assert!(!instance.may("anything", &()));
}

#[test]
fn empty_initial_state_is_rejected_and_duplicate_event_without_from_keeps_transitions() {
    let err = match StateMachine::<()>::builder("").build() {
        Err(error) => error,
        Ok(_) => panic!("empty initial state must fail"),
    };
    assert!(
        matches!(err, StateMachineError::Builder(ref message) if message.contains("initial state"))
    );
    assert!(err.to_string().contains("invalid state machine"));

    let machine = StateMachine::<()>::builder("a")
        .state("b")
        .event("go", &["a"], "b")
        .event("go", &[], "a")
        .build()
        .unwrap();
    let mut instance = machine.instance();
    instance.fire("go", &()).unwrap();
    assert_eq!(instance.state(), "b");
}

#[test]
fn instance_creation_runs_no_callbacks() {
    let log = Log::default();
    let machine = {
        let before_all = log.clone();
        let enter = log.clone();
        StateMachine::<()>::builder("draft")
            .state("published")
            .event("publish", &["draft"], "published")
            .before_all(move |_, _| before_all.push("before_all"))
            .on_enter("draft", move |_, _| enter.push("enter:draft"))
            .build()
            .unwrap()
    };
    let _instance1 = machine.instance();
    let _instance2 = machine.instance();
    assert!(log.entries().is_empty());
}

#[test]
fn error_display_messages_include_context() {
    let unknown = StateMachineError::UnknownEvent("go".to_string());
    assert_eq!(unknown.to_string(), "unknown event `go`");

    let invalid = StateMachineError::InvalidTransition {
        event: "go".to_string(),
        state: "a".to_string(),
    };
    assert_eq!(
        invalid.to_string(),
        "event `go` cannot transition from state `a`"
    );

    let guard = StateMachineError::GuardFailed {
        event: "go".to_string(),
        state: "a".to_string(),
    };
    assert_eq!(
        guard.to_string(),
        "event `go` cannot transition from state `a`: guard failed"
    );
}
