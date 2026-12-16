use std::sync::{Arc, Mutex};

use serde_json::json;
use transitions::{
    Machine, MachineBuildError, MachineBuilder, StateMachineModel, StateRecord, TriggerError,
};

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

fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn state_record_basics() {
    let mut record = StateRecord::new("idle");
    assert_eq!(record.get_state(), "idle");
    assert!(record.extra.is_empty());

    record.set_state("running");
    assert_eq!(record.get_state(), "running");
    assert_eq!(record.state, "running");

    record.extra.insert("count".to_owned(), json!(1));
    let clone = record.clone();
    assert_eq!(clone, record);
    assert_ne!(clone, StateRecord::new("running"));
}

#[test]
fn simple_transitions_and_get_triggers() {
    let machine = Machine::<StateRecord>::builder()
        .state("idle")
        .transition("start", "idle", "running")
        .transition("stop", "running", "idle")
        .transition("pause", "running", "paused")
        .transition("resume", "paused", "running")
        .build()
        .unwrap();

    assert_eq!(machine.states(), vec!["idle", "running", "paused"]);
    assert_eq!(machine.triggers(), vec!["start", "stop", "pause", "resume"]);

    let mut model = StateRecord::new("idle");
    assert_eq!(machine.get_triggers(&model), vec!["start"]);
    assert_eq!(machine.trigger("start", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "running");
    assert_eq!(machine.get_triggers(&model), vec!["stop", "pause"]);

    assert_eq!(machine.trigger("pause", &mut model, &json!(null)), Ok(true));
    assert_eq!(model.state, "paused");
    assert_eq!(machine.get_triggers(&model), vec!["resume"]);

    assert_eq!(machine.trigger("resume", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "running");
    assert_eq!(machine.trigger("stop", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "idle");
}

#[test]
fn known_trigger_without_transition_returns_false_and_runs_nothing() {
    let log = Log::default();
    let prepare_log = log.clone();
    let machine = Machine::<StateRecord>::builder()
        .transition("start", "idle", "running")
        .transition("reset", "running", "idle")
        .prepare("reset", move |model, _| {
            prepare_log.push(format!("prepare:{}", model.get_state()));
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("idle");
    assert_eq!(machine.get_triggers(&model), vec!["start"]);
    assert_eq!(machine.trigger("reset", &mut model, &json!({})), Ok(false));
    assert_eq!(model.state, "idle");
    // No transition from "idle" for "reset": prepare must not run.
    assert!(log.entries().is_empty());

    assert_eq!(machine.trigger("start", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "running");
    assert_eq!(machine.trigger("reset", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "idle");
    assert_eq!(log.entries(), vec!["prepare:running"]);
}

#[test]
fn callback_order_on_success() {
    let log = Log::default();

    let prepare_log = log.clone();
    let condition_log = log.clone();
    let unless_log = log.clone();
    let before_log = log.clone();
    let exit_log = log.clone();
    let enter_log = log.clone();
    let after_log = log.clone();

    let machine = Machine::<StateRecord>::builder()
        .transition("begin", "new", "processing")
        .prepare("begin", move |model, data| {
            prepare_log.push(format!(
                "prepare:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
            let next = model
                .extra
                .get("attempts")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0)
                + 1;
            model.extra.insert("attempts".to_owned(), json!(next));
        })
        .condition("begin", move |model, data| {
            condition_log.push(format!(
                "condition:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
            data["allow"].as_bool().unwrap()
        })
        .unless("begin", move |model, data| {
            unless_log.push(format!(
                "unless:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
            data["block"].as_bool().unwrap()
        })
        .before("begin", move |model, data| {
            before_log.push(format!(
                "before:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
            true
        })
        .on_exit("new", move |model, data| {
            exit_log.push(format!(
                "exit:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
        })
        .on_enter("processing", move |model, data| {
            enter_log.push(format!(
                "enter:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
        })
        .after("begin", move |model, data| {
            after_log.push(format!(
                "after:{}:{}",
                model.get_state(),
                data["n"].as_i64().unwrap()
            ));
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("new");
    let data = json!({"n": 7, "allow": true, "block": false});
    assert_eq!(machine.trigger("begin", &mut model, &data), Ok(true));
    assert_eq!(model.state, "processing");
    assert_eq!(model.extra.get("attempts"), Some(&json!(1)));
    assert_eq!(
        log.entries(),
        vec![
            "prepare:new:7",
            "condition:new:7",
            "unless:new:7",
            "before:new:7",
            "exit:new:7",
            "enter:processing:7",
            "after:processing:7",
        ]
    );
}

#[test]
fn callbacks_in_each_group_run_in_registration_order() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        // Callbacks may be declared before the transition.
        .condition("go", {
            let log = log.clone();
            move |_, _| {
                log.push("c1");
                true
            }
        })
        .prepare("go", {
            let log = log.clone();
            move |_, _| log.push("p1")
        })
        .transition("go", "a", "b")
        .condition("go", {
            let log = log.clone();
            move |_, _| {
                log.push("c2");
                true
            }
        })
        .prepare("go", {
            let log = log.clone();
            move |_, _| log.push("p2")
        })
        .unless("go", {
            let log = log.clone();
            move |_, _| {
                log.push("u1");
                false
            }
        })
        .unless("go", {
            let log = log.clone();
            move |_, _| {
                log.push("u2");
                false
            }
        })
        .before("go", {
            let log = log.clone();
            move |_, _| {
                log.push("b1");
                true
            }
        })
        .before("go", {
            let log = log.clone();
            move |_, _| {
                log.push("b2");
                true
            }
        })
        .on_exit("a", {
            let log = log.clone();
            move |_, _| log.push("exit1")
        })
        .on_exit("a", {
            let log = log.clone();
            move |_, _| log.push("exit2")
        })
        .on_enter("b", {
            let log = log.clone();
            move |_, _| log.push("enter1")
        })
        .on_enter("b", {
            let log = log.clone();
            move |_, _| log.push("enter2")
        })
        .after("go", {
            let log = log.clone();
            move |_, _| log.push("a1")
        })
        .after("go", {
            let log = log.clone();
            move |_, _| log.push("a2")
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("a");
    assert_eq!(machine.trigger("go", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "b");
    assert_eq!(
        log.entries(),
        vec![
            "p1", "p2", "c1", "c2", "u1", "u2", "b1", "b2", "exit1", "exit2", "enter1", "enter2",
            "a1", "a2",
        ]
    );
}

#[test]
fn condition_false_aborts_and_keeps_prepare_mutation() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "new", "done")
        .prepare("go", {
            let log = log.clone();
            move |model, _| {
                log.push("prepare");
                let next = model
                    .extra
                    .get("attempts")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0)
                    + 1;
                model.extra.insert("attempts".to_owned(), json!(next));
            }
        })
        .condition("go", {
            let log = log.clone();
            move |_, data| {
                log.push("condition1");
                data["ok"].as_bool().unwrap()
            }
        })
        .condition("go", {
            let log = log.clone();
            move |_, _| {
                log.push("condition2");
                true
            }
        })
        .unless("go", {
            let log = log.clone();
            move |_, _| {
                log.push("unless");
                false
            }
        })
        .before("go", {
            let log = log.clone();
            move |_, _| {
                log.push("before");
                true
            }
        })
        .on_exit("new", {
            let log = log.clone();
            move |_, _| log.push("exit")
        })
        .on_enter("done", {
            let log = log.clone();
            move |_, _| log.push("enter")
        })
        .after("go", {
            let log = log.clone();
            move |_, _| log.push("after")
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("new");
    assert_eq!(
        machine.trigger("go", &mut model, &json!({"ok": false})),
        Ok(false)
    );
    assert_eq!(model.state, "new");
    assert_eq!(model.extra.get("attempts"), Some(&json!(1)));
    assert_eq!(log.entries(), vec!["prepare", "condition1"]);

    // A second attempt passes: prepare runs again and all callbacks follow.
    log.0.lock().unwrap().clear();
    assert_eq!(
        machine.trigger("go", &mut model, &json!({"ok": true})),
        Ok(true)
    );
    assert_eq!(model.state, "done");
    assert_eq!(model.extra.get("attempts"), Some(&json!(2)));
    assert_eq!(
        log.entries(),
        vec![
            "prepare",
            "condition1",
            "condition2",
            "unless",
            "before",
            "exit",
            "enter",
            "after"
        ]
    );
}

#[test]
fn unless_true_aborts_after_conditions() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .prepare("go", {
            let log = log.clone();
            move |_, _| log.push("prepare")
        })
        .condition("go", {
            let log = log.clone();
            move |_, _| {
                log.push("condition");
                true
            }
        })
        .unless("go", {
            let log = log.clone();
            move |_, data| {
                log.push("unless1");
                data["block"].as_bool().unwrap()
            }
        })
        .unless("go", {
            let log = log.clone();
            move |_, _| {
                log.push("unless2");
                false
            }
        })
        .before("go", {
            let log = log.clone();
            move |_, _| {
                log.push("before");
                true
            }
        })
        .on_exit("a", {
            let log = log.clone();
            move |_, _| log.push("exit")
        })
        .on_enter("b", {
            let log = log.clone();
            move |_, _| log.push("enter")
        })
        .after("go", {
            let log = log.clone();
            move |_, _| log.push("after")
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("a");
    assert_eq!(
        machine.trigger("go", &mut model, &json!({"block": true})),
        Ok(false)
    );
    assert_eq!(model.state, "a");
    // Second unless, before, exit, enter and after must not run.
    assert_eq!(log.entries(), vec!["prepare", "condition", "unless1"]);
}

#[test]
fn before_false_aborts_and_keeps_earlier_before_mutations() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .prepare("go", {
            let log = log.clone();
            move |_, _| log.push("prepare")
        })
        .condition("go", {
            let log = log.clone();
            move |_, _| {
                log.push("condition");
                true
            }
        })
        .unless("go", {
            let log = log.clone();
            move |_, _| {
                log.push("unless");
                false
            }
        })
        .before("go", {
            let log = log.clone();
            move |model, _| {
                log.push("before1");
                model.extra.insert("steps".to_owned(), json!(1));
                true
            }
        })
        .before("go", {
            let log = log.clone();
            move |model, _| {
                log.push("before2");
                let next = model
                    .extra
                    .get("steps")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0)
                    + 1;
                model.extra.insert("steps".to_owned(), json!(next));
                false
            }
        })
        .before("go", {
            let log = log.clone();
            move |_, _| {
                log.push("before3");
                true
            }
        })
        .on_exit("a", {
            let log = log.clone();
            move |_, _| log.push("exit")
        })
        .on_enter("b", {
            let log = log.clone();
            move |_, _| log.push("enter")
        })
        .after("go", {
            let log = log.clone();
            move |_, _| log.push("after")
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("a");
    assert_eq!(machine.trigger("go", &mut model, &json!({})), Ok(false));
    assert_eq!(model.state, "a");
    // Mutations from before1 and before2 stay; before3 never runs.
    assert_eq!(model.extra.get("steps"), Some(&json!(2)));
    assert_eq!(
        log.entries(),
        vec!["prepare", "condition", "unless", "before1", "before2"]
    );
}

#[test]
fn last_transition_declaration_wins() {
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .transition("go", "a", "c")
        .transition("stay", "a", "a")
        .build()
        .unwrap();

    assert_eq!(machine.states(), vec!["a", "b", "c"]);
    assert_eq!(machine.triggers(), vec!["go", "stay"]);

    let mut model = StateRecord::new("a");
    assert_eq!(machine.get_triggers(&model), vec!["go", "stay"]);
    assert_eq!(machine.trigger("go", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "c");
    assert_eq!(machine.get_triggers(&model), Vec::<&str>::new());
}

#[test]
fn self_transition_runs_exit_and_enter() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        .transition("refresh", "on", "on")
        .on_exit("on", {
            let log = log.clone();
            move |model, _| log.push(format!("exit:{}", model.get_state()))
        })
        .on_enter("on", {
            let log = log.clone();
            move |model, _| log.push(format!("enter:{}", model.get_state()))
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("on");
    assert_eq!(machine.trigger("refresh", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "on");
    assert_eq!(log.entries(), vec!["exit:on", "enter:on"]);
}

#[test]
fn unknown_trigger_and_invalid_state_errors() {
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .build()
        .unwrap();

    let mut model = StateRecord::new("a");
    assert_eq!(
        machine.trigger("nope", &mut model, &json!({})),
        Err(TriggerError::UnknownTrigger("nope".to_owned()))
    );
    assert_eq!(model.state, "a");

    let mut lost = StateRecord::new("ghost");
    assert_eq!(
        machine.trigger("go", &mut lost, &json!({})),
        Err(TriggerError::InvalidState("ghost".to_owned()))
    );
    assert_eq!(lost.state, "ghost");

    // Unknown trigger is reported before an invalid state.
    assert_eq!(
        machine.trigger("nope", &mut lost, &json!({})),
        Err(TriggerError::UnknownTrigger("nope".to_owned()))
    );

    assert!(TriggerError::UnknownTrigger("nope".to_owned())
        .to_string()
        .contains("nope"));
    assert!(TriggerError::InvalidState("ghost".to_owned())
        .to_string()
        .contains("ghost"));
}

#[test]
fn get_triggers_and_states_order() {
    let machine = Machine::<StateRecord>::builder()
        .transition("c", "s1", "s2")
        .state("s0")
        .transition("a", "s2", "s3")
        .transition("b", "s1", "s4")
        .transition("c", "s2", "s1")
        .state("s2")
        .build()
        .unwrap();

    assert_eq!(machine.states(), vec!["s1", "s2", "s0", "s3", "s4"]);
    assert_eq!(machine.triggers(), vec!["c", "a", "b"]);

    assert_eq!(
        machine.get_triggers(&StateRecord::new("s1")),
        vec!["c", "b"]
    );
    // Trigger order is first-seen order (c before a), not alphabetical.
    assert_eq!(
        machine.get_triggers(&StateRecord::new("s2")),
        vec!["c", "a"]
    );
    assert_eq!(
        machine.get_triggers(&StateRecord::new("s0")),
        Vec::<&str>::new()
    );
    assert_eq!(
        machine.get_triggers(&StateRecord::new("s4")),
        Vec::<&str>::new()
    );
    assert_eq!(
        machine.get_triggers(&StateRecord::new("unknown")),
        Vec::<&str>::new()
    );

    let mut model = StateRecord::new("s1");
    assert_eq!(machine.trigger("c", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "s2");
    assert_eq!(machine.get_triggers(&model), vec!["c", "a"]);
}

#[test]
fn build_validation_errors() {
    assert_error::<MachineBuildError>();
    assert_error::<TriggerError>();

    let empty_machine = Machine::<StateRecord>::builder().build();
    assert!(matches!(
        empty_machine,
        Err(MachineBuildError::EmptyState(message)) if message.contains("state")
    ));

    let empty_state = Machine::<StateRecord>::builder().state("").build();
    assert!(matches!(empty_state, Err(MachineBuildError::EmptyState(_))));

    let empty_state_later = Machine::<StateRecord>::builder()
        .state("a")
        .state("")
        .build();
    assert!(matches!(
        empty_state_later,
        Err(MachineBuildError::EmptyState(_))
    ));

    let empty_trigger = Machine::<StateRecord>::builder()
        .transition("", "a", "b")
        .build();
    assert!(matches!(
        empty_trigger,
        Err(MachineBuildError::EmptyTrigger(message)) if message.contains("trigger")
    ));

    let empty_source = Machine::<StateRecord>::builder()
        .transition("go", "", "b")
        .build();
    assert!(matches!(
        empty_source,
        Err(MachineBuildError::EmptyState(_))
    ));

    let empty_dest = Machine::<StateRecord>::builder()
        .transition("go", "a", "")
        .build();
    assert!(matches!(empty_dest, Err(MachineBuildError::EmptyState(_))));

    let unknown_state_callback = Machine::<StateRecord>::builder()
        .state("a")
        .transition("go", "a", "b")
        .on_enter("ghost", |_, _| {})
        .build();
    assert!(matches!(
        unknown_state_callback,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger.is_empty() && state == "ghost"
    ));

    let unknown_exit_callback = Machine::<StateRecord>::builder()
        .state("a")
        .transition("go", "a", "b")
        .on_exit("ghost", |_, _| {})
        .build();
    assert!(matches!(
        unknown_exit_callback,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger.is_empty() && state == "ghost"
    ));
}

#[test]
fn build_rejects_callbacks_for_triggers_without_transitions() {
    let base = || Machine::<StateRecord>::builder().transition("go", "a", "b");

    let condition = base().condition("ghost", |_, _| true).build();
    assert!(matches!(
        condition,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger == "ghost" && state.is_empty()
    ));

    let unless = base().unless("ghost", |_, _| false).build();
    assert!(matches!(
        unless,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger == "ghost" && state.is_empty()
    ));

    let before = base().before("ghost", |_, _| true).build();
    assert!(matches!(
        before,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger == "ghost" && state.is_empty()
    ));

    let after = base().after("ghost", |_, _| {}).build();
    assert!(matches!(
        after,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger == "ghost" && state.is_empty()
    ));

    let prepare = base().prepare("ghost", |_, _| {}).build();
    assert!(matches!(
        prepare,
        Err(MachineBuildError::MissingTransitionState { trigger, state })
            if trigger == "ghost" && state.is_empty()
    ));

    let error = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .condition("ghost", |_, _| true)
        .build()
        .unwrap_err();
    let message = error.to_string();
    assert!(message.contains("ghost"));

    let ordered = MachineBuildError::OrderedMismatch("states and triggers differ".to_owned());
    assert!(ordered.to_string().contains("states and triggers differ"));
}

#[test]
fn builds_without_triggers_or_with_default_builder() {
    let machine = Machine::<StateRecord>::builder()
        .state("only")
        .build()
        .unwrap();
    assert_eq!(machine.states(), vec!["only"]);
    assert!(machine.triggers().is_empty());
    let mut model = StateRecord::new("only");
    assert!(machine.get_triggers(&model).is_empty());
    assert_eq!(
        machine.trigger("anything", &mut model, &json!({})),
        Err(TriggerError::UnknownTrigger("anything".to_owned()))
    );

    let from_default = MachineBuilder::<StateRecord>::default()
        .transition("go", "a", "b")
        .build()
        .unwrap();
    let mut model = StateRecord::new("a");
    assert_eq!(from_default.trigger("go", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "b");
}

#[derive(Debug, Clone)]
struct TrafficLight {
    current: String,
    changes: Arc<Mutex<Vec<String>>>,
}

impl TrafficLight {
    fn new(initial: &str) -> TrafficLight {
        TrafficLight {
            current: initial.to_owned(),
            changes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn changes(&self) -> Vec<String> {
        self.changes.lock().unwrap().clone()
    }
}

impl StateMachineModel for TrafficLight {
    fn get_state(&self) -> &str {
        &self.current
    }

    fn set_state(&mut self, state: &str) {
        self.current = state.to_owned();
    }
}

#[test]
fn custom_model_cycles_with_state_callbacks() {
    let machine = Machine::<TrafficLight>::builder()
        .transition("next", "red", "green")
        .transition("next", "green", "yellow")
        .transition("next", "yellow", "red")
        .on_exit("red", |model, _| {
            model.changes.lock().unwrap().push("exit:red".to_owned());
        })
        .on_enter("green", |model, _| {
            model.changes.lock().unwrap().push("enter:green".to_owned());
        })
        .on_exit("green", |model, _| {
            model.changes.lock().unwrap().push("exit:green".to_owned());
        })
        .on_enter("yellow", |model, _| {
            model
                .changes
                .lock()
                .unwrap()
                .push("enter:yellow".to_owned());
        })
        .on_exit("yellow", |model, _| {
            model.changes.lock().unwrap().push("exit:yellow".to_owned());
        })
        .on_enter("red", |model, _| {
            model.changes.lock().unwrap().push("enter:red".to_owned());
        })
        .build()
        .unwrap();

    let mut light = TrafficLight::new("red");
    assert_eq!(machine.trigger("next", &mut light, &json!({})), Ok(true));
    assert_eq!(light.current, "green");
    assert_eq!(machine.get_triggers(&light), vec!["next"]);
    assert_eq!(machine.trigger("next", &mut light, &json!({})), Ok(true));
    assert_eq!(light.current, "yellow");
    assert_eq!(machine.trigger("next", &mut light, &json!({})), Ok(true));
    assert_eq!(light.current, "red");
    assert_eq!(
        light.changes(),
        vec![
            "exit:red",
            "enter:green",
            "exit:green",
            "enter:yellow",
            "exit:yellow",
            "enter:red",
        ]
    );
    assert_eq!(machine.trigger("next", &mut light, &json!({})), Ok(true));
    assert_eq!(light.current, "green");
}

#[test]
fn callbacks_can_read_and_change_extra_via_data_and_prepare() {
    let (log, machine) = {
        let log = Log::default();
        let prepare_log = log.clone();
        let after_log = log.clone();
        let machine = Machine::<StateRecord>::builder()
            .transition("approve", "draft", "published")
            .prepare("approve", move |model, data| {
                let title = data["title"].as_str().unwrap().to_owned();
                model.extra.insert("title".to_owned(), json!(title));
                prepare_log.push("prepared");
            })
            .condition("approve", |model, data| {
                data["role"].as_str() == Some("editor") && model.extra.contains_key("title")
            })
            .after("approve", move |model, _| {
                let title = model.extra.get("title").and_then(|v| v.as_str());
                after_log.push(format!(
                    "after:{}:{}",
                    model.get_state(),
                    title.unwrap_or("")
                ));
            })
            .build()
            .unwrap();
        (log, machine)
    };

    let mut model = StateRecord::new("draft");
    let rejected = machine.trigger(
        "approve",
        &mut model,
        &json!({"role": "guest", "title": "Hello"}),
    );
    assert_eq!(rejected, Ok(false));
    assert_eq!(model.state, "draft");
    // prepare already copied the title into the model.
    assert_eq!(model.extra.get("title"), Some(&json!("Hello")));
    assert_eq!(log.entries(), vec!["prepared"]);

    let accepted = machine.trigger(
        "approve",
        &mut model,
        &json!({"role": "editor", "title": "Updated"}),
    );
    assert_eq!(accepted, Ok(true));
    assert_eq!(model.state, "published");
    assert_eq!(model.extra.get("title"), Some(&json!("Updated")));
    assert_eq!(
        log.entries(),
        vec!["prepared", "prepared", "after:published:Updated"]
    );
}

#[test]
fn debug_output_names_states_and_triggers() {
    let machine = Machine::<StateRecord>::builder()
        .transition("start", "idle", "running")
        .build()
        .unwrap();
    let text = format!("{machine:?}");
    assert!(text.contains("Machine"));
    assert!(text.contains("idle"));
    assert!(text.contains("running"));
    assert!(text.contains("start"));
}

#[test]
fn transitions_apply_to_all_transitions_of_a_trigger() {
    let log = Log::default();
    let machine = Machine::<StateRecord>::builder()
        .transition("next", "one", "two")
        .transition("next", "two", "three")
        .before("next", {
            let log = log.clone();
            move |model, _| {
                log.push(format!("before:{}", model.get_state()));
                true
            }
        })
        .build()
        .unwrap();

    let mut model = StateRecord::new("one");
    assert_eq!(machine.trigger("next", &mut model, &json!({})), Ok(true));
    assert_eq!(machine.trigger("next", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "three");
    assert_eq!(log.entries(), vec!["before:one", "before:two"]);
}

#[test]
fn empty_callback_names_and_duplicate_transitions() {
    let empty_state_callback = Machine::<StateRecord>::builder()
        .state("a")
        .on_enter("", |_, _| {})
        .build();
    assert!(matches!(
        empty_state_callback,
        Err(MachineBuildError::EmptyState(_))
    ));

    let empty_trigger_callback = Machine::<StateRecord>::builder()
        .state("a")
        .condition("", |_, _| true)
        .build();
    assert!(matches!(
        empty_trigger_callback,
        Err(MachineBuildError::EmptyTrigger(_))
    ));

    let log = Log::default();
    let after_log = log.clone();
    let machine = Machine::<StateRecord>::builder()
        .transition("go", "a", "b")
        .transition("go", "a", "c")
        .after("go", move |_, _| after_log.push("after"))
        .build()
        .unwrap();
    assert_eq!(machine.states(), vec!["a", "b", "c"]);
    assert_eq!(machine.triggers(), vec!["go"]);
    let mut model = StateRecord::new("a");
    assert_eq!(machine.get_triggers(&model), vec!["go"]);
    assert_eq!(machine.trigger("go", &mut model, &json!({})), Ok(true));
    assert_eq!(model.state, "c");
    assert_eq!(log.entries(), vec!["after"]);
}
