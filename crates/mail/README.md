# mail

RFC 5322 and MIME email parsing in Rust.

**Ports:** the core of the [`mail`](https://github.com/mikel/mail) gem —
headers, RFC 2047 encoded words, addresses, dates, multipart bodies, transfer
encodings, charsets and attachments.

Part of `rails-ports` (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
mail = { path = "crates/mail" }
```

## Quick start

```rust
use mail::Message;

let raw = b"From: Alice <alice@example.com>\r\n\
            To: bob@example.com\r\n\
            Subject: =?UTF-8?Q?Caf=C3=A9?=\r\n\
            \r\n\
            Hi Bob!\r\n";
let message = Message::parse(raw).unwrap();

assert_eq!(message.subject().as_deref(), Some("Café"));
assert_eq!(message.from()[0].address, "alice@example.com");
assert_eq!(message.text_body().as_deref(), Some("Hi Bob!\r\n"));
```

The crate has no file or network I/O: `Message::parse` takes raw bytes.

## API

| Item | Purpose |
|---|---|
| `Message::parse(&[u8])` | Parse one raw message; CRLF and bare LF accepted |
| `Message::headers()` | `&Headers` with case-insensitive `get`/`all`, `iter`, `len`, `is_empty` |
| `Message::subject()` | RFC 2047 decoded `Subject` |
| `Message::from()` / `to()` / `cc()` / `bcc()` / `reply_to()` | Parsed `Address` lists |
| `Message::date()` | `Option<DateTime<Utc>>` parsed from `Date` |
| `Message::message_id()` | Raw `Message-ID` value (angle brackets kept) |
| `Message::text_body()` / `html_body()` | First non-attachment leaf of that type, decoded |
| `Message::attachments()` | Leaves with disposition `attachment` or any filename |
| `Message::parts()` | Flattened leaf `Part`s in document order |
| `Part::decoded_body()` / `text()` | Apply transfer encoding, then charset |
| `parse_addresses(&str)` | Address list parser (`Name <addr>`, quoted names, comments, encoded words, best-effort groups) |
| `decode_encoded_words(&str)` | RFC 2047 B/Q decoder (UTF-8, US-ASCII, ISO-8859-1, Windows-1252) |
| `MailError` | `MalformedHeader`, `MalformedMessage`, `MissingBoundary`, `InvalidMultipart`, `InvalidBase64` |

## Behaviour notes

- **Headers**: the header block ends at the first blank line. Folded lines
  (starting with space or tab) are joined with one space; empty continuation
  lines are ignored. Duplicate headers are kept in order: `get` returns the
  first value and `all` returns every value. A line without `:` (or with
  whitespace in the header name) is `MalformedHeader`.
- **Encoded words**: `B`/`Q` (case-insensitive), adjacent encoded words
  separated only by whitespace are joined without the whitespace, malformed
  encoded words stay literal. Charsets: UTF-8, US-ASCII (decoded as lossy
  UTF-8), ISO-8859-1, Windows-1252; any other charset falls back to lossy UTF-8.
- **Addresses**: comments are stripped, quoted display names are unescaped,
  RFC 2047 display names are decoded, and group syntax (`Team: a@x, b@x;`) is
  handled best-effort by dropping the group label and keeping the members.
- **Dates**: RFC 2822 via `chrono`; trailing parenthesised comments and
  repeated whitespace are tolerated. An unparseable date yields `None` and
  never fails the message.
- **Content-Type**: media type normalized to lowercase; quoted parameter
  values are unescaped; missing or invalid type (empty part, extra `/` or
  control characters) falls back to `text/plain` while still parsing valid
  parameters. `charset` is lowercased; text parts without a charset default to
  `us-ascii`. `filename` comes from `Content-Disposition` and falls back to
  the Content-Type `name` parameter; RFC 2047 filenames are decoded.
- **Multipart**: recursive splitting on the boundary parameter; a missing
  boundary is `MissingBoundary`, a missing closing `--boundary--` is
  `InvalidMultipart`. Preamble, epilogue and the line ending before a boundary
  are discarded. Nested multiparts are flattened depth-first into `parts()`.
- **Transfer encodings**: `base64` (whitespace ignored, padded or unpadded),
  `quoted-printable` (soft breaks removed, `=XX` decoded, malformed `=` kept
  literally); `7bit`, `8bit`, `binary` and absent pass raw bytes through.
- **Attachments**: a leaf is an attachment when its disposition is
  `attachment` or it has a filename. `text_body`/`html_body` skip attachments.

## Divergences and limits

- Parses one message at a time (no mbox splitting).
- Quoted local parts (`"a b"@example.com`) are not parsed specially, and
  addresses are not validated against RFC 5322 grammar.
- Comments are stripped; they are not promoted to display names.
- RFC 2231 parameter continuations (`filename*=UTF-8''...`) are not decoded.
- `message/rfc822` parts are treated as leaf attachments, not parsed
  recursively.
- Header bytes are decoded as lossy UTF-8 before unfolding.
- `Part::text()` on a non-text part without a charset decodes as lossy UTF-8;
  invalid base64 makes `Part::text()` return `None` and `decoded_body()` return
  `Err(MailError::InvalidBase64)`.
- Groups: the group label is dropped and members are parsed as plain mailboxes;
  nested groups are not supported.

## Tests

```sh
cargo test -p mail --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/mail
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/mail
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/mail-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
