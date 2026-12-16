# dry-monads

Result and Maybe monads for Rust, shaped like `dry-monads`: `DryResult` and `Maybe` with `map`, `and_then`, `or_else`, `unwrap_or`, plus `collect_results` and `try_fn`.

**Ports:** the `dry-monads` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
dry-monads = { path = "crates/dry-monads" }
```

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

- `Maybe`: `some`, `none`, `is_some`, `is_none`, `map`, `and_then`, `or_else`, `unwrap_or`, `unwrap_or_else`, `ok_or`.
- `DryResult`: `ok`, `err`, `is_ok`, `is_err`, `map`, `map_err`, `and_then`, `or_else`, `unwrap_or`, `unwrap_or_else`.
- `collect_results(items)` returns all `Ok` values or the first `Err`.
- `try_fn(f)` lifts a standard `Result` into a `DryResult`.

## Behaviour notes

- `map` and `and_then` on `None` or `Err` skip the closure and keep the empty or error value; `or_else` runs only for `None` or `Err`.
- No method panics on `None` or `Err`; use `unwrap_or` or `unwrap_or_else` for defaults.
- `collect_results` stops at the first error and does not inspect later items.
- Both enums implement `Copy` when their contents do.

## Divergences and limits

- No `do` notation macros, `Try` trait, `Either`, `List`, `Task` or `Validated` types.
- Kept as two small enums instead of Ruby mixins. Zero runtime dependencies. MSRV 1.85.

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
