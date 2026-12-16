# fernet

Authenticated symmetric tokens following the Fernet specification
(AES-128-CBC + HMAC-SHA256), shaped like Python's
`cryptography.fernet.Fernet`.

**Ports:** cryptography.fernet (PyPI: `cryptography`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
fernet = { path = "../python-ports/crates/fernet" }
```

Dependencies: `aes`, `cbc`, `hmac`, `sha2`, `base64`, `getrandom`,
`thiserror`.

## Quick start

```rust
use fernet::{Fernet, FernetError};

fn main() {
    // 32 random bytes as URL-safe base64 with padding (44 characters).
    let key = Fernet::generate_key().unwrap();
    let fernet = Fernet::new(&key).unwrap();

    // encrypt_at fixes the timestamp; encrypt uses the current Unix time.
    let token = fernet.encrypt_at(b"secret message", 1_700_000_000).unwrap();
    assert_eq!(fernet.extract_timestamp(&token).unwrap(), 1_700_000_000);

    // 100 seconds old with a 300 second TTL: valid.
    assert_eq!(
        fernet.decrypt_at(&token, Some(300), 1_700_000_100).unwrap(),
        b"secret message"
    );
    // 301 seconds old: expired. Age == TTL is still valid.
    assert_eq!(
        fernet.decrypt_at(&token, Some(300), 1_700_000_301),
        Err(FernetError::Expired)
    );
    // Negative TTLs are rejected.
    assert_eq!(
        fernet.decrypt_at(&token, Some(-1), 1_700_000_000),
        Err(FernetError::InvalidTtl)
    );

    // Fresh token with the current time, no TTL.
    let live = fernet.encrypt(b"live").unwrap();
    assert_eq!(fernet.decrypt(&live).unwrap(), b"live");
}
```

## API

| Item | Description |
|---|---|
| `Fernet::generate_key() -> Result<String, FernetError>` | 32 random bytes from the OS RNG, URL-safe base64 with `=` padding. |
| `Fernet::new(key: &str) -> Result<Fernet, FernetError>` | Build a cipher from a padded or unpadded URL-safe base64 key that decodes to exactly 32 bytes. |
| `Fernet::encrypt(&self, plaintext: &[u8])` | Encrypt with the current Unix time (seconds) and a fresh IV. |
| `Fernet::encrypt_at(&self, plaintext: &[u8], timestamp: u64)` | Encrypt with an explicit timestamp and a fresh random IV. |
| `Fernet::decrypt(&self, token: &str)` | Verify and decrypt without a TTL check. |
| `Fernet::decrypt_at(&self, token: &str, ttl: Option<i64>, now: u64)` | Verify, decrypt, then check `now.saturating_sub(timestamp) > ttl`. |
| `Fernet::extract_timestamp(&self, token: &str)` | Verify structure, version and HMAC, then return the timestamp without decrypting. |
| `decrypt_any_key(&[Fernet], token: &str)` | Try keys in order, return the first plaintext that decrypts (small `MultiFernet` replacement). |
| `FernetError` | `InvalidKey(String)`, `InvalidToken`, `InvalidTtl`, `Expired`, `Encryption(String)`, `Random(String)`; implements `std::error::Error`. |

`Fernet` implements `Clone` and `Send + Sync`. Its `Debug` output is redacted
(`Fernet { .. }`) so keys do not leak into logs.

## Behaviour

### Key

A key is 32 bytes: the first 16 bytes are the HMAC-SHA256 signing key and the
last 16 bytes are the AES-128-CBC encryption key. `Fernet::new` decodes
URL-safe base64 with or without `=` padding; a bad alphabet, bad padding,
non-canonical trailing bits or a decoded length other than 32 bytes returns
`InvalidKey`. `generate_key` produces the padded 44-character form, as Python
does.

### Token

After URL-safe base64 decoding, a token is:

```
0x80 | timestamp (8 bytes, big-endian u64) | IV (16 bytes) | ciphertext | HMAC-SHA256 (32 bytes)
```

- `ciphertext` is AES-128-CBC with PKCS#7 padding of the plaintext under the
  encryption key and the IV. Every plaintext, including the empty one, gives
  at least one 16-byte ciphertext block.
- `HMAC-SHA256` is computed with the signing key over every preceding byte
  (`version | timestamp | IV | ciphertext`). It is verified in constant time
  before anything is decrypted.
- Encoding uses standard URL-safe base64 **with** `=` padding (for example
  73 raw bytes become 100 characters ending in `==`), matching Python's
  `urlsafe_b64encode`. Decoding accepts both padded and unpadded base64 and
  rejects non-canonical trailing bits; keys follow the same strict decoding.

### Decryption checks

`decrypt_at` runs these checks in order:

1. A negative `ttl` returns `InvalidTtl`.
2. Base64 decoding; any invalid character, padding error or non-zero trailing
   bit returns `InvalidToken`.
3. Length must be at least 73 bytes (25-byte header + one ciphertext block +
   32-byte HMAC) and the ciphertext length must be a positive multiple of 16.
4. Version byte must be `0x80`.
5. HMAC-SHA256 must match (constant-time comparison).
6. AES-128-CBC decryption and PKCS#7 unpadding must succeed.
7. If `ttl` is `Some(m)`: `age = now.saturating_sub(timestamp)`; if
   `age > m as u64`, return `Expired`. `age == ttl` is valid, and timestamps
   in the future (`timestamp > now`) are allowed as clock skew.

`extract_timestamp` runs checks 2–5 only and returns the timestamp; it does not
decrypt, so a correctly signed token with bad ciphertext padding still yields
its timestamp.

`encrypt` reads the system clock; a clock before the Unix epoch returns
`Encryption`. RNG failures return `Random`.

## Interoperability

The token format is the Fernet spec, so tokens interoperate with Python's
`cryptography.fernet.Fernet`:

- The test suite embeds a token produced by Python `cryptography` 50.0.2
  (`Fernet(key).encrypt_at_time(b"hello fernet", 1_700_000_000)`) and decrypts
  it, in both padded and unpadded form.
- A fully deterministic vector built independently with Python AES-CBC and
  HMAC-SHA256 (key bytes `0x00..=0x1f`, timestamp `1_700_000_000`, IV
  `0x00..=0x0f`) is pinned byte for byte.
- Tokens produced by this crate were also decrypted with Python
  `cryptography` 50.0.2 during development (that live check is not part of
  the offline test suite).

## Divergences and limits

- **Expired variant.** Python's `cryptography` raises `InvalidToken` for
  expired tokens; this port returns `FernetError::Expired`.
- **Unsigned timestamps.** Timestamps are `u64` seconds; pre-epoch timestamps
  are not representable (`encrypt_at` takes `u64`).
- **Unpadded input accepted.** Decoding accepts unpadded base64 tokens and
  keys; Python's `Fernet` requires padded tokens. Encoding always emits
  padding, like Python.
- **No `MultiFernet` type.** Use `decrypt_any_key(&keys, token)` to try keys
  in order (no re-encryption-on-rotation helper).
- **No key or plaintext zeroization.** The `zeroize` dependency is not used,
  so key bytes and decrypted buffers are not wiped when dropped.
- **No token size limit.** A very large token string is base64-decoded into
  memory before its length is checked.
- **Not async.** The API is synchronous and CPU-bound; call it from a
  blocking task in async servers.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/fernet cargo test -p fernet --all-features --locked --offline
```

20 integration tests plus 2 doctests cover key parsing and generation, round
trips for lengths 0 to 65,537 and arbitrary binary data, token layout checked
independently with raw HMAC/AES primitives, base64 padding patterns,
non-canonical trailing-bit rejection for keys and tokens, the Python
`cryptography` token and deterministic fixed vector, bit-flip tampering at
every byte of a token, malformed base64, correctly signed tokens with bad
version/length/padding, wrong keys, TTL boundaries, future timestamps, huge
TTLs, `extract_timestamp`, `decrypt_any_key`, and error formatting.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/fernet
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/fernet
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/fernet-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
