# noticed

Notification pipeline for Rust, shaped like the `noticed` gem: recipients, kinds, params, in-app and email channels, read state and grouping.

**Ports:** the `noticed` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

**Online:** [Guide](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/noticed) · [How and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/noticed-how-and-why) · [Source](https://github.com/Bindles/rails-ports/tree/main/crates/noticed)

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
noticed = { path = "crates/noticed" }
```

## Quick start

```rust
use noticed::{Channel, Notifier};
use std::collections::HashMap;

let mut notifier = Notifier::new();
let mut params = HashMap::new();
params.insert("post".to_string(), "1".to_string());
let id = notifier
    .notify("ada", "post.liked", params, &[Channel::InApp, Channel::Email("ada@example.test".to_string())])
    .unwrap();
assert_eq!(notifier.unread_count("ada"), 1);
assert_eq!(notifier.emails().len(), 1);
assert!(notifier.mark_read(id, 500));
assert_eq!(notifier.unread_count("ada"), 0);
```

## API

- `Notifier::new`, `notify(recipient, kind, params, channels)` returns the notification id.
- `Channel::InApp` and `Channel::Email(address)`.
- `notifications`, `unread_count`, `mark_read(id, at)`, `grouped(recipient, key)`, `deliveries(id)` and `emails`.
- `Notification { id, recipient, kind, params, read_at, grouping }`.
- `NoticeError`: `UnknownRecipient`, `EmptyKind`, `NoChannels`, `InvalidEmail`.

## Behaviour notes

- Input is validated before anything is stored: empty recipient, empty kind, no channels or an email without `local@domain.tld` returns an error and creates nothing.
- Each channel records one delivery. Email deliveries are appended as `(address, body)` to the outbox.
- A `grouping` param sets the notification grouping key.
- `mark_read` returns `true` only for an unread notification; repeated calls return `false` and keep the first read time.

## Divergences and limits

- In-memory store and email outbox only. No background jobs, database, Action Cable, real SMTP or per-channel hooks.
- Email validation is a simple shape check, not full RFC 5322. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p noticed --all-features
```

## License

MIT.
