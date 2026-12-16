# public-activity

Activity feed records for Rust, shaped like the `public_activity` gem: an activity key, owner, recipient, trackable, parameters and timestamp, with feed queries.

**Ports:** the `public_activity` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
public-activity = { path = "crates/public-activity" }
```

## Quick start

```rust
use public_activity::{Activity, Feed};

let mut feed = Feed::new();
feed.record(
    Activity::new("post.created", 1_000)
        .owner("ada")
        .trackable("post:1")
        .parameter("title", "Hello"),
);
assert_eq!(feed.by_owner("ada").len(), 1);
assert_eq!(feed.by_trackable("post:1")[0].parameter_value("title"), Some("Hello"));
assert_eq!(feed.len(), 1);
assert!(!feed.is_empty());
```

## API

`Activity` is one activity record. All fields are public:

| Field | Type | Meaning |
|---|---|---|
| `id` | `Option<u64>` | Feed-assigned identifier, set by `Feed::record`. |
| `key` | `String` | Activity key such as `post.created`. |
| `owner` | `Option<String>` | Optional owner identifier. |
| `recipient` | `Option<String>` | Optional recipient identifier. |
| `trackable` | `Option<String>` | Optional trackable identifier. |
| `parameters` | `Vec<(String, String)>` | Ordered parameter pairs. |
| `created_at` | `u64` | Opaque timestamp chosen by the caller. |

`Activity` derives `Debug`, `Clone`, `PartialEq` and `Eq`.

- `Activity::new(key, created_at)` creates an activity with no links or parameters and `id = None`.
- `owner(owner)`, `recipient(recipient)` and `trackable(trackable)` set the matching optional field. Calling one again replaces that field.
- `parameter(key, value)` appends a pair. Repeated keys are kept in order.
- `parameter_value(key)` returns the first value for a key, or `None`.

`Feed` is an ordered in-memory feed. It derives `Debug`, `Clone`, `Default`, `PartialEq` and `Eq`.

- `Feed::new()` creates an empty feed.
- `len()` returns the number of recorded activities and `is_empty()` reports whether the feed has none.
- `record(activity)` assigns a 1-based id, stores the activity and returns the id. Any id already set on the activity is replaced.
- `all()` borrows every recorded activity in insertion order.
- `by_owner(owner)`, `by_recipient(recipient)`, `by_trackable(trackable)` and `by_key(key)` return borrowed matches in insertion order.
- `for_owner_and_trackable(owner, trackable)` returns activities that match both fields.

## Behaviour notes

- Ids start at 1 and increase by 1 for each `record` call. Recording a new activity never reuses an id.
- Setting an optional field on an `Activity` replaces its previous value. An activity can have an owner, a recipient, both, or neither.
- Parameters keep insertion order. `parameter_value` returns the first match when a key is repeated; use `activity.parameters` to inspect every pair.
- Feed queries return references in insertion order. They do not sort by `created_at` or by id.
- Every query compares exact strings with no trimming or case folding. Querying for `"ada"` does not match `"Ada"` or `"ada "`.
- An activity whose owner, recipient or trackable is `None` never matches a query for that field, including a query for `""`.
- `created_at` is not interpreted by the crate. Callers can store Unix seconds, milliseconds or any other clock value.
- `Feed` equality compares both the stored activities and the internal id counter. A clone is independent: recording into one copy does not change the other.

## Detailed examples

Keep a per-user activity history and combine both filter fields:

```rust
use public_activity::{Activity, Feed};

let mut feed = Feed::new();
let id = feed.record(
    Activity::new("comment.created", 1_700_000_000)
        .owner("ada")
        .recipient("grace")
        .trackable("comment:42")
        .parameter("post", "7")
        .parameter("body", "Nice post"),
);
assert_eq!(id, 1);
assert_eq!(feed.by_owner("ada").len(), 1);
assert_eq!(feed.by_recipient("grace")[0].key, "comment.created");
assert_eq!(feed.for_owner_and_trackable("ada", "comment:42").len(), 1);
assert_eq!(feed.all()[0].parameter_value("post"), Some("7"));
```

Track a system event that has no owner or trackable:

```rust
use public_activity::{Activity, Feed};

let mut feed = Feed::new();
feed.record(Activity::new("system.boot", 10));
assert_eq!(feed.by_key("system.boot").len(), 1);
assert!(feed.by_owner("ada").is_empty());
assert!(feed.for_owner_and_trackable("", "").is_empty());
```

## Errors and edge cases

The crate has no error type and no fallible operations. Lookups return `Option` and feed queries return empty vectors when nothing matches. Empty keys, empty owner strings and empty parameter keys are accepted as ordinary strings; querying for them matches only records that stored the same exact string. Repeated parameters and duplicate activity keys are allowed. Missing optional fields are represented as `None`, never as an empty string.

## Divergences and limits

- In-memory feed only. There is no ActiveRecord integration, database querying, pagination, notification delivery or serialization.
- Queries scan the feed linearly and return new vectors of references.
- Timestamps are caller-supplied values; there is no clock, time-zone handling or ordering by time.
- This is a focused record store, not a full port of every `public_activity` helper, controller or view concern.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p public-activity --all-features
```

The suite has 13 integration tests and one runnable doctest. The tests cover empty feeds, id assignment, builders, duplicate parameters, insertion-order queries, exact matching, absent fields, clones and equality.

## License

MIT.

[port-repo]: https://github.com/Bindles/public-activity
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-activity
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-activity-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
