# acts-as-list

[![CI](https://github.com/Bindles/acts-as-list/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/acts-as-list/actions/workflows/ci.yml)

Dense ordered lists and scoped lists with move operations, for Rust.

A Rust port of the [`acts_as_list`](https://github.com/brendon/acts_as_list) gem.
Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub](https://github.com/Bindles/acts-as-list) ·
[Docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/acts-as-list) ·
[How and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/acts-as-list-how-and-why) ·
[Map](https://github.com/Bindles/bindles#rust-ports-rustports).

## Status

Version 0.1.0. One crate, no dependencies, tests on stable Rust.
The core is framework-neutral and enables `#![forbid(unsafe_code)]` and
`#![warn(missing_docs)]`.

## Rails to Rust

| acts_as_list gem | this crate |
| --- | --- |
| `acts_as_list` on a model with a `position` column | one `List<Id>` value per list |
| `acts_as_list scope: :todo_list` | one `List<Id>` per scope in `ScopedLists` |
| `position` (1-based) | `position(&id)` returns `Option<usize>` |
| `higher_item`, `lower_item` | `higher(&id)`, `lower(&id)` |
| `higher_items`, `lower_items` | `above(&id)`, `below(&id)` |
| `first?`, `last?`, `in_list?` | `is_first`, `is_last`, `contains` |
| `insert_at(n)` | `insert(id, n)` (0 or past the end clamps) |
| `move_higher`, `move_lower` | `move_higher`, `move_lower` |
| `move_to_top`, `move_to_bottom` | `move_to_top`, `move_to_bottom` |
| `remove_from_list` | `remove(&id)` |
| `add_new_at: :bottom` | `push(id)` |

## Quick start

```rust
use acts_as_list::{List, ScopedLists};

let mut todo = List::new();
todo.push("write"); // 1
todo.push("tests"); // 2
todo.insert("review", 2); // ["write", "review", "tests"]
assert_eq!(todo.position(&"review"), Some(2));
assert_eq!(todo.move_to_top(&"tests"), Some(1));
assert_eq!(todo.items(), &["tests", "write", "review"]);

let mut boards: ScopedLists<&str, u32> = ScopedLists::new();
boards.list_mut("work").push(1);
boards.list_mut("home").push(1);
assert_eq!(boards.scope_count(), 2);
```

## Rules

- Positions are 1-based and dense. Every move keeps them free of gaps.
- `push` adds at the bottom. `insert` clamps position 0 to 1 and a position
  past the end to the new bottom.
- `push` and `insert` move an item that is already in the list.
- `move_higher` at the top and `move_lower` at the bottom do nothing and still
  return the current position.
- `remove` closes the gap and returns the old position.
- A missing id returns `None` from every operation that takes an id.
- `above` and `below` return slices; a top or bottom item gets an empty slice.
- Each scope in `ScopedLists` has its own independent list.

## API

`List<Id>` is a cloneable vector of items with 1-based positions:

| Method | Returns | Description |
| --- | --- | --- |
| `new`, `default` | `List<Id>` | An empty list. |
| `len`, `is_empty` | `usize`, `bool` | Item count and emptiness. |
| `items` | `&[Id]` | The items from top to bottom. |
| `first`, `last` | `Option<&Id>` | The top or bottom item. |
| `item_at(position)` | `Option<&Id>` | The item at a 1-based position; 0 and past-the-end return `None`. |
| `position`, `contains` | `Option<usize>`, `bool` | Find an item and its 1-based position. |
| `is_first`, `is_last` | `bool` | Whether a present item is at the top or bottom. |
| `push`, `insert` | `usize` | Add or move an item and return its new position. |
| `remove` | `Option<usize>` | Remove an item, close the gap and return its old position. |
| `move_higher`, `move_lower` | `Option<usize>` | Move one place and return the position; edges are no-ops. |
| `move_to_top`, `move_to_bottom` | `Option<usize>` | Move to an edge and return the position. |
| `higher`, `lower` | `Option<&Id>` | The adjacent item above or below. |
| `above`, `below` | `Option<&[Id]>` | Slice above or below the item; an edge returns an empty slice. |

`ScopedLists<Scope, Id>` stores independent `List<Id>` values keyed by scope.
Use `new`/`default`, `list_mut(scope)` (creates on demand), `get(&scope)` and
`scope_count()`. Every operation that takes an id returns `None` when the id
is missing.

## Limits

- The list lives in memory. There is no database column, no callback and no
  `position` attribute on a model.
- `top_of_list: 0`, non-dense lists with gaps, custom position columns and
  `acts_as_list_no_update` blocks are not ported.
- There are no timestamps, no touch callbacks and no sequential-update mode
  for unique constraints. A caller that stores positions writes the new order
  itself.

## Tests

```sh
cargo test
```

CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`
and `cargo test --all-features` on every push.

## License

MIT.
