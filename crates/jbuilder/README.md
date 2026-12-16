# jbuilder

JSON object builder for Rust, shaped like the `jbuilder` gem: set keys, nest objects, build arrays and render compact JSON with correct escaping.

**Ports:** the `jbuilder` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
jbuilder = { path = "crates/jbuilder" }
```

## Quick start

```rust
use jbuilder::{Jbuilder, Value};

let json = Jbuilder::new()
    .int("id", 7)
    .str("name", "Ada")
    .array("tags", vec![Value::Str("rust".to_string())])
    .render();
assert_eq!(json, r#"{"id":7,"name":"Ada","tags":["rust"]}"#);
```

## API

- `Jbuilder::new`, `set`, `str`, `int`, `bool`, `null`, `array`, `object`, `build` and `render`.
- `Value` variants: `Null`, `Bool`, `Int`, `Str`, `Array`, `Object`.
- `Value::to_json` renders compact JSON; `Value::get(key)` reads an object key.

## Behaviour notes

- Object keys keep insertion order. Setting an existing key replaces its value in place.
- Strings escape quotes, backslashes, newlines, carriage returns, tabs and other control characters as `\u00xx`.
- Numbers are signed 64-bit integers only; floats are not supported.

## Divergences and limits

- No partial templates, Rails helpers or `render` callbacks. Build the tree and call `render`.
- No pretty printing or parsing; this crate writes JSON only. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p jbuilder --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/jbuilder-rs
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jbuilder
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jbuilder-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
