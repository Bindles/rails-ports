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

`Resource` is one path rule with public fields: `path`, `origins`, `methods`, `headers`, `expose`, `credentials` and `max_age`. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

- `Resource::new(path)` creates a rule with no origins, headers, exposed headers, credentials or max age. Default methods are `GET`, `HEAD` and `POST`.
- `origin(origin)` adds one exact origin. `origin_any()` adds `*`. Origin strings compare case-sensitively.
- `method(method)` appends one method in uppercase. `methods(&[...])` appends several. Default methods stay in the list, and duplicates are kept in insertion order.
- `header(name)` allows a request header on preflight. `expose(name)` adds a response header to `Access-Control-Expose-Headers`.
- `credentials(bool)` allows credentials. `max_age(seconds)` sets the preflight cache duration.

`CorsRequest` describes the request with public fields `origin`, `method`, `path`, `preflight_method` and `requested_headers`. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

- `CorsRequest::new(method, path, origin)` creates a normal request.
- `CorsRequest::preflight(origin, path, requested_method)` creates an `OPTIONS` request with `preflight_method`.
- `requested_header(name)` appends one header to a preflight request.
- `without_origin()` removes the origin so the origin check rejects the request.

`CorsResponse` has public fields `headers: Vec<(String, String)>` and `preflight: bool`. `header(name)` finds a response header by case-insensitive name.

`CorsError` has four variants: `NoResource`, `DisallowedOrigin`, `DisallowedMethod` and `DisallowedHeader`. It implements `Display` and `std::error::Error`.

`CorsPolicy` is an ordered list of resource rules. `CorsPolicy::new()` creates an empty policy, `resource(rule)` appends a rule, and `evaluate(&request)` returns `CorsResponse` or `CorsError`.

## Behaviour notes

- **Path matching:** `path` is an exact path, `*` to match every path, or a prefix ending in `*`. `Resource::new("/api/*")` matches `/api/` and `/api/posts` but not `/api` or `/apis`. `Resource::new("/api*")` matches `/api`, `/apis` and `/api/posts`. Path matching is case-sensitive. The first matching resource wins.
- **Origin checks:** a missing origin returns `DisallowedOrigin`. A configured origin must equal the request origin exactly, including case. `origin_any()` returns `*` in `Access-Control-Allow-Origin` when credentials are off; when `credentials(true)` is set, it echoes the request origin instead. Named origins with credentials are also echoed.
- **Simple requests:** methods other than `OPTIONS` only check the origin and matching resource. The request method is not checked against `resource.methods`; browsers enforce methods through preflight. Response headers always include `Access-Control-Allow-Origin` then `Vary: Origin`, followed by `Access-Control-Allow-Credentials: true` when credentials are on and `Access-Control-Expose-Headers` when exposed headers exist.
- **Preflight requests:** every `OPTIONS` request is evaluated as a preflight and must have `preflight_method`, otherwise it returns `DisallowedMethod`.
- **Method checks:** methods are stored uppercase. Comparison ignores ASCII case. A `*` method allows any requested method and echoes it uppercase in `Access-Control-Allow-Methods`; otherwise the header lists all configured methods joined with `, `, including defaults and any duplicates. An empty method string is rejected.
- **Header checks:** requested headers are compared case-insensitively against resource headers. A `*` header allows any requested header and echoes the requested header names in their original case. With no requested headers, `Access-Control-Allow-Headers` lists the configured headers joined with `, `, or is omitted when none are configured. A `*` resource header with no requested headers produces `*`.
- **Preflight headers:** the response includes the origin, `Vary`, optional credentials and exposed headers, `Access-Control-Allow-Methods`, optional `Access-Control-Allow-Headers` and optional `Access-Control-Max-Age`.
- `CorsResponse::header` compares header names case-insensitively and returns the first match.

## Detailed examples

Open a public endpoint with wildcard origin and check a preflight:

```rust
use rack_cors::{CorsPolicy, CorsRequest, Resource};

let policy = CorsPolicy::new().resource(
    Resource::new("/public/*")
        .origin_any()
        .method("POST")
        .header("Content-Type")
        .max_age(60),
);
let request = CorsRequest::preflight("https://any.test", "/public/posts", "post")
    .requested_header("content-type");
let response = policy.evaluate(&request).unwrap();
assert!(response.preflight);
assert_eq!(response.header("Access-Control-Allow-Origin"), Some("*"));
assert_eq!(
    response.header("Access-Control-Allow-Methods"),
    Some("GET, HEAD, POST, POST")
);
assert_eq!(response.header("Access-Control-Max-Age"), Some("60"));
```

With credentials, a wildcard origin echoes the request origin:

```rust
use rack_cors::{CorsPolicy, CorsRequest, Resource};

let policy = CorsPolicy::new().resource(
    Resource::new("/private").origin_any().credentials(true),
);
let response = policy
    .evaluate(&CorsRequest::new("GET", "/private", "https://app.test"))
    .unwrap();
assert_eq!(
    response.header("Access-Control-Allow-Origin"),
    Some("https://app.test")
);
assert_eq!(
    response.header("Access-Control-Allow-Credentials"),
    Some("true")
);
```

## Errors and edge cases

Checks run in a fixed order: missing origin returns `DisallowedOrigin`; no matching path returns `NoResource`; an origin not in the matched resource returns `DisallowedOrigin`; for `OPTIONS`, a missing or disallowed method returns `DisallowedMethod`; a disallowed requested header returns `DisallowedHeader`. For non-`OPTIONS` requests, methods and headers are not checked. An empty policy rejects requests that have an origin with `NoResource`, and requests without an origin with `DisallowedOrigin`. A resource with no origins rejects every origin. Evaluation is infallible apart from the typed error and never panics.

## Divergences and limits

- No Rack or Axum middleware, regex paths, wildcard subdomains or actual HTTP request handling. The caller attaches the returned headers and decides whether to answer or reject.
- `methods` and `method` append to defaults rather than replacing them, so duplicates can appear in `Access-Control-Allow-Methods`. Build the list explicitly on the struct if you need a deduplicated header.
- Origin comparison is exact and case-sensitive; there is no URL normalization.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p rack-cors --all-features
```

The suite has 17 integration tests and one runnable doctest. Tests cover path patterns, first-rule priority, defaults, wildcard methods and headers, method and header case handling, credentials, exposed headers, error ordering and error messages.

## License

MIT.

[port-repo]: https://github.com/Bindles/rack-cors
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/rack-cors
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/rack-cors-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
