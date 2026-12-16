# state-machine

State machines, events, guards and callbacks for Rust, shaped like Ruby's
[aasm](https://github.com/aasm/aasm) gem.

**Ports:** `aasm`.

Part of the rails-ports workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
state-machine = { path = "crates/state-machine" }
```

## Quick start

```rust
use state_machine::StateMachine;

let machine = StateMachine::<()>::builder("draft")
    .state("published")
    .state("archived")
    .event("publish", &["draft"], "published")
    .event("archive", &["published"], "archived")
    .build()
    .unwrap();

let mut post = machine.instance();
assert!(post.may("publish", &()));
post.fire("publish", &()).unwrap();
assert_eq!(post.state(), "published");
assert!(post.may("archive", &()));
```

With a context type for guards and callbacks:

```rust
use state_machine::StateMachine;

struct Ctx {
    human_approved: bool,
}

let machine = StateMachine::<Ctx>::builder("draft")
    .state("published")
    .guarded_event("publish", "draft", "published", |ctx| ctx.human_approved)
    .build()
    .unwrap();

let mut post = machine.instance();
assert!(!post.may("publish", &Ctx { human_approved: false }));
post.fire("publish", &Ctx { human_approved: true }).unwrap();
assert_eq!(post.state(), "published");
```

## API

| Item | Purpose |
|---|---|
| `StateMachine::<C>::builder(initial)` | Start a builder whose initial state is registered first. |
| `.state(name)` | Declare a state (duplicates ignored). |
| `.event(name, from, to)` | Add unconditional transitions; repeated calls add transitions. |
| `.guarded_event(name, from, to, guard)` | Add a transition that fires only when `guard(&ctx)` is true. |
| `.before(event, f)` / `.after(event, f)` | Event callbacks. |
| `.before_all(f)` / `.after_all(f)` | Callbacks around every transition. |
| `.on_enter(state, f)` / `.on_exit(state, f)` | State callbacks. |
| `.build()` | Validate and return `StateMachine<C>` or `StateMachineError::Builder`. |
| `machine.initial_state()` / `.states()` / `.events()` | Introspection. |
| `machine.instance()` | New `Instance` in the initial state with empty history. |
| `instance.state()` / `.history()` | Current state and `TransitionRecord` history. |
| `instance.may(event, ctx)` / `.available_events(ctx)` | Enabled checks without changing state. |
| `instance.fire(event, ctx)` | Fire the first enabled transition; returns `Result<&TransitionRecord, StateMachineError>`. |

`TransitionRecord { event, from, to }` is passed to every guard-side
callback and stored in history.

## Behaviour

- `builder(initial)` registers the initial state. States keep declaration
  order; events keep first-insertion order. Declaring the same event again
  appends its transitions.
- `build` rejects: empty initial state or state/event names, events with no
  transitions (including `from = &[]`), transitions naming undeclared states,
  and callbacks naming undeclared events or states.
- `may(event, ctx)` is true when the event exists and at least one transition
  from the current state has no guard or a guard that returns true.
- `fire` picks the first enabled transition from the current state in
  declaration order, short-circuiting guard evaluation at the first true one.
  Errors:
  - `UnknownEvent(event)` — no such event.
  - `InvalidTransition { event, state }` — event exists but has no transition
    from the current state.
  - `GuardFailed { event, state }` — transitions exist from the current state
    but every guard returned false.
- On any error, state, callbacks and history are untouched.
- Callback order on a successful fire:
  `before_all`, `before(event)`, `on_exit(from)`, state change,
  `on_enter(to)`, `after(event)`, `after_all`. Callbacks of the same kind run
  in registration order. Every callback receives the same `TransitionRecord`
  and `&C`.
- Self-transitions (`from == to`) run `on_exit` then `on_enter` and are
  recorded normally.
- Instances are independent and can be created repeatedly from one machine. Creating an instance starts in the initial state with empty history and runs no callbacks; callbacks only run when `fire` succeeds.
- Callbacks are synchronous and run in registration order for their phase. If a callback panics, the panic unwinds to the caller and the history entry is not pushed.

## Divergences and limits

- States and events are strings; there is no generated enum, no `may_<event>`
  method generation, no `aasm` persistence column and no ActiveRecord hooks.
- Guards and callbacks are synchronous and infallible. A callback cannot abort
  a transition, and failures inside callbacks are not modeled.
- No wildcard events, no async callbacks, no machine inheritance.
- Context is shared by reference (`&C`); use interior mutability (for example a
  `Mutex`) when callbacks must record observations.
- `fire` returns the record from history using an internal invariant, so no
  allocation-per-call guarantee is made.

## Tests

```sh
cargo test -p state-machine --all-features --locked --offline
```

The suite covers builder registration and validation, guards and short-circuiting, transition priority, callback order, self-transitions, instance independence, repeated event declarations and every error variant.

## License

MIT.

[port-repo]: https://github.com/Bindles/state-machine
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/state-machine
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/state-machine-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
