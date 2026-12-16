# noticed

Notification pipeline for Rust, shaped like the `noticed` gem: recipients, kinds, params, in-app and email channels, read state and grouping.

**Ports:** the `noticed` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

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

- `Notifier::new()` and `Notifier::default()` create an empty in-memory notifier.
- `Notifier::notify(recipient, kind, params, channels) -> Result<u64, NoticeError>` validates the input, stores one notification and records each channel delivery. The returned id starts at 1 and rises by one for each successful call.
- `Channel::InApp` records an in-app delivery marker. `Channel::Email(address)` records a delivery marker and appends one email to the outbox.
- `Notification { id, recipient, kind, params, read_at, grouping }` is the stored record. `grouping` mirrors the value of the `grouping` param, when present.
- `notifications(recipient) -> Vec<&Notification>` returns all notifications for one exact recipient in creation order.
- `unread_count(recipient) -> usize` counts notifications for that recipient with `read_at == None`.
- `mark_read(id, at) -> bool` sets the first read time. It returns `false` for an unknown id or an already read notification and keeps the original read time.
- `grouped(recipient, grouping) -> Vec<&Notification>` returns notifications whose `grouping` equals the key exactly.
- `deliveries(id) -> Vec<&Channel>` returns the channels recorded for one notification in delivery order.
- `emails() -> &[(String, String)]` returns `(address, body)` email deliveries in send order.
- `NoticeError` variants: `UnknownRecipient`, `EmptyKind`, `NoChannels`, `InvalidEmail(String)`. It implements `Display` and `std::error::Error`.

## Behaviour notes

- Validation runs before any state changes. An empty or whitespace-only recipient returns `UnknownRecipient`; an empty or whitespace-only kind returns `EmptyKind`; an empty channel list returns `NoChannels`.
- Every email address is checked before the notification id is assigned. If any address fails, nothing is stored, the next id does not change and no email is queued.
- The email shape check rejects any whitespace, requires exactly one `@`, requires a non-empty local part and domain, requires at least one dot in the domain, and rejects empty domain labels such as `a@b..c`, leading dots and trailing dots. It accepts ordinary mailbox characters such as letters, digits, `.`, `_`, `-` and `+`.
- Each successful call stores exactly one `Notification`, even when only an email channel is supplied. In-app deliveries are represented by channel entries and read state on that notification; email deliveries also append `(address, body)` to the outbox.
- The generated email body is exactly `"{kind} notification for {recipient}"`.
- Recipient matching for `notifications` and `unread_count` is exact and case-sensitive. `grouped` requires the key to be present; a notification without a `grouping` param is not returned by any `grouped` query.
- `Channel`, `Notification`, `NoticeError` and `Notifier` are cloneable; cloning a notifier gives an independent store.

## Examples

Read state and grouping:

```rust
use noticed::{Channel, Notifier};
use std::collections::HashMap;

let mut notifier = Notifier::new();
let mut params = HashMap::new();
params.insert("grouping".to_string(), "post:1".to_string());

let first = notifier
    .notify("ada", "post.liked", params.clone(), &[Channel::InApp])
    .unwrap();
let second = notifier
    .notify("ada", "post.commented", params, &[Channel::InApp])
    .unwrap();

assert_eq!(notifier.grouped("ada", "post:1").len(), 2);
assert_eq!(notifier.unread_count("ada"), 2);
assert!(notifier.mark_read(first, 100));
assert!(!notifier.mark_read(first, 200));
assert_eq!(notifier.notifications("ada")[0].read_at, Some(100));
assert_eq!(notifier.unread_count("ada"), 1);
assert!(notifier.mark_read(second, 300));
assert_eq!(notifier.unread_count("ada"), 0);
```

Email delivery and validation:

```rust
use noticed::{Channel, NoticeError, Notifier};
use std::collections::HashMap;

let mut notifier = Notifier::new();
assert_eq!(
    notifier.notify(
        "ada",
        "welcome",
        HashMap::new(),
        &[Channel::Email("bad@".to_string())],
    ),
    Err(NoticeError::InvalidEmail("bad@".to_string()))
);
assert!(notifier.emails().is_empty());

let id = notifier
    .notify(
        "ada",
        "welcome",
        HashMap::new(),
        &[Channel::Email("ada+alerts@sub.example.test".to_string())],
    )
    .unwrap();
assert_eq!(id, 1);
assert_eq!(notifier.emails()[0].0, "ada+alerts@sub.example.test");
assert_eq!(notifier.emails()[0].1, "welcome notification for ada");
assert_eq!(notifier.deliveries(id).len(), 1);
```

## Errors and edge cases

- `Display` messages are stable: `recipient is empty`, `notification kind is empty`, `at least one channel is required`, and `invalid email address: <address>`.
- Unknown notification ids make `mark_read` return `false`; `deliveries` for an unknown id returns an empty vector; queries for unknown recipients return empty results.
- Repeated `mark_read` calls return `false` and keep the first read timestamp.
- Duplicate channels are each recorded as separate deliveries. Duplicate email addresses queue separate emails.
- Empty `params` and an empty grouping value are allowed. An empty recipient or kind is not.

## Divergences and limits

- In-memory store and email outbox only. There is no database, background job queue, Action Cable, SMTP transport or per-channel hook system.
- Notifications cannot be deleted, listed across all recipients, or persisted.
- Email validation is a simple shape check, not full RFC 5322 parsing.
- The crate stores and returns parameters as strings only. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p noticed --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/noticed
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/noticed
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/noticed-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
