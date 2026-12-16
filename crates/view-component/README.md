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

`escape_html(input)` escapes element text and quoted attribute values: `&` becomes `&amp;`, `<` becomes `&lt;`, `>` becomes `&gt;`, `"` becomes `&quot;`, and `'` becomes `&#x27;`. Other characters, including Unicode, pass through unchanged.

`Attributes` stores ordered attributes and derives `Debug`, `Clone`, `Default`, `PartialEq` and `Eq`.

- `Attributes::new()` creates an empty attribute set.
- `set(&mut self, name, value)` adds an attribute, or replaces an existing value in place while keeping its position.
- `attribute(self, name, value)` is the chaining form of `set`.
- `get(name)` returns the raw, unescaped value, or `None`.
- `render()` returns ` name="value"` pairs with a leading space for each attribute and escaped values. An empty set renders as an empty string.

`Component` stores a template, attributes, main content and named slots. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

- `Component::new(template)` creates a component from a trusted template string.
- `attribute(name, value)` sets an attribute and returns the component.
- `content(content)` sets the main content substituted for `{{content}}`.
- `slot(name, content)` sets a named slot substituted for `{{slot:name}}`. Setting the same slot again replaces its content.
- `template()` returns the original template string.
- `render()` returns the template with placeholders substituted.

`render_collection(items, renderer)` calls the closure for each item, renders every returned component and concatenates the HTML in input order with no separator.

## Behaviour notes

- Templates are trusted markup and are not escaped. Only the three placeholder families are replaced: `{{attributes}}`, `{{content}}` and `{{slot:name}}`.
- **Substitution is single-pass.** Attribute values, slot values and main content are inserted as literal output and are never scanned for placeholders again. A content value of `{{slot:title}}` stays that text instead of expanding the title slot, and an attribute value containing `{{content}}` stays literal.
- Attribute values, slot values and main content are HTML escaped. Attribute names are emitted verbatim, like the template, so they must be trusted markup names and never user input.
- Repeated placeholders all expand. `{{slot:x}}-{{slot:x}}` renders the slot twice.
- Unknown placeholders such as `{{unknown}}` and `{{slot:missing}}` stay in the output unchanged. Unclosed `{{` sequences and braces in ordinary text are preserved too.
- Missing main content defaults to an empty string. A missing slot keeps its placeholder rather than becoming empty.
- Empty slot names work: set `slot("", "value")` and use `{{slot:}}` in the template. Slot names containing `}}` cannot be matched because the token ends at the first `}}`.
- Attributes keep insertion order. Setting an attribute twice replaces its value in place and keeps its original position. `get` returns the original raw value while `render` escapes it.
- `escape_html` escapes five characters: `&`, `<`, `>`, `"` and `'`. It does not remove tags or sanitize HTML; `<b>` becomes visible text `&lt;b&gt;`.
- `render_collection` on an empty slice returns an empty string and does not call the closure.

## Detailed examples

Escape untrusted content while keeping placeholders literal:

```rust
use view_component::Component;

let card = Component::new("<div{{attributes}}><h2>{{slot:title}}</h2><p>{{content}}</p></div>")
    .attribute("id", "post-1")
    .attribute("title", "{{content}} & more")
    .slot("title", "Tom & Jerry's")
    .content("{{slot:title}} <script>alert(1)</script>");
assert_eq!(
    card.render(),
    "<div id=\"post-1\" title=\"{{content}} &amp; more\"><h2>Tom &amp; Jerry&#x27;s</h2><p>{{slot:title}} &lt;script&gt;alert(1)&lt;/script&gt;</p></div>"
);
```

Render a list of components:

```rust
use view_component::{render_collection, Component};

let titles = ["One", "Two"];
let html = render_collection(&titles, |title| {
    Component::new("<li>{{content}}</li>").content(*title)
});
assert_eq!(html, "<li>One</li><li>Two</li>");
```

## Errors and edge cases

All operations are infallible and there is no error type. An empty template renders as `""`. Unknown, missing and malformed placeholders never panic; they are copied to the output. Escaping handles empty strings and Unicode safely. Attribute names are never validated or escaped, so callers must pass trusted names. `Attributes::get` returns raw values, not escaped HTML.

## Divergences and limits

- No ERB, partials, template compilation, lifecycle hooks, sidecar templates or Rails view context.
- No raw/untrusted template mode and no HTML sanitizer. Templates and attribute names are trusted; content, slot values and attribute values are escaped.
- Rendering uses a single linear pass and a small set of placeholder tokens; there is no expression language, loops or conditionals.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p view-component --all-features
```

The suite has 15 integration tests and one runnable doctest. Tests cover escaping, attributes, content, slots, single-pass placeholder safety, unknown and malformed placeholders, repeated placeholders, collection rendering, clones and repeatable renders.

## License

MIT.

[port-repo]: https://github.com/Bindles/view-component
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/view-component
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/view-component-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
