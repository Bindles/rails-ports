# doorkeeper

OAuth 2 provider core for Rust, shaped like the `doorkeeper` gem: clients, scopes, authorization codes, bearer tokens, refresh tokens, revocation and plain PKCE checks.

**Ports:** the `doorkeeper` gem. Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Not on crates.io yet. Use a path dependency:

```toml
[dependencies]
doorkeeper = { path = "crates/doorkeeper" }
```

## Quick start

```rust
use doorkeeper::Doorkeeper;

let mut server = Doorkeeper::new();
let client = server
    .register_client("app", "secret", &["https://app.test/cb"], &["read"])
    .unwrap();
let tokens = server
    .client_credentials(&client.id, "secret", &["read"], 100)
    .unwrap();
assert_eq!(tokens.token_type, "Bearer");
assert_eq!(server.introspect(&tokens.access_token, 101).unwrap().client_id, "app");
```

## API

- `register_client(id, secret, redirect_uris, scopes)` returns a `Client`; an empty secret makes a public client.
- `authorize(client_id, redirect_uri, scopes, resource_owner_id, code_challenge, now)` returns an authorization code that lives for 600 seconds.
- `exchange_code(code, client_id, client_secret, redirect_uri, code_verifier, now)` returns a `TokenResponse`; codes are single use.
- `client_credentials` and `refresh` issue new tokens; access tokens live for 3,600 seconds.
- `revoke(token)` returns `true` for a known token; `introspect(token, now)` returns `TokenInfo`.
- `OAuthError` values: `InvalidClient`, `UnauthorizedClient`, `InvalidRedirectUri`, `InvalidScope`, `InvalidGrant`, `InvalidRefreshToken`, `Expired`, `Revoked`.

## Behaviour notes

- Redirect URIs must exactly match a registered URI. Requested scopes must be a subset of the client scopes.
- Authorization codes record the redirect URI and optional PKCE challenge; reuse returns `InvalidGrant`.
- The only PKCE method is `plain`: `code_verifier` must equal the stored challenge. S256 is not implemented.
- Refresh rotates the pair and revokes the old access token. Revoking an unknown token returns `false`.

## Divergences and limits

- In-memory storage only; there are no database models, Rails controllers, routes or token secrets.
- Token values are predictable counters (`tok-1`, `ref-1`) for tests, not random secrets. Do not use them in production.
- No implicit, password or device grants. Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p doorkeeper --all-features
```

## License

MIT.

[port-repo]: https://github.com/Bindles/doorkeeper
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/doorkeeper
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/doorkeeper-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
