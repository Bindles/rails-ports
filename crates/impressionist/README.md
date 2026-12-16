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
assert_eq!(tracker.count_by_user("post:1", "ada"), 2);
assert!(tracker.has_seen("post:1", Some("ada"), None));
```

## API

`Impression` is one recorded view. All fields are public and the type derives `Debug`, `Clone`, `PartialEq` and `Eq`.

| Field | Type | Meaning |
|---|---|---|
| `impressionable` | `String` | Viewed record identifier, compared exactly. |
| `user` | `Option<String>` | Optional viewer user identifier. |
| `ip` | `Option<String>` | Optional viewer IP address. |
| `request_hash` | `Option<String>` | Optional fallback identifier when no user or IP exists. |
| `created_at` | `u64` | Opaque timestamp chosen by the caller. |

`Tracker` is an in-memory impression store. It derives `Debug`, `Clone`, `Default`, `PartialEq` and `Eq`.

- `Tracker::new()` creates an empty tracker.
- `record(impressionable, user, ip, request_hash, at)` appends one view. All identity arguments are optional.
- `count(impressionable)` returns the total number of views for one record.
- `unique_count(impressionable)` returns the number of unique viewers for one record.
- `count_by_user(impressionable, user)` returns total views for one record and one exact user identifier.
- `has_seen(impressionable, user, ip)` checks whether a known user or IP has viewed the record.
- `impressions(impressionable)` returns borrowed impressions for one record in insertion order.
- `reset(impressionable)` removes all impressions for one record and returns the number removed.

## Behaviour notes

- Every count and query is scoped to the exact `impressionable` string. `post:1`, `Post:1` and `post:10` are separate records. Empty strings are accepted as ordinary record keys or identities.
- Views are stored in insertion order. `created_at` is not sorted or interpreted; it only travels with the impression.
- **Unique identity precedence is per view:** user when present, otherwise IP, otherwise request hash, otherwise each view counts as its own unique view.
- **Identity kinds use separate namespaces (fixed in the polish pass).** A user named `1.1.1.1` and an anonymous viewer from IP `1.1.1.1` count as two unique views. Likewise user `abc`, IP `abc` and request hash `abc` are three separate identities.
- Repeated views by the same identity increase `count` but not `unique_count`. Anonymous views with no user, IP or hash each add one unique view.
- `count_by_user` counts only views whose user field matches exactly. It does not inspect IP or request hash.
- `has_seen` checks the user when `user` is `Some`, even if an `ip` argument is also passed; the IP is ignored in that case. When `user` is `None` and `ip` is `Some`, only IP addresses are checked. With both arguments `None`, it returns `false`. Comparisons are exact and case-sensitive.
- `reset` removes only impressions for the named record, keeps all other records in their original order, and returns the number removed. Resetting a missing or already-reset record returns `0`.
- A tracker clone is independent; equality compares the ordered impression list.

## Detailed examples

Identity namespaces stay separate even when identifiers share text:

```rust
use impressionist::Tracker;

let mut tracker = Tracker::new();
tracker.record("post:1", Some("1.1.1.1"), None, None, 1);
tracker.record("post:1", None, Some("1.1.1.1"), None, 2);
tracker.record("post:1", None, None, Some("1.1.1.1"), 3);
assert_eq!(tracker.count("post:1"), 3);
assert_eq!(tracker.unique_count("post:1"), 3);
```

Understand the `has_seen` user precedence:

```rust
use impressionist::Tracker;

let mut tracker = Tracker::new();
tracker.record("post:1", Some("ada"), Some("1.1.1.1"), None, 10);
assert!(tracker.has_seen("post:1", Some("ada"), Some("9.9.9.9")));
assert!(!tracker.has_seen("post:1", Some("grace"), Some("1.1.1.1")));
assert!(tracker.has_seen("post:1", None, Some("1.1.1.1")));
assert!(!tracker.has_seen("post:1", None, None));
```

## Errors and edge cases

The crate has no error type and no fallible operations. Missing records return `0`, an empty vector or `false`. Empty identity strings are treated as real values, so `Some("")` matches a stored empty user or IP. Multiple views with the same timestamp are allowed. `reset` on an unknown record is a no-op that returns `0`. There are no panics on empty keys, missing identities or unknown users.

## Divergences and limits

- In-memory store only. There is no ActiveRecord integration, controller concern, bots filtering, IP geolocation, cache counter, time-window query or unique-view TTL.
- Identity deduplication compares identifier strings only. There is no normalization of IP addresses or user identifiers.
- `has_seen` follows the gem-style rule of checking the user first and ignoring IP when a user is supplied.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p impressionist --all-features
```

The suite has 14 integration tests and one runnable doctest. Tests cover total, unique and per-user counts, identity precedence and namespace separation, anonymous views, `has_seen` rules, exact record scoping, reset, impression fields, empty keys and clone equality.

## License

MIT.

[port-repo]: https://github.com/Bindles/impressionist
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/impressionist
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/impressionist-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
