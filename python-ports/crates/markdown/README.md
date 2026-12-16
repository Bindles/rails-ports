# markdown

Markdown to HTML conversion shaped like Python-Markdown's core syntax, with
opt-in GFM pipe tables. Built on the workspace `markupsafe` crate.

**Ports:** Python-Markdown (PyPI: `Markdown`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
markdown = { path = "../python-ports/crates/markdown" }
```

Dependencies: `markupsafe` (sibling crate, for attribute escaping).

## Quick start

```rust
use markdown::{to_html, Markdown};

fn main() {
    assert_eq!(to_html("# Hello"), "<h1>Hello</h1>");
    assert_eq!(
        to_html("Hello **world** and *you*"),
        "<p>Hello <strong>world</strong> and <em>you</em></p>"
    );
    assert_eq!(
        to_html("```rust\nfn main() {}\n```"),
        "<pre><code class=\"language-rust\">fn main() {}\n</code></pre>"
    );
    assert_eq!(to_html("- a\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");

    let html = Markdown::new().tables(true).render(
        "| Name | Age |\n| --- | ---: |\n| Alice | 30 |",
    );
    assert!(html.contains("<th align=\"right\">Age</th>"));
}
```

## API

| Item | Description |
|---|---|
| `Markdown::new()` | Converter with tables disabled (`Default` is the same). |
| `Markdown::tables(bool)` | Enable or disable GFM pipe tables when `true`. |
| `Markdown::render(&str) -> String` | Render Markdown to HTML. |
| `to_html(&str) -> String` | Free function equivalent to `Markdown::new().render(input)`. |

## Behaviour

Blocks are parsed in this order: fenced code, ATX headings, thematic breaks,
blockquotes, lists, pipe tables (when enabled), indented code, raw HTML
blocks, paragraphs. Blocks are joined with one `\n`; there is no trailing
newline, and empty input gives `""`. `\r\n` and `\r` are normalized to `\n`.

| Construct | Syntax | Output |
|---|---|---|
| Heading | `#`..`######` plus space | `<h1>..</h1>`..`<h6>..</h6>`; closing `#`s stripped; inline parsed |
| Paragraph | consecutive text lines | `<p>...</p>`; single newlines kept as `\n`; two or more trailing spaces before a newline give `<br>\n` |
| Thematic break | `---`, `***`, `___` (3+ markers, spaces allowed) | `<hr>` |
| Fenced code | ```` ```lang ```` or `~~~lang`, closed by the same marker (3+ chars) | `<pre><code class="language-lang">...\n</code></pre>`; no class without an info string; unclosed fences run to the end |
| Indented code | 4 spaces or a tab | `<pre><code>...\n</code></pre>` |
| Blockquote | lines starting with `>` | `<blockquote>\n...\n</blockquote>`; inner content rendered recursively |
| Unordered list | `- `, `* `, `+ ` | `<ul>\n<li>...</li>\n</ul>` |
| Ordered list | `1. ` or `1) ` | `<ol>\n<li>...</li>\n</ol>` |
| Table (opt-in) | header row, delimiter row (`---`, `:---`, `---:`, `:---:`), body rows | `<table>`, `<thead>`, `<tbody>`; `align="left\|center\|right"` only when the delimiter specifies it |
| Raw HTML block | line starting with `<tag`, `</tag`, `<!` or `<?` (not an autolink) | passed through unchanged until the next blank line |

Inline markup, handled in one left-to-right pass:

- Backslash escapes for ASCII punctuation: `\*`, `\_`, `` \` ``, `\[`, `\|`,
  `\\`, `\#` and so on; a backslash before other characters stays literal.
- Code spans: backtick runs; content is escaped (`&`, `<`, `>` only) and not
  parsed; one matching space at both ends is stripped.
- Images: `![alt](url "title")` -> `<img src="..." alt="..." title="...">`
  (title optional, single or double quotes).
- Links: `[text](url "title")` -> `<a href="..." title="...">rendered text</a>`
  (title optional; nested brackets and balanced parentheses in the URL work;
  use `<url with spaces>` for destinations containing spaces).
- Autolinks: `<https://...>`, `<http://...>`, `<mailto:...>`.
- Strong and emphasis: `**text**`, `__text__`, `*text*`, `_text_`. `_` does
  not emphasize inside words (`snake_case_name` stays unchanged); `*` does.
- Raw inline HTML tags (`<b>`, `<br/>`, `<span class="x">`, comments) pass
  through unchanged.
- Existing entities in normal text (`&amp;`, `&copy;`, `&#169;`, `&#xA9;`)
  are preserved; a bare `&` becomes `&amp;`.

Escaping: text and code escape `&`, `<` and `>` only (quotes stay literal).
Attributes (URLs, titles, alt text, fence language) use `markupsafe::escape`,
which also escapes quotes.

Pinned examples:

| Input | Output |
|---|---|
| `# Hello` | `<h1>Hello</h1>` |
| `Hello **world** and *you*` | `<p>Hello <strong>world</strong> and <em>you</em></p>` |
| ```` ```rust\nfn main() {}\n``` ```` | `<pre><code class="language-rust">fn main() {}\n</code></pre>` |
| `- a\n- b` | `<ul>\n<li>a</li>\n<li>b</li>\n</ul>` |
| `line one  \nline two` | `<p>line one<br>\nline two</p>` |
| `[Rust](https://www.rust-lang.org "Rust site")` | `<p><a href="https://www.rust-lang.org" title="Rust site">Rust</a></p>` |
| `a < b & c > d` | `<p>a &lt; b &amp; c &gt; d</p>` |
| `> quoted **bold**` | `<blockquote>\n<p>quoted <strong>bold</strong></p>\n</blockquote>` |
| `---` | `<hr>` |

Pipe tables (with `Markdown::new().tables(true)`) for:

```
| Name | Age |
| --- | ---: |
| Alice | 30 |
```

render as:

```html
<table>
<thead>
<tr>
<th>Name</th>
<th align="right">Age</th>
</tr>
</thead>
<tbody>
<tr>
<td>Alice</td>
<td align="right">30</td>
</tr>
</tbody>
</table>
```

Table cells are split on unescaped `|`; `\|` puts a literal pipe in a cell.
Extra cells in a body row are dropped; missing cells are padded with empty
cells. A table needs a header row containing a pipe and a matching delimiter
row; it ends at a blank line, a line without a pipe, or the start of another
block.

## Divergences and limits

- No reference-style links or images, footnotes, definition lists, setext
  headings, strikethrough, highlighted code blocks or tables of contents.
- Lists are flat: nested lists are not built, indented markers become sibling
  items, and continuation lines are rendered as inline text joined by
  newlines. `<ol>` has no `start` attribute.
- Blockquotes require `>` on every line (no lazy continuation).
- Indented code blocks are recognized only at the top level.
- Emphasis handles simple nesting (`**a *b* c**`); runs of three or more
  markers are not special-cased.
- Link titles must be quoted; destinations with spaces must use `<...>`.
- Raw HTML is **not sanitized** in any way. Pass untrusted output through a
  sanitizer such as the workspace `bleach` crate before serving it.
- Python-Markdown's extension framework (`extra`, `codehilite`, `toc`,
  `attr_list`, ...) is not ported; only core syntax and pipe tables are here.
- `Display` is not implemented for `Markdown`; call `render`.
- Recursive nesting is capped at 64 levels for blockquotes and for inline link
  labels and emphasis. Markers beyond that depth stay as escaped literal text
  instead of recursing, so deeply nested untrusted input cannot overflow the
  stack.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/markdown cargo test -p markdown --all-features --locked --offline
```

The suite covers every pinned example plus heading, paragraph, break, inline,
list, blockquote, code, raw HTML, table, escaping, entity and error-shape edge
cases. It also checks that deeply nested blockquotes and inline containers stop
at the 64-level cap without overflowing the stack.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/markdown
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/markdown
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/markdown-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
