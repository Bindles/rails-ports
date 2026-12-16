# interactor

[![CI](https://github.com/Bindles/interactor/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/interactor/actions/workflows/ci.yml)

Service objects with a shared context, hooks, organizers and rollback, for Rust.

A Rust port of the [`interactor`](https://github.com/collectiveidea/interactor) gem.
Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub](https://github.com/Bindles/interactor) ·
[Docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/interactor-hooks) ·
[How and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/interactor-hooks-how-and-why) ·
[Map](https://github.com/Bindles/bindles#rust-ports-rustports).

## Status

Version 0.1.0. One crate, no dependencies, tests on stable Rust.
The core is framework-neutral and enables `#![forbid(unsafe_code)]` and
`#![warn(missing_docs)]`. An Axum layer, an Iron battery and a
Laravel-shaped adapter are later cards.

## Rails to Rust

| interactor gem | this crate |
| --- | --- |
| `include Interactor` and `def call` | `impl Interactor` with `fn call` |
| `context.user = user` | `ctx.state_mut()` over your own state type |
| `context.fail!(error: "...")` | `return Err(ctx.fail(...))` |
| `context.failure?` | `ctx.failure()` |
| `before { ... }` | `fn before` |
| `after { ... }` | `fn after` (runs only on success) |
| `around { \|i\| ... }` | `fn around` with `next(ctx)` |
| `include Interactor::Organizer` | `Organizer::new().with(...)` |
| `rollback` on completed steps, in reverse | `fn rollback` on completed steps, in reverse |

Hooks wrap in this order: `around` opens, `before` runs, `call` runs, `after`
runs on success, `around` closes.

## Quick start

```rust
use interactor::{Context, Failure, Interactor, Organizer};

struct Charge {
    amount: i64,
}

impl Interactor for Charge {
    type State = i64; // balance in cents

    fn call(&self, ctx: &mut Context<Self::State>) -> Result<(), Failure> {
        if *ctx.state() < self.amount {
            return Err(ctx.fail(Failure::error("insufficient_funds")));
        }
        *ctx.state_mut() -= self.amount;
        Ok(())
    }

    fn rollback(&self, ctx: &mut Context<Self::State>) {
        *ctx.state_mut() += self.amount;
    }
}

let organizer = Organizer::new().with(Charge { amount: 500 });
let ctx = organizer.call(Context::new(1_000));
assert!(ctx.success());
assert_eq!(ctx.into_state(), 500);
```

`invoke(&step, state)` runs one interactor and returns a `Context`.

## Failure rules

- The failing step does not run `rollback`. Its `after` hook does not run.
- Completed steps are rolled back in reverse order.
- Steps after the failing step do not run.
- A returned `Err` is recorded on the context when the step did not call
  `ctx.fail` itself.
- `Failure` carries an optional `error` key and an optional `message`, like the
  gem's `context.error` and `context.message`.

## API

`Context<S>` holds the shared state and optional `Failure`: `new(state)`,
`state()`, `state_mut()`, `into_state()`, `success()`, `failure()` and
`fail(failure)`. `Failure` has optional `error` and `message` fields, builders
`new`, `error`, `message`, `with_error` and `with_message`, and conversions
from `&str` and `String`.

The `Interactor` trait has an associated `State` type, a required `call(&self,
ctx) -> Result<(), Failure>`, and the default hooks `before`, `after`, `around`
and `rollback`. `invoke(&step, state)` runs one step and returns its `Context`.

`Organizer<S>` is built with `Organizer::new().with(step)`; `len`, `is_empty`
and `call(ctx)` run the steps in order. A failure in step `i` records the
failure and rolls back steps `0..i` in reverse order without allocating a list
of completed steps.

## Limits

- Hooks are trait methods, not registered lists. One `before` method can call
  several helpers; hook order inside it is yours.
- `around` is a normal Rust method. Use `next(ctx)` to continue the step.
- There is no exception unwinding. A panic is not a failure and rolls nothing
  back.
- No async trait and no I/O. Callers wrap the work in their runtime.

## Roadmap

- Axum handler glue and an Iron battery card on the port board.
- A framework adapter crate once the target framework exists.

## Tests

```sh
cargo test
```

CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`
and `cargo test --all-features` on every push.

## License

MIT.
