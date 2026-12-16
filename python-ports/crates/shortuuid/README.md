# shortuuid

Short, ambiguity-free UUID encodings shaped like the Python `shortuuid` package.

**Ports:** shortuuid (PyPI: `shortuuid`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
shortuuid = { path = "../python-ports/crates/shortuuid" }
```

Dependencies: `getrandom`, `thiserror`.

## Quick start

```rust
use shortuuid::ShortUuid;

fn main() {
    let su = ShortUuid::new();

    // Encode a canonical hyphenated UUID (or 32 plain hex digits).
    let uuid = "12345678-1234-5678-1234-567812345678";
    let short = su.encode(uuid).unwrap();
    assert_eq!(short, "5FdNqEYASQvT6ZhBtUuVoV");
    assert_eq!(su.decode(&short).unwrap(), uuid);

    // Generate a random version 4 UUID as a short string.
    let random_short = su.uuid().unwrap();
    assert!(!random_short.is_empty() && random_short.chars().count() <= 22);
    let _random_uuid = su.decode(&random_short).unwrap();

    // Custom alphabet: plain hex digits.
    let hex = ShortUuid::with_alphabet("0123456789abcdef").unwrap();
    assert_eq!(hex.decode("10").unwrap(), "00000000-0000-0000-0000-000000000010");
}
```

## API

| Item | Description |
|---|---|
| `DEFAULT_ALPHABET` | 57 characters: `2-9`, `A-Z`, `a-z` without `0`, `O`, `I`, `l` |
| `ShortUuidError` | `InvalidAlphabet(String)`, `InvalidUuid`, `InvalidCharacter(char)` (`thiserror`) |
| `ShortUuid::new()` | Encoder with `DEFAULT_ALPHABET` (also `Default`) |
| `ShortUuid::with_alphabet(&str)` | Encoder with 1..=57 unique characters |
| `ShortUuid::alphabet(&self)` | The alphabet in use |
| `ShortUuid::encode(&self, uuid: &str)` | Hyphenated or 32-hex UUID to short string (base-N, most significant digit first) |
| `ShortUuid::decode(&self, short: &str)` | Short string to lowercase hyphenated UUID |
| `ShortUuid::uuid(&self)` | Random version 4 UUID, encoded |

## Behaviour

- **Encoding.** The UUID is parsed as a big-endian 128-bit integer and printed
  in base N (N = alphabet length), most significant digit first, using
  `alphabet[0]` as digit zero. Zero encodes as the single character
  `alphabet[0]`. A full 128-bit value needs 22 characters with the default
  alphabet (`57^21 <= 2^128 - 1 < 57^22`). Encoding is minimal with no
  padding, so smaller values use fewer characters.
- **Decoding.** Digits are accumulated left to right with overflow checks. A
  character outside the alphabet gives `InvalidCharacter(ch)`. An empty string
  or a value that does not fit in 128 bits gives `InvalidUuid`. Leading
  `alphabet[0]` characters (digit zero) are accepted as padding.
- **UUID input.** `encode` accepts the canonical hyphenated form (`8-4-4-4-12`,
  hyphens at the fixed positions), 32 hex digits without hyphens, and hex
  digits in either case. Anything else is `InvalidUuid`.
- **Random ids.** `uuid()` takes 16 bytes from the OS RNG (`getrandom`), sets
  the version 4 nibble and the RFC 4122 variant bits, and encodes the result.
- **Alphabet rules.** 1 to 57 unique Unicode scalar values. Encoding and
  decoding work in characters rather than bytes, so non-ASCII alphabets
  round-trip correctly. Every error from `with_alphabet` carries a reason in
  the `InvalidAlphabet` string.
- **Single-character alphabet.** A one-character alphabet encodes every UUID
  as that one character; decoding any run of that character gives the all-zero
  UUID.

## Performance notes

- Alphabet validation builds a character-to-index map in one pass and rejects
  duplicates without nested scans. `decode` uses that map instead of a linear
  character search.
- `encode` reads hex digits directly from the input bytes without first
  stripping hyphens into a temporary string. UUID formatting writes hex bytes
  directly into a string reserved for 36 bytes.

## Divergences from the Python package

- Python's `shortuuid` class accepts alphabets longer than 57 characters and
  only fails when it generates random ids; this port rejects longer alphabets
  immediately.
- Python's `decode` raises `ValueError` on bad input; this port returns typed
  errors, rejects the empty string, and returns the lowercase hyphenated UUID.
- Python keeps a module-global alphabet changed by `shortuuid.set_alphabet`.
  This port has no global state; each `ShortUuid` owns its alphabet.
- An OS RNG failure in `uuid()` is reported as `ShortUuidError::InvalidUuid`
  (there is no separate random-error variant).

## Limits

- No word-based ids (`ShortUUID.random(length=...)` from older shortuuid
  releases); only UUID encoding and v4 generation.
- No decoding to a compact 32-hex form and no uppercase output option.
- No explicit random source injection for `uuid()`; the OS RNG is always used.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/shortuuid cargo test -p shortuuid --all-features --locked --offline
```

The suite covers the pinned default-alphabet vectors, both UUID input forms,
uppercase hex, zero padding, round trips, custom alphabets (hex, base 26,
binary, one character, reversed 57 characters and a 24-letter Greek Unicode
alphabet), alphabet validation, overflow and bad characters, and version 4
shape of generated ids.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/shortuuid
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/shortuuid
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/shortuuid-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
