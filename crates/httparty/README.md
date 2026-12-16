# httparty

HTTP client core for Rust, shaped like the `httparty` gem: request building, shared headers, basic auth and redirects over a pluggable `Transport` trait.

**Ports:** the `httparty` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
httparty = { path = "crates/httparty" }
```

## Quick start

```rust
use httparty::{Client, HttpError, Request, Response, Transport};
use std::collections::HashMap;

struct Mock;

impl Transport for Mock {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response {
            status: 200,
            headers: HashMap::new(),
            body: "[]".to_string(),
        })
    }
}

let response = Client::new()
    .header("Accept", "application/json")
    .get(&Mock, "https://example.test/posts")
    .unwrap();
assert_eq!(response.status, 200);
```

## API

- `Client::new`, `header`, `basic_auth`, `max_redirects`, `get`, `post` and `request`.
- `Request { method, url, headers, body }` and `Response { status, headers, body }`.
- `Transport::send(&Request) -> Result<Response, HttpError>`.
- `HttpError`: `Network(String)`, `TooManyRedirects`, `MissingLocation`.

## Behaviour notes

- The default redirect limit is 5. `301`, `302`, `303`, `307` and `308` are followed.
- A `303` response switches the next request to `GET` and drops the body; other redirects keep the method and body.
- Headers are cloned for each request. Basic auth sets the `Authorization` header from `user:password` with standard base64.
- Redirect `Location` lookup is case-insensitive. Missing header returns `MissingLocation`.

## Divergences and limits

- No built-in socket transport, TLS, cookies, multipart upload or JSON decoding. Implement `Transport` with your HTTP stack.
- No timeout or retry logic. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p httparty --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/httparty
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/httparty
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/httparty-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
