# meta-tags

Meta tag builder for Rust, shaped like the `meta-tags` gem: title with site suffix, description, keywords, robots, canonical URL, Open Graph and Twitter tags, escaping and removal.

**Ports:** the `meta-tags` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
meta-tags = { path = "crates/meta-tags" }
```

## Quick start

```rust
use meta_tags::MetaTags;

let html = MetaTags::new()
    .title("Hello")
    .site_name("Bindles")
    .description("A port")
    .canonical("https://example.test/posts/1")
    .open_graph("og:type", "article")
    .twitter("twitter:card", "summary")
    .render();
assert!(html.contains("<title>Hello | Bindles</title>"));
assert!(html.contains("name=\"description\" content=\"A port\""));
```

## API

- Builders: `title`, `site_name`, `description`, `canonical`, `keywords(&[&str])`, `robots`, `open_graph(property, value)` and `twitter(name, value)`.
- `full_title()` joins title and site as `Title | Site`.
- `remove(key)` removes a field or an exact `og:*` / `twitter:*` tag and returns whether it existed.
- `render()` returns HTML lines for every set tag.

## Behaviour notes

- Render order: title, description, keywords, robots, canonical, Open Graph entries, Twitter entries.
- All text and attribute values are HTML escaped (`&`, `<`, `>`, `"`, `'`).
- Setting an Open Graph or Twitter key again replaces its value in place. Unknown keys to `remove` return `false`.
- `keywords` joins with `, `. An empty site name does not add a suffix.

## Divergences and limits

- No Rails view helpers, I18n, defaults, controllers or meta-tag inference from models.
- No JSON-LD or structured data builders; emits `<title>`, `<meta>` and canonical `<link>` lines only. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p meta-tags --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/meta-tags
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/meta-tags
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/meta-tags-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
