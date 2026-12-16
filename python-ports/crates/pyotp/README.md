# pyotp

HOTP and TOTP one-time passwords, `otpauth://` provisioning URIs and random
base32 secrets, shaped like PyOTP.

**Ports:** PyOTP (PyPI: `pyotp`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
pyotp = { path = "../python-ports/crates/pyotp" }
```

Dependencies: `hmac`, `sha1`, `sha2`, `getrandom`, `thiserror` (`base64` is
frozen in the workspace manifest and unused at present).

## Quick start

```rust
use pyotp::{Algorithm, Hotp, Totp};

fn main() {
    // RFC 6238 test secret: ASCII "12345678901234567890".
    let totp = Totp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
    assert_eq!(totp.at(59), "287082");
    assert!(totp.verify("287082", 59));
    assert!(!totp.verify("287082", 90));

    let totp8 = Totp::builder("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
        .digits(8)
        .interval(30)
        .algorithm(Algorithm::Sha1)
        .build()
        .unwrap();
    assert_eq!(totp8.at(59), "94287082");
    assert_eq!(
        totp8.provisioning_uri("alice@example.com", Some("Acme")),
        "otpauth://totp/Acme%3Aalice%40example.com?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Acme&digits=8"
    );

    let hotp = Hotp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
    assert_eq!(hotp.at(1), "287082");
    assert!(hotp.verify(" 287082 ", 1));

    let secret = pyotp::random_base32(32).unwrap();
    let fresh = Totp::new(&secret).unwrap();
    let code = fresh.at(1_700_000_000);
    assert!(fresh.verify(&code, 1_700_000_000));
}
```

## API

| Item | Purpose |
|---|---|
| `Algorithm { Sha1, Sha256, Sha512 }` | HMAC hash choice; `name()` returns `SHA1`, `SHA256`, `SHA512`. |
| `PyotpError` | Error type: `InvalidBase32(String)`, `InvalidDigits(u32)`, `InvalidPeriod(u64)`, `InvalidLength`, `Random(String)`. |
| `Totp::new(secret)` | TOTP with 6 digits, 30 second step, HMAC-SHA-1. |
| `TotpBuilder` | Returned by `Totp::builder(secret)`; `.digits(u32)`, `.interval(u64)`, `.algorithm(Algorithm)`, `.build() -> Result<Totp, PyotpError>`. |
| `Totp::builder(secret)` | Entry point for the custom TOTP builder. |
| `Totp::at(unix_seconds)` | Code for the time step `unix_seconds / interval`. |
| `Totp::verify(code, unix_seconds)` | True when `code` matches that exact time step. |
| `Totp::provisioning_uri(name, issuer)` | `otpauth://totp/...` URI. |
| `Totp::digits()`, `interval()`, `algorithm()`, `secret()` | Accessors. |
| `Hotp::new(secret)` | Counter-based OTP with 6 digits and HMAC-SHA-1 by default. |
| `HotpBuilder` | Returned by `Hotp::builder(secret)`; `.digits(u32)`, `.algorithm(Algorithm)`, `.build() -> Result<Hotp, PyotpError>`. |
| `Hotp::builder(secret)` | Entry point for the custom HOTP builder. |
| `Hotp::at(counter)` | Code for an 8-byte big-endian counter. |
| `Hotp::verify(code, counter)` | True when `code` matches the counter. |
| `Hotp::digits()`, `algorithm()`, `secret()` | Accessors. |
| `random_base32(length)` | Random base32 secret of `1..=1024` characters from `A-Z2-7`. |

## Behaviour

- **Secrets.** Input is normalized: ASCII whitespace and `=` characters are
  removed, ASCII letters are uppercased. The alphabet is RFC 4648 base32
  (`A-Z2-7`). `secret()` returns the normalized form.
- **Decoding.** Unused trailing bits (1 to 4) are ignored. Truncated groups
  (length modulo 8 of 1, 3 or 6), unknown characters, and secrets that decode
  to zero bytes return `PyotpError::InvalidBase32`.
- **Validation.** Builder `build()` checks digits (`6..=10`), then interval
  (`>= 1`), then the secret. Invalid values return `InvalidDigits`,
  `InvalidPeriod` or `InvalidBase32`.
- **Codes.** RFC 4226 dynamic truncation over HMAC-SHA1/SHA256/SHA512 with the
  8-byte big-endian counter `floor(unix_seconds / interval)`; codes are
  zero-padded to `digits` characters.
- **Verification.** `verify` trims surrounding whitespace, requires exactly
  `digits` ASCII digits and compares in constant time. There is no drift
  window: check neighbouring time steps or counters yourself.
- **Provisioning URI.** `otpauth://totp/<label>?<query>`. The label is
  `"{issuer}:{name}"` when `issuer` is `Some` and non-empty, otherwise `name`.
  Label and query values percent-encode everything outside `A-Za-z0-9-_.~`
  with uppercase hex escapes over UTF-8 bytes. Query order is `secret`,
  `issuer` (only when given and non-empty), `algorithm` (`SHA256`/`SHA512`,
  omitted for SHA-1), `digits` (omitted for 6), `period` (omitted for 30). The
  secret itself is not percent-encoded.
- **Random secrets.** `random_base32(length)` returns `length` characters
  chosen uniformly from the 32-character base32 alphabet using bytes from
  `getrandom`; `length` 0 or above 1024 returns `InvalidLength`; an OS failure
  returns `Random`.

### Drift window example

`verify` checks one exact time step. Check neighbouring steps yourself when
clients may have clock drift:

```rust
fn main() {
    let totp = pyotp::Totp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
    let code = "287082"; // valid for step 59 / 30 = 1
    let now = 60u64;     // next step
    let window = [-1i64, 0, 1].iter().any(|offset| {
        let time = if *offset < 0 {
            now.saturating_sub(totp.interval())
        } else {
            now + totp.interval() * (*offset as u64)
        };
        totp.verify(code, time)
    });
    assert!(window);
}
```

### Divergences and limits

- Time is always passed in (`u64` Unix seconds); there is no `now()` helper and
  no built-in clock.
- No HOTP provisioning helper and no `totp`-type switch; URIs always use
  `totp`.
- `random_base32` lengths whose base32 form is truncated (length modulo 8 of
  1, 3 or 6) are generated as specified, but a length of 1 decodes to zero
  bytes and cannot build a `Totp`/`Hotp`; lengths 3 and 6 modulo 8 are
  rejected as truncated groups. Use lengths such as 16, 20 or 32 for secrets.
- Non-ASCII digits (for example full-width digits) never verify.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/pyotp cargo test -p pyotp --all-features --locked --offline
```

The test suite checks all RFC 4226 counters 0 to 9, all RFC 6238 SHA-1,
SHA-256 and SHA-512 vectors, time step boundaries, digits and interval
validation, base32 normalization and errors, verification edge cases
(including Unicode surrounding whitespace and a drift-window scan),
provisioning URIs and random secrets.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/pyotp
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pyotp
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pyotp-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
