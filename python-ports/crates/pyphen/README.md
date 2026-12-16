# pyphen

Liang hyphenation patterns and Hunspell `.dic` parsing, shaped like `pyphen`:
a curated English (US) word list, a general pattern engine, and dictionary
loading for per-word hyphenation.

**Ports:** pyphen (PyPI: `pyphen`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
pyphen = { path = "../python-ports/crates/pyphen" }
```

Dependencies: `thiserror`.

## Quick start

```rust
use pyphen::Hyphenator;

fn main() {
    let hy = Hyphenator::english_us();
    assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
    assert_eq!(hy.inserted("hyphenation", "-"), "hy-phen-ation");
    assert_eq!(
        hy.wrap("hyphenation", 8, "-"),
        Some(("hyphen-".to_string(), "ation".to_string()))
    );
    assert_eq!(
        hy.iterate("hyphenation"),
        vec![
            ("hyphen".to_string(), "ation".to_string()),
            ("hy".to_string(), "phenation".to_string()),
        ]
    );

    let dic = "UTF-8\n% comment\nLEFTHYPHENMIN 2\nRIGHTHYPHENMIN 2\nhy3ph\nen3a\n";
    let custom = Hyphenator::from_dic(dic).expect("valid dictionary");
    assert_eq!(custom.positions("hyphenation"), vec![2, 6]);
}
```

## API

| Item | Description |
|---|---|
| `PyphenError` | Error enum: `UnsupportedLanguage(String)` and `InvalidDictionary(String)`. |
| `Hyphenator::english_us()` | Curated English (US) hyphenator with left/right minima of 2. |
| `Hyphenator::for_language(&str)` | Valid English tags (`en`, `en_US`, `en-GB`, `en_<suffix>`) map to `english_us`; other tags error. |
| `Hyphenator::from_dic(&str)` | Parse a standard UTF-8 Hunspell `.dic` pattern text into a hyphenator. |
| `.left(usize)` / `.right(usize)` | Set the minimum characters before the first / after the last allowed break (builder methods). |
| `.left_min()` / `.right_min()` | Read the current minima. |
| `.positions(&str) -> Vec<usize>` | Ascending character indices where the word can break, filtered by the minima. |
| `.inserted(&str, &str) -> String` | Insert the hyphen string at every returned position, preserving case. |
| `.iterate(&str) -> Vec<(String, String)>` | All splits, longest first (descending position order). |
| `.wrap(&str, usize, &str) -> Option<(String, String)>` | Longest first part that fits the width with the hyphen attached. |
| `language_fallback(&str) -> Option<&'static str>` | Returns `Some("en_US")` for valid English tags and `None` otherwise. |

## Behaviour

- Positions are Unicode scalar-value indices strictly between characters
  (`0 < position < word.chars().count()`). Words are lowercased for matching;
  `inserted`, `iterate` and `wrap` keep the original casing and slice on
  character boundaries.
- Filtering is `left <= position <= word_chars - right`. Defaults are 2/2.
  Setting a minimum larger than the word yields no positions.
- Built-in English words not in the curated table return no positions.
- `from_dic` follows the pyphen pattern format: the first line is an encoding
  header and is skipped; blank lines, `%`/`#` comments and
  `LEFTHYPHENMIN`/`RIGHTHYPHENMIN`/compound-minimum lines are ignored.
  `^^hh` escapes are decoded before parsing; patterns are alternating optional
  single digits and non-digit characters, with leading/trailing zero weights
  trimmed into an offset. All-zero patterns are skipped and a later duplicate
  pattern key replaces an earlier one.
- The Liang engine pads the word with `.`, matches every pattern substring up
  to the longest pattern key, takes the maximum weight for each aligned gap,
  and returns positions with odd weights.
- `inserted` inserts the hyphen string at every position in ascending order.
  `iterate` returns `(before, after)` pairs from the largest position to the
  smallest.
- `wrap(word, width, hyphen)` subtracts the hyphen's character count from
  `width`; it returns the first split from `iterate` whose first part fits,
  with the hyphen attached, or `None` when no split fits or `width` is no
  larger than the hyphen.

Pinned examples with `Hyphenator::english_us()`:

| Call | Result |
|---|---|
| `positions("hyphenation")` | `[2, 6]` |
| `inserted("hyphenation", "-")` | `"hy-phen-ation"` |
| `iterate("hyphenation")` | `[("hyphen", "ation"), ("hy", "phenation")]` |
| `wrap("hyphenation", 8, "-")` | `Some(("hyphen-", "ation"))` |
| `wrap("hyphenation", 6, "-")` | `Some(("hy-", "phenation"))` |
| `positions("HyPhenation")` | `[2, 6]` |
| `positions("computer")` | `[3, 6]` |
| `positions("project")` | `[]` |

## Divergences and limits

- The built-in English (US) list is a curated word-position table of 131
  common words, not the full LibreOffice `hyph_en_US.dic` dictionary. No
  third-party dictionary data is bundled. Valid English tags other than
  `en_US` map to the same curated list; `enigma`, `en_` and other malformed
  `en`-prefixed tags are rejected. No other languages are bundled.
- Only per-word hyphenation is implemented: there is no text-level splitting,
  `Pyphen(...)` constructor object, dictionary cache, or `__call__` alias.
- Nonstandard Hunspell hyphenation alternatives (`/...=` lines and `DataInt`
  metadata) are rejected with `InvalidDictionary`, not supported.
- `from_dic` accepts UTF-8 text directly. Header minima lines are ignored;
  left/right minima always start at 2/2 until `.left()`/`.right()` is called.
- A malformed `^^` escape, a pattern line with no non-digit characters,
  consecutive digits, internal whitespace, `/`/`=` alternatives, or a
  dictionary with no usable patterns returns `InvalidDictionary` with a
  line-numbered message where applicable.
- Patterns are matched against lowercased text; decoded pattern keys are used
  as written. Unicode character indices are used throughout; width and hyphen
  lengths in `wrap` count Unicode characters.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/pyphen cargo test -p pyphen --all-features --locked --offline
```

The suite covers the curated list, pinned outputs, minima filtering (including
zero minima), custom `.dic` parsing with CRLF and ignored header minima,
zero-offset trimming, duplicate overrides, `^^hh` escapes, Unicode
character-index handling, multi-character hyphens, error paths and doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/pyphen
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/pyphen
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/pyphen-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
