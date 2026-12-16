# data-uri

Data URI parsing and building in Rust.

**Ports:** the [`data_uri`](https://github.com/dball/data_uri) Ruby gem.

Part of the rails-ports workspace (0.1.0). No `unsafe`.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
data-uri = { path = "crates/data-uri" }
```

## Quick start

```rust
use data_uri::DataUri;

let uri = DataUri::parse("data:text/plain;charset=utf-8,Hello%20World").unwrap();
assert_eq!(uri.media_type(), "text/plain");
assert_eq!(uri.charset(), Some("utf-8"));
assert_eq!(uri.text().as_deref(), Some("Hello World"));
assert_eq!(uri.to_uri(), "data:text/plain;charset=utf-8,Hello%20World");

let built = DataUri::from_text("text/plain", "hi").unwrap();
assert_eq!(built.to_uri(), "data:text/plain;base64,aGk=");
```

## API

| Item | Purpose |
|---|---|
| `DataUri::parse(input)` | Parse `data:[<type>][;params][;base64],<data>` |
| `DataUri::from_bytes(type, bytes)` | Base64 URI from raw bytes (plain `type/subtype` only) |
| `DataUri::from_text(type, text)` | Base64 URI from UTF-8 text |
| `media_type()`, `charset()`, `parameters()`, `is_base64()` | Header metadata (media type and charset lowercased; charset kept separate; other params in order) |
| `data()`, `len()`, `is_empty()`, `text()` | Decoded bytes, byte length, UTF-8 lossy text |
| `to_uri()`, `Display` | Canonical data URI |

## Errors (`DataUriError`)

Every variant implements `Display + Error` and carries no payload except where noted:

| Variant | Meaning |
|---|---|
| `MissingPrefix` | Input does not start with `data:` (case-insensitive, byte 0) |
| `MissingComma` | Header has no separator comma outside quoted values |
| `InvalidHeader(String)` | Bad media type, parameter name, or `charset` value |
| `InvalidBase64` | Payload is not valid base64, including excess or misplaced padding |
| `InvalidPercentEscape` | Truncated `%` escape or non-hex digits after `%` |

## Behaviour notes

- The scheme is matched case-insensitively (`data:` / `DATA:`); input must
  start with it at byte 0.
- The header before the separator comma is split on `;`, ignoring semicolons
  and commas inside double-quoted parameter values. An empty media type
  defaults to `text/plain`. A media type must be `type/subtype` with token
  characters; otherwise `InvalidHeader`.
- Segments after the media type may be `base64` (case-insensitive) or
  `key=value`. Keys are trimmed and lowercased. Quoted values are unquoted and
  backslash escapes inside quotes are resolved. `charset` is stored separately
  (last wins, lowercased); other parameters are kept in order, including
  duplicates.
- Base64 payloads drop ASCII whitespace and accept missing or partial padding;
  excess, misplaced or otherwise malformed padding is `InvalidBase64` (for
  example `====` and `SGVsbG8==` are rejected, while `SGVsbG8` and `SGVsbA=`
  both decode). Non-base64 payloads are percent-decoded; other bytes are copied
  unchanged and malformed `%` escapes are `InvalidPercentEscape`.
- `text()` always returns `Some(String)`: it decodes the bytes with UTF-8 lossy
  replacement, never fails, and is not a check that the payload is text.
- `to_uri()` writes `data:<type>[;charset=..][;params][;base64],<payload>`.
  Base64 uses standard padded base64. Other payloads percent-encode every byte
  except ASCII alphanumerics and `-_.~`.   Parameter values (including `charset`) that are empty, contain `;`, `,`,
  `"`, or have leading/trailing whitespace are quoted (with `"` and `\`
  escaped) so the output parses back to an equal `DataUri`.
- `charset()` reports only an explicitly present charset (no implicit
  `us-ascii` default).

## Divergences and limits

- `from_text` builds a base64 URI rather than a percent-encoded one.
- There is no input size limit; cap untrusted input before parsing.
- Non-ASCII bytes in non-base64 payloads are preserved as sent (typically
  UTF-8); no charset transcoding is done. `charset` is retained as metadata
  and never changes how bytes are decoded.
- Quoted header values are only unquoted during parsing; an unclosed quote in
  the header means no separator comma is found (`MissingComma`).
- Canonical output always puts `charset` before other parameters, emits
  duplicate non-charset parameters in order, and uses padded standard base64
  just as `from_bytes`/`from_text` do.

## Tests

```sh
cargo test -p data-uri --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/data-uri
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/data-uri
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/data-uri-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
