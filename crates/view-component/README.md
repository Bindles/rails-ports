# view-component

Server-side component builder for Rust, shaped like `view_component`: template strings with attributes, content, named slots, HTML escaping and collection rendering.

**Ports:** the `view_component` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
view-component = { path = "crates/view-component" }
```

## Quick start

```rust
use view_component::Component;

let card = Component::new("<article{{attributes}}><h2>{{slot:title}}</h2><p>{{content}}</p></article>")
    .attribute("id", "post-1")
    .slot("title", "Hello")
    .content("Body <b>text</b>");
assert_eq!(
    card.render(),
    "<article id=\"post-1\"><h2>Hello</h2><p>Body &lt;b&gt;text&lt;/b&gt;</p></article>"
);
```

## API

- `Component::new(template)` with builder methods `attribute`, `slot` and `content`.
- `Component::render` replaces `{{attributes}}`, `{{slot:<name>}}` and `{{content}}`.
- `Attributes::{new, set, attribute, get, render}` keep ordered, escaped `name="value"` pairs.
- `escape_html` escapes `&`, `<`, `>`, `"` and `'`.
- `render_collection(items, renderer)` joins rendered components in input order.

## Behaviour notes

- Attribute values, slot content and main content are HTML escaped. Templates are trusted markup and are not escaped.
- Setting an attribute twice replaces the value in place and keeps its original position.
- Placeholders with no matching slot stay in the output; default content is empty.
- `render_collection` makes one component per item and concatenates the HTML.

## Divergences and limits

- No ERB, partials, template compilation, lifecycle hooks, sidecar templates or Rails view context.
- No raw/untrusted template mode and no HTML sanitizer. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p view-component --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/view-component
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/view-component
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/view-component-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
