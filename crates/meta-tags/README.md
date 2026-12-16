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

| Item | Description |
|---|---|
| `MetaTags::new()` / `MetaTags::default()` | Create an empty metadata set. |
| `title(&str)` | Set the page title; calling it again replaces the previous title. |
| `site_name(&str)` | Set the site name used as a suffix and as a fallback title. |
| `description(&str)` | Set the meta description. |
| `canonical(&str)` | Set the canonical document URL. |
| `keywords(&[&str])` | Replace the keyword list. An empty slice removes the keyword tag. |
| `robots(&str)` | Set the robots directive. |
| `open_graph(property, value)` | Add an Open Graph property or replace its value in place. |
| `twitter(name, value)` | Add a Twitter tag or replace its value in place. |
| `full_title() -> Option<String>` | Join a non-empty title and non-empty site name as `Title | Site`. |
| `remove(key) -> bool` | Remove a named field or an exact `og:*` / `twitter:*` entry; return whether something was removed. |
| `render() -> String` | Render all set tags as newline-separated HTML lines. |

## Behaviour notes

- Render order is fixed: title, description, keywords, robots, canonical link, Open Graph entries in insertion order, then Twitter entries in insertion order. Lines are joined with `\n` and there is no trailing newline.
- Scalar fields (`title`, `site_name`, `description`, `canonical`, `robots`) keep only the latest value. `keywords` replaces the whole list.
- `full_title` rules: a non-empty title and non-empty site name produce `"Title | Site"`; an empty or unset title with a non-empty site name produces just the site name; a non-empty title with an empty or unset site name produces just the title; both empty or unset produce `None`. When both values are present, the separator is exactly ` | `.
- `remove` accepts the exact lowercase keys `title`, `site_name`, `description`, `canonical`, `keywords`, `robots`, or an exact key that starts with `og:` or `twitter:`. It is case-sensitive. Removing an unknown key or a missing entry returns `false`.
- Setting an Open Graph or Twitter key again updates the existing entry in place, so the original position is kept.
- All text and attribute values are HTML escaped: `&` becomes `&amp;`, `<` becomes `&lt;`, `>` becomes `&gt;`, `"` becomes `&quot;`, and `'` becomes `&#x27;`. This applies to titles, site names, descriptions, keywords, robots, canonical URLs, Open Graph properties and values, and Twitter names and values.
- Optional empty values (`description("")`, `robots("")`, `open_graph("og:title", "")`) are still set and rendered with empty attribute values.

## Examples

All tag groups:

```rust
use meta_tags::MetaTags;

let html = MetaTags::new()
    .title("Hello")
    .site_name("Bindles")
    .description("A port")
    .keywords(&["rust", "axum"])
    .robots("index,follow")
    .canonical("https://example.test/posts/1")
    .open_graph("og:title", "Hello")
    .open_graph("og:type", "article")
    .twitter("twitter:card", "summary")
    .render();
assert_eq!(
    html,
    "<title>Hello | Bindles</title>\n<meta name=\"description\" content=\"A port\">\n<meta name=\"keywords\" content=\"rust, axum\">\n<meta name=\"robots\" content=\"index,follow\">\n<link rel=\"canonical\" href=\"https://example.test/posts/1\">\n<meta property=\"og:title\" content=\"Hello\">\n<meta property=\"og:type\" content=\"article\">\n<meta name=\"twitter:card\" content=\"summary\">"
);
```

Updating, escaping and removing:

```rust
use meta_tags::MetaTags;

let mut tags = MetaTags::new()
    .title("Tom & Jerry's <Show>")
    .site_name("Bindles")
    .description("Say \"hi\"")
    .open_graph("og:title", "old")
    .open_graph("og:title", "new")
    .twitter("twitter:card", "summary");
let html = tags.render();
assert!(html.starts_with("<title>Tom &amp; Jerry&#x27;s &lt;Show&gt; | Bindles</title>"));
assert!(html.contains("<meta property=\"og:title\" content=\"new\">"));
assert!(tags.remove("og:title"));
assert!(!tags.remove("og:title"));
assert!(tags.remove("title"));
assert_eq!(tags.full_title().as_deref(), Some("Bindles"));
```

## Errors and edge cases

- Building and rendering never fail and never panic; there is no error type.
- Rendering an empty `MetaTags` returns an empty string. Setting only `site_name` renders `<title>Site</title>`; setting only `title("")` renders nothing.
- Calling `keywords(&[])` clears the keyword list and renders no keyword tag. `remove("keywords")` returns `false` when no keywords are set.
- Removing `title` or `site_name` falls back to the remaining part for `full_title`; removing both makes `full_title` return `None`.
- An empty `site_name` does not add a suffix, and an empty `title` does not add a leading separator.
- Unknown keys, uppercase key names such as `OG:title`, bare prefixes such as `og:` and bare `twitter:` return `false` from `remove`.

## Divergences and limits

- There are no Rails view helpers, I18n defaults, controller integration or model-based inference.
- There are no JSON-LD or structured-data builders. The crate emits only `<title>`, `<meta>` and canonical `<link>` lines.
- Output is a plain string; attribute quote style and tag order are fixed as documented.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p meta-tags --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/meta-tags
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/meta-tags
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/meta-tags-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
