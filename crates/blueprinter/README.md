# blueprinter

JSON presenters for Rust, shaped like the Ruby
[`blueprinter`](https://github.com/procore-oss/blueprinter) gem: fields,
identifiers, views, associations, roots and render-many, built from plain
closures with no derive macro.

**Ports:** [blueprinter](https://github.com/procore-oss/blueprinter) (base
view, views, associations, roots, render-many).

Part of the rails-ports workspace (0.1.0). Independent
port; not affiliated with the blueprinter gem.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
blueprinter = { path = "crates/blueprinter" }
serde_json = "1"
```

## Quick start

```rust
use blueprinter::Blueprint;
use serde_json::json;

#[derive(Clone)]
struct Post {
    id: u64,
    title: String,
    comments: Vec<Comment>,
}

#[derive(Clone)]
struct Comment {
    id: u64,
    body: String,
}

struct User {
    id: u64,
    name: String,
    email: String,
    posts: Vec<Post>,
}

let comment_bp = Blueprint::<Comment>::new()
    .identifier("id", |c| json!(c.id))
    .field("body", |c| json!(c.body));

let post_bp = Blueprint::<Post>::new()
    .identifier("id", |p| json!(p.id))
    .field("title", |p| json!(p.title))
    .has_many("comments", |p| p.comments.clone(), comment_bp);

let user_bp = Blueprint::<User>::new()
    .identifier("id", |u| json!(u.id))
    .field("name", |u| json!(u.name))
    .field("email", |u| json!(u.email))
    .has_many("posts", |u| u.posts.clone(), post_bp)
    .view("public", |view| view.include(&["name", "posts"]));

let user = User {
    id: 7,
    name: "Ada".into(),
    email: "ada@example.test".into(),
    posts: vec![Post {
        id: 1,
        title: "Hello".into(),
        comments: vec![Comment { id: 2, body: "Nice".into() }],
    }],
};
let rendered = user_bp.render(&user);
assert_eq!(rendered["name"], "Ada");
assert_eq!(rendered["posts"][0]["comments"][0]["body"], "Nice");
assert!(user_bp.render_view(&user, "public").unwrap().get("email").is_none());
```

`render` returns `serde_json::Value`; use `serde_json::to_string` when you need
text.

## API

| Item | Purpose |
|---|---|
| `Blueprint::<T>::new()` / `Default` | Empty blueprint |
| `.identifier(name, \|&T\| Value)` | Set the identifier (rendered in every view, never excluded) |
| `.field(name, \|&T\| Value)` | Add a field |
| `.view(name, \|ViewConfig\| ViewConfig)` | Declare a view with `.include(&[..])` / `.exclude(&[..])`; repeated calls append names |
| `ViewConfig::new()` / `Default` | Empty config: no include restriction and no exclusions |
| `ViewConfig::includes()` / `.excludes()` | Names added so far, in insertion order |
| `.has_one(name, \|&T\| Option<U>, Blueprint<U>)` | Render `null` or the child object |
| `.has_many(name, \|&T\| Vec<U>, Blueprint<U>)` | Render an array of child objects in order |
| `.render(&T)` | Base render: identifier + fields + associations |
| `.render_view(&T, "view")` | Render with a named view, `Result<Value, BlueprintError>` |
| `.render_with_root(&T, "root")` | Wrap one object in `{"root": {...}}` |
| `.render_view_with_root(&T, "view", "root")` | View render wrapped in a root |
| `.render_many(&[T])` | Array of base renders |
| `.render_many_view(&[T], "view")` | Array of view renders; validates the view even for an empty slice |
| `.render_many_with_root(&[T], "root")` | Wrap the array in `{"root": [...]}` |

Errors (`blueprinter::BlueprintError`, implements `Display + Error`):

- `UnknownView(String)` — the named view was never declared.
- `UnknownField(String)` — a view's include/exclude names something that is not
  a declared identifier, field or association. Includes are checked first,
  then excludes, and the first unknown name is reported.

```rust
use blueprinter::{Blueprint, BlueprintError};

let bp = Blueprint::<()>::new();
assert_eq!(
    bp.render_view(&(), "missing"),
    Err(BlueprintError::UnknownView("missing".into()))
);
let bad = Blueprint::<()>::new().view("bad", |view| view.include(&["missing"]));
assert_eq!(
    bad.render_many_view(&[], "bad"),
    Err(BlueprintError::UnknownField("missing".into()))
);
```

## View semantics

Base = identifier + all fields + all associations. For a named view:

1. If `include` is non-empty, keep the identifier and only the listed
   field/association names.
2. Then `exclude` removes its listed names.

The identifier is always kept; excluding it is allowed and ignored. Include and
exclude may be called more than once; names accumulate. An identifier name in
include/exclude counts as declared.

## Behaviour notes and divergences

- An empty blueprint renders `{}`; `render_many(&[])` returns `[]`;
  `render_many_with_root(&[], "users")` returns `{"users": []}`.
- A view with an empty `include` list has no include restriction, so all
  fields and associations are rendered unless excluded.
- Duplicate declarations: a later field or association with the same name
  replaces the earlier one in place; a later identifier replaces the earlier
  identifier; a later view with the same name replaces the earlier config.
- If a field has the identifier's name, the identifier wins in the rendered
  object.
- Associations render the child blueprint's base view; views do not propagate
  into children. `has_one` with `None` renders `null`; `has_many` renders `[]`.
- Views are validated before rendering, so `render_many_view(&[], "bad")` still
  returns an error for an unknown view or undeclared field name.
- Unknown include/exclude names are reported in order (includes first, then
  excludes).

## Limits

- No derive macro / `Blueprinter::Base` class DSL; blueprints are built with
  builder methods and closures.
- No `meta`, `reflection`, field/association options (`datetime_format`, `if`,
  etc.) or automatic root naming; roots are explicit.
- Closures are `Fn(&T) -> Value + Send + Sync + 'static`; records are passed by
  reference, associations return owned child values, and child types in
  `has_one` / `has_many` must be `'static`.
- Output is `serde_json::Value`; with serde_json's default features object keys
  are sorted alphabetically, so key order is not insertion order.

## Tests

```sh
cargo test -p blueprinter --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/blueprinter
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/blueprinter
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/blueprinter-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
