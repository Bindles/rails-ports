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
```

## API

- `Activity::new(key, created_at)` with builder methods `owner`, `recipient`, `trackable`, `parameter` and getter `parameter_value`.
- `Feed::new`, `record`, `all`, `by_owner`, `by_recipient`, `by_trackable`, `by_key` and `for_owner_and_trackable`.
- `record` assigns a 1-based id and returns it.

## Behaviour notes

- Parameters keep insertion order; repeated keys are kept and `parameter_value` returns the first match.
- Feed queries return references in insertion order, not sorted by time.
- A record can have an owner, a recipient, both or neither; filters compare exact strings.
- `created_at` is an opaque `u64` chosen by the caller (for example Unix seconds).

## Divergences and limits

- In-memory feed only; no ActiveRecord, database queries, notifications, pagination or serialization.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p public-activity --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/public-activity
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-activity
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-activity-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
