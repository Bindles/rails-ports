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
| `AcceptLanguage::default()` | Empty header with no languages |
| `AcceptLanguage::languages()` | All parsed `Language { tag, quality }`, sorted by quality desc (stable) |
| `AcceptLanguage::preferred_languages()` | Entries with `quality > 0`, including duplicates |
| `AcceptLanguage::user_preferred_languages()` | Preferred tags, deduplicated case-insensitively, first kept |
| `AcceptLanguage::compatible_language_from(available)` | Best available match (original available spelling) |
| `Language { tag, quality }` | One parsed entry: normalized tag and `f32` quality |

## Behaviour notes

- Entries are comma-separated `tag;q=value`. Tags are trimmed and `_` becomes
  `-`; letter case is kept as sent. Empty header entries are ignored.
- Missing quality defaults to `1.0`. An unparsable or out-of-range quality
  (`NaN`, `inf`, `< 0`, `> 1`, text, empty) becomes `0.0`: the entry stays in
  `languages()` but is never preferred or matched.
- Only the first `q` parameter is read; other parameters are ignored. The `q`
  key and value accept surrounding whitespace, and repeated `q` keys keep the
  first value.
- Invalid tags (empty subtags, leading/trailing `-`, characters outside ASCII
  letters/digits/`-`/`*`) are skipped. `*` is allowed as a tag.
- Equal qualities keep their header order (stable sort). `user_preferred_languages()`
  drops zero-quality entries and removes duplicates case-insensitively, so an
  earlier higher-quality spelling wins.
- Matching: preferred tags are tried in quality order. For each tag, an exact
  case-insensitive match wins; otherwise the longest available tag sharing a
  prefix at a `-` boundary in either direction wins (`en` <-> `en-US`), with
  ties resolved by the order of `available`. Prefixes must align to a `-`
  boundary, so `en` does not match `english`. `*` returns the first available
  entry, but only after higher-quality tags fail. `quality == 0` entries are
  never matched. Available entries are matched after trimming and normalizing
  `_` to `-`, but returned as given with their original spelling.
- When nothing matches, `compatible_language_from` returns `None`; an empty
  `available` slice also returns `None`.

Example with wildcard fallback and malformed entries:

```rust
use accept_language::AcceptLanguage;

let header = AcceptLanguage::parse("fr;q=0.9, en;q=0.8, *;q=0.1, bad!
");
// The higher-quality `en` match wins over the wildcard.
assert_eq!(header.compatible_language_from(&["de", "en"]).as_deref(), Some("en"));
// Only the wildcard matches here, returning the first available entry.
assert_eq!(header.compatible_language_from(&["de", "es"]).as_deref(), Some("de"));
```

## Divergences and limits

- The Ruby gem returns tags in a slightly different normalized form; this crate
  keeps the original case of tags and only normalizes `_` to `-`.
- No BCP 47 canonicalization (region/script casing) and no Unicode tags.
- No built-in HTTP middleware; parse the header at the edge and pass the value
  in. Only parsed entries are exposed; no serializer back to a header string is
  provided.
- Sorting uses stable quality comparison; qualities are stored as `f32`, so
  only values representable as `f32` compare exactly.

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
