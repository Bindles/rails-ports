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

| Item | Kind | Description |
|---|---|---|
| `Jbuilder::new()` | constructor | Create an empty JSON object builder. Also implements `Default`, `Clone`, `Debug`, `PartialEq` and `Eq`. |
| `Jbuilder::set(&mut self, key, value)` | method | Set a key to any `Value`. An existing key is replaced in place; a new key is appended. |
| `Jbuilder::str(self, key, value)` | builder | Set a string value. Accepts `&str` and `String` through `Into<String>`. |
| `Jbuilder::int(self, key, value)` | builder | Set a signed 64-bit integer value. |
| `Jbuilder::bool(self, key, value)` | builder | Set a boolean value. |
| `Jbuilder::null(self, key)` | builder | Set a JSON `null` value. |
| `Jbuilder::array(self, key, items)` | builder | Set a JSON array from `Vec<Value>`. |
| `Jbuilder::object(self, key, nested)` | builder | Build another `Jbuilder` and store it as a nested object value. |
| `Jbuilder::build(self)` | method | Consume the builder and return `Value::Object`. |
| `Jbuilder::render(&self)` | method | Borrow the builder and return compact JSON text. The builder stays usable. |
| `Value` | enum | JSON value variants: `Null`, `Bool(bool)`, `Int(i64)`, `Str(String)`, `Array(Vec<Value>)` and `Object(Vec<(String, Value)>)`. |
| `Value::to_json(&self)` | method | Render any value as compact JSON. |
| `Value::get(&self, key)` | method | Read an object key. Returns `None` for non-objects and missing keys. |

## Behaviour notes

- Object keys keep insertion order. Calling a setter again for an existing key replaces its value at the original position; the key does not move to the end.
- `render` and `Value::to_json` emit compact JSON with no spaces or newlines. Arrays and objects use commas between entries only.
- `Jbuilder::render` borrows the builder and writes directly from the stored pairs, so it makes no clone of the values. Calling it more than once gives the same text. `build` consumes the builder and moves the pairs into `Value::Object`.
- Strings and object keys are escaped per RFC 8259. Quotes, backslashes, newlines, carriage returns and tabs use the short escapes `\"`, `\\`, `\n`, `\r` and `\t`. Other control characters below `U+0020` use lowercase `\u00xx` escapes.
- Forward slashes are not escaped. Non-ASCII characters, including accented letters and emoji, are written as UTF-8 without ASCII escaping.
- Only signed 64-bit integers are supported. The full range from `i64::MIN` to `i64::MAX` renders without loss. There is no floating-point variant.
- A `Value::Object` built directly can hold duplicate keys. `to_json` keeps every pair in stored order, while `Value::get` returns the first matching pair. The `Jbuilder` setters never create duplicate keys.
- `Value::get` reads one level only. For a nested object, call `get` on the child value as well.

## Errors and edge cases

This crate has no error type and no fallible public methods; it only builds and writes values the caller supplies. It cannot panic on user input and contains no `unsafe` code.

- An empty builder renders as `{}`.
- Empty arrays render as `[]`, empty objects as `{}` and empty strings as `""`.
- A missing key returns `None`. Calling `get` on `Null`, `Bool`, `Int`, `Str` or `Array` also returns `None`.
- `Value::Array` and `Value::Object` can be nested to any depth the caller builds.
- `Value` and `Jbuilder` implement `Clone` and `PartialEq`, so builders can be compared or copied before rendering.

## Examples

Build a post with an author object and a typed array:

```rust
use jbuilder::{Jbuilder, Value};

let author = Jbuilder::new().int("id", 2).str("name", "Grace");
let json = Jbuilder::new()
    .int("id", 1)
    .str("title", "Ports")
    .bool("published", true)
    .null("deleted_at")
    .object("author", author)
    .array(
        "tags",
        vec![Value::Str("rust".to_string()), Value::Int(4)],
    )
    .render();
assert_eq!(
    json,
    r#"{"id":1,"title":"Ports","published":true,"deleted_at":null,"author":{"id":2,"name":"Grace"},"tags":["rust",4]}"#
);
```

Update a key in place and inspect a built tree:

```rust
use jbuilder::{Jbuilder, Value};

let mut builder = Jbuilder::new();
builder.set("status", Value::Str("draft".to_string()));
builder.set("id", Value::Int(9));
builder.set("status", Value::Str("published".to_string()));
assert_eq!(builder.render(), r#"{"status":"published","id":9}"#);

let value = builder.build();
assert_eq!(value.get("id"), Some(&Value::Int(9)));
assert_eq!(value.get("status"), Some(&Value::Str("published".to_string())));
```

## Divergences and limits

- No partial templates, Rails helpers, blocks or `render` callbacks. Build a tree and call `render`.
- No pretty printing, parsing, number floats, serialization of Rust structs or `serde` integration.
- The crate writes JSON only and has zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p jbuilder --all-features
```

The tests cover nested builders, all `Value` variants, integer extremes, string and key escaping, control characters, Unicode, duplicate keys in direct `Value::Object` values, insertion-order updates and repeated rendering.

## License

MIT.

[port-repo]: https://github.com/Bindles/jbuilder-rs
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jbuilder
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jbuilder-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
