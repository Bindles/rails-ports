# dry-types

Typed coercions and constraints for Rust, shaped like `dry-types`: strict signed integers and finite floats, boolean words, filled strings, Unicode character lengths and inclusive integer bounds.

**Ports:** the `dry-types` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
dry-types = { path = "crates/dry-types" }
```

The crate has zero runtime dependencies and supports Rust 1.85 or newer.

## Quick start

```rust
use dry_types::{min_length, to_bool, to_integer, TypeError};

assert_eq!(to_integer(" 42 "), Ok(42));
assert_eq!(to_bool("yes"), Ok(true));
assert_eq!(min_length("hi", 3), Err(TypeError::TooShort(3)));
```

## API

### Coercions

| Function | Input | Success | Notes |
|---|---|---|---|
| `filled(input: &str) -> Result<&str, TypeError>` | Any string | Original `input` | Fails with `Blank` when `input.trim()` is empty. |
| `to_integer(input: &str) -> Result<i64, TypeError>` | Trimmed decimal integer | Signed 64-bit integer | `Blank` for empty trimmed input, `NotAnInteger` for anything outside `i64`. |
| `to_float(input: &str) -> Result<f64, TypeError>` | Trimmed float | Finite `f64` | `Blank`, `NotAFloat`, or `NotFinite` for `NaN` and infinities. |
| `to_bool(input: &str) -> Result<bool, TypeError>` | Trimmed boolean word or digit | `true` or `false` | `Blank` or `NotABoolean`; matching ignores ASCII case. |

### Constraints

| Function | Rule | Error |
|---|---|---|
| `min_length(value: &str, min: usize)` | Character count `>= min` | `TooShort(min)` |
| `max_length(value: &str, max: usize)` | Character count `<= max` | `TooLong(max)` |
| `min_integer(value: i64, min: i64)` | `value >= min` | `TooSmall(min)` |
| `max_integer(value: i64, max: i64)` | `value <= max` | `TooLarge(max)` |

Each constraint returns the original value on success. Length constraints count Unicode scalar values with `chars().count()`, not UTF-8 bytes and not grapheme clusters.

### Errors

`TypeError` has these variants: `Blank`, `NotAnInteger`, `NotAFloat`, `NotABoolean`, `NotFinite`, `TooShort(usize)`, `TooLong(usize)`, `TooSmall(i64)` and `TooLarge(i64)`. It implements `Debug`, `Clone`, `PartialEq`, `Eq`, `Display` and `std::error::Error`.

## Behaviour notes

- `to_integer`, `to_float` and `to_bool` trim leading and trailing Unicode whitespace before parsing. `filled` checks trimmed content but returns the original string unchanged.
- Accepted boolean true values are `true`, `1`, `yes`, `on` and `t`; false values are `false`, `0`, `no`, `off` and `f`. Any ASCII case is accepted.
- Booleans are matched against complete words only. `yess`, `tru`, `enable` and `2` return `NotABoolean`.
- Integers accept a leading `+` or `-`. Non-decimal forms such as `0x10`, underscores and spaces inside the number return `NotAnInteger`.
- Integer parsing checks the full `i64` range. `i64::MIN` and `i64::MAX` succeed; values one past either end return `NotAnInteger`.
- Floats use Rust's decimal parser and must be finite. `NaN`, `nan`, `inf`, `-inf`, `Infinity` and overflowing values such as `1e309` return `NotFinite`.
- `-0.0` is accepted and keeps its negative sign bit. `to_float("1_000")` returns `NotAFloat`.
- Length and integer bounds are inclusive. `min_length("abc", 3)` and `max_length("abc", 3)` both succeed, as do `min_integer(5, 5)` and `max_integer(5, 5)`.
- Unicode text counts scalar values: `"aé😀"` has three characters even though it takes seven UTF-8 bytes, and `"e\u{0301}"` counts as two.
- `filled(" ")` is `Blank`, including non-breaking spaces and other Unicode whitespace. `filled(" hi ")` returns `" hi "`.

## Errors and edge cases

- Error messages are stable and descriptive: for example `TypeError::NotAFloat` displays `value is not a float`, and `TypeError::TooSmall(5)` displays `value is smaller than 5`.
- Empty and whitespace-only input returns `Blank` for every coercion. `filled`, `min_length` and `max_length` operate on strings; length constraints do not reject blank strings by themselves.
- A zero minimum and zero maximum are valid bounds. `max_length("", 0)` and `min_length("", 0)` succeed.
- Each helper is independent, so any combination of constraints can be chained. Helpers never panic on arbitrary string input.

## Detailed examples

Coerce and validate a user-supplied age:

```rust
use dry_types::{filled, max_integer, min_integer, to_integer, TypeError};

fn parse_age(input: &str) -> Result<i64, TypeError> {
    filled(input)
        .and_then(to_integer)
        .and_then(|age| min_integer(age, 0))
        .and_then(|age| max_integer(age, 130))
}

assert_eq!(parse_age(" 42 "), Ok(42));
assert_eq!(parse_age("   "), Err(TypeError::Blank));
assert_eq!(parse_age("200"), Err(TypeError::TooLarge(130)));
```

Validate a short Unicode display name:

```rust
use dry_types::{filled, max_length, min_length};

let name = filled("Ada Lovelace").unwrap();
assert!(min_length(name, 2).is_ok());
assert!(max_length(name, 40).is_ok());
```

## Divergences and limits

- This is a focused set of coercion and constraint helpers, not a full type system. There are no struct, array, hash, sum, enum, optional, constructor or schema DSL types.
- Booleans use a small explicit vocabulary instead of Ruby's broader truthiness rules. There is no `nil` coercion.
- Floats reject non-finite values instead of returning them, and integers are limited to `i64`.
- `dry-types` in Ruby raises exceptions; this port returns `Result<_, TypeError>` values and never raises or panics on input.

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
