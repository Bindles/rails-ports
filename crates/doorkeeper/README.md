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

| Item | Kind | Description |
|---|---|---|
| `Client` | struct | Public fields `id`, `secret`, `redirect_uris` and `scopes`. `is_confidential()` is true when `secret` is non-empty. |
| `TokenResponse` | struct | Public fields `access_token`, `token_type` (always `Bearer`), `expires_in`, `refresh_token: Option<String>` and `scope` (spaces between scopes). |
| `TokenInfo` | struct | Public fields `client_id`, `resource_owner_id`, `scopes`, `expires_at` and `revoked` (always `false` for successful introspection). |
| `Doorkeeper::new()` | constructor | Empty in-memory provider. Also implements `Default`. |
| `register_client(id, secret, redirect_uris, scopes)` | method | Validate and store a client. Returns a copy of the registered `Client`. |
| `client(&self, id)` | method | Look up a registered client by id. |
| `authorize(client_id, redirect_uri, scopes, resource_owner_id, code_challenge, now)` | method | Issue a single-use authorization code valid for 600 time units. Returns the code string. |
| `exchange_code(code, client_id, client_secret, redirect_uri, code_verifier, now)` | method | Exchange a code for a bearer token pair. |
| `client_credentials(client_id, client_secret, scopes, now)` | method | Issue a token pair for a confidential client. |
| `refresh(refresh_token, client_id, client_secret, now)` | method | Rotate a refresh token into a new token pair and revoke the old access token. |
| `revoke(&mut self, token)` | method | Mark a known access token revoked and return `true`; unknown tokens return `false`. Repeated revokes keep returning `true`. |
| `introspect(&self, token, now)` | method | Return `TokenInfo` for an active token, or an error for unknown, revoked or expired tokens. |
| `OAuthError` | enum | `InvalidClient`, `UnauthorizedClient`, `InvalidRedirectUri`, `InvalidScope`, `InvalidGrant`, `InvalidRefreshToken`, `Expired` and `Revoked`. |

## Behaviour notes

- Client registration rejects a blank id, an empty redirect URI list, an empty scope list, any blank redirect URI or scope entry, and a duplicate id, all with `InvalidClient`. An empty secret creates a public client. Redirect URIs and scopes compare exactly as strings.
- `authorize` requires a known client, an exact redirect URI match, a non-empty scope list where every scope is allowed by the client, a non-blank resource owner id and a non-blank PKCE challenge when one is supplied. A blank owner or challenge returns `InvalidGrant`. Failed validation does not consume the code counter. Codes live for 600 time units; time uses saturating addition so very large `now` values do not overflow.
- `exchange_code` authenticates the client (wrong secret or unknown client returns `InvalidClient`) before reading the code. Unknown codes, reused codes, a code issued to another client, or a redirect URI that differs from the one recorded at authorization return `InvalidGrant`. A code at or past `expires_at` returns `Expired`. When authorization recorded a challenge, `code_verifier` must be `Some` with the exact same string; without a recorded challenge the verifier is ignored. The code is marked used only after every check passes.
- The PKCE method is plain only: the verifier equals the stored challenge. S256 is not implemented.
- `client_credentials` requires a confidential client with the right secret. Passing an empty scope list grants all client scopes; a non-empty list must be a subset of them and is kept in request order. A public client returns `UnauthorizedClient`.
- `refresh` requires client credentials that match the client that owns the token. An unknown client or wrong secret returns `InvalidClient`; a refresh token from another client returns `InvalidRefreshToken`. A rotated or revoked record returns `Revoked`. The refresh record uses the same lifetime as the access token issued with it, so a refresh at or after `expires_at` returns `Expired`. A successful refresh revokes the old access token and preserves owner and scopes.
- Access tokens live for 3,600 time units with saturating expiry arithmetic. `introspect` checks revocation before expiry, so a revoked token returns `Revoked` even after its expiry time.
- Tokens and codes are predictable counters (`code-1`, `tok-2`, `ref-2` share one counter) for tests and local use, not cryptographically random secrets.

