# slugify

URL-friendly slugs from arbitrary text, shaped like Python's `python-slugify`:
transliteration, literal replacements, stopwords and word-boundary truncation.

**Ports:** python-slugify (PyPI: `python-slugify`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
slugify = { path = "../python-ports/crates/slugify" }
```

Dependencies: `deunicode` (`thiserror` is frozen in the workspace manifest and
unused at present).

## Quick start

```rust
use slugify::{slugify, Slugify};

fn main() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("Café Münster"), "cafe-munster");

    let slug = Slugify::new()
        .separator("_")
        .allow_unicode(true)
        .replacement("&", "and")
        .stopwords(&["the", "a"])
        .slugify("The Café & Münster");
    assert_eq!(slug, "café_and_münster");

    let short = Slugify::new().max_length(9).slugify("one two three");
    assert_eq!(short, "two-three");

    let ordered = Slugify::new()
        .max_length(9)
        .save_order(true)
        .slugify("one two three");
    assert_eq!(ordered, "one-two");
}
```

## API

| Item | Description |
|---|---|
| `Slugify::new()` | Builder with default settings (`Default` also works). |
| `.separator(&str)` | String placed between words. Default `"-"`. May be empty or multi-character. |
| `.replacement(old, new)` | Literal replacement applied before transliteration. Repeatable; applied in insertion order. |
| `.allow_unicode(bool)` | Keep Unicode letters and digits instead of transliterating to ASCII. Default `false`. |
| `.lowercase(bool)` | Lowercase before filtering. Default `true`. |
| `.max_length(usize)` | Maximum length in characters. `0` = unlimited. Default `0`. |
| `.word_boundary(bool)` | Truncate on whole words when `true`, hard-cut when `false`. Default `true`. |
| `.save_order(bool)` | With word boundaries: keep a greedy left-to-right prefix. Default `false` (longest words first). |
| `.stopwords(&[&str])` | Replace the stopword list. Case-insensitive whole-token matching. |
| `.slugify(&str) -> String` | Run the pipeline. |
| `slugify(&str) -> String` | Free function: `Slugify::new().slugify(text)`. |
| `Display for Slugify` | Compact summary of separator, flags, max length, stopword count and replacement count. |

## Behaviour

Pipeline, in order:

1. Trim the input. If there are stopwords, split on whitespace, drop tokens
   whose lowercase form is a stopword, and join the remaining tokens with one
   space. Stopwords are matched before replacements and are not transliterated.
2. Apply replacements in insertion order (`&` -> `and` then
   `"Salt & Pepper"` -> `salt-and-pepper`). An empty search string is ignored.
3. Unless `allow_unicode(true)`, transliterate to ASCII with `deunicode`.
4. Lowercase unless `lowercase(false)`.
5. Keep Unicode alphanumeric characters (`allow_unicode(true)`) or ASCII
   alphanumerics (default). Every run of dropped characters becomes one
   separator; leading and trailing separators are never emitted. An empty or
   punctuation-only input gives `""`. The contiguous alphanumeric runs are
   recorded as words.
6. Truncate when `max_length > 0` and the slug is longer than the limit.
   Word-boundary truncation uses the recorded word runs, so a separator that
   also appears inside a word (for example `separator("x")`) never splits a
   word or drops characters.
   - `word_boundary(false)`: hard-cut to `max_length` characters and remove
     trailing separators.
   - `word_boundary(true)`, `save_order(true)`: scan words left to right,
     keep each word while it fits (separator included), stop at the first
     word that does not fit.
   - `word_boundary(true)`, `save_order(false)` (default): prefer the longest
     words that fit (separator included), skipping words that do not fit,
     then put the kept words back in their original order. Equal-length words
     are tried later word first, which is why `"one two three"` with
     `max_length(9)` gives `"two-three"`.
   - If no single word fits, the first word is hard-cut to `max_length`.

Pinned examples:

| Input | Settings | Output |
|---|---|---|
| `"Hello, World!"` | defaults | `"hello-world"` |
| `"Café Münster"` | defaults | `"cafe-munster"` |
| `"Café Münster"` | `allow_unicode(true)` | `"café-münster"` |
| `"Salt & Pepper"` | `replacement("&", "and")` | `"salt-and-pepper"` |
| `"The Cat"` | `stopwords(&["the", "a"])` | `"cat"` |
| `"Hello World"` | `separator("_")` | `"hello_world"` |
| `"one two three"` | `max_length(9)` | `"two-three"` |
| `"one two three"` | `max_length(9).save_order(true)` | `"one-two"` |
| `"Hello World"` | `max_length(4)` | `"hell"` |

## Divergences and limits

- No error type: the API is infallible and never panics on user input.
- `python-slugify` options `entities`, `decimal`, `hexadecimal`,
  `regex_pattern` and alternate transliteration backends are not implemented.
  HTML entities are not decoded before slugging.
- Transliteration uses `deunicode`, not `text-unidecode`; symbols and emoji
  can produce different ASCII text (emoji become their ASCII descriptions, for
  example, rather than being dropped).
- Stopwords are whole whitespace-separated tokens. A token with attached
  punctuation (`"the,"`) does not match the stopword `"the"`.
- When stopword filtering is active, whitespace between the remaining tokens
  is normalized to single spaces before replacements run.
- Lengths are measured in Unicode scalar values (`char`), not bytes.
- With a multi-character separator, a hard cut that lands inside the separator
  removes only complete trailing separators.
- `save_order(false)` truncation differs from `python-slugify`: words are
  chosen longest-first across the whole slug, and ties prefer the later word.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/slugify cargo test -p slugify --all-features --locked --offline
```

The suite covers every pinned example, all builder options, replacement
chains, stopword handling, Unicode and emoji transliteration, separators,
truncation edge cases including alphanumeric separators that overlap words,
configuration `Display` output and doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/slugify
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/slugify
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/slugify-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
