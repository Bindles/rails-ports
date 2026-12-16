# mobility

Translated attributes for Rust, shaped like the `mobility` gem: per-locale values per record and attribute, ordered fallbacks, a default locale, deletion and sorted locale lists, with pluggable storage through the `Backend` trait.

**Ports:** the `mobility` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
mobility = { path = "crates/mobility" }
```

The crate has zero runtime dependencies and supports Rust 1.85 or newer.

## Quick start

```rust
use mobility::Mobility;

let mut mobility = Mobility::new("en").add_fallback("fr");
mobility.write(1, "en", "title", "Hello").unwrap();
mobility.write(1, "fr", "title", "Bonjour").unwrap();
assert_eq!(mobility.read(1, "fr", "title").as_deref(), Some("Bonjour"));
assert_eq!(
    mobility.read_with_fallback(1, "de", "title").as_deref(),
    Some("Bonjour")
);
```

## API

| Item | Purpose |
|---|---|
| `Backend` trait | Storage contract with `read`, `write`, `delete` and `locales` methods. |
| `MemoryBackend` | Default in-memory backend; implements `Backend`, `Default`, `Clone`, `PartialEq` and `Eq`. |
| `Mobility::new(default_locale)` | Create an empty `Mobility<MemoryBackend>` with the given default locale. |
| `Mobility::with_backend(backend, default_locale)` | Wrap any `Backend` implementation. `Mobility` without a type argument means `Mobility<MemoryBackend>`. |
| `Mobility::add_fallback(locale)` | Append a fallback locale; duplicate locales are ignored. Returns the builder. |
| `Mobility::write(id, locale, attribute, value)` | Store a translation; rejects an empty locale or attribute with `MobilityError`. |
| `Mobility::read(id, locale, attribute)` | Read exactly one locale with no fallback. |
| `Mobility::read_with_fallback(id, locale, attribute)` | Try the locale, then fallbacks in order, then the default locale. |
| `Mobility::delete(id, locale, attribute)` | Remove one translation and return whether it existed. |
| `Mobility::locales(id)` | Return sorted locales that have at least one translation for the record. |
| `Mobility { default_locale, fallbacks }` | Public fields for the default locale and fallback order. |
| `MobilityError` | `EmptyLocale` or `EmptyAttribute`; implements `Display` and `Error`. |

The `Backend` methods are `read(&self, id, locale, attribute) -> Option<String>`, `write(&mut self, id, locale, attribute, value)`, `delete(&mut self, id, locale, attribute) -> bool` and `locales(&self, id) -> Vec<String>`.

## Behaviour notes

- `write` rejects an empty locale with `EmptyLocale` and an empty attribute with `EmptyAttribute`. If both are empty, `EmptyLocale` wins. Invalid writes change nothing.
- Empty translation values are valid and distinct from missing translations. `read` returns `Some("")` for a stored empty string, and fallbacks do not replace it.
- Keys are exact strings. There is no trimming or case folding: `"en"`, `"EN"` and `"en "` are separate locales, and `"title"` and `"Title"` are separate attributes.
- Duplicate fallback locales are ignored while keeping the first position. Fallbacks are tried in configuration order.
- `read_with_fallback` checks the requested locale first, then each configured fallback, then `default_locale`. This also applies when the requested locale is the default locale and its value is missing, so a configured fallback can answer before returning `None`.
- `read` and `delete` return `None` and `false` when the translation is missing. `delete` removes empty parent maps in `MemoryBackend`, so locale lists reflect only live translations.
- `locales(id)` returns sorted unique locales with at least one attribute stored. Different records are fully isolated.
- `MemoryBackend` stores translations per record and locale with nested maps. Lookups borrow `&str` keys without allocating new strings.

## Errors and edge cases

- `MobilityError::EmptyLocale` displays as `locale is empty`; `MobilityError::EmptyAttribute` displays as `attribute is empty`.
- `write` returns `Result<(), MobilityError>`. `read`, `read_with_fallback`, `delete` and `locales` do not fail on missing records or unknown keys.
- Overwriting an existing translation replaces only that attribute and keeps other attributes and locales for the record.
- `with_backend` starts with an empty fallback list even when the backend already contains translations.
- A custom backend can return any locale order from `locales`; the `Mobility` wrapper passes that result through unchanged. `MemoryBackend` returns sorted unique locales.

## Detailed examples

Fallback chain with a default locale:

```rust
use mobility::Mobility;

let mut store = Mobility::new("en").add_fallback("fr").add_fallback("es");
store.write(7, "en", "title", "Hello").unwrap();
store.write(7, "es", "title", "Hola").unwrap();
assert_eq!(store.read_with_fallback(7, "de", "title").as_deref(), Some("Hola"));
store.delete(7, "es", "title");
assert_eq!(store.read_with_fallback(7, "de", "title").as_deref(), Some("Hello"));
assert_eq!(store.locales(7), vec!["en".to_string()]);
```

Use a custom backend:

```rust
use mobility::{Backend, MemoryBackend, Mobility};

#[derive(Default)]
struct Custom(MemoryBackend);

impl Backend for Custom {
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        self.0.read(id, locale, attribute)
    }
    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str) {
        self.0.write(id, locale, attribute, value);
    }
    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        self.0.delete(id, locale, attribute)
    }
    fn locales(&self, id: u64) -> Vec<String> {
        self.0.locales(id)
    }
}

let mut mobility = Mobility::with_backend(Custom::default(), "en").add_fallback("fr");
mobility.write(1, "fr", "title", "Bonjour").unwrap();
assert_eq!(mobility.read_with_fallback(1, "de", "title").as_deref(), Some("Bonjour"));
```

## Divergences and limits

- No ActiveRecord integration, table/column/key-value adapters, query plugins, caching, dirty tracking or locale-specific database columns.
- `MemoryBackend` is the only backend included. Implement `Backend` for another store and pass it to `Mobility::with_backend`.
- Locale validation checks only for an empty string. It does not validate BCP 47 tags or normalize regional forms.
- Fallback configuration is a simple ordered list with no per-attribute rules, symbols or I18n backend integration.
- No async trait is provided. Backend implementations are synchronous.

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
