# taggable

[![CI](https://github.com/Bindles/taggable/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/taggable/actions/workflows/ci.yml)

Tag list parsing, in-memory taggings, counts and tag queries, for Rust.

A Rust port of the [`acts-as-taggable-on`](https://github.com/mbleigh/acts-as-taggable-on) gem.
Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub](https://github.com/Bindles/taggable) ·
[Docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/taggable) ·
[How and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/taggable-how-and-why) ·
[Map](https://github.com/Bindles/bindles#rust-ports-rustports).

## Status

Version 0.1.0. One crate, no dependencies, tests on stable Rust.
The core is framework-neutral and enables `#![forbid(unsafe_code)]` and
`#![warn(missing_docs)]`.

## Rails to Rust

| acts-as-taggable-on gem | this crate |
| --- | --- |
| `acts_as_taggable_on :tags, :skills` | contexts passed to `Taggings` methods |
| `tag_list = "a, b"` | `Taggings::set(taggable, context, "a, b")` |
| `tag_list.add("a, b", parse: true)` | `Taggings::add(...)` |
| `tag_list.remove("a", parse: true)` | `Taggings::remove(...)` |
| `tag_list` | `Taggings::tags(taggable, context)` |
| `TagList` | `TagList` |
| `tag_counts_on(:tags)` | `Taggings::counts("tags")` |
| `Tag.most_used(n)`, `Tag.least_used(n)` | `most_used`, `least_used` |
| `tagged_with(tags, :any => true, :on => :tags)` | `tagged_with(context, tags, TagMatch::Any, false)` |
| `tagged_with(tags, :exclude => true)` | `tagged_with(..., true)` |
| `force_lowercase`, `strict_case_match` | `TagOptions::force_lowercase`, `TagOptions::strict_case` |
| `delimiter = ','` or an array | `TagOptions::with_delimiters` |

## Quick start

```rust
use taggable::{TagList, TagMatch, Taggings};

let list = TagList::parse("rust, rails, rust");
assert_eq!(list.len(), 2);

let mut store = Taggings::default();
store.set("post:1", "tags", "rust, rails");
store.set("post:2", "tags", "rust, wasm");
assert_eq!(store.add("post:1", "tags", "wasm"), 1);
assert_eq!(store.counts("tags")[0].name, "rust");
let both = store.tagged_with("tags", &["rust", "wasm"], TagMatch::All, false);
assert_eq!(both, vec!["post:1", "post:2"]);
```

## Rules

- `TagList::parse` splits on the delimiter, trims each part, drops empty parts
  and removes duplicates in order.
- With the default options, tags match case-insensitively and keep the spelling
  they had when first added. `force_lowercase` stores them in lowercase;
  `strict_case` makes matching exact.
- `Taggings` keeps one tag list per taggable key and context. Keys are strings,
  such as `"post:1"`.
- `counts` merges spellings that match under the current options and uses the
  first spelling seen as the display name. It sorts by count, highest first,
  then by name.
- `set` with an empty input removes the entry. `add` with an empty input does
  not create an entry. `remove` also removes an entry when no tags are left.
- `tagged_with` with `TagMatch::Any` matches at least one tag, `TagMatch::All`
  matches every tag, and an empty tag slice matches nothing. `exclude` flips
  the result.

## API

`TagOptions` has `new`/`default`, `with_delimiters(&[char])`,
`force_lowercase()` and `strict_case()`, plus public fields.

`TagList` holds unique tags in insertion order: `new`, `parse(input)`,
`parse_with(input, options)`, `tags()`, `len()`, `is_empty()`,
`into_tags()`, `contains(tag)`, `contains_with(tag, options)`,
`add(input, options)` and `remove(input, options)`. Both `add` and `remove`
return the number of tags added or removed. `Display` joins tags with `", "`.

`Taggings` stores one `TagList` per `(taggable, context)` key: `new(options)`,
`options()`, `default()`, `set(taggable, context, input)`,
`add(taggable, context, input)`, `remove(taggable, context, input)`,
`tags(taggable, context)`, `counts(context)`, `most_used(context, limit)`,
`least_used(context, limit)` and
`tagged_with(context, tags, TagMatch, exclude)`.

`TagCount` has public `name` and `count` fields. `TagMatch` is `Any` or `All`.
`TagList::add` builds a key set once for duplicate checks, and `counts` sorts
without allocating per comparison.

## Limits

- The store is in memory. There is no ActiveRecord model, `Tag` or `Tagging`
  table, SQL query or counter cache.
- There is no custom parser trait, owned-tag API, tenant column, dirty
  tracking, tag cloud view helper or `force_parameterize`.
- Metadata-style tag lists (such as `contexts` with `context` and `taggable`
  columns) and `acts_as_ordered_taggable` options are not ported.
- `Display` always joins with `", "`, even when `TagOptions` uses other
  delimiters.

## Tests

```sh
cargo test
```

CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`
and `cargo test --all-features` on every push.

## License

MIT.
