# dry-types

Typed coercions and constraints for Rust, shaped like `dry-types`: strict integers and floats, boolean words, filled strings, character lengths and integer bounds.

**Ports:** the `dry-types` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
dry-types = { path = "crates/dry-types" }
```

## Quick start

```rust
use dry_types::{min_length, to_bool, to_integer, TypeError};

assert_eq!(to_integer(" 42 "), Ok(42));
assert_eq!(to_bool("yes"), Ok(true));
assert_eq!(min_length("hi", 3), Err(TypeError::TooShort(3)));
```

## API

- Coercions: `to_integer`, `to_float`, `to_bool`, `filled`.
- Constraints: `min_length`, `max_length`, `min_integer`, `max_integer`.
- `TypeError`: `Blank`, `NotAnInteger`, `NotAFloat`, `NotABoolean`, `NotFinite`, `TooShort`, `TooLong`, `TooSmall`, `TooLarge`.

## Behaviour notes

- Integer, float and boolean coercions trim surrounding whitespace first; blank input returns `Blank`.
- Integers are signed 64-bit. Floats reject `NaN`, `inf` and `-inf` with `NotFinite`.
- Booleans accept `true/false`, `1/0`, `yes/no`, `on/off` and `t/f` in any case.
- `filled` returns the original string, not a trimmed one, when it has non-whitespace content.
- Length constraints count Unicode scalar values (`chars`). Bounds are inclusive.

## Divergences and limits

- A small set of coercion helpers, not a type system: no structs, arrays, hashes, sums, enums or constructor DSL.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p dry-types --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/dry-types
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/dry-types
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/dry-types-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
