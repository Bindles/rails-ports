# paper-trail

Version snapshots, diffs and restore for JSON records.

**Ports:** the Ruby [`paper_trail`](https://github.com/paper-trail-gem/paper_trail)
gem: record create, update and destroy versions, see what changed, and restore
an earlier snapshot.

Part of rails-ports (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
paper-trail = { path = "crates/paper-trail" }
serde_json = "1"
```

## Quick start

```rust
use paper_trail::{Event, MemoryStore, Tracker};
use serde_json::json;

let mut trail = Tracker::new(MemoryStore::new(), "Post");

let created = trail
    .create("1", json!({"title": "Draft", "published": false}))
    .expect("create version");
let updated = trail
    .update(
        "1",
        &json!({"title": "Draft", "published": false}),
        json!({"title": "Live", "published": true}),
    )
    .expect("update version");

assert_eq!(created.id, 1);
assert_eq!(updated.event, Event::Update);
assert_eq!(updated.changes.len(), 2);
assert_eq!(
    trail.restore(created.id).expect("restore exists"),
    json!({"title": "Draft", "published": false})
);
assert_eq!(trail.versions("1").expect("history exists").len(), 2);
```

## API

| Item | Purpose |
|---|---|
| `Event` | `Create`, `Update`, `Destroy`; `as_str()` returns the lowercase name |
| `Change` | `before: Option<Value>` and `after: Option<Value>` for one field |
| `Changes` | `BTreeMap<String, Change>` in sorted field order |
| `Version` | Saved version: `id`, `item_type`, `item_id`, `event`, `object`, `changes`, `created_at`; `change(field)` |
| `NewVersion` | A version before the store assigns an id |
| `Store` | Trait: `insert`, `get`, `list`, `delete`; custom stores return `TrailError::Store` on failure |
| `MemoryStore` | In-memory store with increasing ids, `all`, `len`, `is_empty`, `Default` |
| `diff(before, after)` | Top-level JSON diff |
| `Tracker::new(store, item_type)`, `store`, `store_mut`, `into_store` | Construct a tracker and borrow or unwrap its store |
| `Tracker::create`, `update`, `destroy` | Record events with `Utc::now()` |
| `Tracker::create_at`, `update_at`, `destroy_at` | Record events with an explicit UTC timestamp |
| `Tracker::versions(item_id)` | List versions for this tracker's item type, ascending by id |
| `Tracker::version(id)` | Look up one version, or `Ok(None)` when absent |
| `Tracker::restore(id)` | Return the snapshot value, or `TrailError::NotFound(id)` |
| `TrailError` | `NotFound(id)` or `Store(message)` (implements `Error` and `Display`) |

## Behaviour notes

- `diff` compares two JSON objects key by key in sorted order. Added fields
  have `before: None`; removed fields have `after: None`; changed fields keep
  both values; unchanged fields are omitted. Nested objects and arrays are
  compared as whole top-level values. If either side is not an object, equal
  values produce no changes and different values produce one entry under `"$"`.
- `create` snapshots the after value and records every top-level field as added.
  `update` snapshots the after value and records `diff(before, after)`; a no-op
  update still saves a version with empty changes. `destroy` snapshots the
  before value and records every top-level field as removed. Scalar records use
  the `"$"` key.
- `restore(id)` returns the version's `object` snapshot. For create and update
  versions that is the after state; for destroy versions it is the before
  state. A missing id returns `TrailError::NotFound(id)`.
- `versions(item_id)` returns only versions with the tracker's `item_type` and
  that exact `item_id`, ordered by ascending id. `version(id)` looks up one
  version by id. Item ids and item types are stored verbatim, including empty
  ids and surrounding spaces.
- `MemoryStore` assigns ids starting at 1 and keeps increasing after deletes.
  `all()` returns insertion order; `list()` filters and sorts by id; `delete()`
  returns `true` only when a version existed. A custom store can return
  `TrailError::Store`.
- `create`, `update` and `destroy` use `Utc::now()`; `create_at`, `update_at`
  and `destroy_at` take an explicit UTC timestamp. `Version`, `Event` and
  `Change` serialize to JSON.
- Empty item ids and empty item types are accepted without validation. The
  crate has no panics on user input and no `unsafe` code.
- `Tracker::version(id)` returns `Ok(None)` for an unknown id, while
  `Tracker::restore(id)` turns the same absence into `TrailError::NotFound(id)`.
  `versions(item_id)` returns an empty vector for an unknown item.
- Custom `Store` implementations own id assignment and ordering; propagate
  their errors through `TrailError::Store`. `MemoryStore` returns a
  `TrailError::Store` if its `i64` id space would overflow instead of reusing
  an id.

## Error handling

```rust
use paper_trail::{MemoryStore, TrailError, Tracker};

let tracker = Tracker::new(MemoryStore::new(), "Post");
assert_eq!(tracker.version(42).unwrap(), None);
assert_eq!(tracker.restore(42), Err(TrailError::NotFound(42)));
assert_eq!(
    TrailError::Store("disk full".to_string()).to_string(),
    "store error: disk full"
);
```

## Divergences and limits

- Records are JSON values only. There are no model macros, ORM callbacks or
  dirty-tracking hooks; call the tracker when you write the record.
- Diffs are top-level only. A nested object change is stored as one old/new
  value, not as `meta.title`-style nested paths.
- No `whodunnit`, request metadata, custom version columns, callbacks or
  automatic restore writes. `restore` returns the snapshot value; the caller
  applies it to the record.
- `MemoryStore` is a simple in-process vector and is not a database. Implement
  `Store` for persistent storage and transactions.
- Timestamps are UTC only; there is no local-time or timezone conversion.

## Tests

```sh
cargo test -p paper-trail --all-features --locked --offline
```

The suite covers sorted top-level diffs (added, removed, changed, nested and
non-object values), create/update/destroy snapshots and timestamps, no-op
updates, restore and missing ids, item-type isolation, store ordering and
deletion, custom store error propagation, serde round-trips, helper accessors
and `MemoryStore` id-overflow protection.

## License

MIT.

[port-repo]: https://github.com/Bindles/paper-trail
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/paper-trail
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/paper-trail-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
