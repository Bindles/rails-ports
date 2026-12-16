# dry-monads

Result and Maybe monads for Rust, shaped like `dry-monads`: `DryResult` and `Maybe` with `map`, `map_err`, `and_then`, `or_else`, `unwrap_or`, `unwrap_or_else` and `ok_or`, plus `collect_results` and `try_fn`.

**Ports:** the `dry-monads` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
dry-monads = { path = "crates/dry-monads" }
```

The crate has zero runtime dependencies and supports Rust 1.85 or newer.

## Quick start

```rust
use dry_monads::{DryResult, Maybe};

let doubled = DryResult::<i32, &str>::ok(21).map(|value| value * 2);
assert_eq!(doubled, DryResult::ok(42));
let found = Maybe::some(3).and_then(|value| {
    if value > 2 {
        Maybe::some(value + 1)
    } else {
        Maybe::none()
    }
});
assert_eq!(found.unwrap_or(0), 4);
```

## API

### `Maybe<T>`

`Maybe` is an enum with `Some(T)` and `None`, deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq` when `T` supports them.

| Method | Result | Notes |
|---|---|---|
| `Maybe::some(value)` | `Maybe<T>` | Wrap a present value. |
| `Maybe::none()` | `Maybe<T>` | Create an empty value. |
| `is_some()` / `is_none()` | `bool` | Check which variant is present. |
| `map(f)` | `Maybe<U>` | Apply `f` to `Some`; skip `f` for `None`. |
| `and_then(f)` | `Maybe<U>` | Chain a step returning `Maybe<U>`; skip for `None`. |
| `or_else(f)` | `Maybe<T>` | Keep `Some`; call `f()` to replace `None`. |
| `unwrap_or(default)` | `T` | Return the value or the default. |
| `unwrap_or_else(f)` | `T` | Return the value or call `f()` on `None`. |
| `ok_or(error)` | `DryResult<T, E>` | Convert `Some` to `Ok`, `None` to `Err(error)`. |

### `DryResult<T, E>`

`DryResult` is an enum with `Ok(T)` and `Err(E)`, deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq` when its contents support them.

| Method | Result | Notes |
|---|---|---|
| `DryResult::ok(value)` | `DryResult<T, E>` | Create a success value. |
| `DryResult::err(error)` | `DryResult<T, E>` | Create a failure value. |
| `is_ok()` / `is_err()` | `bool` | Check which variant is present. |
| `map(f)` | `DryResult<U, E>` | Apply `f` to `Ok`; keep `Err` unchanged. |
| `map_err(f)` | `DryResult<T, F>` | Apply `f` to `Err`; keep `Ok` unchanged. |
| `and_then(f)` | `DryResult<U, E>` | Chain a step returning `DryResult<U, E>`; skip `Err`. |
| `or_else(f)` | `DryResult<T, F>` | Keep `Ok`; call `f(error)` on `Err` to recover. |
| `unwrap_or(default)` | `T` | Return the value or the default on error. |
| `unwrap_or_else(f)` | `T` | Return the value or call `f(error)` to make a default. |

### Free functions

- `collect_results(items) -> DryResult<Vec<T>, E>` collects all `Ok` values from an iterator of `DryResult<T, E>` and stops at the first `Err`.
- `try_fn(f) -> DryResult<T, E>` calls a closure that returns a standard `Result<T, E>` and lifts the outcome into `DryResult`.

## Behaviour notes

- `map` and `and_then` skip their closure on `None` or `Err` and keep the empty or error value unchanged. `map_err` skips its closure on `Ok`.
- `or_else` runs only for `None` or `Err`. `unwrap_or_else` runs only for `None` or `Err`; it does not evaluate the fallback closure for a present value.
- No method panics on `None` or `Err`. Use `unwrap_or` or `unwrap_or_else` for defaults.
- `collect_results` stops consuming the iterator after the first error and returns that error. Later items are not inspected, and an empty iterator returns `Ok(Vec::new())`.
- `collect_results` reserves the iterator's lower size hint for the output vector.
- `try_fn` calls its closure exactly once and maps `Ok` and `Err` directly.
- Both enums are `Copy` when their contents are `Copy`, and own their contents otherwise.

## Errors and edge cases

- Neither enum has a custom error type; `E` is chosen by the caller and can be any value. There is no `Display` requirement.
- `Maybe::ok_or(error)` consumes the maybe value and returns `Err(error)` only for `None`. The error value is moved eagerly, so it must be available even when the maybe is `Some`.
- `DryResult::or_else` may change the error type, which makes it useful for converting one failure type into another.
- `collect_results` returns the first error in iteration order. It does not combine errors into a list.
- There are no panicking `unwrap` or `expect` helpers in this port.
- In a chain, each step runs only on the active branch; closures are never called speculatively.

## Detailed examples

Recover from a failed parse with a typed fallback:

```rust
use dry_monads::{try_fn, DryResult};

fn parse_port(text: &str) -> DryResult<u16, String> {
    try_fn(|| text.parse::<u16>().map_err(|_| format!("bad port: {text}")))
}

let port = parse_port("abc").or_else(|message| {
    if message.contains("bad port") {
        DryResult::ok(8080)
    } else {
        DryResult::err(message)
    }
});
assert_eq!(port, DryResult::ok(8080));
```

Turn a `Maybe` into a `DryResult` and chain it:

```rust
use dry_monads::{DryResult, Maybe};

fn first_word(text: &str) -> Maybe<&str> {
    text.split_whitespace().next().map(Maybe::some).unwrap_or(Maybe::none())
}

let word = first_word("  hello world").ok_or("empty").map(str::to_uppercase);
assert_eq!(word, DryResult::ok("HELLO".to_string()));
assert_eq!(first_word("   ").ok_or("empty"), DryResult::Err("empty"));
```

Collect a list of results:

```rust
use dry_monads::{collect_results, DryResult};

let results = vec![
    DryResult::<i32, &str>::ok(1),
    DryResult::ok(2),
    DryResult::ok(3),
];
assert_eq!(collect_results(results), DryResult::ok(vec![1, 2, 3]));
let stopped = collect_results(vec![
    DryResult::<i32, &str>::ok(1),
    DryResult::err("stop"),
    DryResult::err("later"),
]);
assert_eq!(stopped, DryResult::err("stop"));
```

## Divergences and limits

- No `do` notation macros, `Try` trait integration, `Either`, `List`, `Task` or `Validated` types.
- These are two small enums with chainable helpers, not Ruby mixins and not a general effect system.
- There are no async combinators or `From` conversions beyond the explicit constructors and `try_fn`.
- Closures are synchronous and run only on the matching branch.

## Tests

```sh
cargo test -p dry-monads --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/dry-monads
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-monads
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-monads-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
