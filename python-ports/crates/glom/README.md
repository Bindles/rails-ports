# glom

Dot-path access and updates for nested JSON values, shaped like Python's
`glom`: read paths, read with a fallback, set values on a clone, delete
values on a clone.

**Ports:** glom (PyPI: `glom`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
glom = { path = "../python-ports/crates/glom" }
```

Dependencies: `serde_json` and `thiserror`.

## Quick start

```rust
use glom::Path;
use serde_json::json;

fn main() {
    let doc = json!({"users": [{"name": "Ada"}]});

    let path = Path::new("users.0.name").unwrap();
    assert_eq!(path.get(&doc).unwrap(), &json!("Ada"));

    let updated = path.set(&doc, json!("Grace")).unwrap();
    assert_eq!(updated, json!({"users": [{"name": "Grace"}]}));
    assert_eq!(doc["users"][0]["name"], json!("Ada")); // input unchanged

    let deleted = Path::new("users.0").unwrap().delete(&updated).unwrap();
    assert_eq!(deleted, json!({"users": []}));

    assert_eq!(
        Path::new("users.5.name").unwrap().get_with_default(&doc, json!("anonymous")),
        json!("anonymous")
    );
}
```

## API

| Item | Description |
|---|---|
| `Path::new(&str) -> Result<Path, GlomError>` | Parse a dot-separated spec into segments. |
| `Path::spec(&self) -> &str` | The original spec text. |
| `Path::segments(&self) -> &[String]` | Parsed segments in order. |
| `Path::get(&self, &Value) -> Result<&Value, GlomError>` | Borrow the value at the path. |
| `Path::get_with_default(&self, &Value, Value) -> Value` | Clone the value at the path, or return the default on any error. |
| `Path::set(&self, &Value, Value) -> Result<Value, GlomError>` | Set the value at the path and return a new document. |
| `Path::delete(&self, &Value) -> Result<Value, GlomError>` | Delete the value at the path and return a new document. |
| `get(&Value, &str) -> Result<&Value, GlomError>` | Free function: parse and get in one call. |
| `GlomError::InvalidSpec(String)` | Malformed spec (empty, empty segment, `[` or `]`). |
| `GlomError::PathAccess { path, segment, message }` | Access failed while reading or walking. |
| `GlomError::TypeMismatch(String)` | A write or delete needed an object or array and found another value. |

## Specs

- The spec is split on `.`. Segments are used verbatim: no trimming, and
  spaces, unicode and digits are ordinary characters (`"a b. "` has the
  segments `"a b"` and `" "`).
- An empty or whitespace-only spec is `InvalidSpec`.
- An empty segment (leading dot, trailing dot, `a..b`) is `InvalidSpec`.
- A segment containing `[` or `]` is `InvalidSpec`.
- Every valid spec has at least one segment, so a path always addresses a
  value below or at the root; it never names "the root itself".

## Reading (`get`)

Segments are applied left to right:

| Current value | Segment | Result |
|---|---|---|
| object | any text | literal key lookup, even if numeric (`doc.0` reads key `"0"`) |
| array | ASCII digits only (`0`, `01`, `12`) | index lookup; leading zeros are allowed |
| array | anything else (`x`, `-1`, `+1`, `1x`) or digits that overflow `usize` | `PathAccess` message `"invalid array index"` |
| array | index `>= len` | `PathAccess` message `"index out of range"` |
| object | missing key | `PathAccess` message `"missing key"` |
| null, bool, number, string | any segment | `PathAccess` message `"expected object or array"` |

Every `PathAccess` error carries the full spec as `path`, the failing
`segment`, and one of the messages above. `get_with_default` returns a clone of
the value when `get` succeeds and the provided default for any error.

## Writing (`set`)

`set` clones the target and returns a new document; the target is never
changed.

- Intermediate object segments: an existing key is followed; a missing key
  creates an empty object `{}`. Later numeric segments inside that new object
  are literal keys. For example, `Path::new("a.0").set(&json!({}), json!(1))`
  gives `{"a": {"0": 1}}`.
- Intermediate array segments: the index must already exist. A non-numeric
  segment gives `PathAccess` `"invalid array index"`; an index `>= len` gives
  `PathAccess` `"index out of range"`. Arrays are never created implicitly and
  an intermediate index equal to the length is not an append.
- Intermediate values that are `null`, booleans, numbers or strings give
  `TypeMismatch`, including when the target itself is a primitive. An existing
  `null` is not replaced by an object.
- Final object segment: inserts or replaces the key (numeric text is a literal
  key).
- Final array segment: replaces an existing element; an index equal to the
  array length appends; a larger index gives `PathAccess` `"index out of
  range"`; a non-numeric segment gives `PathAccess` `"invalid array index"`.

`TypeMismatch` messages have the form
`"{spec}: segment {segment:?} requires an object or array, found {kind}"`,
where `kind` is `null`, `boolean`, `number`, `string`, `array` or `object`.

## Deleting (`delete`)

`delete` clones the target and returns a new document; the target is never
changed.

- All segments except the last must exist (`PathAccess` for missing keys,
  invalid indices and out-of-range indices; `TypeMismatch` for primitives).
- The last object segment removes the key; a missing key gives `PathAccess`
  `"missing key"`.
- The last array segment removes the element and shifts later elements left;
  an out-of-range index gives `PathAccess` `"index out of range"` and a
  non-numeric segment gives `PathAccess` `"invalid array index"`.
- Deleting a whole container leaves its (possibly empty) parent in place.

## Divergences and limits

- Dot paths over JSON only. The glom spec language (`T`, `Iter`, `Spec`,
  `Match`, `Coalesce`, `Check`, callables) is not implemented.
- No bracket or quoted path syntax: keys containing `.`, `[` or `]` cannot be
  addressed.
- No trimming: whitespace around or inside segments is part of the key.
- Array indices must be plain ASCII digits; signs, spaces and other numeric
  spellings are rejected. A long digit-only segment that does not fit in
  `usize` is reported as `"invalid array index"`, not `"index out of range"`.
- `set` has no default-factory, "skip existing" or "require existing" modes.
- `get_with_default` returns the default for every access error from `get`.
  Malformed specs still fail earlier, in `Path::new`.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/glom cargo test -p glom --all-features --locked --offline
```

The suite covers spec parsing and rejection, object/array/primitive
traversal, every `PathAccess` message, overflowing array-index digits,
`get_with_default`, `set` updates, inserts, intermediate object creation,
numeric keys versus array indices, array replace/append and index errors,
`TypeMismatch`, delete for keys and array items, round trips, unicode and
whitespace segments, error displays and input immutability.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/glom
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/glom
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/glom-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
