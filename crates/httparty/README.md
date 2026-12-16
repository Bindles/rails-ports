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

| Item | Kind | Description |
|---|---|---|
| `Request` | struct | Outgoing request fields: `method`, `url`, `headers: HashMap<String, String>` and `body: Option<String>`. Derives `Default`, `Clone`, `Debug`, `PartialEq` and `Eq`. |
| `Response` | struct | Incoming response fields: `status: u16`, `headers` and `body: String`. |
| `Transport::send(&self, &Request)` | trait method | Send one request and return `Result<Response, HttpError>`. Implement this for a socket stack or a test mock. |
| `Client::new()` | constructor | Client with no headers, no basic auth and a redirect limit of 5. Also implements `Default`. |
| `Client::header(self, key, value)` | builder | Add or replace a default request header. Header names keep the spelling given. |
| `Client::basic_auth(self, user, password)` | builder | Set basic auth credentials for every request. |
| `Client::max_redirects(self, max)` | builder | Set how many redirects may be followed. |
| `Client::get(&self, transport, url)` | method | Send a `GET` request with no body. |
| `Client::post(&self, transport, url, body)` | method | Send a `POST` request with a text body. |
| `Client::request(&self, transport, method, url, body)` | method | Send an arbitrary method and optional body, following redirects. |
| `HttpError` | enum | `Network(String)`, `TooManyRedirects` and `MissingLocation`. |

## Behaviour notes

- Default headers are cloned for each request attempt, including every redirect hop. Changing a request inside `Transport` never changes the client's stored headers.
- Basic auth computes standard base64 over the UTF-8 bytes of `user:password`. The `Authorization` header is `Basic <token>`. If default headers already contain an `Authorization` key in any letter case, those keys are removed for that request and replaced by the basic auth header.
- Header names added with `Client::header` are stored exactly as written; adding the same spelling again replaces the value. Header lookup inside the client for `Authorization` is case-insensitive only for the basic auth override described above.
- The redirect statuses are `301`, `302`, `303`, `307` and `308`. All other statuses, including `300`, `304`, `305` and `306`, return the response unchanged without following a `Location` header.
- A `303` redirect changes the next request method to `GET` and drops the body. The other redirect statuses keep the original method and body on the next hop.
- The `Location` header name is matched without regard to case. Leading and trailing whitespace is trimmed from its value. A missing, empty or whitespace-only value returns `HttpError::MissingLocation`.
- The redirect limit defaults to 5 and may be set to 0. The limit is checked before the `Location` lookup: once the number of followed redirects equals the limit, another redirect returns `HttpError::TooManyRedirects` even if that response lacks a usable `Location` header. A limit of 5 allows five redirect hops followed by a final response.
- A transport error stops the loop and is returned unchanged as `HttpError::Network`.
- The `Location` value is used verbatim as the next URL. Relative URLs are not resolved against the previous URL.

## Errors and edge cases

`HttpError` implements `Display` and `std::error::Error`:

| Variant | Message | When it occurs |
|---|---|---|
| `Network(String)` | `network error: <message>` | Returned by `Transport::send` on any hop. |
| `TooManyRedirects` | `too many redirects` | A further redirect arrives after the configured limit is reached. |
| `MissingLocation` | `redirect response has no Location header` | A redirect response has no `Location` header or its value is blank. |

The client does not panic on any input. Empty credentials are valid (`":"` encodes as `Og==`), bodies are optional for any method, and a redirect response with an empty body is still inspected for headers.

## Examples

Use basic auth and a default header:

```rust
use httparty::{Client, HttpError, Request, Response, Transport};
use std::cell::RefCell;
use std::collections::HashMap;

struct Capture(RefCell<Vec<Request>>);

impl Transport for Capture {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.0.borrow_mut().push(request.clone());
        Ok(Response {
            status: 200,
            headers: HashMap::new(),
            body: "ok".to_string(),
        })
    }
}

let transport = Capture(RefCell::new(Vec::new()));
let response = Client::new()
    .header("Accept", "application/json")
    .basic_auth("user", "pass")
    .get(&transport, "https://example.test/posts")
    .unwrap();
assert_eq!(response.status, 200);
assert_eq!(
    transport.0.borrow()[0].headers.get("Authorization").map(String::as_str),
    Some("Basic dXNlcjpwYXNz")
);
```

Follow a redirect chain:

```rust
use httparty::{Client, HttpError, Request, Response, Transport};
use std::collections::HashMap;

struct Redirects;
impl Transport for Redirects {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        if request.url.ends_with("/old") {
            let mut headers = HashMap::new();
            headers.insert("Location".to_string(), "https://example.test/new".to_string());
            Ok(Response { status: 302, headers, body: String::new() })
        } else {
            Ok(Response { status: 200, headers: HashMap::new(), body: "done".to_string() })
        }
    }
}

let response = Client::new()
    .get(&Redirects, "https://example.test/old")
    .unwrap();
assert_eq!(response.body, "done");
```

## Divergences and limits

- No built-in socket transport, TLS, cookies, multipart upload, connection pooling or JSON decoding. Implement `Transport` with your HTTP stack.
- No timeout, retry, proxy, relative-URL resolution or request/response compression logic.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p httparty --all-features
```

Tests cover GET and POST, custom methods, header propagation across redirects, all redirect statuses, the exact redirect limit, limit precedence, missing and blank locations, case-insensitive location lookup, basic auth override and base64 padding, transport errors and error display.

## License

MIT.

[port-repo]: https://github.com/Bindles/httparty
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/httparty
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/httparty-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
