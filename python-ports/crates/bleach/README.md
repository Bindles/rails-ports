# bleach

Allow-list HTML sanitizing for Rust, shaped like Python's `bleach`: keep the
tags, attributes and URL protocols you allow, escape or strip everything else.
No dependencies, no `unsafe`.

**Ports:** bleach (PyPI: `bleach`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
bleach = { path = "../python-ports/crates/bleach" }
```

Dependencies: none.

## Quick start

```rust
use bleach::{clean, Cleaner};

fn main() {
    // Defaults: 12 text tags, <a href title>, http/https/mailto.
    assert_eq!(clean("<b>Hello</b>"), "<b>Hello</b>");
    assert_eq!(
        clean("<script>alert(1)</script>"),
        "&lt;script&gt;alert(1)&lt;/script&gt;"
    );
    assert_eq!(clean("<a href=\"javascript:alert(1)\">x</a>"), "<a>x</a>");

    // Custom policy: strip disallowed tags, allow <p>, let <a> keep rel.
    let cleaner = Cleaner::new()
        .strip(true)
        .add_tags(&["p"])
        .attributes("a", &["href", "rel"]);
    assert_eq!(
        cleaner.clean(
            "<p>Hi <a href=\"https://example.com\" rel=\"nofollow\" \
             onclick=\"x\">there</a></p>"
        ),
        "<p>Hi <a href=\"https://example.com\" rel=\"nofollow\">there</a></p>"
    );
}
```

## API

| Item | Description |
|---|---|
| `Cleaner::new()` | Cleaner with the default allow-lists (`Default` is the same). |
| `.tags(&[&str])` | Replace the allowed tag set (trimmed, lowercased, deduplicated). |
| `.add_tags(&[&str])` | Add tags to the allowed set. |
| `.attributes(tag, &[&str])` | Replace the allowed attributes for one tag. An empty list removes them all. |
| `.add_attributes(tag, &[&str])` | Add attributes to one tag. |
| `.protocols(&[&str])` | Replace the allowed URL schemes (names without `:`, case-insensitive). |
| `.strip(bool)` | `false` (default): disallowed tags are escaped as text. `true`: tag markers are removed. |
| `.strip_comments(bool)` | `true` (default): comments are removed. `false`: comments are escaped as text. |
| `.clean(&str) -> String` | Sanitize a fragment. |
| `clean(&str) -> String` | Free function: `Cleaner::new().clean(html)`. |

`Cleaner` implements `Clone`, `Debug`, `Default`, `Display`, `PartialEq`,
`Eq`, `Send` and `Sync`. `Display` shows the sizes of the allow-lists and the
two flags, not the lists themselves.

## Behaviour

Defaults:

- **Tags:** `a, abbr, acronym, b, blockquote, code, em, i, li, ol, strong, ul`
- **Attributes:** `a: [href, title]`
- **Protocols:** `http, https, mailto`
- **Flags:** `strip = false`, `strip_comments = true`

Pipeline and rules:

1. **Text.** Characters are copied unless they are `<`, `>` or `&`. `<` starts
   a construct only when followed by an ASCII letter (start tag), `/` plus a
   letter (end tag), `!` (comment, doctype, CDATA) or `?` (processing
   instruction). Any other `<` becomes `&lt;`, `>` in text becomes `&gt;`, and
   a `&` that does not start a recognized character reference becomes `&amp;`.
   Recognized entities in text are copied unchanged, so `&amp;`, `&#39;` and
   `&hellip;` are not double-escaped. Numeric references with a semicolon are
   recognized regardless of digit count; a semicolon-less numeric reference in
   text is escaped.
2. **Tags and attributes.** Tag names are lowercased for matching and emitted
   lowercased. For an allowed tag, only attributes on that tag's allow-list
   are emitted, in input order, lowercased, with double quotes. Duplicate
   attributes keep the first occurrence; boolean attributes become
   `name=""`.
3. **Attribute values.** Values are entity-decoded (numeric decimal/hex
   references with or without a semicolon, including references with any
   number of leading zeros; named references from the crate's table, including
   legacy no-semicolon forms such as `&amp`), then escaped on output (`&`,
   `"`, `<`, `>`). Out-of-range numeric values become `U+FFFD`. Single-quoted
   and unquoted values are accepted on input and normalized to double quotes.
4. **URL attributes.** `href`, `src`, `action`, `cite`, `poster`,
   `formaction`, `background`, `longdesc`, `usemap`, `data` and `xlink:href`
   are checked: the value is decoded, ASCII whitespace and control characters
   (`<= 0x20`, `0x7f`) are removed, and if the part before the first `:` is a
   valid scheme (`[A-Za-z][A-Za-z0-9+.-]*`) it must be on the protocol list.
   Otherwise the value is treated as relative (path, `#fragment`, `?query`,
   `//host/path`, empty) and kept. A rejected scheme drops only that
   attribute. So `javascript:`, `JaVaScRiPt:`, `java&#115;cript:`,
   `javascript&#58;`, `java&Tab;script:`, `data:`, `vbscript:`, `file:` and
   unknown schemes (for example `ftp:`) are dropped by default. Values with a
   colon after a path segment (for example `/a:b`) have no scheme and pass.
5. **Disallowed tags, `strip(false)` (default).** The tag markers are escaped
   as visible text (`&lt;div class="x"&gt;...&lt;/div&gt;`), attributes
   included. For the raw-content tags `script`, `style`, `iframe`, `object`
   and `embed`, everything from the start tag to the matching closing tag
   (ASCII case-insensitive) is escaped as text instead of parsed.
6. **Disallowed tags, `strip(true)`.** Only the tag markers are removed. Text
   and allowed nested tags stay. For the raw-content tags above, the content
   up to the closing tag is removed too; an unclosed `script`, `style`,
   `iframe` or `object` swallows the rest of the input, while `embed` without
   a closing tag is treated as a void tag (only the tag is dropped).
7. **Closing tags and balance.** Allowed void tags are `br`, `hr`, `img`,
   `input`, `meta`, `link`; they never push an open tag, and their closing
   tags are dropped. Allowed non-void tags are tracked on a stack: a closing
   tag closes any inner open allowed tags first, a stray allowed closing tag
   is dropped, and unclosed allowed tags are closed at the end of the input
   (`<b>unclosed` becomes `<b>unclosed</b>`). A self-closing non-void allowed
   tag such as `<div/>` becomes `<div></div>`.
8. **Comments and declarations.** Comments (`<!-- ... -->`) are removed by
   default, or escaped as text with `strip_comments(false)`. Doctypes
   (`<!...>`), processing instructions (`<?...?>`) and CDATA sections are
   removed with `strip(true)` and escaped as text otherwise. Unterminated
   constructs are malformed: the `<` is escaped and scanning continues as
   text.
9. **Raw-content tags stay opt-in.** Adding `script` or `style` to the tag
   allow-list makes them pass through as normal tags with their content (and
   URL checks still apply to any allowed attributes such as `src`).

## Divergences and limits

- **No full HTML5 tree.** This is a tolerant token scanner with an open-tag
  stack, not a tree builder like html5lib: there is no implied `<tbody>`,
  no auto-closing of `<li>`/`<p>` on a new sibling, and no table or list
  repair. Mismatched input is still balanced safely (inner tags are closed
  before an outer closing tag).
- **Escaped disallowed markup keeps its original spelling** (tag case and
  attribute quoting), because the raw tag text is escaped. Allowed tags are
  emitted lowercased and normalized.
- **Entity table, not full HTML5 named references.** Only common named
  entities are recognized (the five XML entities plus `nbsp`, `copy`, `reg`,
  `trade`, punctuation names, arrows-free punctuation like `colon`, `sol`,
  `Tab`, `NewLine`, `hellip`, dashes, curly quotes, currency and fractions;
  see `lookup_named` in the source). Unknown `&name;` in text is escaped as
  `&amp;name;`. Numeric references in text are preserved as written.
- **`style` and `on*` attributes are not sanitized.** They are dropped unless
  you explicitly list them in `.attributes(tag, ...)`. If you allow them, their
  values pass through (decoded and re-escaped, with URL checks only for URL
  attributes). Explicit allow-listing is the security boundary.
- **Raw-content set is fixed** to `script`, `style`, `iframe`, `object`,
  `embed`; other elements whose text could contain markup (for example
  `textarea`, `title`, `noscript`, `svg`, `math`) are handled as ordinary
  disallowed tags: escaped by default, or stripped while their inner text is
  still filtered as markup.
- **No CSS sanitizer, no linkifier, no tree filter**, no `BleachSanitizerFilter`
  or html5lib integration.
- **Unquoted attribute edge case:** in `<img src=x/>` the `/` is read as part
  of the unquoted value `x/` (HTML attribute rules); write `<img src="x"/>`
  or `<img src=x />` for a self-closing tag.
- **Only whole fragments** are sanitized; byte-order marks and server-side
  headers are out of scope.

## Examples

```rust
use bleach::Cleaner;

// Long numeric references decode fully before URL checks.
let cleaner = Cleaner::new().attributes("a", &["href", "title"]);
assert_eq!(
    cleaner.clean(r#"<a href="java&#0000000099;cript:alert(1)" title="&#x000000041;">x</a>"#),
    r#"<a title="A">x</a>"#
);
// Numeric references in text stay as written.
assert_eq!(bleach::clean("&#000000065;"), "&#000000065;");
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/bleach cargo test -p bleach --all-features --locked --offline
```

The suite has 24 test functions with more than 170 assertions: every default
tag, default and custom attributes, protocol filtering (obfuscation with case,
whitespace, control characters and short or long character references),
quoting styles, long numeric references in attrs and text,
duplicate attributes, comments, doctypes, processing instructions, CDATA,
raw-content elements in both modes, explicit opt-in for `script`/`style`,
bare `<`/`>`/`&`, malformed and unterminated input, entity handling, custom
configurations, void tags, and a security sweep asserting that default
policies never emit active `<script`, `<iframe`, `<object`, `<embed` or
`<style` markup. The crate-level docs contain three runnable doctests.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/bleach
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/bleach
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/bleach-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
