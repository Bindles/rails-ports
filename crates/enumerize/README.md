# enumerize

Enum attributes for Rust, shaped like the `enumerize` gem: named values, labels, validation, predicates and value filters.

**Ports:** the `enumerize` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
enumerize = { path = "crates/enumerize" }
```

## Quick start

```rust
use enumerize::Enumerize;

let status = Enumerize::new()
    .value("active", "active", Some("Active"))
    .value("archived", "archived", None);
assert!(status.valid_value("active"));
assert_eq!(status.label("active"), Some("Active"));
assert_eq!(status.label("archived"), Some("archived"));
assert!(status.predicate("archived", "archived"));
```

## API

- `Enumerize::new` and `value(name, value, label)` to define entries.
- `values`, `from_name`, `from_value`, `valid_value` and `label` for lookup.
- `predicate(value, candidate)` checks the stored value's enum name.
- `matching(records, value)` returns ids from `(id, value)` pairs in input order.

## Behaviour notes

- Labels fall back to the enum name when `label` is `None`.
- Values are strings; numeric-looking values such as `"2"` are stored exactly as given.
- Lookups and filters compare exact strings, with no trimming or case folding.
- Duplicate names or values are kept in insertion order; `from_name` and `from_value` return the first match.

## Divergences and limits

- No Rails model integration, scopes, I18n backend, forms or dirty tracking.
- No derive macro; build the definition once and share it. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p enumerize --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/enumerize
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/enumerize
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/enumerize-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
