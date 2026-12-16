# jwt-auth

JSON Web Token authentication for Rust, shaped like the Ruby [`jwt`](https://github.com/jwt/ruby-jwt)
and [`knock`](https://github.com/nsarno/knock) gems.

**Ports:** `jwt` / `knock` (HS256, HS384 and HS512 compact tokens, claim
validation, revocation list and an optional axum bearer extractor).

Part of the rails-ports workspace (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

Path dependency inside this workspace:

```toml
[dependencies]
jwt-auth = { path = "crates/jwt-auth" }
serde_json = "1"
```

Enable the optional axum bearer extractor:

```toml
[dependencies]
jwt-auth = { path = "crates/jwt-auth", features = ["axum"] }
axum = "0.8"
```

Not on crates.io yet.

## Quick start

```rust
use jwt_auth::{Algorithm, JwtConfig};
use serde_json::json;

fn main() -> Result<(), jwt_auth::JwtError> {
    let config = JwtConfig::new(b"super-secret-key")
        .with_algorithm(Algorithm::HS256)
        .with_issuer("auth.example")
        .with_audience("api")
        .require("sub");

    let token = config.encode(&json!({
        "sub": "user-1",
        "role": "admin",
        "iss": "auth.example",
        "aud": ["api", "mobile"],
        "exp": 1_900_000_000_i64,
    }))?;

    let decoded = config.decode_at(&token, 1_800_000_000)?;
    assert_eq!(decoded.claim("sub"), Some(&json!("user-1")));
    assert_eq!(decoded.header().alg, Algorithm::HS256);
    assert_eq!(decoded.header().typ.as_deref(), Some("JWT"));
    Ok(())
}
```

Revocation checks the `jti` claim, so tokens without `jti` cannot be revoked.
The axum extractor reads a `JwtAuth` extension and a bearer token:

```rust,ignore
use axum::{Extension, Router, routing::get};
use jwt_auth::{AuthenticatedToken, JwtAuth, JwtConfig, JwtError};
use serde_json::json;

let config = JwtConfig::new(b"super-secret-key");
let token = config
    .encode(&json!({"sub": "user-1", "jti": "token-1"}))
    .unwrap();
let auth = JwtAuth::new(config);
auth.revoke("token-1", None);
assert_eq!(auth.verify(&token, 0), Err(JwtError::Revoked));

let app: Router = Router::new()
    .route("/me", get(|token: AuthenticatedToken| async move {
        format!("{:?}", token.claims())
    }))
    .layer(Extension(auth));
```

## API

| Item | Purpose |
|---|---|
| `Algorithm` | `HS256`, `HS384`, `HS512`; `name()` and `from_name(&str)`. |
| `Header` | `alg`, optional `typ` and `kid`; `Header::new(alg)` sets `typ = "JWT"`. |
| `JwtConfig::new(secret)` | HS256, zero leeway, no expected issuer/audience/required claims. |
| `.with_algorithm(alg)` / `.with_leeway(secs)` | Configure signing algorithm; negative leeway clamps to 0. |
| `.with_issuer(iss)` / `.with_audience(aud)` / `.require(claim)` | Add claim validation rules; `require` preserves order. |
| `.encode(&claims)` / `.encode_with_header(&claims, &header)` | Sign an object payload; header algorithm must match the config. |
| `.decode(&token)` / `.decode_at(&token, now)` | Verify and parse using current time or an explicit Unix time in seconds. |
| `.decode_at_with_revocations(&token, &list, now)` | Same, plus `jti` revocation check. |
| `DecodedToken` | `header()`, `claims()`, `claim(name)`, `into_claims()`. |
| `RevocationList` | `revoke(jti, Option<exp>)`, `is_revoked`, `is_revoked_at`, `prune(now)`, `len`, `is_empty`, `clear`. |
| `JwtError` | `InvalidKey`, `InvalidToken`, `InvalidAlgorithm`, `InvalidSignature`, `InvalidClaims`, `Json`, `MissingRequiredClaim`, `Expired`, `Immature`, `InvalidIssuer`, `InvalidAudience`, `Revoked`. |
| `JwtAuth` (feature `axum`) | Cloneable config + revocation state; `verify`, `decode_token`, `revoke`, `is_revoked`, `prune_revocations`. |
| `AuthenticatedToken` (feature `axum`) | `FromRequestParts` bearer extractor; `header()`, `claims()`, `claim()`, `into_claims()`. |

## Behaviour

- Tokens are JWS compact serialization:
  `base64url(header).base64url(claims).base64url(signature)`. Base64url is
  unpadded, URL-safe and canonical; padding, `+`/`/` and non-canonical trailing
  bits are rejected with `InvalidToken`.
- The signature is HMAC-SHA256, HMAC-SHA384 or HMAC-SHA512 over
  `"<header>.<claims>"`, compared in constant time over the full MAC.
- `encode` writes the header `{"alg":"HS256","typ":"JWT"}` (or `HS384` /
  `HS512`) and requires a non-empty secret (`InvalidKey`) and an object payload
  (`InvalidClaims`). No `iat` is added automatically. `encode_with_header`
  checks that the supplied header's `alg` matches the configured algorithm.
- Decode order: three non-empty segments and strict base64url; header JSON
  object; algorithm name and match against the config; claims segment and
  claims JSON object; signature verification; claim validation. A malformed
  header or header `typ`/`kid` that is not a string gives `InvalidToken`;
  missing, unknown or mismatched `alg` gives `InvalidAlgorithm`; invalid claims
  JSON or non-object claims gives `Json`.
- Claim checks run in this order and stop at the first failure: required claims
  in registration order, `exp`, `nbf`, `iat`, `iss`, `aud`, then `jti` when a
  revocation list is supplied. `exp` and `nbf` must be JSON integers, leeway is
  applied in seconds, and a token exactly at `exp + leeway` or
  `now + leeway == nbf` is accepted. `iat` is type-checked only.
- `iss` must be a string when present; with an expected issuer it must match,
  otherwise `InvalidIssuer`. `aud` must be a string or an array of strings;
  when an expected audience is configured, the claim must contain it or
  `InvalidAudience` is returned. Without an expected audience any string or
  array of strings passes (an empty array is allowed).
- `jti` is checked only by `decode_at_with_revocations` and the axum extractor;
  it must be a string when present. Tokens without `jti` cannot be revoked.
  Revocation entries may be permanent (`None`) or expire at `Some(exp)`:
  `is_revoked_at` is true while `now < exp`; `prune(now)` removes entries with
  `Some(exp) <= now` and returns the count removed.
- Axum extractor: reads `JwtAuth` from request extensions and an
  `Authorization: Bearer <token>` header (scheme case-insensitive, surrounding
  whitespace trimmed). Missing/malformed header, missing extension or invalid
  token returns `401 Unauthorized` with `WWW-Authenticate: Bearer` and body
  `unauthorized`.

## Divergences and limits

- **HS algorithms only.** There is no RSA, ECDSA or EdDSA signing, no JWK/JWKS
  key lookup by `kid`, no `none` algorithm and no JWE encryption. The backlog
  note for `jwt / knock` mentions HS/RS; this crate deliberately ships the HS
  family first using the workspace HMAC dependencies.
- **No `typ` enforcement.** `typ` is parsed and preserved as an optional string
  but is not required to equal `JWT`.
- **Caller-managed revocation.** There is no shared database or automatic
  cleanup loop; callers own the `RevocationList` and decide when to call
  `prune`. The axum `JwtAuth` keeps its list in memory behind a lock.
- **No login or token issuance policy.** Refresh tokens, password checks,
  scopes and key rotation are outside this crate.
- **Unknown header fields are ignored on decode.** Only `alg`, `typ` and `kid`
  are exposed on `Header`.
- `JwtConfig` has a custom `Debug` that redacts the secret.
- The secret is any non-empty byte string; an empty key is `InvalidKey` for
  both encoding and decoding.

## Tests

```sh
cargo fmt -p jwt-auth
cargo clippy -p jwt-auth --all-targets --all-features --locked --offline -- -D warnings
cargo test -p jwt-auth --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/jwt-auth
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jwt-auth
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jwt-auth-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
