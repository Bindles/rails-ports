# html-entities

HTML entity decoding and encoding for Rust, shaped like the [`htmlentities`](https://github.com/threedaymonk/htmlentities) gem. Decode named, decimal and hexadecimal entities with HTML5 rules, escape the five markup characters, and optionally convert non-ASCII text to numeric entities.

**Ports:** the `htmlentities` gem.

Part of `rails-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
html-entities = { path = "crates/html-entities" }
```

Dependencies: none.

## Quick start

```rust
use html_entities::{decode, decode_attribute, encode, encode_non_ascii, lookup};

assert_eq!(decode("Caf&eacute; &amp; &#x1F600;"), "Café & 😀");
assert_eq!(decode("5 &lt; 6 &amp;&amp; 7 &gt; 6"), "5 < 6 && 7 > 6");
assert_eq!(decode_attribute("&quot;hi&quot;"), "\"hi\"");

assert_eq!(encode("<p>Tom & Jerry's</p>"), "&lt;p&gt;Tom &amp; Jerry&#39;s&lt;/p&gt;");
assert_eq!(encode_non_ascii("café 😀"), "caf&#xE9; &#x1F600;");
assert_eq!(lookup("hellip"), Some('…'));
```

## API

| Item | Behaviour |
|---|---|
| `decode(input)` | Replace known named and numeric entities. Unknown or malformed entities stay unchanged. |
| `decode_attribute(input)` | Same rules as `decode`, exposed for attribute values. |
| `encode(input)` | Escape `&`, `<`, `>`, `"` and `'` as `&amp;`, `&lt;`, `&gt;`, `&quot;` and `&#39;`. |
| `encode_non_ascii(input)` | Escape the five markup characters and turn every non-ASCII scalar into `&#xHEX;` (uppercase hex). |
| `lookup(name)` | Return the character for a named entity without `&` or `;`. Case-sensitive. |

## Behaviour notes

- **Named entities need a semicolon.** `&amp;`, `&eacute;`, `&copy;` and `&hellip;` decode; `&amp` stays as written. Names are case-sensitive (`&AMP;` and `&amp;` both exist, `&EACUTE;` does not).
- **Numeric entities are decimal or hexadecimal.** `&#233;` and `&#xE9;` both decode to `é`. The trailing semicolon is optional for numeric entities, as in HTML (`&#65` gives `A`).
- **Windows-1252 range.** Code points `0x80..=0x9F` map to their HTML5 characters, for example `&#146;` becomes `’` and `&#x80;` becomes `€`. Undefined entries in that range keep their control character.
- **Invalid code points.** `0`, surrogate values `0xD800..=0xDFFF` and values above `0x10FFFF` decode to U+FFFD. A numeric value that overflows `u32` leaves the source text unchanged.
- **Leading zeros.** Numeric entities accept leading zeros (`&#00065;` and `&#x0041;` decode to `A`).
- **Malformed input is kept.** `&#;`, `&#x;`, `&#xZZ;` and unknown names pass through unchanged. A single `&` never panics or loops.
- **No double decoding.** Decoding runs once left to right; `&amp;lt;` becomes `&lt;`, not `<`.
- **Encoding is asymmetric by design.** `encode` escapes only the five markup characters and preserves Unicode. `encode_non_ascii` also turns every non-ASCII scalar into a hexadecimal numeric entity. There is no named-entity encoder.
- **Lookup and encoding cost.** Named entity lookup binary-searches the sorted table. `decode` copies spans between `&` characters, and the encoders scan bytes and append slices, so plain text is not copied character by character.

## Divergences and limits

- The named table is a curated set of over 100 common Latin, punctuation, currency, mathematical, arrow and Greek entities. It is not the full HTML5 named character reference table (about 2,000 names, including multi-codepoint entities).
- Legacy HTML named entities that omit the semicolon are not decoded.
- HTML's context-dependent attribute parsing (where some legacy entities are not decoded before `=` or alphanumerics) is not modelled; `decode_attribute` matches `decode`.
- Multi-codepoint named entities (for example some ligatures) are not represented because `lookup` returns a single `char`.
- No streaming decoder or writer, no DOM integration and no sanitizer. Do not use this crate alone to make untrusted HTML safe.
- Invalid legacy numeric forms such as `&#x0D;`-style line-end handling follow the simple rules above, not a full HTML parser's error recovery.

## Tests

```sh
cargo test -p html-entities --all-features --locked --offline
```

The suite covers named and numeric decoding, unknown and malformed inputs, leading zeros, Windows-1252 and invalid code points, numeric overflow, double-decoding, encoding, large Unicode input and `lookup`, plus the runnable doctest.

## License

MIT.

[port-repo]: https://github.com/Bindles/html-entities
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/html-entities
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/html-entities-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
