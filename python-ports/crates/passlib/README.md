# passlib

PBKDF2 password hashing and verification shaped like passlib's
`pbkdf2_sha256` and `pbkdf2_sha512` handlers, with passlib-compatible hash
strings.

**Ports:** passlib (PyPI: `passlib`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
passlib = { path = "../python-ports/crates/passlib" }
```

Dependencies: `hmac`, `sha2`, `base64`, `getrandom`, `thiserror`.

## Quick start

```rust
use passlib::pbkdf2_sha256::{hash_password, verify_password, verify_and_update};

fn main() {
    // Hash a new password: 29,000 rounds and a fresh 16-byte random salt.
    let hash = hash_password("correct horse").unwrap();
    assert!(hash.starts_with("$pbkdf2-sha256$29000$"));
    assert!(verify_password("correct horse", &hash).unwrap());
    assert!(!verify_password("guess", &hash).unwrap());

    // Verify an old hash and upgrade it when its rounds are below 29,000.
    let old = "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM";
    let (valid, upgraded) = verify_and_update("password", old).unwrap();
    assert!(valid);
    let upgraded = upgraded.expect("old rounds are upgraded");
    assert!(upgraded.starts_with("$pbkdf2-sha256$29000$"));
    assert!(verify_password("password", &upgraded).unwrap());
}
```

## API

| Item | Description |
|---|---|
| `DEFAULT_ROUNDS` | `29_000`; used by `hash_password` and as the update threshold. |
| `PasslibError` | `MalformedHash(String)`, `InvalidRounds(u32)`, `InvalidSalt`, `Random(String)`. Implements `Error`, `Display`, `Clone`, `PartialEq`, `Eq`. |
| `pbkdf2_sha256::hash_password(&str)` | Hash at `DEFAULT_ROUNDS` with a new 16-byte random salt. |
| `pbkdf2_sha256::hash_password_with_rounds(&str, u32)` | Hash at the given rounds with a new random salt. |
| `pbkdf2_sha256::hash_password_with_salt(&str, u32, &[u8])` | Deterministic hash with an explicit salt (4–64 bytes). |
| `pbkdf2_sha256::verify_password(&str, &str)` | Constant-time check; `Ok(false)` for a wrong password. |
| `pbkdf2_sha256::verify_and_update(&str, &str)` | `(valid, Option<new_hash>)`; rehashes valid old-rounds hashes at `DEFAULT_ROUNDS`. |
| `pbkdf2_sha512::hash_password(&str)` | Same as above for PBKDF2-HMAC-SHA512. |
| `pbkdf2_sha512::hash_password_with_rounds(&str, u32)` | SHA-512 variant. |
| `pbkdf2_sha512::hash_password_with_salt(&str, u32, &[u8])` | SHA-512 variant. |
| `pbkdf2_sha512::verify_password(&str, &str)` | SHA-512 variant. |
| `pbkdf2_sha512::verify_and_update(&str, &str)` | SHA-512 variant. |
| `identify(&str) -> Option<&'static str>` | `Some("pbkdf2_sha256")`, `Some("pbkdf2_sha512")`, or `None`, by prefix. |
| `needs_update(&str) -> Result<bool, PasslibError>` | Parses the hash and reports whether its rounds are below 29,000. |

## Behaviour

- **Hash format.** `$pbkdf2-sha256$<rounds>$<salt_ab64>$<checksum_ab64>` or
  `$pbkdf2-sha512$<rounds>$<salt_ab64>$<checksum_ab64>`.
- **Adapted base64 (ab64).** Standard base64 alphabet with `+` replaced by `.`
  and no `=` padding. Encoding uses no padding. Decoding accepts `.` and `+`
  for value 62, `/` for 63, and rejects `=`, URL-safe `-`/`_`, whitespace and
  any other character with `MalformedHash`.
- **PBKDF2.** Standard PBKDF2-HMAC (RFC 8018) with SHA-256 or SHA-512. The
  derived key is 32 bytes for SHA-256 and 64 bytes for SHA-512. The keyed HMAC
  state is initialized once per block and cloned per iteration, avoiding
  per-round temporary allocations in the hot loop.
- **Rounds.** Stored in decimal, valid range `1000..=99_999_999`. A
  syntactically valid number outside the range gives `InvalidRounds(value)`;
  a non-decimal value or a negative/signed number gives `MalformedHash`.
  Decimal values larger than `u32::MAX` are reported as
  `InvalidRounds(u32::MAX)`.
- **Salt.** 16 random bytes from `getrandom` by default. `with_salt` requires
  `4..=64` bytes, otherwise `InvalidSalt`. Hashes whose decoded salt is
  outside `4..=64` bytes are `MalformedHash` when verified.
- **Password bytes.** Passwords are used as UTF-8 bytes without Unicode
  normalization or truncation. Empty passwords are allowed.
- **Verification.** Parses the hash for the module's algorithm, recomputes the
  checksum with the stored salt and rounds, and compares checksums without
  early exit (XOR accumulation over equal-length slices). A wrong password
  returns `Ok(false)`. A hash of the other algorithm, a wrong field count, bad
  base64, or a wrong checksum length returns `MalformedHash`.
- **`verify_and_update`.** Verifies first. A wrong password returns
  `(false, None)` and never rehashes. A valid password with fewer than
  `DEFAULT_ROUNDS` rounds returns `(true, Some(new_hash))` with the same
  algorithm, `DEFAULT_ROUNDS` rounds, and a fresh 16-byte random salt. A valid
  password at or above `DEFAULT_ROUNDS` returns `(true, None)`.
- **`needs_update`.** Accepts either algorithm prefix, fully parses the hash
  (so malformed hashes error), and returns `Ok(true)` when `rounds < 29000`.
- **Errors.** `Random(String)` carries the OS random generator error text; it
  only occurs if `getrandom` fails.

Pinned vector (`password` = `"password"`, salt = `"salt"`, rounds = 1000):

```text
$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM
$pbkdf2-sha512$1000$c2FsdA$r.bFUweFtsxrHGRTOEcxvV7kMu5Un9QvtmlXea2KHFv1neacSPd078QAfVKY.QM8AkHVq2kwXntk7O642DTP7A
```

## Divergences and limits

- Only the two PBKDF2 handlers are ported. There is no bcrypt, argon2, scrypt,
  sha256_crypt, sha512_crypt, `CryptContext`, policy object, pepper handling,
  or hash migration framework.
- Python passlib applies SASLprep normalization to passwords by default; this
  port hashes the raw UTF-8 bytes, so composed and decomposed Unicode forms
  produce different hashes.
- The decoder accepts plain `+` in addition to `.` (both decode to value 62);
  encoders always emit `.`.
- Python passlib's `verify_and_update` also supports a `secret` pepper argument
  and arbitrary external handlers; this port supports neither.
- Decimal round counts above `u32::MAX` saturate to `InvalidRounds(u32::MAX)`
  because the error variant stores a `u32`.
- The upper round bound (99,999,999) is validated without hashing by
  `needs_update`; hashing at that round count is intentionally not exercised
  because it is very slow.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/passlib cargo test -p passlib --all-features --locked --offline
```

The suite covers fixed deterministic vectors for both algorithms computed
independently with Python `hashlib.pbkdf2_hmac`, ab64 `.`/`/`/`+` handling,
empty and Unicode passwords, default format and random salts, rounds and salt
bounds (including the upper round bound through `needs_update`), malformed and
tampered hashes, `identify`, `needs_update`, and `verify_and_update` including
rehash decisions.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/passlib
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/passlib
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/passlib-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
