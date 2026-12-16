# counter-cache

Counter caches for Rust, shaped like `counter_culture`: named counter columns, optional conditions on child attributes, increment and decrement, delta apply, atomic rebuilds and checked underflow errors.

**Ports:** the `counter_culture` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
counter-cache = { path = "crates/counter-cache" }
```

The crate has zero runtime dependencies and supports Rust 1.85 or newer.

## Quick start

```rust
use counter_cache::{CounterCache, CounterConfig};

let mut cache = CounterCache::new();
cache.add_config(CounterConfig::new("comments_count"));
cache.increment("comments_count", 10).unwrap();
cache.increment("comments_count", 10).unwrap();
assert_eq!(cache.count("comments_count", 10), 2);
cache.decrement("comments_count", 10).unwrap();
assert_eq!(cache.count("comments_count", 10), 1);
```

## API

| Item | Purpose |
|---|---|
| `CounterConfig::new(column)` | Create a config for one counter column without a condition. |
| `CounterConfig::condition(attribute, value)` | Count only children whose first `attribute` value equals `value`. |
| `CounterConfig { column, condition }` | Public fields for the column name and optional `(attribute, value)` condition. |
| `Record::new(id, parent_id)` | Create a child record linked to a parent with no attributes. |
| `Record::attr(key, value)` | Append an attribute used by conditions; the builder returns the record. |
| `Record::attr_value(key)` | Read the first value for `key`, or `None` when absent. |
| `Record { id, parent_id, attrs }` | Public fields for the child id, optional parent id and attribute pairs. |
| `CounterCache::new()` | Create an empty cache with no configs and no counts. |
| `CounterCache::add_config(config)` | Register a config, replacing any earlier config for the same column. |
| `CounterCache::increment(column, parent_id)` | Increment one count and return the new value. |
| `CounterCache::decrement(column, parent_id)` | Decrement one count and return the new value; zero returns `Underflow`. |
| `CounterCache::count(column, parent_id)` | Read a count; a missing key reads as `0`. |
| `CounterCache::apply(record, added)` | Add or remove one child across every matching column, atomically. |
| `CounterCache::rebuild(column, records)` | Recompute one column from an iterator of records, atomically. |
| `CounterError` | `UnknownColumn(String)`, `MissingParent` or `Underflow`; implements `Display` and `Error`. |

## Behaviour notes

- Counts are stored per `(column, parent_id)`. Different parents and different columns never share a counter. A missing key returns `0`.
- Each counter column has one active config. Calling `add_config` again for an existing column replaces its condition in place, so one child can never increment the same column twice.
- `increment` and `decrement` require a configured column. An unknown column returns `UnknownColumn(column)` before any count changes.
- `decrement` on a zero or missing count returns `Underflow` and leaves the count at zero. It never stores a negative value.
- `apply(record, true)` increments every config that matches the record and returns the changed column names in config order. `apply(record, false)` decrements them.
- `apply` validates the whole update first. When removing a child would underflow any matching column, it returns `Underflow` and leaves every counter unchanged.
- `apply` checks the parent id before matching configs. A record with `parent_id: None` returns `MissingParent`. A record that matches no config returns `UnknownColumn("no counter config matches the record")`.
- `rebuild` counts all matching records, then replaces the counts for that column in one step. A missing parent on a matching record returns `MissingParent` and keeps all previous counts for every column. Records that do not match a conditional config are ignored even when they have no parent.
- `rebuild` with an empty or non-matching record set clears old counts for that column and returns `0`.
- Conditions compare the first attribute value for the named key with exact string equality. Repeated attribute keys keep the first value, and there is no trimming or case folding.
- `Record::new` sets `parent_id` to `Some(parent_id)`. Build an orphan directly with `Record { id, parent_id: None, attrs: Vec::new() }`.

## Errors and edge cases

- `CounterError::UnknownColumn("likes")` displays as `no counter config for: likes`.
- `CounterError::MissingParent` displays as `record has no parent id`.
- `CounterError::Underflow` displays as `counter cannot go below zero`.
- Failed `increment`, `decrement`, `apply` and `rebuild` calls leave the cache unchanged.
- Counts fit in `i64`. The API only increments by one per call, so normal use cannot overflow in practice.

## Detailed examples

Conditional counters for an approved-comments column:

```rust
use counter_cache::{CounterCache, CounterConfig, Record};

let mut cache = CounterCache::new();
cache.add_config(CounterConfig::new("comments_count"));
cache.add_config(CounterConfig::new("approved_comments_count").condition("status", "approved"));
let approved = Record::new(1, 5).attr("status", "approved");
let pending = Record::new(2, 5).attr("status", "pending");
assert_eq!(
    cache.apply(&approved, true).unwrap(),
    vec!["comments_count", "approved_comments_count"]
);
assert_eq!(cache.apply(&pending, true).unwrap(), vec!["comments_count"]);
assert_eq!(cache.count("comments_count", 5), 2);
assert_eq!(cache.count("approved_comments_count", 5), 1);
```

Rebuild one column from source-of-truth records:

```rust
use counter_cache::{CounterCache, CounterConfig, Record};

let mut cache = CounterCache::new();
cache.add_config(CounterConfig::new("comments_count"));
let records = [
    Record::new(1, 10),
    Record::new(2, 10),
    Record::new(3, 11),
];
assert_eq!(cache.rebuild("comments_count", records.iter()).unwrap(), 3);
assert_eq!(cache.count("comments_count", 10), 2);
assert_eq!(cache.count("comments_count", 11), 1);
```

## Divergences and limits

- In-memory counters only. There are no ActiveRecord callbacks, SQL statements, transactions, polymorphic parents or delta column updates.
- The cache does not enforce uniqueness of child ids. Calling `apply` twice with the same record and `added = true` counts it twice.
- No async runtime or thread synchronization is provided. Wrap the cache in your own lock for shared access.
- Rebuild is atomic within one call, but concurrent readers need external synchronization.

## Tests

```sh
cargo test -p counter-cache --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/counter-cache
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/counter-cache
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/counter-cache-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
