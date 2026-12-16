# nanoid

Compact, URL-safe random identifiers shaped like the Python `nanoid` package.

**Ports:** nanoid (PyPI: `nanoid`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
nanoid = { path = "../python-ports/crates/nanoid" }
```

Dependencies: `getrandom`, `thiserror`.

## Quick start

```rust
fn main() {
    let id = nanoid::nanoid();
    assert_eq!(id.chars().count(), 21);
    assert!(id.chars().all(|c| nanoid::DEFAULT_ALPHABET.contains(c)));

    let short = nanoid::nanoid_with_size(12);
    assert_eq!(short.chars().count(), 12);

    let pin = nanoid::nanoid_custom("0123456789", 6).unwrap();
    assert_eq!(pin.len(), 6);
    assert!(pin.chars().all(|c| c.is_ascii_digit()));

    // Deterministic sampling: alphabet of 3, mask 3, index 3 is rejected.
    let fixed = nanoid::format_custom("abc", 4, &[0, 1, 2, 3, 0]).unwrap();
    assert_eq!(fixed, "abca");
}
```

## API

| Item | Description |
|---|---|
| `DEFAULT_ALPHABET` | 64 URL-safe characters: `_-0123456789a-zA-Z` |
| `DEFAULT_SIZE` | `21` |
| `NanoidError` | `EmptyAlphabet`, `NotEnoughRandomBytes` (`thiserror`) |
| `nanoid() -> String` | 21-character id from `DEFAULT_ALPHABET` |
| `nanoid_with_size(size: usize) -> String` | `size`-character id from `DEFAULT_ALPHABET` |
| `nanoid_custom(alphabet: &str, size: usize) -> Result<String, NanoidError>` | random id from a custom alphabet |
| `format_custom(alphabet: &str, size: usize, random_bytes: &[u8]) -> Result<String, NanoidError>` | deterministic core: maps supplied bytes to characters |

## Behaviour

- **Sampling mask.** `mask` is one less than the next power of two greater
  than or equal to the alphabet length (for 64 characters the mask is 63, for
  3 characters it is 3). Each random byte gives `index = byte & mask`; indices
  `>= alphabet length` are skipped, so characters stay uniform for alphabets
  that are not a power of two.
- **Alphabet indexing.** The alphabet is indexed by Unicode scalar value
  (`chars().nth(index)` order), so multi-byte characters are never split. For
  ASCII alphabets (including `DEFAULT_ALPHABET`), lookup indexes the alphabet
  bytes directly and does not allocate a temporary `Vec<char>`; non-ASCII
  alphabets build a character vector once per call.
- **`format_custom`.** Stops as soon as `size` characters are produced and
  ignores remaining bytes. Bytes whose masked index is `>= alphabet length` are
  rejected and skipped; if the usable bytes run out before `size` characters,
  it returns `Err(NanoidError::NotEnoughRandomBytes)`.
- **`nanoid_custom`.** Checks the alphabet, then draws 32-byte batches from the
  operating system RNG (`getrandom`) until the id is complete. Alphabets up to
  64 characters have an acceptance rate of at least 50% per byte; a
  1-character alphabet accepts every byte.
- **Zero size.** `size == 0` returns an empty string (`Ok("")` from the
  fallible functions). An empty alphabet is still `EmptyAlphabet` even when
  `size == 0`.
- **Errors.** `EmptyAlphabet` for an empty alphabet; `NotEnoughRandomBytes`
  when `format_custom` has too few usable bytes, or when the OS RNG fails.
- `nanoid()` and `nanoid_with_size()` return `String` directly and only panic
  if the OS RNG fails.

## Divergences from the Python package

- Python's `nanoid.format_custom` returns a short string when the byte supply
  is exhausted and raises `ValueError` on an empty alphabet; here both are
  typed errors.
- Python's `nanoid_custom` draws in chunks and loops; this port does the same
  without exposing a custom random source. Use `format_custom` for
  deterministic input.
- Malformed input never panics. An OS RNG failure is reported as
  `NotEnoughRandomBytes` from `nanoid_custom`.

## Limits

- One byte is consumed per character, so indices 256 and above cannot be
  reached in a single step. Alphabets longer than 256 characters are accepted
  but only their first 256 characters can be selected.
- No `NonSecure` generator (Python's `nanoid.non_secure_generate`) is provided.
- No async API.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/nanoid cargo test -p nanoid --all-features --locked --offline
```

The suite covers the sampling mask, power-of-two boundaries, rejection runs
and byte exhaustion, early stop after `size` bytes, zero-size precedence,
deterministic byte vectors, Unicode alphabets, ASCII fast-path length and
membership, alphabets longer than 256 characters, generated id lengths and
membership, and error display.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/nanoid
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/nanoid
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/nanoid-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
