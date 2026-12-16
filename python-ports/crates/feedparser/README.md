# feedparser

RSS 2.0 and Atom 1.0 feed parsing shaped like Python's `feedparser`:
a self-contained XML tokenizer, feed extraction and date parsing, with no
network access at build or test time.

**Ports:** feedparser (PyPI: `feedparser`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
feedparser = { path = "../python-ports/crates/feedparser" }
```

Dependencies: `chrono` and `thiserror`.

## Quick start

```rust
use feedparser::{parse, FeedType};

fn main() {
    let xml = r#"<rss version="2.0"><channel>
      <title>Rust News</title>
      <link>https://example.com/</link>
      <item>
        <title>Release day</title>
        <guid>post-1</guid>
        <pubDate>Tue, 10 Jun 2003 04:00:00 GMT</pubDate>
      </item>
    </channel></rss>"#;

    let feed = parse(xml).unwrap();
    assert_eq!(feed.feed_type, FeedType::Rss2);
    assert_eq!(feed.title.as_deref(), Some("Rust News"));
    assert_eq!(feed.entries[0].id.as_deref(), Some("post-1"));
    assert_eq!(
        feed.entries[0].published.unwrap().to_rfc3339(),
        "2003-06-10T04:00:00+00:00"
    );

    let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom">
      <title>Example</title>
      <link rel="self" href="https://example.com/atom.xml"/>
      <link rel="alternate" href="https://example.com/"/>
      <entry><title>First</title><id>tag:1</id></entry>
    </feed>"#;
    let feed = parse(atom).unwrap();
    assert_eq!(feed.feed_type, FeedType::Atom10);
    assert_eq!(feed.link.as_deref(), Some("https://example.com/"));
}
```

## API

| Item | Description |
|---|---|
| `FeedType` | `Rss2` or `Atom10`. |
| `FeedError` | `MalformedXml(String)`, `NotAFeed`, `Unsupported(String)` (`thiserror`). |
| `Enclosure` | `url`, `mime_type: Option<String>`, `length: Option<u64>`. |
| `Entry` | `title`, `link`, `summary`, `content`, `id`, `published`, `updated`, `authors`, `categories`, `enclosures`. All fields public; `Default` gives an empty entry. |
| `Feed` | `feed_type`, `title`, `link`, `description`, `language`, `updated`, `published`, `authors`, `categories`, `entries`. |
| `parse(&str) -> Result<Feed, FeedError>` | Parse a complete RSS 2.0 or Atom 1.0 XML document. |

## Behaviour

### XML tokenizer

- Elements and attributes with single or double quoted values; self-closing
  tags; comments, processing instructions and `<!DOCTYPE ...>` declarations
  are skipped. CDATA sections are read as literal text.
- The five XML entities (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`) and
  numeric character references (`&#65;`, `&#x1F600;`) are decoded in text and
  attribute values. CDATA sections are not entity-decoded.
- Unknown named entities (for example `&nbsp;`) and a bare `&` stay literal.
  Malformed numeric references (`&#;`, `&#xZZ;`, `&#0;`, surrogates, values
  above `U+10FFFF`) are `MalformedXml`.
- Mismatched or unclosed tags, unterminated comments/CDATA/PIs, unquoted or
  unterminated attribute values, text outside the root element, multiple root
  elements and an empty document are `MalformedXml`.
- An optional UTF-8 BOM before the XML declaration or root is ignored.

### Element and attribute matching

Names are matched by local name: the part after `:` in `content:encoded`,
`dc:creator`, `atom:link`, `xml:lang` or `xlink:href`. Matching is
case-sensitive (`<TITLE>` is not `<title>`).

### RSS 2.0 (`<rss><channel>...</channel></rss>`)

- Channel fields: `<title>`, `<link>` (text), `<description>`, `<language>`,
  `<pubDate>` → `published`, `<lastBuildDate>` → `updated`,
  `<managingEditor>` → one author, `<category>` (repeatable, document order),
  `<item>` → entries. `<rss>` without a `<channel>` is `NotAFeed`.
- Item fields: `<title>`, `<link>`, `<description>` → `summary`,
  `<content:encoded>` → `content`, `<guid>` → `id` (any `isPermaLink`),
  `<pubDate>` → `published` and `updated`, `<dc:creator>` and `<author>` →
  `authors` (document order), `<category>` → `categories`, `<enclosure>` →
  `enclosures`.
- Enclosures: `url` is required (an empty or missing `url` skips the
  enclosure); `type` maps to `mime_type`; `length` maps to `length` when it
  parses as `u64`, otherwise `None`.
- Scalar fields take the first non-empty value; lists keep document order.
- HTML inside `<description>` or `<content:encoded>` (CDATA or escaped
  markup) stays as text: `<![CDATA[<p>Hi</p>]]>` becomes `<p>Hi</p>` and
  `&lt;p&gt;Hi&lt;/p&gt;` also becomes `<p>Hi</p>`.

