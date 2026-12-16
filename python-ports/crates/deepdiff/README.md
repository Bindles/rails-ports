# deepdiff

Structured diffs and patches for JSON values, shaped like Python's `deepdiff`:
deterministic paths, typed change kinds and in-order patching.

**Ports:** deepdiff (PyPI: `deepdiff`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
deepdiff = { path = "../python-ports/crates/deepdiff" }
```

Dependencies: `serde_json` and `thiserror`.

## Quick start

```rust
use deepdiff::{diff, patch};
use serde_json::json;

fn main() {
    let old = json!({"user": {"name": "Ada", "age": 36}, "tags": ["rust", "axum"]});
    let new = json!({"user": {"name": "Ada"}, "tags": ["rust", "axum", "python"]});

    let diffs = diff(&old, &new);
    assert_eq!(diffs[0].path, "root['tags'][2]");
    assert_eq!(diffs[1].path, "root['user']['age']");
    assert_eq!(diffs[0].to_string(), "root['tags'][2]: added \"python\"");
    assert_eq!(diffs[1].to_string(), "root['user']['age']: removed 36");

    let patched = patch(&old, &diffs).unwrap();
    assert_eq!(patched, new);
    // The input value is never changed.
    assert_eq!(old["user"]["age"], json!(36));
}
```

## API

| Item | Description |
|---|---|
| `DiffKind::Added(Value)` | Value present only in the new document. |
| `DiffKind::Removed(Value)` | Value present only in the old document. |
| `DiffKind::Changed { old, new }` | Value in both documents that differs (or changed JSON kind). |
| `Diff { path, kind }` | One change at `path`. Implements `Display`. |
| `diff(&old, &new) -> Vec<Diff>` | Compare two JSON values; equal values give an empty list. |
| `patch(&value, &diffs) -> Result<Value, PatchError>` | Apply diffs in order to a clone of `value`. |
| `PatchError::InvalidPath(String)` | Malformed path, or an attempt to add/remove `root`. |
| `PatchError::PathNotFound(String)` | Missing parent/target key or index, or an added array index past the end. |
| `PatchError::TypeMismatch { path, message }` | A segment met a container of the wrong kind; `path` is the container path. |

## Paths

The root value is `root`. Object members append `['key']`, with `'` escaped
as `\'` and `\` escaped as `\\`. Array elements append `[N]` with a zero-based
index. Examples:

- `root`
- `root['a']['b']`
- `root['items'][2]`
- `root['it\'s']`
- `root['']` (empty key)

`patch` parses this syntax only: `root`, then any number of `['...']` or
`[N]` segments. `N` must be ASCII digits and fit in `usize`. Inside quoted
keys only `\'` and `\\` are valid escapes.

## Behaviour

### `diff`

- **Objects** are compared key by key in byte-wise sorted key order (the union
  of old and new keys). A key only in `new` gives `Added`, a key only in `old`
  gives `Removed`, and a key in both values recurses.
- **Arrays** compare indices `0..min(old.len(), new.len())` pairwise. Extra
  elements in `new` give `Added` diffs in **ascending** index order. Extra
  elements in `old` give `Removed` diffs in **descending** index order (highest
  old index first), so the list applies in order with `patch`, every removal
  path refers to the old array, and `patch(old, diff(old, new))` round-trips.
- **Everything else** (scalars, or two different JSON kinds) produces a single
  `Changed { old, new }` at the current path, or nothing when the values are
  equal. Equality is `serde_json::Value` equality: `1` and `1.0` differ, and
  float comparison is exact.
- Ordering is deterministic: object keys sorted, array changes ascending, tail
  additions ascending, tail removals descending.

### `Display` for `Diff`

Values are printed as compact JSON:

| Kind | Format |
|---|---|
| `Changed { old, new }` | `{path}: {old} => {new}` |
| `Added(new)` | `{path}: added {new}` |
| `Removed(old)` | `{path}: removed {old}` |

Examples: `root['b']: 1 => 2`, `root['c']: added 5`,
`root['d']: removed {"k":[1,true]}`.

### `patch`

- Diffs apply in order to a clone of the input; the input and the diff list
  are not changed.
- `Changed` at `root` replaces the whole value. `Added` or `Removed` at `root`
  returns `InvalidPath("cannot add or remove root")`.
- `Added`: on an object inserts or replaces the key; on an array inserts at
  index `N` (shifting later elements) when `N <= len`, appending when
  `N == len`; `N > len` gives `PathNotFound`.
- `Removed`: on an object removes the key (`PathNotFound` when missing); on an
  array removes the element at index `N` (`PathNotFound` when `N >= len`),
  shifting later elements left.
- `Changed`: the target key or index must already exist (`PathNotFound`
  otherwise).
- The old value stored in `Changed.old`, and the value stored in `Removed`,
  are descriptive only: `patch` does not verify them against the input.
  `Added` on an object replaces an existing key with its stored value.
- Parent traversal through a missing key or index gives `PathNotFound` with
  the full diff path. A segment that meets the wrong container kind gives
  `TypeMismatch` whose `path` is the container path reached so far (for
  example `root['a']`) and whose `message` names the expected and found kinds.

## Divergences and limits

- JSON values only. There are no set/date/custom-object diffs, operators,
  `ignore_order`, `significant_digits`, `exclude_paths` or report objects.
- Paths differ from Python `deepdiff`'s `root['a'][0]`-style `path()` output
  only in escaping: quotes and backslashes in keys are backslash-escaped here.
- No float tolerance and no type coercion; `1` and `1.0` are different.
- `patch` applies diffs sequentially and does not re-index arbitrary
  out-of-order array removals. Use the diff list produced by `diff` (or diffs
  ordered the same way) for array shrink operations.

## Examples

```rust
use deepdiff::{patch, Diff, DiffKind};
use serde_json::json;

let old = json!({"count": 1, "obsolete": true});
let diffs = vec![
    Diff {
        path: "root['count']".to_string(),
        kind: DiffKind::Changed { old: json!(1), new: json!(2) },
    },
    Diff {
        path: "root['obsolete']".to_string(),
        kind: DiffKind::Removed(json!(true)),
    },
];
assert_eq!(patch(&old, &diffs).unwrap(), json!({"count": 2}));

let err = patch(
    &old,
    &[Diff {
        path: "root['missing']".to_string(),
        kind: DiffKind::Removed(json!(null)),
    }],
)
.unwrap_err();
assert_eq!(err.to_string(), "path not found: root['missing']");
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/deepdiff cargo test -p deepdiff --all-features --locked --offline
```

The suite covers equal values, every kind of change, object key ordering and
Display strings, array growth/shrink ordering, number equality, key escaping,
complex diff/patch round trips, root replacement, explicit add/remove/change
patches, stale payload values, every `PatchError` case, malformed paths,
edited diffs and Unicode keys.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/deepdiff
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/deepdiff
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/deepdiff-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
