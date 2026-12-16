# friendly-id

Slug generation, uniqueness and history for Rust.

**Ports:** the pure core of the
[`friendly_id`](https://github.com/norman/friendly_id) gem.

It turns text into a URL-safe slug, limits length at a word boundary, avoids
reserved words, adds `-2`, `-3`, ... on collisions, and keeps an in-memory
slug history so old URLs keep resolving after a rename.

Part of the rails-ports workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
friendly-id = { path = "crates/friendly-id" }
```

## Quick start

```rust
use friendly_id::{SlugHistory, Slugger};

let slugger = Slugger::new()
    .separator("-")
    .max_length(40)
    .reserved(&["new", "admin"]);

assert_eq!(slugger.slugify("Café Münster!"), "cafe-munster");
assert_eq!(slugger.unique("New", &[]), "new-2");
assert_eq!(
    slugger.unique("Hello World", &["hello-world".to_string()]),
    "hello-world-2"
);

let mut history = SlugHistory::new();
assert_eq!(history.create(1, "Hello, World!"), "hello-world");
assert_eq!(history.create(2, "Hello, World!"), "hello-world-2");
assert_eq!(history.change(1, "Hello, Rust!"), Ok("hello-rust".into()));
assert_eq!(history.find("hello-world"), Some(1));
assert_eq!(history.find("hello-rust"), Some(1));
assert_eq!(history.current(1), Some("hello-rust"));
```

## API

| Item | Purpose |
|---|---|
| `Slugger::new()` / `Default` | Separator `"-"`, no length limit, no reserved words. |
| `.separator(&str)` | Word separator; empty falls back to `"-"`. |
| `.max_length(usize)` | Character limit (word boundary preferred, hard cut for one long word; `0` gives `""`). |
| `.reserved(&[&str])` | Reserved words, normalized to slugs; repeats ignored. |
| `.is_reserved(&str)` | Trimmed, case-insensitive reserved check. |
| `.slugify(&str) -> String` | Lowercase ASCII slug via `inflector::parameterize`; length limit applied, reserved/unique not applied. |
| `.unique(&str, &[String]) -> String` | Slug that is not reserved and not in `taken` (trimmed, case-insensitive); `-2`, `-3`, ...; `"record"` fallback; fits `max_length`. |
| `SlugHistory::new()` / `with_slugger(Slugger)` | In-memory registry. |
| `.create(id, text) -> String` | Unique slug against every current and historical slug. Calling it again for an existing id replaces the current slug and keeps earlier slugs resolvable through `find`. |
| `.change(id, text) -> Result<String, FriendlyIdError>` | New unique slug, old slug stays in history; same slug is a no-op; unknown id errors. |
| `.find(slug) -> Option<u64>` | Resolve a current or historical slug. |
| `.current(id) -> Option<&str>` | Latest slug for a record. |
| `.slugger() -> &Slugger` | Configured slugger. |
| `FriendlyIdError::UnknownRecord(u64)` | `change` on an id that was never created. |

## Behaviour notes

- **Slug text.** Uses `inflector::parameterize(text, separator)`: deunicode
  transliteration to ASCII, lowercase, runs of non-alphanumeric characters
  collapsed to the separator, no leading/trailing separators. Note that
  `parameterize` treats `_` and `-` as separators too, so `"foo_bar"` becomes
  `"foo-bar"` with the default separator, and emoji/Chinese characters are
  transliterated to ASCII words (`"💥💥"` -> `"boom-boom"`).
- **Length limit.** Whole words are kept while they fit. If the first word
  alone exceeds the limit it is hard-cut to `max` chars. A mid-word cut is
  never kept when a whole-word prefix exists. Trailing separators are trimmed.
  Limits count Unicode characters, and a multi-character or multi-byte
  separator counts as its full character length (for example `·` and `--`).
- **Uniqueness.** `unique` checks the base slug first; on collision it tries
  `{base}{separator}2`, `{base}{separator}3`, ... (start at 2). `taken` entries
  are trimmed and compared case-insensitively; reserved words are normalized
  when added and compared trimmed/case-insensitively.
- **Tight limits.** With `max_length`, the base is shortened so the suffix
  fits. When the separator plus suffix leaves no room for a base (for example
  `max_length(2)` or `max_length(1)`), the numeric part of the suffix is
  truncated to fit: `max_length(1)` gives `"2"`. `max_length(0)` always
  yields `""`.
- **History.** `create` treats all current and historical slugs as taken.
  Calling `create` for an id that already exists replaces that record's current
  slug; earlier slugs stay in history and still resolve to the id. `change`
  excludes the record's own current slug from `taken`, so changing to the same
  text returns the current slug unchanged, while every old slug stays in
  history pointing at the same id. A new record cannot reuse a historical
  slug. `change` on an unknown id returns `FriendlyIdError::UnknownRecord(id)`
  (its `Display` message is `unknown record: <id>`).

## Divergences and limits

- **No ORM layer.** FriendlyId's ActiveRecord finder, slug column persistence
  and `friendly_id :title, use: :slugged` model hook are not ported;
  `SlugHistory` is an in-memory candidate and lookup store that a database
  adapter can mirror. `find_by_slug` is `SlugHistory::find` plus your own
  record lookup.
- **No scoped slugs, no per-locale slugs.** Only `deunicode` transliteration
  via `inflector::parameterize`.
- **Collision suffix uses the configured separator** (`post_2` with
  `separator("_")`), not a hard-coded `-`.
- **Separator format.** Punctuation separators are intended (default `"-"`);
  an alphanumeric separator is accepted but can split words containing it.
- **Bounded attempts.** If the available candidate space is exhausted (for
  example `max_length(1)` with every digit in `taken`), `unique` returns `""`
  after 10,000 attempts instead of looping forever. `max_length(0)` always
  returns `""`; `max_length(1)` can only return a single character so suffix
  candidates are truncated to one digit.
- **Separator normalization.** `reserved` words and slug text pass through
  `inflector::parameterize`, which treats punctuation as word boundaries, while
  `is_reserved` and `taken` comparisons trim and lowercase their argument but do
  not slugify it. Pass an already-slugified value to those checks.
- **Not persistent, not thread-safe** (`&mut self` methods, plain maps). Wrap
  in your application state or persist changes in your storage layer.

## Tests

```sh
cargo test -p friendly-id --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/friendly-id
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/friendly-id
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/friendly-id-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
