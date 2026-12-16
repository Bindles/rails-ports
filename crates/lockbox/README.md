# lockbox

Application-level attribute encryption with blind indexes for Rust, shaped
like the Ruby [`lockbox`](https://github.com/ankane/lockbox) gem.

**Ports:** [lockbox](https://github.com/ankane/lockbox) (encryption with AAD
context, blind indexes, key parsing).

Part of the rails-ports workspace (0.1.0). One 32-byte
master key gives you:

- **Authenticated encryption**: AES-256-GCM with a fresh 96-bit nonce per
  message, optional context bound as associated data.
- **Blind indexes**: deterministic, keyed HMAC-SHA256 lookup hashes for
  equality queries without storing the plaintext.
- **Portable keys**: raw bytes or standard base64; `Debug` never prints key
  material.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
lockbox = { path = "crates/lockbox" }
```

## Quick start

```rust
use lockbox::Lockbox;

fn main() -> Result<(), lockbox::LockboxError> {
    let lockbox = Lockbox::generate()?;

    let ciphertext = lockbox.encrypt("secret note")?;
    assert!(ciphertext.starts_with("v1:"));
    assert_eq!(lockbox.decrypt(&ciphertext)?, "secret note");

    let bound = lockbox.encrypt_with_context("secret note", "users.email")?;
    assert_eq!(lockbox.decrypt_with_context(&bound, "users.email")?, "secret note");

    let index = lockbox.blind_index_normalized(" User@Example.com ");
    assert_eq!(index, lockbox.blind_index_normalized("user@example.com"));
    assert_eq!(index.len(), 64);

    // Store the key elsewhere and restore it later.
    let saved = lockbox.key_base64();
    let restored = Lockbox::from_base64(&saved)?;
    assert_eq!(restored.decrypt(&ciphertext)?, "secret note");
    Ok(())
}
```

## API

| Item | Behaviour |
|---|---|
| `Lockbox::generate()` | New random 32-byte key from the OS (`getrandom`). |
| `Lockbox::from_key([u8; 32])` | Build from raw bytes. |
| `Lockbox::from_base64(&str)` | Decode a standard-base64 32-byte key (outer whitespace ignored). |
| `key_base64()` / `key_bytes()` | Export the key (padded base64, 44 characters / 32 bytes). |
| `encrypt(plaintext)` / `decrypt(ciphertext)` | Encrypt/decrypt with no context. Empty string passes through. |
| `encrypt_with_context(plaintext, context)` / `decrypt_with_context(ciphertext, context)` | Same, authenticating `context` as AAD. |
| `blind_index(value)` | HMAC-SHA256 index of the exact value, 64 lowercase hex chars. |
| `blind_index_normalized(value)` | Index of `value.trim().to_lowercase()`. |
| `LockboxError` | `InvalidKey`, `InvalidFormat`, `DecryptionFailed`, `Random`, `EncryptionFailed`. |

## Stored format

Non-empty ciphertexts are:

```text
v1:<standard base64( nonce[12] || ciphertext || GCM tag[16] )>
```

- Decoding requires the exact `v1:` prefix and standard base64 with padding;
  anything else is `InvalidFormat`. A decoded body shorter than 28 bytes is
  also `InvalidFormat`.
- Authentication failures (wrong key, wrong context, tampered nonce/ciphertext/
  tag, or non-UTF-8 plaintext) return `DecryptionFailed`.
- Every encryption uses a fresh random nonce, so encrypting the same plaintext
  twice gives different ciphertexts.
- `encrypt("") == Ok("")` and `decrypt("") == Ok("")`. An empty plaintext is
  not encrypted and carries no context binding, so
  `decrypt_with_context("", any_context)` also returns `Ok("")`.
- `from_base64` requires padded standard base64 that decodes to 32 bytes (44
  characters with one `=`); unpadded, URL-safe or wrong-length keys return
  `InvalidKey`.

## Blind indexes

```text
derived_key = HMAC-SHA256(key = master_key,    data = "lockbox blind index v1")
index       = HMAC-SHA256(key = derived_key,   data = value)  // lowercase hex
```

The derivation is domain separation: the master key is never used directly as
an HMAC key, and the label leaves room for a future index version or a
separate index key during rotation. `blind_index_normalized` applies
`trim()` and Unicode `to_lowercase()` before hashing. Blind indexes are
deterministic across instances with the same key and differ across keys.
Changing keys changes every index, so plan re-indexing when you rotate.

## Divergences and limits

- **Strings only (UTF-8).** There are no attribute macros, ORM hooks or
  `encrypts :field` declarations; call `encrypt` / `decrypt` where you read and
  write the value.
- **No key management.** No KMS adapters, key files, or automatic rotation /
  re-encryption helpers.
- **No length hiding.** Ciphertext length reveals plaintext length.
- **Empty passthrough.** Empty plaintext is returned as `Ok("")`, which the
  gem's attribute helpers also do; do not rely on `encrypt("")` to hide that
  a value is blank.
- **Context is caller-supplied.** A ciphertext is not tied to a column or
  record unless you pass a context when encrypting and decrypting.
- **Extra error variant.** `LockboxError::EncryptionFailed` exists for the
  theoretical case where AES-GCM rejects an input larger than its message
  limit (about 64 GiB); the four contract variants are `InvalidKey`,
  `InvalidFormat`, `DecryptionFailed` and `Random`.
- **`from_base64` trims outer whitespace** (handy for environment variables);
  the decoded key must still be exactly 32 bytes.
- `Debug` prints `Lockbox { key: "<redacted>" }` and never key material.

## Tests

```sh
cargo test -p lockbox --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/lockbox
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/lockbox
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/lockbox-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
