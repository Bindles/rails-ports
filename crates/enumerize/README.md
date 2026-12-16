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
assert_eq!(status.len(), 2);
```

## API

`EnumValue` describes one entry. All fields are public and the type derives `Debug`, `Clone`, `PartialEq` and `Eq`.

| Field | Type | Meaning |
|---|---|---|
| `name` | `String` | Name used by predicates and name lookups. |
| `value` | `String` | Stored value associated with the name. |
| `label` | `String` | Display label, defaulting to the name when `None` was passed. |

`Enumerize` is the enum definition. It derives `Debug`, `Clone`, `Default`, `PartialEq` and `Eq`.

- `Enumerize::new()` creates an empty definition.
- `len()` returns the number of defined entries and `is_empty()` reports whether there are none.
- `value(name, value, label)` appends one entry and returns the definition for chaining. When `label` is `None`, the name is used. Duplicate names and duplicate stored values are kept.
- `values()` borrows all entries in insertion order.
- `from_name(name)` returns the first entry whose name matches exactly.
- `from_value(value)` returns the first entry whose stored value matches exactly.
- `valid_value(value)` returns true when any entry stores `value`.
- `label(value)` returns the label of the first entry that stores `value`.
- `predicate(value, candidate)` returns true when the first entry storing `value` has the name `candidate`.
- `matching(records, value)` returns the ids of `(id, stored_value)` pairs whose stored value equals `value`, in input order.

## Behaviour notes

- **Names and stored values are separate.** An entry such as `("pending", "2", Some("Pending review"))` has name `pending`, stored value `2` and label `Pending review`. `from_name("pending")` finds it; `from_value("2")` finds it; `valid_value("2")` is true and `valid_value("pending")` is false.
- Labels fall back to the enum name only when the label argument is `None`. Passing `Some("")` keeps an empty label.
- Values and names are stored as exact strings. Numeric-looking strings such as `"2"` are not converted to numbers.
- Every lookup compares exact strings with no trimming or case folding. `"Active"`, `"active"` and `"active "` are different values.
- Duplicate names are allowed. `from_name` returns the first entry; all duplicates stay visible through `values()`.
- Duplicate stored values are allowed. `from_value`, `label` and `predicate` use the first matching entry.
- `predicate` checks the stored value against an entry, then compares that entry's name with `candidate`. Passing a name as the first argument does not work unless a stored value has the same text.
- `matching` is a literal filter over the supplied `(id, value)` pairs. It does not require the value to be defined in the enum and does not transform the input. Duplicate ids are kept if duplicate matching records are supplied.
- Empty names, empty values and empty labels are valid strings and compare exactly.
- Unicode text is preserved as-is.
- A clone is independent and equality compares the full ordered entry list.

## Detailed examples

Look up names, values and labels without confusing them:

```rust
use enumerize::Enumerize;

let status = Enumerize::new()
    .value("active", "1", Some("Active"))
    .value("pending", "2", Some("Pending review"));

assert_eq!(status.from_name("pending").unwrap().value, "2");
assert_eq!(status.from_value("2").unwrap().name, "pending");
assert_eq!(status.label("2"), Some("Pending review"));
assert!(status.predicate("2", "pending"));
assert!(!status.predicate("pending", "pending"));
assert_eq!(status.from_name("missing"), None);
assert_eq!(status.label("missing"), None);
```

Filter a list of records and keep input order:

```rust
use enumerize::Enumerize;

let status = Enumerize::new()
    .value("active", "active", Some("Active"))
    .value("archived", "archived", None);
let records = [("1", "active"), ("2", "archived"), ("3", "active")];
assert_eq!(status.matching(&records, "active"), vec!["1", "3"]);
assert!(status.matching(&records, "ACTIVE").is_empty());
```

## Errors and edge cases

The crate has no error type and no fallible operations. Every lookup returns `Option` or `bool`, and `matching` always returns a vector. An empty definition returns `None`, `false`, an empty slice and an empty match list. Duplicate entries never panic; the first matching entry wins for single-value lookups. `matching` with an empty record slice returns an empty vector.

## Divergences and limits

- This crate holds the enum definition, labels and lookup helpers. It has no Rails model integration, scopes, I18n backend, forms, validations or dirty tracking.
- There is no derive macro. Build one `Enumerize` definition and share or clone it.
- Storage, serialization and conversion to application-specific enums stay in caller code.
- `matching` is a simple equality filter, not an ActiveRecord scope.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p enumerize --all-features
```

The suite has 14 integration tests and one runnable doctest. Tests cover empty definitions, duplicate names and values, label fallback, name/value separation, exact comparisons, literal matching, order preservation, Unicode, empty strings and clone equality.

## License

MIT.

[port-repo]: https://github.com/Bindles/enumerize
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/enumerize
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/enumerize-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
