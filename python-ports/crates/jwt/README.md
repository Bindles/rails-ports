# jwt

JSON Web Tokens (HS256, HS384, HS512) with HMAC signing and claim validation,
shaped like PyJWT.

**Ports:** PyJWT (PyPI: `PyJWT`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
jwt = { path = "../python-ports/crates/jwt" }
serde_json = "1"
```

Dependencies: `hmac`, `sha2`, `base64`, `serde_json`, `thiserror` (`serde` is
frozen in the workspace manifest and unused at present).

## Quick start

```rust
use jwt::{decode, encode, Algorithm, Validation};
use serde_json::json;

fn main() {
    let key = b"super-secret-key";
    let claims = json!({
        "sub": "user-1",
        "role": "admin",
        "exp": 1_900_000_000_u64,
        "aud": "api://default",
        "iss": "auth.example",
    });

    // Encode: header is {"alg":"HS256","typ":"JWT"}.
    let token = encode(&claims, key, Algorithm::HS256).unwrap();

    // Decode with the default validation (exp and nbf checked, no leeway).
    let decoded = decode(&token, key, &[Algorithm::HS256]).unwrap();
    assert_eq!(decoded.claims["sub"], "user-1");
    assert_eq!(decoded.header.alg, Algorithm::HS256);

    // Stricter validation: audience, issuer and required claims.
    let validation = Validation::new()
        .audience("api://default")
        .issuer("auth.example")
        .require("sub")
        .leeway(30);
    let decoded = jwt::decode_with_validation(&token, key, &[Algorithm::HS256], &validation).unwrap();
    assert_eq!(decoded.claims["role"], "admin");
}
```

## API

| Item | Description |
|---|---|
| `Algorithm` | `HS256`, `HS384`, `HS512`; `name()`, `from_name(&str) -> Option<Algorithm>`. |
| `JwtError` | `InvalidToken`, `InvalidSignature`, `ExpiredSignature`, `ImmatureSignature`, `InvalidAlgorithm`, `InvalidKey`, `InvalidClaim(String)`, `InvalidAudience`, `InvalidIssuer`, `MissingRequiredClaim(String)`, `Json(String)`. |
| `Header { alg, typ, kid, extra }` | JOSE header. `Header::new(alg)` sets `typ = Some("JWT")`. Unknown fields are kept in `extra: BTreeMap<String, Value>`. |
| `DecodedToken { header, claims }` | Result of a successful decode. `claims` is always a JSON object. |
| `Validation` | `new()`, `leeway(secs)`, `audience(aud)`, `issuer(iss)`, `require(claim)`, `without_exp()`, `without_nbf()`. `Default` equals `new()`. |
| `encode(&claims, key, alg)` | Sign an object payload with the default header. |
| `encode_with_header(&claims, key, &header)` | Sign with a caller-supplied header (uses `header.alg`). |
| `decode(token, key, &[alg])` | Verify with `Validation::new()` and the current time. |
| `decode_with_validation(token, key, &[alg], &validation)` | Verify with explicit options and the current time. |
| `decode_at(token, key, &[alg], &validation, now)` | Deterministic variant that takes the Unix time `now` in seconds. |

## Behaviour

### Token format

- JWS compact serialization:
  `base64url(header) . base64url(claims) . base64url(signature)`.
- Base64url is unpadded (`-` and `_`). Padding (`=`), the standard alphabet
  (`+`, `/`), non-ASCII and non-canonical trailing bits are rejected.
- The signature is `HMAC-SHA256/384/512(key, "<header>.<claims>")` and is
  compared in constant time over the full MAC length.
- `encode` emits the header `{"alg":"HS256","typ":"JWT"}` (or `HS384` /
  `HS512`) with exactly that key order. Claims are serialized compactly with
  object keys in sorted order.
- `encode_with_header` writes `alg`, then `typ` when set, then `kid` when set,
  then `extra` entries in `BTreeMap` order. Entries in `extra` named `alg`,
  `typ` or `kid` are ignored because those fields are typed.
- An empty key is `InvalidKey` in every encode and decode function (checked
  before anything else).

### Decode order

1. Segment count (exactly 3), non-empty header and claims segments, strict
   base64url of the header, header JSON object, `typ`/`kid` strings when
   present. Failures here are `InvalidToken`. A malformed `typ` or `kid` is
   reported before the algorithm allow-list is checked.
2. Header `alg`: must be the string `HS256`, `HS384` or `HS512` and must be in
   the caller's allow-list. Missing, non-string, unknown, `"none"`, or
   unlisted algorithms give `InvalidAlgorithm`. This check runs before the
   claims and signature segments are decoded, so an `alg: "none"` token with an
   empty signature reports `InvalidAlgorithm`, not `InvalidToken`.
3. Strict base64url of the claims and signature segments (`InvalidToken`).
4. HMAC verification (`InvalidSignature`). An empty signature segment with an
   allowed HMAC algorithm is `InvalidSignature`; any well-formed signature of
   the wrong length is also `InvalidSignature`.
5. Claims JSON parsing (`Json` on syntax errors or when the payload is not a
   JSON object).
6. Claim validation in the order below.

### Claim validation order

| Step | Claim | Rule | Error |
|---|---|---|---|
| 1 | `required_claims` | Each listed name must be present, in builder order. Presence is enough, even for `null`. | `MissingRequiredClaim(name)` |
| 2 | `exp` | Must be a JSON integer (not a float, string, bool, null, array or object). If `verify_exp`, expired when `now > exp + leeway`. | `InvalidClaim("exp")`, `ExpiredSignature` |
| 3 | `nbf` | Must be a JSON integer. If `verify_nbf`, immature when `now + leeway < nbf`. | `InvalidClaim("nbf")`, `ImmatureSignature` |
| 4 | `iat` | Must be a JSON integer. Not compared with the clock. | `InvalidClaim("iat")` |
| 5 | `aud` | With an expected audience: a string equal to it, or an array of strings containing it; missing or absent match is `InvalidAudience`. Without an expected audience: a string or an array of strings when present (an empty array is accepted). Other types are `InvalidClaim("aud")`. | `InvalidAudience`, `InvalidClaim("aud")` |
| 6 | `iss` | With an expected issuer: must be a string equal to it. Without one: a string when present. | `InvalidIssuer`, `InvalidClaim("iss")` |
| 7 | `sub`, `jti` | Must be strings when present. | `InvalidClaim("sub")`, `InvalidClaim("jti")` |

- Type checks for `exp`/`nbf` still run when clock verification is disabled
  with `without_exp()` / `without_nbf()`.
- `exp == now + leeway` is valid; `now + leeway == nbf` is valid. A future
  `exp` and a past `nbf` are always accepted. Negative `exp` values are
  expired at `now = 0` unless leeway covers them.
- Numeric date values use `u64`/`i64` JSON integers; comparisons use wide
  integers, so `u64::MAX` and large leeway values do not overflow.
- A claim check failure stops validation; later claims are not examined.

## Divergences from PyJWT

- Only the HMAC family (`HS256`, `HS384`, `HS512`) is implemented. There is no
  RSA, ECDSA, EdDSA, JWK/JWKS support and no automatic key lookup by `kid`.
- Errors are typed `JwtError` values instead of Python exception classes.
  `InvalidToken` covers structural, base64, header-JSON and `typ`/`kid` type
  errors; `Json` covers claims JSON syntax and non-object payloads.
- `encode` emits the header keys in the fixed order `alg`, `typ`, `kid`, then
  sorted extras. `decode` preserves unknown header parameters in
  `Header::extra`.
- `aud` with no expected audience only checks that the claim is a string or an
  array of strings; PyJWT can accept a sequence of acceptable audiences.
- `iss` accepts a single expected issuer string rather than a list.
- `sub`, `jti`, `iat`, `nbf` type checks are always on (PyJWT has separate
  verify switches for some of these).
- `decode` uses the system clock (`SystemTime::now`); tests and deterministic
  callers use `decode_at(..., now)`.
- Leeway is one `u64` applied to both `exp` and `nbf`, with no separate
  per-claim options.

## Limits

- No JWE/encryption, no detached payloads, no unencoded payloads (`b64: false`),
  no critical-header handling and no `typ` enforcement.
- No async key fetching, no clock injection other than `decode_at`, and no
  `validate_aud=False`-style individual disable switches beyond
  `without_exp()` and `without_nbf()`.
- Claims must be a JSON object for both encoding and decoding.
- Non-empty keys of any byte length are accepted (including short keys); key
  quality and rotation are the caller's responsibility.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/jwt cargo test -p jwt --all-features --locked --offline
```

The suite covers independent HMAC vectors for all three algorithms, exact
header JSON, token shape, tampering, wrong keys, allow-list enforcement,
`alg: "none"` handling, malformed and non-canonical base64url, signed
non-object and invalid claims JSON, every claim check and boundary, leeway,
overflow-safe numeric dates, required claims, check order, error messages and
the real-clock wrappers.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/jwt
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jwt
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jwt-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
