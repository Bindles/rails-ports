# rack-cors

CORS policy core for Rust, shaped like the `rack-cors` gem: resources by path, allowed origins, methods, request headers, exposed headers, credentials, max age and preflight checks.

**Ports:** the `rack-cors` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
rack-cors = { path = "crates/rack-cors" }
```

## Quick start

```rust
use rack_cors::{CorsPolicy, CorsRequest, Resource};

let policy = CorsPolicy::new().resource(
    Resource::new("/api/*")
        .origin("https://app.test")
        .methods(&["GET", "POST"])
        .header("Content-Type")
        .credentials(true),
);
let request = CorsRequest::new("GET", "/api/posts", "https://app.test");
let response = policy.evaluate(&request).unwrap();
assert_eq!(response.header("Access-Control-Allow-Origin"), Some("https://app.test"));
```

## API

- `Resource::new(path)` with builders `origin`, `origin_any`, `method`, `methods`, `header`, `expose`, `credentials` and `max_age`.
- `CorsPolicy::new`, `resource` and `evaluate`.
- `CorsRequest::new(method, path, origin)`, `preflight(origin, path, requested_method)`, `requested_header` and `without_origin`.
- `CorsResponse { headers, preflight }` with `header(name)` lookup.
- `CorsError`: `NoResource`, `DisallowedOrigin`, `DisallowedMethod`, `DisallowedHeader`.

## Behaviour notes

- Path patterns are exact or a prefix ending in `/*`. The first matching resource wins.
- `origin_any` answers `*` for simple requests unless credentials are on; then the request origin is echoed.
- Every allowed response includes `Vary: Origin`. A preflight is an `OPTIONS` request with `preflight_method`.
- Default methods are `GET`, `HEAD` and `POST`. Method checks ignore case; header checks ignore case too.
- Preflight headers include allow-methods, the requested headers (or the resource headers when none were requested), and max-age when set.

## Divergences and limits

- No Rack or Axum middleware, regex paths, wildcard subdomains or actual request handling.
- Returns the headers to attach and an error for refused requests. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p rack-cors --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/rack-cors
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rack-cors
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rack-cors-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
