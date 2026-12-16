# markupsafe

HTML-safe strings for Rust, shaped like Python's MarkupSafe: escape untrusted
text and keep trusted HTML in a `Markup` wrapper.

**Ports:** MarkupSafe (PyPI: `MarkupSafe`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
markupsafe = { path = "../python-ports/crates/markupsafe" }
```

Dependencies: none.

## Quick start

```rust
use markupsafe::{escape, Markup};

fn main() {
    assert_eq!(
        escape("<b>Tom & Jerry's</b>").as_str(),
        "&lt;b&gt;Tom &amp; Jerry&#39;s&lt;/b&gt;"
    );
    assert_eq!(Markup::escape_silent(None).as_str(), "");
    assert_eq!(Markup::escape_silent(Some("a<b")).as_str(), "a&lt;b");

    let mut page = Markup::new("<p>");
    page.push_str("1 < 2 & 3 > 2");
    page.push_markup(&Markup::new("</p>"));
    assert_eq!(page.as_str(), "<p>1 &lt; 2 &amp; 3 &gt; 2</p>");

    let items = [escape("a&b"), Markup::new("<i>c</i>")];
    assert_eq!(Markup::join(&items, &Markup::new(", ")).as_str(), "a&amp;b, <i>c</i>");
}
```

## API

| Item | Description |
|---|---|
| `Markup` | Wrapper around a trusted HTML `String` (`Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Ord`, `Default`). |
| `Markup::new(&str)` | Trusted HTML: stored verbatim, never escaped. |
| `Markup::escape(&str)` | Escapes untrusted text and wraps it. |
| `Markup::escape_silent(Option<&str>)` | `Some(s)` -> `Markup::escape(s)`, `None` -> empty `Markup`. |
| `Markup::as_str(&self)` | The HTML as `&str`. |
| `Markup::push_str(&mut self, &str)` | Escapes the text and appends it directly to the buffer (no temporary string). |
| `Markup::push_markup(&mut self, &Markup)` | Appends trusted HTML verbatim. |
| `Markup::join(&[Markup], &Markup)` | Joins items with a trusted separator, preallocating the exact output size. |
| `Markup::len(&self)` / `is_empty(&self)` | Byte length / emptiness of the HTML content. |
| `Markup::into_string(self)` | Consumes the wrapper and returns the HTML `String`. |
| `escape(&str) -> Markup` | Free function equivalent to `Markup::escape`. |
| `Display`, `AsRef<str>` | The HTML is written verbatim and borrowed as `&str`. |

## Behaviour

`escape` replaces each character in one pass:

| Character | Replacement |
|---|---|
| `&` | `&amp;` |
| `<` | `&lt;` |
| `>` | `&gt;` |
| `"` | `&#34;` |
| `'` | `&#39;` |

- The output is never double-escaped in the same pass: `a & b` becomes
  `a &amp; b`, not `a &amp;amp; b`.
- Escaping text that already contains entities escapes the ampersand again:
  `&amp;` becomes `&amp;amp;`. Keep trusted HTML in a `Markup` value instead.
- `Markup::new` trusts its input. Never pass user input to `Markup::new`
  without escaping it first.
- `push_str` escapes; `push_markup` does not.
- `join` inserts items and the separator verbatim; build the separator with
  `Markup::new` (trusted) or `escape` as needed.

## Divergences and limits

- No `%` formatting or `.format()` emulation; use `push_str` / `push_markup`
  or `join`.
- `len()` reports the byte length of the HTML content, not the Unicode code
  point count of the Python string.
- MarkupSafe's `soft_str`, `Markup.unescape`, `url_quote` and comparison
  helpers are not ported.
- There is no `From<&str>` conversion: wrapping text in `Markup` must be an
  explicit `Markup::new` (trusted) or `escape` (untrusted) call.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/markupsafe cargo test -p markupsafe --all-features --locked --offline
```

The suite covers every escaped character, one-pass escaping, double-escaping
behaviour, `escape_silent`, `new`, `push_str`, `push_markup`, repeated
appends, `join` (including large joins and edge cases), lengths, `Display`,
`AsRef`, `into_string` and ordering.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/markupsafe
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/markupsafe
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/markupsafe-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
