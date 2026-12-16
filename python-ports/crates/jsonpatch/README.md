# jsonpatch

RFC 6902 JSON Patch parsing and application for Rust, shaped like Python's [`jsonpatch`](https://github.com/stefankoegl/python-json-patch) package. Parse a JSON array of operations into typed values, apply `add`, `remove`, `replace`, `move`, `copy` and `test` in order, and serialize a typed patch back to JSON.

**Ports:** `jsonpatch` (PyPI: `jsonpatch`).

Part of `python-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
jsonpatch = { path = "../python-ports/crates/jsonpatch" }
```

Default dependencies: `serde_json`.

## Quick start

```rust
use jsonpatch::{apply, Operation, Patch};
use serde_json::json;

let doc = json!({"name": "Ada", "roles": ["admin"]});

let patch = Patch::new()
    .add("/city", json!("London"))
    .add("/roles/-", json!("author"))
    .replace("/name", json!("Grace"))
    .test("/roles/0", json!("admin"))
    .remove("/city");

let result = patch.apply(&doc).unwrap();
assert_eq!(result, json!({"name": "Grace", "roles": ["admin", "author"]}));
assert_eq!(doc, json!({"name": "Ada", "roles": ["admin"]}));

// Parse raw JSON Patch values and apply in one call.
let raw = json!([
    {"op": "copy", "from": "/name", "path": "/alias"},
    {"op": "move", "from": "/alias", "path": "/display"}
]);
assert_eq!(apply(&doc, &raw).unwrap(), json!({
    "name": "Ada",
    "roles": ["admin"],
    "display": "Ada"
}));
```

## API

| Item | Behaviour |
|---|---|
| `Patch::new()` | Empty patch. |
| `Patch::parse(&Value)` | Parse a JSON array of operation objects into typed operations. |
| `Patch::to_value()` | Serialize operations back into a JSON array in order. |
| `Patch::apply(&doc)` | Apply all operations on a clone; return the new document or an error. |
| `Patch::add(path, value)` etc. | Builder methods `add`, `remove`, `replace`, `move_to(from, path)`, `copy_from(from, path)` and `test(path, value)`. |
| `Patch::len()`, `Patch::is_empty()` | Operation count and emptiness check. |
| `apply(&doc, &Value)` | Parse and apply a raw patch in one call. |
| `Operation` | Typed `Add`, `Remove`, `Replace`, `Move`, `Copy`, `Test` variants. |
| `PatchError` | `NotArray`, `InvalidOperation { index, message }`, `Pointer { index, path, message }`, `NotFound { index, path }`, `TestFailed { index, path }`, `CannotRemoveRoot { index }`, `CannotMoveIntoChild { index, from, path }`. |

## Behaviour notes

- **Operations.**
  - `add` inserts or replaces an object member, inserts into an array at an index from `0` through the array length, or appends with `-`. An absent target object is not created.
  - `remove` deletes an existing object member or array element; later array elements shift left. Removing the root is rejected.
  - `replace` requires the target to exist and replaces object members or existing array elements; the root can be replaced.
  - `move` removes the value at `from` and adds it at `path`, with `path` resolved after the removal. Array indices therefore follow the post-removal array: moving `/list/0` to `/list/2` in `["a", "b", "c"]` gives `["b", "c", "a"]`. Moving a path onto itself is a no-op after checking that the source exists. Moving a value into one of its own descendants is rejected.
  - `copy` clones the value at `from` and adds it at `path`. The clone is independent of the source.
  - `test` compares the resolved value with `value` using `serde_json::Value` equality and fails with `TestFailed` on a mismatch. Object member order does not matter.
- **Pointers.** Paths use RFC 6901 pointer syntax implemented inside this crate. Tokens escape `~` as `~0` and `/` as `~1`. A non-empty pointer must start with `/`. Object tokens are exact; array tokens are decimal without leading zeros except `0`, and `-` is accepted only as the final `add` token.
- **Pointer parsing cost.** The token vector reserves capacity from the slash count. Tokens without `~` borrow slices of the path; only escaped tokens allocate an unescaped `String`.
- **Order and atomicity.** Operations run strictly in array order on a clone of the input document. If any operation fails, `apply` returns the error and drops the partial clone, so the caller's document is never changed. Array indices in later operations see the changes made by earlier operations.
- **Errors include context.** Parse and apply errors carry the zero-based operation index. Pointer and not-found errors include the pointer text; `TestFailed` includes the operation index and path; move errors identify both paths.
- **Parsing.** The top-level patch must be a JSON array. Each item must be an object with a string `op` and a string `path`. `add`, `replace` and `test` require a `value` member (any JSON value, including `null`); `move` and `copy` require a string `from`. Unknown operations, missing fields and wrong field types are `InvalidOperation`. Extra members in an operation object are ignored. `to_value` emits only the standard members for each operation.

## Divergences and limits

- RFC 6902 operations only. There is no JSON Merge Patch, JSON Patch diff generation, formatting, reordering, validity checking or JSONPath support.
- `test` uses `serde_json::Value` equality without numeric coercion or float tolerance. JSON numbers with different internal representations may compare as unequal.
- Pointer parsing lives inside this crate, so `jsonpatch` does not depend on a sibling `jsonpointer` crate. Its pointer rules match RFC 6901, but there is no public pointer resolve/set API here.
- `Patch::apply` always clones the document and returns a new value. There is no in-place mutable application or streaming application.
- Error variants carry index/path/message rather than a full conflict object or list of all failures; application stops at the first failing operation.
- Object member ordering after updates follows `serde_json` map ordering, not the source text ordering.

## Tests

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo test -p jsonpatch --all-features --locked --offline
```

The suite covers every operation, root add/replace/test/remove, array index and append rules (including post-removal indices for `move` inside arrays), nested paths, pointer escaping and invalid pointers, ignored extra operation members, `null` values, test success and failure, move and copy errors, failure atomicity, all parse errors and typed patch round trips.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/jsonpatch
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jsonpatch
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jsonpatch-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