## Errors and edge cases

`OAuthError` implements `Display` and `std::error::Error`:

| Variant | Message | When it occurs |
|---|---|---|
| `InvalidClient` | `invalid client` | Missing or duplicate registration id, blank client fields, wrong secret, unknown client. |
| `UnauthorizedClient` | `client is not allowed this grant` | A public client calls `client_credentials`. |
| `InvalidRedirectUri` | `redirect uri is not registered` | Authorization redirect URI is not registered for the client. |
| `InvalidScope` | `scope is not allowed` | Empty scope list on authorization, or a scope outside the client's allowed list. |
| `InvalidGrant` | `invalid grant` | Unknown or reused code, client/redirect mismatch, missing or wrong PKCE verifier, blank owner or challenge, or unknown token in `introspect`. |
| `InvalidRefreshToken` | `invalid refresh token` | Unknown refresh token or one owned by another client. |
| `Expired` | `token or code has expired` | `now` is at or past the stored expiry for a code, token or refresh record. |
| `Revoked` | `token has been revoked` | Token or refresh record was revoked, including reuse after rotation. |

No method panics on bad input or extreme timestamps. Expiry boundaries are inclusive: `now == expires_at` is expired. Re-registering after a failed registration works because failed attempts store nothing.

## Examples

Run the authorization code flow with plain PKCE:

```rust
use doorkeeper::{Doorkeeper, OAuthError};

let mut server = Doorkeeper::new();
server
    .register_client("app", "secret", &["https://app.test/cb"], &["read", "write"])
    .unwrap();
let code = server
    .authorize("app", "https://app.test/cb", &["read"], "user-1", Some("challenge"), 10)
    .unwrap();
assert_eq!(
    server.exchange_code(&code, "app", "secret", "https://app.test/cb", Some("wrong"), 11),
    Err(OAuthError::InvalidGrant)
);
let tokens = server
    .exchange_code(&code, "app", "secret", "https://app.test/cb", Some("challenge"), 11)
    .unwrap();
assert_eq!(tokens.scope, "read");
assert_eq!(server.exchange_code(&code, "app", "secret", "https://app.test/cb", Some("challenge"), 12), Err(OAuthError::InvalidGrant));
let info = server.introspect(&tokens.access_token, 12).unwrap();
assert_eq!(info.resource_owner_id.as_deref(), Some("user-1"));
```

Rotate a refresh token:

```rust
use doorkeeper::{Doorkeeper, OAuthError};

let mut server = Doorkeeper::new();
server
    .register_client("app", "secret", &["https://app.test/cb"], &["read"])
    .unwrap();
let first = server.client_credentials("app", "secret", &["read"], 100).unwrap();
let refresh = first.refresh_token.unwrap();
let second = server.refresh(&refresh, "app", "secret", 200).unwrap();
assert_eq!(server.introspect(&first.access_token, 201), Err(OAuthError::Revoked));
assert!(server.introspect(&second.access_token, 201).is_ok());
assert_eq!(server.refresh(&refresh, "app", "secret", 201), Err(OAuthError::Revoked));
```

## Divergences and limits

- In-memory storage only; no database models, Rails controllers, routes, migrations or token secrets.
- Predictable counter token values are not production-safe.
- No implicit, password, device or token-exchange grants, no S256 PKCE, no dynamic client registration, consent screens, scopes registry or cleanup of expired records.
- Zero runtime dependencies. MSRV 1.85.

## Tests

```sh
cargo test -p doorkeeper --all-features
```

Tests cover client validation, public and confidential clients, authorization errors, PKCE checks, code reuse and expiry boundaries, access token expiry, redirect URI matching, client credentials, public client refresh, refresh rotation and ownership, revocation, introspection errors, saturation at large timestamps and error display.

## License

MIT.

[port-repo]: https://github.com/Bindles/doorkeeper
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/doorkeeper
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/doorkeeper-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
