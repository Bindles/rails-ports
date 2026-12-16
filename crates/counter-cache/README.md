# counter-cache

Counter caches for Rust, shaped like `counter_culture`: named counter columns, optional conditions on child attributes, increment/decrement, delta apply, rebuilds and underflow errors.

**Ports:** the `counter_culture` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
counter-cache = { path = "crates/counter-cache" }
```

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

- `CounterConfig::new(column)` and `.condition(attribute, value)`.
- `Record::new(id, parent_id)` with `.attr(key, value)` and `attr_value(key)`.
- `CounterCache::new`, `add_config`, `increment`, `decrement`, `count`, `rebuild` and `apply`.
- `CounterError`: `UnknownColumn`, `MissingParent`, `Underflow`.

## Behaviour notes

- Counts are stored per `(column, parent_id)`; a missing key reads as 0. Decrement at 0 returns `Underflow` and keeps 0.
- `apply(record, added)` changes every matching config and returns the changed column names. A record with no parent id returns `MissingParent`; no matching config returns `UnknownColumn`.
- `rebuild(column, records)` counts matching records, replaces old counts for that column and returns how many records matched. It is atomic: a missing parent leaves the previous counts intact.
- A condition compares an exact child attribute value.

## Divergences and limits

- In-memory counters only; no ActiveRecord callbacks, SQL, transactions, polymorphic parents or delta column updates.
- Zero runtime dependencies. MSRV 1.85.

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
