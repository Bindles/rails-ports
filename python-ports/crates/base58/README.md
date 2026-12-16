# base58

Base58 encoding and decoding for Rust, shaped like Python's [`base58`](https://github.com/keis/base58) package. Encode bytes with the Bitcoin alphabet or a custom 58–94 character printable ASCII alphabet, decode with typed errors, and preserve leading zero bytes through leading alphabet-zero characters.

**Ports:** `base58` (PyPI: `base58`).

Part of `python-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
base58 = { path = "../python-ports/crates/base58" }
```

Dependencies: none.

## Quick start

```rust
use base58::{decode, decode_with_alphabet, encode, encode_with_alphabet, is_valid};

assert_eq!(encode(b"hello world"), "StV1DL6CwTryKyV");
assert_eq!(decode("StV1DL6CwTryKyV").unwrap(), b"hello world");

assert_eq!(encode(&[0, 0, 1]), "112");
assert_eq!(decode("112").unwrap(), vec![0, 0, 1]);
assert!(is_valid("StV1DL6CwTryKyV"));
assert!(!is_valid("0OIl"));

let ripple = "rpshnaf39wBUDNEGHJKLM4PQRST7VWXYZ2bcdeCg65jkm8oFqi1tuvAxyz";
let text = encode_with_alphabet(b"hello world", ripple).unwrap();
assert_eq!(decode_with_alphabet(&text, ripple).unwrap(), b"hello world");
```

## API

| Item | Behaviour |
|---|---|
| `encode(&[u8])` | Encode bytes with the Bitcoin alphabet. Empty input gives `""`. |
| `decode(&str)` | Decode with the Bitcoin alphabet, returning `Result<Vec<u8>, Base58Error>`. |
| `encode_with_alphabet(&[u8], alphabet)` | Validate a custom alphabet and encode. |
| `decode_with_alphabet(&str, alphabet)` | Validate a custom alphabet and decode. |
| `is_valid(&str)` | `true` when the string decodes with the Bitcoin alphabet. |
| `BITCOIN_ALPHABET` | The 58-character Bitcoin alphabet constant. |
| `Base58Error` | `InvalidAlphabet(String)` or `InvalidCharacter { character, index }`. |

## Behaviour notes

- **Alphabet rules.** An alphabet must have 58 to 94 unique printable ASCII characters (`!` through `~`) and no whitespace or non-ASCII characters. Too short, too long, duplicate characters and non-printable characters produce `InvalidAlphabet` with a reason. The first character represents digit zero.
- **Leading zeros.** Each leading `0x00` byte encodes as one leading zero-digit character (`1` for Bitcoin). Decoding leading zero-digit characters produces that many `0x00` bytes. An all-zero input encodes to only zero-digit characters, and the empty input maps to the empty string and empty bytes.
- **Big-number conversion.** Non-zero bytes are converted as one big-endian base-256 number to base 58 without requiring a big-integer dependency. The implementation shifts and carries digits directly.
- **Lookup and allocation cost.** The Bitcoin alphabet uses a compile-time lookup table; `is_valid` checks characters without decoding. Custom alphabets are validated once per call, and output buffers reserve space up front. Big-number conversion remains the dominant cost for large inputs.
- **Decode errors.** Any character outside the alphabet, including whitespace, punctuation and non-ASCII text, returns `InvalidCharacter` with the character and its zero-based position counted in Unicode scalar values (characters, not bytes). Invalid characters after leading zero digits report their position in the full input.
- **No checksum.** `decode` accepts any string made only of alphabet characters. The package does not add or check a checksum; layer a checksum format on top when you need error detection.
- **Round trips.** `decode(encode(bytes)) == bytes` for all byte slices, including all-zero and high-bit inputs, with any valid alphabet.

## Divergences and limits

- The Python package's module layout and helper modules (`base58.b58encode_check`, `b58decode_check`, `b58encode_int`, CLI) are not ported. Only plain encoding, decoding, custom alphabets and validity checks exist.
- Custom alphabets are validated as 58 to 94 unique printable ASCII characters. Non-ASCII Unicode alphabets are rejected.
- Output is eager (`String` and `Vec<u8>`); there are no streaming encoders or decoders.
- Encoding large inputs is quadratic in input size because base conversion is done digit by digit. Very large inputs should use a specialised big-integer base conversion.
- No checksum, no Base58Check and no leading-zero preservation for arbitrary Unicode strings.

## Examples

```rust
use base58::{decode, decode_with_alphabet, encode_with_alphabet, Base58Error};

let alphabet: String = (b'!'..=b'~').map(|b| b as char).collect();
let encoded = encode_with_alphabet(&[0, 255], &alphabet).unwrap();
assert_eq!(decode_with_alphabet(&encoded, &alphabet).unwrap(), vec![0, 255]);

let err = decode("1é").unwrap_err();
assert_eq!(err, Base58Error::InvalidCharacter { character: 'é', index: 1 });
```

## Tests

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo test -p base58 --all-features --locked --offline
```

The suite covers reference vectors, round trips of all 256 byte values, long payloads with default and custom alphabets, leading zeros, invalid characters with character positions under custom alphabets, the 58-character minimum and 94-character maximum alphabet bounds, alphabet validation errors and large zero-prefixed binary inputs.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/base58
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/base58
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/base58-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
