# accept-language

Accept-Language header parsing and language negotiation in Rust.

**Ports:** the
[`http_accept_language`](https://github.com/scambra/http_accept_language) Ruby
gem.

Part of the rails-ports workspace (0.1.0). Framework-agnostic, zero
dependencies, no `unsafe`.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Inside this workspace, use a path dependency (zero dependencies):

```toml
[dependencies]
accept-language = { path = "crates/accept-language" }
```

## Quick start

```rust
use accept_language::AcceptLanguage;

let header = AcceptLanguage::parse("en-US,en;q=0.9,fr;q=0.8");
assert_eq!(header.user_preferred_languages(), vec!["en-US", "en", "fr"]);
assert_eq!(header.compatible_language_from(&["fr", "en"]).as_deref(), Some("en"));
assert_eq!(header.compatible_language_from(&["de"]), None);
```

With axum, parse `headers.get("accept-language").and_then(|v| v.to_str().ok())`
and pass the string to `AcceptLanguage::parse`.

## API

| Item | Purpose |
|---|---|
| `AcceptLanguage::parse(header)` | Parse a header value; never fails |
| `AcceptLanguage::languages()` | All parsed `Language { tag, quality }`, sorted by quality desc (stable) |
| `AcceptLanguage::preferred_languages()` | Entries with `quality > 0` |
| `AcceptLanguage::user_preferred_languages()` | Preferred tags, deduplicated case-insensitively, first kept |
| `AcceptLanguage::compatible_language_from(available)` | Best available match (original available spelling) |

## Behaviour notes

- Entries are comma-separated `tag;q=value`. Tags are trimmed and `_` becomes
  `-`; letter case is kept as sent.
- Missing quality defaults to `1.0`. An unparsable or out-of-range quality
  (`NaN`, `< 0`, `> 1`, text) becomes `0.0`: the entry stays in `languages()`
  but is never preferred or matched.
- Only the first `q` parameter is read; other parameters are ignored.
- Invalid tags (empty subtags, leading/trailing `-`, characters outside ASCII
  letters/digits/`-`/`*`) are skipped. `*` is allowed.
- Matching: preferred tags are tried in quality order. For each tag, an exact
  case-insensitive match wins; otherwise the longest available tag sharing a
  prefix at a `-` boundary in either direction wins (`en` <-> `en-US`), with
  ties resolved by the order of `available`. `*` returns the first available
  entry. `quality == 0` entries are never matched. Available entries are
  matched after normalizing `_` to `-`, but returned as given.

## Divergences and limits

- The Ruby gem returns tags in a slightly different normalized form; this crate
  keeps the original case of tags and only normalizes `_` to `-`.
- No BCP 47 canonicalization (region/script casing) and no Unicode tags.
- No built-in HTTP middleware; parse the header at the edge and pass the value
  in.

## Tests

```sh
cargo test -p accept-language --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/accept-language
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/accept-language
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/accept-language-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
