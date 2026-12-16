# impressionist

Impression tracking for Rust, shaped like the `impressionist` gem: record views, count total and unique impressions, count per user, check `has_seen` and reset one record.

**Ports:** the `impressionist` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
impressionist = { path = "crates/impressionist" }
```

## Quick start

```rust
use impressionist::Tracker;

let mut tracker = Tracker::new();
tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 100);
tracker.record("post:1", Some("ada"), Some("127.0.0.1"), None, 200);
tracker.record("post:1", Some("grace"), Some("10.0.0.1"), None, 300);
assert_eq!(tracker.count("post:1"), 3);
assert_eq!(tracker.unique_count("post:1"), 2);
```

## API

- `Tracker::new`, `record(impressionable, user, ip, request_hash, at)`.
- `count`, `unique_count`, `count_by_user`, `has_seen`, `impressions` and `reset`.
- `Impression { impressionable, user, ip, request_hash, created_at }`.

## Behaviour notes

- Unique identity is the user when present, else the IP, else the request hash. A view with no identity counts as its own unique view.
- `has_seen` checks the user when given, otherwise the IP; with neither it returns `false`.
- `reset` removes all impressions for one record and returns how many were removed. Other records stay.
- Every count and query is scoped to the exact `impressionable` string.

## Divergences and limits

- In-memory only; no ActiveRecord, controllers, bots filtering, IP geolocation, cache counters or time windows.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p impressionist --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/impressionist
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/impressionist
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/impressionist-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
