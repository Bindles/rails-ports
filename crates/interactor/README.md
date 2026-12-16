# interactor

Service objects and organizers for Rust, shaped like Ruby's
[interactor](https://github.com/collectiveidea/interactor) gem.

**Ports:** `interactor` (including `Interactor::Organizer`).

Part of the rails-ports workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
interactor = { path = "crates/interactor" }
```

## Quick start

```rust
use interactor::{Context, Error, Interactor, Organizer};

struct ValidateEmail;

impl Interactor for ValidateEmail {
    fn call(&self, ctx: &mut Context) -> Result<(), Error> {
        if ctx.get_str("email").is_none() {
            return Err(ctx.fail("email", "is required"));
        }
        Ok(())
    }
}

struct ChargeCard;

impl Interactor for ChargeCard {
    fn call(&self, ctx: &mut Context) -> Result<(), Error> {
        if ctx.get_i64("amount").unwrap_or(0) <= 0 {
            return Err(ctx.fail("amount", "must be positive"));
        }
        ctx.set("charged", true);
        Ok(())
    }

    fn rollback(&self, ctx: &mut Context) {
        ctx.set("charged", false);
    }
}

let mut ctx = Context::new();
ctx.set("email", "user@example.com");
ctx.set("amount", 1200_i64);

let organizer = Organizer::new(vec![Box::new(ValidateEmail), Box::new(ChargeCard)]);
assert!(organizer.call(&mut ctx).is_ok());
assert_eq!(ctx.get_bool("charged"), Some(true));
```

A failing step records the original error on the context after earlier steps roll back:

```rust
use interactor::{Context, Error, Interactor, Organizer};

struct Reject;
impl Interactor for Reject {
    fn call(&self, ctx: &mut Context) -> Result<(), Error> {
        Err(ctx.fail("amount", "must be positive"))
    }
}

let organizer = Organizer::new(vec![Box::new(Reject)]);
let mut ctx = Context::new();
let error = organizer.call(&mut ctx).unwrap_err();
assert_eq!(ctx.failure(), Some(&error));
assert_eq!(error.to_string(), "amount: must be positive");
```

## API

| Item | Purpose |
|---|---|
| `Context::new()` | Empty context with no failure. |
| `ctx.set(key, value)` | Store a JSON-convertible value. |
| `ctx.get(key)` / `get_str` / `get_i64` / `get_bool` | Read values by key and type. |
| `ctx.remove(key)` / `contains(key)` | Remove a value / test presence. |
| `ctx.fail(key, message)` | Record a failure and return the `Error` to return from `call`. |
| `ctx.failure()` / `is_failure()` | Inspect the recorded failure. |
| `Error::new(message)` / `Error::with_key(key, message)` | Build errors directly. |
| `error.key()` / `error.message()` | Error accessors; `Display` prints `key: message` or `message`. |
| `trait Interactor` | `call(&self, &mut Context) -> Result<(), Error>` and default no-op `rollback(&self, &mut Context)`. |
| `Organizer::new(Vec<Box<dyn Interactor>>)` | Create an organizer. |
| `organizer.call(&mut ctx)` | Run in order; roll back prior steps in reverse on failure. |
| `organizer.len()` / `is_empty()` | Size helpers. |

## Behaviour

- `Context` values are `serde_json::Value`. `get_str`, `get_i64` and
  `get_bool` return `None` when the key is missing or the JSON type differs.
- `Context::fail(key, message)` sets the context failure and returns the
  `Error`, so a step reads naturally:
  `return Err(ctx.fail("email", "is invalid"));`.
- `Context::failure()` returns the recorded error; `is_failure()` is true when
  one is recorded.
- `Organizer::call`:
  1. Clears any previous context failure at the start of the call.
  2. Runs each interactor in order with the same `&mut Context`.
  3. On the first error at index `i`, calls `rollback(ctx)` on the successful
     interactors `i-1 ..= 0` in reverse order. The failing interactor and all
     later interactors are neither called nor rolled back.
  4. Returns the original error and records it as the context failure, even
     when the step returned `Error::new(...)` without calling `ctx.fail`, and
     even when a rollback records a different failure. Rollbacks may freely
     change or remove other context values; that does not change the returned
     or recorded error.
  5. On success returns `Ok(())` and leaves `ctx.failure()` as `None`.
- An organizer can be reused across calls with fresh contexts; interactors
  take `&self`.

## Divergences and limits

- Context values are JSON rather than arbitrary Rust objects. Typed structs
  should be serialized into the context (or kept in a captured `Arc`).
- Interactors are synchronous; there is no `async fn call`.
- `rollback` returns `()` and rollback errors are not collected separately;
  the original failure stays on the context.
- No `fail!` / `with` macros, no model validation integration, and no
  ActiveRecord transaction wrapping. Rollback is your code.
- `Context::fail` overwrites any earlier recorded failure on the context.

## Tests

```sh
cargo test -p interactor --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/interactor-rs
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/interactor
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/interactor-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
