# jsonpointer

RFC 6901 JSON Pointer parsing, lookup and editing for Rust, shaped like Python's [`jsonpointer`](https://github.com/stefankoegl/python-json-pointer) package. Resolve pointers against `serde_json::Value`, check existence, return edited documents with `set`, and remove values with `remove`.

**Ports:** `jsonpointer` (PyPI: `jsonpointer`).

Part of `python-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
jsonpointer = { path = "../python-ports/crates/jsonpointer" }
```

Default dependencies: `serde_json`.

## Quick start

```rust
use jsonpointer::{build, escape, exists, parse, remove, resolve, set, unescape};
use serde_json::json;

let doc = json!({
    "users": [{"name": "Ada"}, {"name": "Grace"}],
    "a/b": {"m~n": 1}
});

assert_eq!(resolve(&doc, "/users/0/name").unwrap(), &json!("Ada"));
assert_eq!(resolve(&doc, "/a~1b/m~0n").unwrap(), &json!(1));
assert!(exists(&doc, "/users/1"));
assert!(!exists(&doc, "/users/2"));

let updated = set(&doc, "/users/1/name", json!("Hopper")).unwrap();
assert_eq!(resolve(&updated, "/users/1/name").unwrap(), &json!("Hopper"));

let (shrunk, removed) = remove(&doc, "/users/0").unwrap();
assert_eq!(removed, json!({"name": "Ada"}));
assert_eq!(shrunk["users"].as_array().unwrap().len(), 1);

assert_eq!(escape("a/b~c"), "a~1b~0c");
assert_eq!(unescape("a~1b~0c").unwrap(), "a/b~c");
assert_eq!(build(&["a/b", "m~n"]), "/a~1b/m~0n");
assert_eq!(parse("/a~1b/m~0n").unwrap(), vec!["a/b".to_string(), "m~n".to_string()]);
```

## API

| Item | Behaviour |
|---|---|
| `parse(pointer)` | Parse into unescaped tokens. Empty pointer gives `[]`; non-empty must start with `/`. |
| `escape(token)` | Escape `~` as `~0` and `/` as `~1`. |
| `unescape(token)` | Decode `~0` and `~1`; other `~` escapes return `InvalidEscape`. |
| `build(tokens)` | Join unescaped tokens into a pointer with `/` separators. |
| `resolve(doc, pointer)` | Return `Result<&Value, PointerError>` for the target value. Empty pointer returns the document. |
| `exists(doc, pointer)` | `true` when `resolve` succeeds, `false` for invalid or missing pointers. |
| `set(doc, pointer, value)` | Return a cloned document with the root, object member or existing array element set; `-` appends. |
| `remove(doc, pointer)` | Return `(new_document, removed_value)`; removing the root is `CannotRemoveRoot`. |
| `PointerError` | Typed errors: `InvalidPointer`, `InvalidEscape`, `NotFound`, `NotIndex`, `IndexOutOfBounds`, `NotContainer`, `CannotRemoveRoot`. |

## Behaviour notes

- **Pointer syntax.** The empty string points to the whole document. Every other pointer must start with `/`. Tokens are split on `/`, so `"/"` is one empty token (the empty object key), `"//"` is two empty tokens, and `"/a//b"` contains an empty middle token. `~0` and `~1` unescape in a single pass, so `~01` becomes `~1`, not `/`.
- **Object lookup.** Object tokens are exact, case-sensitive strings. Missing keys return `NotFound`. Unicode keys work directly (`"/café/日本"`).
- **Array indices.** Tokens must be ASCII digits with no leading zeros except `0`. `01`, `-`, empty tokens, signs and non-digits return `NotIndex` on lookup. A digit string that overflows `usize` also returns `NotIndex` (for `resolve`, `set` and `remove`), while an index that fits but is at or past the array length returns `IndexOutOfBounds`. The `-` token is accepted only as the final token of `set`, where it appends.
- **Set semantics.** `set` clones the input document. The empty pointer replaces the whole document. Object members are inserted or replaced. Array elements are replaced only at an existing index; `-` appends. Missing intermediate objects, arrays, keys or indices return an error; `set` never creates intermediate containers.
- **Remove semantics.** `remove` clones the document, checks the path, removes an object member or an array element (shifting later elements left) and returns both the new document and the removed value. A missing member, bad index, out-of-bounds index, scalar traversal or root removal returns an error. The original document is unchanged in every case.
- **Traversal errors.** Walking a token through a string, number, boolean or null returns `NotContainer`. A bad escape returns `InvalidEscape` before any lookup. Error display text includes the pointer or token for logs.
- **Lookup and escaping cost.** `resolve` and `exists` walk pointer tokens without building a token list, and tokens without `~` borrow from the pointer. `escape` and `build` escape in one pass with reserved capacity. `set` and `remove` still parse tokens because they edit the document.

## Divergences and limits

- Only RFC 6901 JSON Pointer. URI fragment form (`#/foo`) is not accepted; pass the percent-decoded pointer text instead. Relative JSON Pointers and `~` percent-encoding are not handled.
- `set` replaces existing array elements and appends with `-`; it does not insert at an arbitrary index or create missing intermediate containers. Use a JSON Patch crate when you need those operations.
- `remove` returns a new document plus the removed value instead of mutating in place. There is no mutable-reference `resolve_mut` API.
- Errors carry the full pointer text and a typed variant; they do not carry the offending token or array length as separate fields. There is no JSONPath, JSON Patch or schema integration.
- `serde_json::Value` is the only document type. Map key ordering follows `serde_json` configuration.

## Tests

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo test -p jsonpointer --all-features --locked --offline
```

The suite covers the RFC 6901 example document, Unicode keys, empty and escaped keys, token parsing and escapes, every resolve error, overflowing array indices, set add/replace/append/root and failure cases, remove object/array/root and failure cases, and input immutability.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/jsonpointer
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jsonpointer
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jsonpointer-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
