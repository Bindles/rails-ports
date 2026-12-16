# pagy

Offset pagination for Rust, shaped like the [pagy](https://github.com/ddnexus/pagy)
gem. One small value type for page math, overflow modes, navigation series
with gaps, JSON metadata, RFC 8288 `Link` headers and an optional Axum
extractor.

**Ports:** [pagy](https://github.com/ddnexus/pagy) (offset pagination,
overflow modes, series, metadata, Link headers, Axum extractor).

Part of `rails-ports` (#rustports) (0.1.0, path dependency only). No Rails or
Axum dependency in the core.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
pagy = { path = "crates/pagy" }
```

For the Axum extractor, enable the feature instead:
`pagy = { path = "crates/pagy", features = ["axum"] }` (and add `axum = "0.8"`
to the application).

## Quick start

```rust
use pagy::{Overflow, Pagy, SeriesItem};

let pagy = Pagy::new(95, 3, 10).unwrap();
assert_eq!(pagy.last(), 10);
assert_eq!((pagy.from(), pagy.to()), (21, 30));
assert_eq!(pagy.next_page(), Some(4));
assert_eq!(
    pagy.series(),
    vec![
        SeriesItem::Page(1),
        SeriesItem::Page(2),
        SeriesItem::Page(3),
        SeriesItem::Page(4),
        SeriesItem::Page(5),
        SeriesItem::Gap,
        SeriesItem::Page(10),
    ]
);

// Link header for the HTTP response:
let link = pagy.link_header("/posts?q=rust").unwrap();
assert!(link.contains("rel=\"next\""));

// Out-of-range pages can clamp or become empty instead of erroring:
let clamped = Pagy::with_overflow(95, 99, 10, Overflow::LastPage).unwrap();
assert_eq!(clamped.page(), 10);
```

### Axum

```rust
use axum::{Router, routing::get};
use pagy::PageQuery;

async fn list(q: PageQuery) -> String {
    let pagy = q.into_pagy(95, 20).unwrap();
    let link = pagy.link_header("/items").unwrap_or_default();
    format!("page {} of {} | {link}", pagy.page(), pagy.last())
}

let app: Router = Router::new().route("/items", get(list));
```

`PageQuery` implements `FromRequestParts` with `Rejection = Infallible`: a
missing, non-numeric or zero `page` becomes 1; a missing, non-numeric or zero
`per` becomes `None`.

## API

| Item | Purpose |
|---|---|
| `Pagy::new(count, page, per)` | Strict build (`page 0` -> 1, out-of-range -> error) |
| `Pagy::with_overflow(count, page, per, Overflow)` | Overflow: `Error`, `LastPage`, `EmptyPage` |
| `count`, `page`, `per`, `last` | Basic page math (`last = max(1, ceil(count / per))`) |
| `offset`, `from`, `to` | Collection slicing bounds (`from`/`to` are 1-based, 0 when empty) |
| `prev_page`, `next_page`, `empty` | Navigation helpers |
| `series()` | `Vec<SeriesItem>` with `Page(n)` and `Gap` |
| `metadata()` | `PagyMeta` implementing `Serialize`/`Deserialize` |
| `link_header(base_url)` | RFC 8288 `first`/`prev`/`next`/`last` links, `None` for <= 1 page |
| `PageQuery` (feature `axum`) | `page`/`per` query extractor + `into_pagy(count, default_per)` |

## Behaviour notes and divergences

- `page == 0` is treated as 1; `per == 0` is `PagyError::PerZero`.
- `last()` is at least 1 so an empty collection has one empty page; counts
  beyond `u32::MAX` pages saturate at `u32::MAX`.
- `new` is strict (raises `PageOutOfRange`) like Pagy's default overflow;
  `with_overflow` provides Pagy's `:last_page` and `:empty_page` modes.
- `series()` shows page 1, the last page and the current page +/- 2; skipped
  runs become a single `Gap`.
- `link_header` always emits `first`, then `prev` and `next` when present,
  then `last`; it returns `None` when there is only one page. Existing query
  parameters are preserved and an existing `page` parameter is replaced in
  place; fragments are stripped.
- `PageQuery` never rejects; duplicate `page`/`per` parameters use the first
  value.

## Limits

- Offset pagination only (no keyset, elasticsearch or array pagination).
- The series window is fixed at +/- 2 pages (no custom slots yet).
- The Axum extractor lives behind the `axum` feature; Iron/Laravel Rust adapters
  can use the core `Pagy` directly.
- `link_header` re-encodes preserved query parameters with
  `application/x-www-form-urlencoded`, so values may be normalized
  (`%20` -> `+`).

## Tests

```sh
cargo test -p pagy --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/pagy
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pagy
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pagy-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
