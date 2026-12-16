# turbo-rails

Server-side [Turbo](https://turbo.hotwired.dev) helpers for Rust, shaped like the
server-side parts of the `turbo-rails` gem.

**Ports:** `turbo-rails` (`Turbo::Streams::TagBuilder` and `turbo_frame_tag`).

Part of `rails-ports`, the Rust port set for the Axum, Iron and Laravel Rust
ecosystem (0.1.0, path dependency only).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Core crate (no web framework dependency):

```toml
[dependencies]
turbo-rails = { path = "crates/turbo-rails" }
http = "1"
```

Add `features = ["axum"]` for the response helpers (`stream_response`,
`frame_response`, `redirect_to`).

## Quick start

```rust
use turbo_rails::{detect, turbo_frame, turbo_stream, TurboStream};

// One Turbo Stream element.
let html = turbo_stream::append("posts", "<article>New post</article>");
assert_eq!(
    html,
    "<turbo-stream action=\"append\" target=\"posts\"><template><article>New post</article></template></turbo-stream>"
);

// Several elements in one response.
let body = TurboStream::new()
    .append("posts", "<article>One</article>")
    .replace("post_2", "<article>Two</article>")
    .remove("post_9")
    .render();

// A Turbo Frame.
let frame = turbo_frame::frame("post_1", "<p>Hello</p>");

// What did the client ask for?
let mut headers = http::HeaderMap::new();
headers.insert("accept", "text/vnd.turbo-stream.html".parse().unwrap());
headers.insert("turbo-frame", "post_1".parse().unwrap());
let request = detect(&headers);
assert!(request.stream);
assert_eq!(request.frame.as_deref(), Some("post_1"));
if request.stream {
    // answer with stream_response(body) when the `axum` feature is on
} else if let Some(id) = request.frame {
    // narrow render to that frame
}
```

With the `axum` feature:

```rust,ignore
use axum::response::{IntoResponse, Response};
use axum::{routing::get, Router};
use turbo_rails::{detect, stream_response, TurboStream};

async fn posts(headers: http::HeaderMap) -> Response {
    let request = detect(&headers);
    let body = TurboStream::new().append("posts", "<p>New</p>").render();
    if request.stream {
        stream_response(body)
    } else {
        "<p>Full page</p>".into_response()
    }
}

let app: Router = Router::new().route("/posts", get(posts));
```

## API

| Item | What it does |
|---|---|
| `turbo_stream::append/prepend/replace/update/before/after/morph(target, content)` | One stream with `target="..."` |
| `turbo_stream::append_targets/.../morph_targets(selector, content)` | One stream with `targets="..."` (CSS selector) |
| `turbo_stream::remove(target)` | Stream with an empty template |
| `turbo_stream::refresh()` | `<turbo-stream action="refresh"></turbo-stream>` |
| `TurboStream::new()` + same methods + `render()` | Builder; elements joined with `\n` |
| `turbo_frame::frame(id, content)` | `<turbo-frame id="...">content</turbo-frame>` |
| `turbo_frame::frame_with_src(id, src)` | `<turbo-frame id="..." src="..."></turbo-frame>` |
| `detect(&HeaderMap)` | `TurboRequest { frame, stream }` |
| `STREAM_CONTENT_TYPE` | `text/vnd.turbo-stream.html; charset=utf-8` |
| `stream_response(body)` (`axum` feature) | 200 + stream content type |
| `frame_response(body)` (`axum` feature) | 200 + `text/html; charset=utf-8` |
| `redirect_to(location)` (`axum` feature) | 303 See Other + `Location` |

## Behaviour notes and divergences

- Stream output is a single line per element:
  `<turbo-stream action="append" target="posts"><template>...</template></turbo-stream>`.
  `remove` renders an empty `<template></template>`; `refresh` has no target
  and no template.
- `content` is raw HTML and is never escaped. Attribute values (`target`,
  `targets`, `id`, `src`) are escaped for `&`, `"`, `<` and `>`.
- `detect` treats `Turbo-Frame` as present only when non-empty after trimming.
  Stream detection scans every `Accept` header value for
  `text/vnd.turbo-stream.html` case-insensitively; parameters such as `q=...`
  do not prevent a match.
- `redirect_to` sanitizes the location into a valid header value: spaces and
  non-ASCII bytes are percent-encoded, so CR/LF header injection is impossible.

## Limits

- No template rendering; pass rendered HTML strings.
- No `turbo_stream_from` / Action Cable signed stream names.
- Turbo Frame helper covers `id` and `src` only; no extra attributes builder.
- No `Vary: Accept` management or cookie handling.
- Refresh streams carry no `request-id`/`scroll` attributes.
- Minimum Rust 1.85, edition 2021, MIT.

## Tests

```sh
cargo test -p turbo-rails --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/turbo-rails
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/turbo-rails
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/turbo-rails-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
