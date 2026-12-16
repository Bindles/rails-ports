# email-address

Strict email address parsing and normalization for Rust.

**Ports:** [`email_address`](https://github.com/Shopify/email_address) (the
Shopify gem).

Part of [`rails-ports`](../../README.md) and
[#rustports](https://github.com/Bindles/bindles#rust-ports-rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
email-address = { path = "crates/email-address" }
```

## Quick start

```rust
use email_address::{EmailAddress, Provider};

let email = EmailAddress::parse("Jane.Doe+news@Gmail.com").unwrap();
assert_eq!(email.mailbox(), "Jane.Doe");
assert_eq!(email.tag(), Some("news"));
assert_eq!(email.domain(), "gmail.com");
assert_eq!(email.provider(), Provider::Gmail);
assert_eq!(email.canonical(), "janedoe@gmail.com");
assert_eq!(email.redact(), "J***@gmail.com");
```

## API

| Item | Behaviour |
|---|---|
| `EmailAddress::parse(&str)` / `FromStr` | Trim, validate, split the address. |
| `original()` | Trimmed input with local case preserved and domain lowercased. |
| `local()` | Local part including the tag, original case. |
| `mailbox()` | Local part before the first `+`. |
| `tag()` | `Option<&str>` text after the first `+` (may be `""`). |
| `domain()` | Lowercased domain. |
| `tld()` / `sld()` | Last domain label / label before it. |
| `canonical()` | Lowercase mailbox + domain, tag dropped; Gmail also drops dots. |
| `redact()` | First mailbox character + `***@` + domain. |
| `provider()` | `Provider::{Gmail, Outlook, Yahoo, ICloud, Protonmail, Aol, Hey, Fastmail, Unknown}`. |
| `Display` | `local@domain` (tag kept, domain lowercased). |
| `EmailAddressError` | Typed validation errors: `Empty`, `MissingAt`, `MultipleAt`, `InvalidFormat`, `EmptyLocal`, `LocalTooLong`, `InvalidLocal`, `EmptyDomain`, `NonAsciiDomain`, `DomainTooLong`, `InvalidDomain`, `InvalidTld`, `AddressTooLong`. Implements `Display + Error`. |

## Behaviour notes and divergences

- Validation is strict like the gem: no display names, angle-bracket
  wrappers, comments or inner whitespace (`InvalidFormat`).
- Local part: 1..=64 **bytes** (non-ASCII UTF-8 counts by encoded bytes, so
  `"é".repeat(32)` is the 64-byte limit). ASCII letters, digits, `.` and
  ``!#$%&'*+-/=?^_`{|}~`` are allowed; non-ASCII UTF-8 characters are allowed
  when they are not whitespace or control characters. Dots may not lead, trail
  or repeat. Outer whitespace is trimmed before validation; inner whitespace,
  control characters, `<`, `>`, `(` and `)` return `InvalidFormat`.
- Domain: ASCII only, lowercased, 1..=253 bytes, at least two labels, each
  1..=63 chars `[a-z0-9-]` with no edge hyphen; TLD is 2..=63 ASCII letters.
  Total address is at most 254 bytes.
- An empty tag (`user+@example.com`) is accepted; `tag()` returns
  `Some("")` and canonical drops it. A leading `+` (`+tag@example.com`) is
  rejected because the mailbox is empty.
- Yahoo matching is by domain prefix `yahoo.` (so `yahoo.com` and
  `yahoo.co.uk` are Yahoo, and `yahoo.example.com` also matches that prefix).
  Gmail is matched exactly on `gmail.com` and `googlemail.com`.
- Error variants are typed (not a single generic error); the gem's validation
  errors map to the specific variants listed above (`LocalTooLong`,
  `DomainTooLong`, `AddressTooLong`, `InvalidTld` are additions for clearer
  messages).

Provider table:

| Provider | Domains |
|---|---|
| `Provider::Gmail` | `gmail.com`, `googlemail.com` (canonical removes dots) |
| `Provider::Outlook` | `outlook.com`, `hotmail.com`, `live.com`, `msn.com` |
| `Provider::Yahoo` | any domain starting with `yahoo.` |
| `Provider::ICloud` | `icloud.com`, `me.com`, `mac.com` |
| `Provider::Protonmail` | `protonmail.com`, `proton.me` |
| `Provider::Aol` | `aol.com` |
| `Provider::Hey` | `hey.com` |
| `Provider::Fastmail` | `fastmail.com`, `fastmail.fm` |
| `Provider::Unknown` | every other domain |

Validation example:

```rust
use email_address::{EmailAddress, EmailAddressError};

let email = EmailAddress::parse("  Jane.Doe+news@Gmail.com ").unwrap();
assert_eq!(email.original(), "Jane.Doe+news@gmail.com");
assert_eq!(email.canonical(), "janedoe@gmail.com");
assert_eq!(email.redact(), "J***@gmail.com");
assert_eq!(
    EmailAddress::parse("user@localhost"),
    Err(EmailAddressError::InvalidDomain("domain must have at least two labels".into()))
);
```

## Limits

- Quoted local parts (`"john"@example.com`) are not supported.
- Non-ASCII (internationalized) domains are rejected with `NonAsciiDomain`.
- No display names, comments, RFC 5322 groups or folding whitespace.
- This is the gem's practical strict shape, not a full RFC 5322 parser.

## Tests

```sh
cargo test -p email-address --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/email-address
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/email-address
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/email-address-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
