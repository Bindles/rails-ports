# pagy

Offset pagination for Rust, shaped like the [pagy](https://github.com/ddnexus/pagy)
gem. One small value type for page math, overflow modes, navigation series
with gaps, JSON metadata, RFC 8288 `Link` headers and an optional Axum
extractor.

**Ports:** [pagy](https://github.com/ddnexus/pagy) (offset pagination,
overflow modes, series, metadata, Link headers, Axum extractor).

Part of `rails-ports` (#rustports) (0.1.0). No Rails or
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
| `Overflow` | Overflow policy: `Error` (default), `LastPage`, `EmptyPage` |
| `Pagy::new(count, page, per)` | Strict build (`page 0` -> 1, out-of-range -> `PageOutOfRange`) |
| `Pagy::with_overflow(count, page, per, Overflow)` | Build with an explicit overflow policy |
| `count`, `page`, `per`, `last` | Basic page math (`last = max(1, ceil(count / per))`, capped at `u32::MAX`) |
| `offset`, `from`, `to` | Collection slicing bounds (`offset` is 0-based, `from`/`to` are 1-based, 0 when empty) |
| `prev_page`, `next_page`, `empty` | Navigation helpers (`None` at the first or last page) |
| `series()` | `Vec<SeriesItem>` with `SeriesItem::Page(n)` and `SeriesItem::Gap` |
| `metadata()` | `PagyMeta` snapshot (`count`, `page`, `per`, `last`, `offset`, `from`, `to`, `prev`, `next`) implementing `Serialize`/`Deserialize` |
| `link_header(base_url)` | RFC 8288 `first`/`prev`/`next`/`last` links, `None` for <= 1 page |
| `PagyError` | `PerZero`, `PageOutOfRange { page, last }` (implements `Error` and `Display`) |
| `PageQuery` (feature `axum`) | `page`/`per` query extractor + `page()`, `per()`, `into_pagy(count, default_per)` |

## Slicing and metadata

Use `offset()` and `per()` (or check `from()`/`to()`) to slice an in-memory
collection. Empty collections still have page 1, and `from()`/`to()` return 0:

```rust
use pagy::{Overflow, Pagy};

let records: Vec<i32> = (1..=95).collect();
let pagy = Pagy::new(records.len() as u64, 3, 10).unwrap();
let start = pagy.offset() as usize;
let end = (start + pagy.per() as usize).min(records.len());
assert_eq!(&records[start..end], &records[20..30]);
assert_eq!((pagy.from(), pagy.to()), (21, 30));

let meta = pagy.metadata();
assert_eq!((meta.page, meta.last, meta.prev, meta.next), (3, 10, Some(2), Some(4)));

let clamped = Pagy::with_overflow(95, 99, 10, Overflow::LastPage).unwrap();
assert_eq!(clamped.page(), 10);
let empty = Pagy::with_overflow(95, 99, 10, Overflow::EmptyPage).unwrap();
assert_eq!((empty.count(), empty.page(), empty.per()), (0, 1, 10));
assert!(empty.link_header("/items").is_none());
```

`Overflow::Error` (used by `Pagy::new`) returns `PagyError::PageOutOfRange`,
`Overflow::LastPage` clamps to the final page, and `Overflow::EmptyPage`
returns an empty page 1 while keeping the requested page size. `per == 0`
always returns `PagyError::PerZero`, including for `count == 0`.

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
  value. Negative, zero, non-numeric and overflowing integers fall back to the
  default (page 1, no `per`); surrounding whitespace is trimmed.
- `series()` never emits two adjacent gaps and includes both page 1 and the
  last page even when the current page is far away.
- `metadata()` fields mirror the accessors; serializing produces a flat JSON
  object with `prev`/`next` as `null` when absent.
- `PagyError` implements `std::error::Error`, `Display`, `Clone`, `PartialEq`
  and `Eq`; nothing panics on numeric edge cases or huge counts.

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

The suite covers page math, zero and partial pages, every overflow mode,
clamped and repeated series windows, metadata JSON shape, `Link` headers
(query preservation, duplicate `page`, fragments, normalization), huge
`u64`/`u32` boundaries, and the Axum extractor fallbacks including invalid,
negative, overflowing, whitespace-trimmed and duplicate parameters.

## License

MIT.

[port-repo]: https://github.com/Bindles/pagy
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pagy
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pagy-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