### Atom 1.0 (`<feed>...</feed>`)

- Feed fields: `<title>`, `<subtitle>` (preferred) or `<tagline>` →
  `description`, `<updated>` → `updated`, `<published>` → `published` when
  present, `<author>` → `authors`, `<category term="...">` → `categories`,
  `<entry>` → entries. `language` comes from `xml:lang` on the `<feed>`
  element.
- Authors use the `<name>` child when present, otherwise the flattened text
  of `<author>`.
- Links: the first `<link>` whose `rel` is absent or contains `alternate`
  (`rel` tokens are case-insensitive and space-separated) becomes the
  primary `link`. If none exists, the first link that is neither `self` nor
  `enclosure` is used.
  `<link rel="enclosure" href="..." type="..." length="...">`
  becomes an enclosure on entries.
- Entry fields: `<title>`, `<summary>` → `summary`, `<content>` → `content`
  (a `src`-only content element with no text is ignored), `<id>` → `id`,
  `<published>` → `published`, `<updated>` → `updated`, `<author>`,
  `<category term>`, and links as above.
- A missing `<published>` stays `None`; it is never derived from `<updated>`.

### Dates

- RSS `<pubDate>`, `<lastBuildDate>`: RFC 2822. Optional weekday (text before
  the first comma is ignored), 2-digit or 4-digit ASCII-digit year with no
  sign (00–49 → 2000s, 50–99 → 1900s), optional seconds, full or 3-letter month names, named zones
  `GMT`, `UT`, `UTC`, `EST`, `EDT`, `CST`, `CDT`, `MST`, `MDT`, `PST`, `PDT`,
  and numeric offsets `±HHMM`.
- Atom dates: RFC 3339 with `Z` or `±HH:MM` and optional fractional seconds.
  A date without an offset is invalid.
- Invalid or unrecognised dates become `None`; they never fail the parse.

## Divergences and limits

- No DTD or entity expansion. `<!DOCTYPE ...>` is skipped, its internal
  subset is not interpreted, and declared entities are not expanded. Other
  `<!...>` declarations are `MalformedXml`.
- Only RSS 2.0-shaped `<rss>` documents and Atom 1.0-shaped `<feed>`
  documents. RSS 1.0 / RDF roots return `Unsupported`; RSS 0.9x documents
  shaped like RSS 2.0 and Atom 0.3 documents shaped like Atom 1.0 are parsed
  as `Rss2` / `Atom10`; JSON Feed, CDF and other formats are not supported.
- Elements with child elements are flattened to their descendant text.
  There is no XHTML serialization: `<title type="html"><b>Hi</b></title>`
  gives `"Hi"`, not `"<b>Hi</b>"`. Use CDATA or escaped HTML to keep markup.
- Atom `<author>` with a `<name>` child uses only that child's text; other
  child elements (`email`, `uri`) are not exposed.
- Channel-level `<pubDate>` on an Atom feed is not treated specially;
  `<published>` is read when present.
- Feed-level RSS `<pubDate>` and Atom `<published>` are mapped to
  `Feed.published`; Atom `<updated>` is not copied into `published`.
- No relative URL resolution (links and enclosure URLs are returned as
  written, trimmed and entity-decoded), no HTML sanitization, no HTTP
  fetching, no content type guessing and no `feedparser`-style `bozo` flags
  or detail dicts.
- Attribute values may not contain a literal `<`, and duplicate attribute
  names are rejected (XML well-formedness).

## Examples

```rust
use feedparser::{parse, FeedError};

let feed = parse(
    r#"<feed xmlns="http://www.w3.org/2005/Atom">
      <title>Example</title>
      <link rel="self" href="https://example.com/atom.xml"/>
      <link href="https://example.com/"/>
      <entry><title>First</title><id>tag:1</id><updated>not-a-date</updated></entry>
    </feed>"#,
)
.unwrap();
assert_eq!(feed.link.as_deref(), Some("https://example.com/"));
assert!(feed.entries[0].updated.is_none()); // bad dates become None
assert!(matches!(parse("<html><body/></html>"), Err(FeedError::NotAFeed)));
```

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/feedparser cargo test -p feedparser --all-features --locked --offline
```

The suite covers full RSS 2.0 and Atom 1.0 documents, multiple entries,
CDATA, entities and numeric references, namespace prefixes, quoting styles,
self-closing elements, enclosure edge cases, link preference rules, author
and category handling, RFC 2822 and RFC 3339 dates (valid, invalid and
signed-year rejection),
malformed XML, non-feed and RDF roots, DOCTYPE skipping, whitespace trimming,
UTF-8 BOM and non-ASCII content.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/feedparser
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/feedparser
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/feedparser-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
