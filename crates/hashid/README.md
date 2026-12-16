# hashid

Reversible, obfuscated ids from integers — the Hashids algorithm in Rust.

**Ports:** [`hashids`](https://rubygems.org/gems/hashids) and
[`hashid-rails`](https://rubygems.org/gems/hashid-rails) (the Hashids
algorithm, <https://hashids.org>).

Part of [`rails-ports`](../../README.md) (0.1.0).

The output matches the reference implementations (hashids.js v2.3.0 and the
other official ports) for the same salt, minimum length and alphabet, so hashes
created by a Rails app decode in Rust and Rust-created hashes decode in Rails.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
hashid = { path = "crates/hashid" }
```

Zero dependencies.

## Quick start

```rust
use hashid::Hashids;

let hashids = Hashids::new("this is my salt", 0, "").unwrap();
let id = hashids.encode(&[1, 2, 3]).unwrap();
assert_eq!(id, "laHquq");
assert_eq!(hashids.decode(&id).unwrap(), vec![1, 2, 3]);

let single = hashids.encode_one(12345).unwrap();
assert_eq!(single, "NkK9");
assert_eq!(hashids.decode_one(&single).unwrap(), 12345);
```

With a minimum length and a custom alphabet:

```rust
use hashid::Hashids;

let hashids = Hashids::new(
    "this is my salt",
    30,
    "xzal86grmb4jhysfoqp3we7291kuct5iv0nd",
).unwrap();
let id = hashids.encode(&[1, 2, 3]).unwrap();
assert_eq!(id, "18apy3wlqkjvd5h1id7mn5ore2d06b");
```

## API

| Item | Purpose |
|---|---|
| `Hashids::new(salt, min_length, alphabet)` | Build a codec. `alphabet == ""` uses the default `a-zA-Z0-9` alphabet. |
| `Hashids::default()` / `Default` | No salt, minimum length 0, default alphabet. Same as `new("", 0, "")`. |
| `hashids.encode(&[u64])` | Encode one or more numbers. `&[]` gives `""`. |
| `hashids.encode_one(u64)` | Encode a single number. |
| `hashids.decode(&str)` | Decode back to `Vec<u64>`. `""` gives `vec![]`. |
| `hashids.decode_one(&str)` | Decode a hash that must hold exactly one number. |
| `HashidsError` | `InvalidAlphabet(String)` or `InvalidHash`; implements `Display + Error`. |

### Errors

```rust
use hashid::{Hashids, HashidsError};

let hashids = Hashids::new("this is my salt", 0, "").unwrap();
assert_eq!(hashids.encode(&[]).unwrap(), "");
assert_eq!(hashids.decode("").unwrap(), Vec::<u64>::new());
assert_eq!(hashids.decode_one(""), Err(HashidsError::InvalidHash));
assert_eq!(hashids.decode("NkK9!").unwrap_err(), HashidsError::InvalidHash);
assert!(matches!(
    Hashids::new("", 0, "short"),
    Err(HashidsError::InvalidAlphabet(_))
));
```

Both error variants implement `Display + Error`. `InvalidAlphabet(String)`
names the reason (too short or a duplicate character); `InvalidHash` covers any
malformed, tampered, wrong-codec or multi-value `decode_one` input. `encode`
never fails for `u64` input and returns `Result` for signature consistency.

## Behaviour and divergences

- **Reference algorithm.** Separators come from `cfhistuCFHISTU`, guards are
  computed from the shuffled alphabet, the lottery character and the consistent
  shuffle match hashids.js. Verified against the official hashids.js v2.3.0
  test vectors (default params, custom params, salted, BigInt/u64, custom
  alphabets) and against 400 random reference cases generated with hashids.js
  (varying salt, min length, alphabet and number lists).
- **Numbers are `u64`.** Values up to `u64::MAX` work and match hashids.js
  BigInt output (`encode_one(u64::MAX)` -> `AOo9Ql5nQR1VO`). Negative numbers
  cannot be passed in Rust; the Ruby/JS gems return an empty string for them.
- **Alphabet validation.** Whitespace is removed from the alphabet, then the
  alphabet must have at least 16 unique characters and must not contain
  duplicates (`InvalidAlphabet`). The reference JS implementation silently
  deduplicates characters; this crate returns an error instead, as the
  contract requires. An alphabet with 16 characters where 12+ are separators
  is valid: separators are split out by the algorithm, exactly as in the
  reference code.
- **Unicode.** Alphabets and salts are processed as Unicode scalar values
  (code points), so emoji alphabets work and match hashids.js output.
- **Errors instead of empty results.** `decode` returns
  `Err(HashidsError::InvalidHash)` for tampered hashes, wrong salts, wrong
  minimum lengths, wrong alphabets, characters outside the alphabet, and
  values that overflow `u64`. The Ruby gem returns `[]` for invalid input;
  empty input still returns `Ok(vec![])` for `decode` and `Ok("")` for
  `encode`. Every decoded result is re-encoded and compared with the input to
  detect tampering. `decode_one` returns `InvalidHash` for empty input or a
  hash that decodes to anything other than exactly one number.
- **Deterministic settings.** Salt, minimum length and alphabet are fixed at
  construction; changing any of them changes which hashes decode. Clones keep
  the same settings and are independent values.

## Limits

- Classic Hashids only: no `encode_hex` / `decode_hex` helpers (hashids.js
  v2 additions). Encoding hex as numbers is a one-line loop in caller code.
- Decoding is not constant-time and Hashids is obfuscation, not encryption.
  Do not use it to protect secrets.
- `decode` verifies by re-encoding, so a hash is only accepted if this exact
  codec produces it.

## Tests

```sh
cargo test -p hashid --all-features --locked --offline
```

## License

MIT.

[port-repo]: https://github.com/Bindles/hashid
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/hashid
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/hashid-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
