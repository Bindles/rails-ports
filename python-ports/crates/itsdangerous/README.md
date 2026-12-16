# itsdangerous

Signed values, timestamps and timed URL-safe serializers for Rust, shaped like
Python's itsdangerous package.

**Ports:** itsdangerous (PyPI: `itsdangerous`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
itsdangerous = { path = "../python-ports/crates/itsdangerous" }
serde_json = "1"
```

Dependencies: `hmac`, `sha1`, `sha2`, `base64`, `serde_json`, `thiserror`.

## Quick start

```rust
use itsdangerous::{ItsdangerousError, Signer, TimestampSigner, URLSafeTimedSerializer};
use serde_json::json;

fn main() -> Result<(), ItsdangerousError> {
    // Sign and verify a value.
    let signer = Signer::new(b"secret-key", b"salt");
    let signed = signer.sign(b"remember=me")?;
    assert_eq!(signer.unsign(&signed)?, b"remember=me");

    // Add a timestamp and check the age.
    let stamps = TimestampSigner::new(b"secret-key", b"salt");
    let signed = stamps.sign_at(b"session-1", 1_700_000_000)?;
    assert_eq!(stamps.unsign_at(&signed, 1_700_000_030, Some(60))?, b"session-1");

    // Expiring JSON tokens (for example for reset links).
    let ser = URLSafeTimedSerializer::new(b"secret-key", b"salt");
    let token = ser.dumps_at(&json!({ "user": 42 }), 1_700_000_000)?;
    assert_eq!(ser.loads(&token, 1_700_000_030, Some(60))?, json!({ "user": 42 }));
    Ok(())
}
```

## API

| Item | Methods | Purpose |
|---|---|---|
| `Algorithm` | `Sha1` (default), `Sha256`, `Sha512`, `as_str()` | Digest for key derivation and HMAC |
| `Signer` | `new`, `with_digest`, `digest`, `derive_key`, `signature`, `sign`, `unsign` | `<value>.<signature>` signing |
| `TimestampSigner` | `new`, `with_digest`, `digest`, `signer`, `sign_at`, `unsign_at`, `timestamp_of` | `<value>.<timestamp>.<signature>` with age checks |
| `URLSafeSerializer` | `new`, `with_digest`, `dumps`, `loads` | Signed compact JSON |
| `URLSafeTimedSerializer` | `new`, `with_digest`, `signer`, `dumps`, `dumps_at`, `loads` | Timed, expiring JSON tokens |
| `ItsdangerousError` | `InvalidValue`, `BadSignature`, `Expired { age, max_age }`, `BadPayload` | Error type (`std::error::Error`) |

## Behaviour

- Key derivation is itsdangerous `django-concat`:
  `derived = digest(salt || b"signer" || secret_key)`.
- A signature is `HMAC(digest, derived_key, value)` in URL-safe base64 with no
  `=` padding. `Signer::signature` returns it; `Signer::sign` returns
  `<value>.<signature>`.
- Verification decodes the provided signature and compares it with the
  expected MAC without an early exit (constant-time comparison). Base64url
  decoding is strict: padding and non-canonical encodings with non-zero
  trailing bits are rejected as `BadSignature`.
- `Signer::sign` and `TimestampSigner::sign_at` accept only UTF-8 values
  without `.`. `unsign` splits at the last dot.
- Timestamps are non-negative Unix seconds (`i64`), stored as 8 big-endian
  bytes in unpadded base64url. `sign_at` returns
  `<value>.<timestamp_b64>.<signature>`, where the signature covers
  `value.timestamp_b64`. A non-canonical timestamp encoding with non-zero
  trailing bits fails with `BadSignature`, even when its signature is valid.
- `unsign_at(signed, now, max_age)`: `age = now - timestamp` (saturating).
  With `Some(max)`, the value is valid while `age <= max` and returns
  `Expired { age, max_age }` when `age > max`. `None` skips the age check.
  Future timestamps (`age < 0`) are accepted.
- `URLSafeSerializer::dumps` signs compact JSON (`serde_json::to_string`).
  `loads` verifies the signature and parses JSON; invalid JSON is
  `BadPayload`.
- `URLSafeTimedSerializer` encodes compact JSON as unpadded base64url, then
  signs that text with `TimestampSigner`. `loads(signed, now, max_age)`
  verifies, checks expiry and decodes JSON. Any JSON value works, including
  numbers with decimal points.

### Pinned examples

```text
Signer::new(b"secret-key", b"salt").sign(b"value")
  -> value.geAJKrsRVhs176yze8gV1Uj0DLI

TimestampSigner::new(b"secret-key", b"salt").sign_at(b"value", 1_700_000_000)
  -> value.AAAAAGVT8QA.DGIIcii6wKJFDvh94ky0031v-Ro

URLSafeTimedSerializer::new(b"secret-key", b"salt").dumps_at(&json!({"a": 1}), 1_700_000_000)
  -> eyJhIjoxfQ.AAAAAGVT8QA.VlLRxb_0brgPBaMbDegeXWoftRo
```

## Divergences from Python itsdangerous

- Python raises exceptions; this crate returns `Result<_, ItsdangerousError>`.
- `URLSafeSerializer` signs compact JSON text directly and does not base64 or
  zlib encode the payload. JSON text containing a dot (floats, dotted strings)
  is rejected with `InvalidValue`. Use `URLSafeTimedSerializer` or encode the
  JSON yourself for such values.
- `URLSafeTimedSerializer` base64url-encodes the JSON payload without padding
  before signing, so arbitrary JSON is safe; padded payloads are not accepted
  on load.
- Signatures and payloads are unpadded base64url; padded signatures are
  rejected.
- Timestamps are limited to `0..=i64::MAX`; larger 8-byte values fail
  verification with `BadSignature`.
- `with_digest` exposes SHA-1, SHA-256 and SHA-512 directly; Python selects
  digests through `hashlib` names.

## Limits

- No payload compression.
- No key rotation (`Key`), fallback signers, or signer chaining.
- No `load_payload` keyword arguments or payload encoders other than compact
  JSON.
- No network or clock access except `URLSafeTimedSerializer::dumps`, which
  reads the system clock for the current Unix time.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/itsdangerous cargo test -p itsdangerous --all-features --locked --offline
```

The suite (31 integration tests plus 5 doctests) covers SHA-1/SHA-256/SHA-512
vectors, unpadded base64url encoding, non-canonical trailing-bit rejection for
signatures and timestamps, tampering, key/salt/digest mismatches, timestamps
and TTL boundaries, URL-safe JSON serializers, load errors, the system-clock
path and error formatting.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/itsdangerous
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/itsdangerous
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/itsdangerous-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
