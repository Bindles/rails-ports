# mobility

Translated attributes for Rust, shaped like the `mobility` gem: per-locale values per record and attribute, ordered fallbacks, default locale, deletion and locale lists.

**Ports:** the `mobility` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
mobility = { path = "crates/mobility" }
```

## Quick start

```rust
use mobility::Mobility;

let mut mobility = Mobility::new("en").add_fallback("fr");
mobility.write(1, "en", "title", "Hello").unwrap();
mobility.write(1, "fr", "title", "Bonjour").unwrap();
assert_eq!(mobility.read(1, "fr", "title").as_deref(), Some("Bonjour"));
assert_eq!(mobility.read_with_fallback(1, "de", "title").as_deref(), Some("Bonjour"));
```

## API

- `Mobility::new(default_locale)`, `with_backend(backend, default_locale)`, `add_fallback(locale)`.
- `write(id, locale, attribute, value) -> Result<(), MobilityError>`.
- `read`, `read_with_fallback`, `delete`, `locales(id)`.
- `Backend` trait (`read`, `write`, `delete`, `locales`) with `MemoryBackend`.
- `MobilityError`: `EmptyLocale`, `EmptyAttribute`.

## Behaviour notes

- `write` rejects an empty locale or attribute with an error and stores nothing. Empty values are allowed.
- `read` reads only the requested locale. `read_with_fallback` tries the locale, then configured fallbacks in order, then the default locale.
- Duplicate fallbacks are ignored. `delete` returns whether a translation existed.
- `MemoryBackend::locales(id)` returns sorted, unique locales that have at least one translation for the record.

## Divergences and limits

- No ActiveRecord, table/column/key-value backends, query plugins, caching, dirty tracking or locale-specific database columns.
- In-memory backend only; implement `Backend` for other stores. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p mobility --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/mobility
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/mobility
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/mobility-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
