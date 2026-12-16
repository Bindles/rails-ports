# transitions

Finite state machines with triggers, guards and callbacks, shaped like
Python's `transitions` package.

**Ports:** transitions (PyPI: `transitions`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
transitions = { path = "../python-ports/crates/transitions" }
```

Dependencies: `serde_json` and `thiserror`.

## Quick start

```rust
use serde_json::json;
use transitions::{Machine, StateRecord};

fn main() {
    let machine = Machine::<StateRecord>::builder()
        .state("draft")
        .transition("submit", "draft", "review")
        .transition("approve", "review", "published")
        .transition("reject", "review", "draft")
        .condition("approve", |model, data| {
            model.extra.get("reviewed").and_then(|v| v.as_bool()).unwrap_or(false)
                && data.get("force") != Some(&json!(true))
        })
        .before("submit", |model, data| {
            model.extra.insert("title".to_owned(), data["title"].clone());
            true
        })
        .on_enter("review", |_, data| {
            assert_eq!(data["title"], json!("Hello"));
        })
        .build()
        .unwrap();

    let mut doc = StateRecord::new("draft");
    assert_eq!(machine.get_triggers(&doc), vec!["submit"]);

    let data = json!({"title": "Hello"});
    assert_eq!(machine.trigger("submit", &mut doc, &data), Ok(true));
    assert_eq!(doc.state, "review");
    assert_eq!(machine.get_triggers(&doc), vec!["approve", "reject"]);

    // Guard fails: no state change, no exit/enter/after callbacks.
    assert_eq!(machine.trigger("approve", &mut doc, &json!({})), Ok(false));
    assert_eq!(doc.state, "review");

    doc.extra.insert("reviewed".to_owned(), json!(true));
    assert_eq!(machine.trigger("approve", &mut doc, &json!({})), Ok(true));
    assert_eq!(doc.state, "published");
}
```

## API

| Item | Description |
|---|---|
| `StateMachineModel` | Trait with `get_state(&self) -> &str` and `set_state(&mut self, &str)`. |
| `StateRecord` | Ready-made model: `state: String`, `extra: BTreeMap<String, serde_json::Value>`, `StateRecord::new(initial)`. |
| `EventData` | Alias for `serde_json::Value`, passed to triggers and callbacks. |
| `Machine<M>::builder()` | Starts a `MachineBuilder<M>` (also `MachineBuilder::new()` / `Default`). |
| `MachineBuilder::state(name)` | Registers a state (keeps first-seen order, no duplicates). |
| `MachineBuilder::transition(trigger, source, dest)` | Adds `(trigger, source) -> dest`; registers states and trigger; last declaration for the same trigger+source wins. |
| `MachineBuilder::prepare(trigger, f)` | `Fn(&mut M, &EventData)`; runs first on each attempt. |
| `MachineBuilder::condition(trigger, f)` | `Fn(&M, &EventData) -> bool`; all must return `true`. |
| `MachineBuilder::unless(trigger, f)` | `Fn(&M, &EventData) -> bool`; none may return `true`. |
| `MachineBuilder::before(trigger, f)` | `Fn(&mut M, &EventData) -> bool`; all must return `true`. |
| `MachineBuilder::on_exit(state, f)` / `on_enter(state, f)` | `Fn(&M, &EventData)`; run when the state is left or entered. |
| `MachineBuilder::after(trigger, f)` | `Fn(&M, &EventData)`; runs last on success. |
| `MachineBuilder::build()` | Validates and returns `Result<Machine<M>, MachineBuildError>`. |
| `Machine::states()` / `triggers()` | Registered states / triggers in first-seen order. |
| `Machine::get_triggers(&model)` | Triggers with a transition from the model's current state, in trigger order. |
| `Machine::trigger(trigger, &mut model, &data)` | Fires the trigger; `Ok(true)` moved, `Ok(false)` rejected, `Err(TriggerError)` for unknown trigger or unregistered state. |
| `MachineBuildError` | `EmptyState(String)`, `EmptyTrigger(String)`, `MissingTransitionState { trigger, state }`, `OrderedMismatch(String)`. |
| `TriggerError` | `UnknownTrigger(String)`, `InvalidState(String)`. |

All callbacks are `Fn + Send + Sync + 'static`; `prepare` and `before` also
receive `&mut M`. Builders consume and return `self` for chaining.

## Behaviour

- **Registration order matters for output only.** `states()` lists states in
  first-seen order (from `state` or from transition endpoints); `triggers()`
  lists triggers in the order their first transition was declared.
  `get_triggers` returns the subset of triggers that have a transition from the
  model's current state, in that same order.
- **Callback order on success:**
  1. `prepare` callbacks (registration order)
  2. every `condition` (stops at the first `false`)
  3. every `unless` (stops at the first `true`)
  4. every `before` (stops at the first `false`)
  5. `on_exit` callbacks of the current state
  6. `set_state(destination)`
  7. `on_enter` callbacks of the destination state
  8. `after` callbacks
- **State visibility.** `on_exit` reads the model while it still reports the
  old state; `on_enter` and `after` read the new state. A self transition runs
  exit then enter for the same state.
- **Rejection.** A false `condition`, a true `unless`, or a false `before`
  returns `Ok(false)` with no state change and no exit, enter or after
  callbacks. Any mutation already made by `prepare` or earlier `before`
  callbacks remains in the model.
- **Missing transition.** A known trigger with no transition from the current
  state returns `Ok(false)` and runs no callbacks (not even `prepare`).
- **Duplicate declarations.** Calling `transition` again with the same trigger
  and source replaces the destination (last one wins). Callbacks attached to a
  trigger apply to all of its transitions; callbacks cannot be attached to a
  single transition. Repeated state or trigger registrations keep one entry,
  so `states()`, `triggers()` and `get_triggers()` list each name once and a
  trigger's callbacks run once per trigger call.
- **Build validation.**
  - `EmptyState` when no state is declared, a state name is empty, or a state
    callback uses an empty name. The payload is a short description.
  - `EmptyTrigger` when a trigger name is empty (in a transition or a trigger
    callback). The payload is a short description.
  - `MissingTransitionState { trigger, state }` when a callback names a trigger
    that has no transitions (`state` is empty) or a state that was never
    registered (`trigger` is empty).
  - A machine with states but no triggers is valid; every trigger call then
    returns `UnknownTrigger`.
- **Trigger errors.** `UnknownTrigger(name)` is checked first, then
  `InvalidState(state)` for a model whose current state is not registered. A
  registered trigger from an unregistered state does not run callbacks.
- **`EventData`.** Event data is passed by shared reference, unchanged, to
  every callback and may be any JSON value (including `null`).

## Divergences from the Python package

- Python attaches callbacks to model instances and allows per-transition and
  per-source callbacks plus `model.add_transition`; this port compiles a
  machine definition once and passes the model into each trigger call. Trigger
  callbacks apply to every transition of that trigger.
- Callbacks are `Fn` (not `FnMut`) and must be `Send + Sync + 'static`; use
  `Arc<Mutex<_>>` or model fields for shared mutable state.
- Python raises `MachineError` and returns booleans differently; this port
  returns typed errors (`MachineBuildError`, `TriggerError`) and
  `Result<bool, TriggerError>`.
- Ordered transitions (`add_ordered_transitions`) are not implemented; the
  `OrderedMismatch` variant exists for API stability but the builder never
  produces it.
- `StateRecord.extra` uses `serde_json::Value` instead of arbitrary Python
  objects.

## Limits

- No hierarchical (nested) states, parallel states, history states, queued
  processing, timeouts or async/await support.
- No automatic transitions on enter/exit, no `may_*` convenience methods, no
  model registry inside the machine.
- No logging hooks beyond user callbacks.
- Not thread-safe as a shared mutable object for callbacks that need mutation:
  callbacks are `Fn`, so mutating shared state requires interior mutability
  such as `Mutex` or atomics.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/transitions cargo test -p transitions --all-features --locked --offline
```

The suite covers state registration order, trigger order, `get_triggers`,
callback order on success, multiple callbacks per group, `prepare`/`condition`/
`unless`/`before` abort paths, last-declaration-wins and duplicate transition
registration, self transitions, error variants, build validation errors
including empty callback names, a custom `StateMachineModel`, `Debug` output
and crate doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/transitions
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/transitions
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/transitions-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
