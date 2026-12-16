use markdown::{to_html, Markdown};

fn tables(input: &str) -> String {
    Markdown::new().tables(true).render(input)
}

// ---------------------------------------------------------------------------
// Headings, paragraphs, breaks
// ---------------------------------------------------------------------------

#[test]
fn heading_levels() {
    assert_eq!(to_html("# Hello"), "<h1>Hello</h1>");
    assert_eq!(to_html("## Second"), "<h2>Second</h2>");
    assert_eq!(to_html("### Third"), "<h3>Third</h3>");
    assert_eq!(to_html("#### Fourth"), "<h4>Fourth</h4>");
    assert_eq!(to_html("##### Fifth"), "<h5>Fifth</h5>");
    assert_eq!(to_html("###### Sixth"), "<h6>Sixth</h6>");
}

#[test]
fn heading_edge_cases() {
    // Seven hashes is not a heading.
    assert_eq!(to_html("####### Seventh"), "<p>####### Seventh</p>");
    // No space after the hashes is not a heading.
    assert_eq!(to_html("#hashtag"), "<p>#hashtag</p>");
    // Closing hashes are stripped when preceded by a space.
    assert_eq!(to_html("## Title ##"), "<h2>Title</h2>");
    assert_eq!(to_html("# Title #"), "<h1>Title</h1>");
    // Hashes without a space before them stay.
    assert_eq!(to_html("# C#"), "<h1>C#</h1>");
    // Empty heading.
    assert_eq!(to_html("###"), "<h3></h3>");
    // Inline markup inside a heading.
    assert_eq!(to_html("# Hello *you*"), "<h1>Hello <em>you</em></h1>");
    // Up to three leading spaces are allowed.
    assert_eq!(to_html("   # Indented"), "<h1>Indented</h1>");
    // Four spaces make an indented code block instead.
    assert_eq!(
        to_html("    # Not a heading"),
        "<pre><code># Not a heading\n</code></pre>"
    );
}

#[test]
fn paragraphs_and_blank_lines() {
    assert_eq!(to_html("Hello, world!"), "<p>Hello, world!</p>");
    assert_eq!(
        to_html("first line\nsecond line"),
        "<p>first line\nsecond line</p>"
    );
    assert_eq!(to_html("one\n\ntwo"), "<p>one</p>\n<p>two</p>");
    assert_eq!(to_html("one\n\n\n\ntwo"), "<p>one</p>\n<p>two</p>");
    assert_eq!(to_html(""), "");
    assert_eq!(to_html("   \n\t\n"), "");
}

#[test]
fn hard_breaks_need_two_trailing_spaces() {
    assert_eq!(
        to_html("line one  \nline two"),
        "<p>line one<br>\nline two</p>"
    );
    assert_eq!(
        to_html("line one   \nline two"),
        "<p>line one<br>\nline two</p>"
    );
    // A single trailing space is not a hard break.
    assert_eq!(to_html("line one \nline two"), "<p>line one\nline two</p>");
    // Two trailing spaces on the final line do not add a break.
    assert_eq!(to_html("only line  "), "<p>only line</p>");
}

#[test]
fn multiple_blocks_are_joined_by_newlines() {
    assert_eq!(
        to_html("# Title\n\nSome *text*.\n\n- a\n- b"),
        "<h1>Title</h1>\n<p>Some <em>text</em>.</p>\n<ul>\n<li>a</li>\n<li>b</li>\n</ul>"
    );
    // No trailing newline.
    assert!(!to_html("# Title").ends_with('\n'));
}

#[test]
fn crlf_and_cr_are_normalized() {
    assert_eq!(
        to_html("# Hi\r\n\r\nText **bold**\r\n"),
        "<h1>Hi</h1>\n<p>Text <strong>bold</strong></p>"
    );
    assert_eq!(to_html("a\rb"), "<p>a\nb</p>");
}

// ---------------------------------------------------------------------------
// Inline markup
// ---------------------------------------------------------------------------

#[test]
fn strong_and_emphasis_pinned() {
    assert_eq!(
        to_html("Hello **world** and *you*"),
        "<p>Hello <strong>world</strong> and <em>you</em></p>"
    );
    assert_eq!(to_html("**bold**"), "<p><strong>bold</strong></p>");
    assert_eq!(to_html("__bold__"), "<p><strong>bold</strong></p>");
    assert_eq!(to_html("_italic_"), "<p><em>italic</em></p>");
    assert_eq!(
        to_html("**bold _and italic_**"),
        "<p><strong>bold <em>and italic</em></strong></p>"
    );
    assert_eq!(
        to_html("**a *b* c**"),
        "<p><strong>a <em>b</em> c</strong></p>"
    );
}

#[test]
fn underscore_does_not_emphasize_inside_words() {
    assert_eq!(to_html("snake_case_name"), "<p>snake_case_name</p>");
    assert_eq!(
        to_html("some_long_identifier_here"),
        "<p>some_long_identifier_here</p>"
    );
    // Asterisks do emphasize inside words.
    assert_eq!(to_html("foo*bar*baz"), "<p>foo<em>bar</em>baz</p>");
    // Underscore works at word boundaries.
    assert_eq!(to_html("a _b_ c"), "<p>a <em>b</em> c</p>");
    assert_eq!(to_html("(_x_)"), "<p>(<em>x</em>)</p>");
}

#[test]
fn unmatched_markers_stay_literal() {
    assert_eq!(to_html("2 * 3 * 4"), "<p>2 * 3 * 4</p>");
    assert_eq!(to_html("a ** b"), "<p>a ** b</p>");
    assert_eq!(to_html("*no close"), "<p>*no close</p>");
    assert_eq!(to_html("_no close"), "<p>_no close</p>");
    assert_eq!(to_html("**"), "<p>**</p>");
    assert_eq!(to_html("*not closed here"), "<p>*not closed here</p>");
}

#[test]
fn inline_code_spans() {
    assert_eq!(
        to_html("Use `cargo test` now"),
        "<p>Use <code>cargo test</code> now</p>"
    );
    assert_eq!(to_html("`a < b`"), "<p><code>a &lt; b</code></p>");
    assert_eq!(
        to_html("`x & y > z`"),
        "<p><code>x &amp; y &gt; z</code></p>"
    );
    // Quotes in code are not escaped.
    assert_eq!(to_html("`\"quoted\"`"), "<p><code>\"quoted\"</code></p>");
    // Entities inside code are shown literally.
    assert_eq!(to_html("`&amp;`"), "<p><code>&amp;amp;</code></p>");
    // Markup inside code is not parsed.
    assert_eq!(
        to_html("`**not bold** _nor em_`"),
        "<p><code>**not bold** _nor em_</code></p>"
    );
    // Double-backtick spans can contain single backticks.
    assert_eq!(to_html("``a ` b``"), "<p><code>a ` b</code></p>");
    // Unmatched backticks are literal.
    assert_eq!(to_html("a ` b"), "<p>a ` b</p>");
}

#[test]
fn links_with_and_without_titles() {
    assert_eq!(
        to_html("[Rust](https://www.rust-lang.org)"),
        "<p><a href=\"https://www.rust-lang.org\">Rust</a></p>"
    );
    assert_eq!(
        to_html("[Rust](https://www.rust-lang.org \"Rust site\")"),
        "<p><a href=\"https://www.rust-lang.org\" title=\"Rust site\">Rust</a></p>"
    );
    assert_eq!(
        to_html("[docs](/guide 'Guide')"),
        "<p><a href=\"/guide\" title=\"Guide\">docs</a></p>"
    );
    assert_eq!(
        to_html("[**bold** link](https://example.com/a?b=1&c=2)"),
        "<p><a href=\"https://example.com/a?b=1&amp;c=2\"><strong>bold</strong> link</a></p>"
    );
    assert_eq!(
        to_html("[space](<https://example.com/a b>)"),
        "<p><a href=\"https://example.com/a b\">space</a></p>"
    );
    // Parentheses inside the destination are balanced.
    assert_eq!(
        to_html("[Rust](https://en.wikipedia.org/wiki/Rust_(programming_language))"),
        "<p><a href=\"https://en.wikipedia.org/wiki/Rust_(programming_language)\">Rust</a></p>"
    );
    // Brackets without a destination stay literal.
    assert_eq!(
        to_html("[not a link] and text"),
        "<p>[not a link] and text</p>"
    );
    // Quotes in a title are attribute-escaped (MarkupSafe uses &#34; and &#39;).
    assert_eq!(
        to_html(r#"[x](/a 'say "hi"')"#),
        "<p><a href=\"/a\" title=\"say &#34;hi&#34;\">x</a></p>"
    );
    assert_eq!(
        to_html(r#"[x](/a "it's fine")"#),
        "<p><a href=\"/a\" title=\"it&#39;s fine\">x</a></p>"
    );
}

#[test]
fn images() {
    assert_eq!(
        to_html("![logo](/logo.png)"),
        "<p><img src=\"/logo.png\" alt=\"logo\"></p>"
    );
    assert_eq!(
        to_html("![logo](/logo.png \"The logo\")"),
        "<p><img src=\"/logo.png\" alt=\"logo\" title=\"The logo\"></p>"
    );
    assert_eq!(
        to_html("![a \"quote\" & more](/i.png)"),
        "<p><img src=\"/i.png\" alt=\"a &#34;quote&#34; &amp; more\"></p>"
    );
    // An image inside a link.
    assert_eq!(
        to_html("[![badge](/b.svg)](https://example.com)"),
        "<p><a href=\"https://example.com\"><img src=\"/b.svg\" alt=\"badge\"></a></p>"
    );
    // A lone exclamation mark is text.
    assert_eq!(to_html("Hello!"), "<p>Hello!</p>");
}

#[test]
fn autolinks() {
    assert_eq!(
        to_html("<https://example.com/path?x=1&y=2>"),
        "<p><a href=\"https://example.com/path?x=1&amp;y=2\">https://example.com/path?x=1&amp;y=2</a></p>"
    );
    assert_eq!(
        to_html("See <http://example.com>."),
        "<p>See <a href=\"http://example.com\">http://example.com</a>.</p>"
    );
    assert_eq!(
        to_html("<mailto:foo@example.com>"),
        "<p><a href=\"mailto:foo@example.com\">foo@example.com</a></p>"
    );
}

#[test]
fn backslash_escapes() {
    assert_eq!(to_html(r"\*not em\*"), "<p>*not em*</p>");
    assert_eq!(to_html(r"\_not em\_"), "<p>_not em_</p>");
    assert_eq!(to_html(r"\`not code\`"), "<p>`not code`</p>");
    assert_eq!(to_html(r"\[not a link\](url)"), "<p>[not a link](url)</p>");
    assert_eq!(to_html(r"\# not a heading"), "<p># not a heading</p>");
    assert_eq!(to_html(r"a \\ b"), "<p>a \\ b</p>");
    // Backslash before a non-punctuation character stays.
    assert_eq!(to_html(r"a \b"), "<p>a \\b</p>");
}

#[test]
fn text_escaping_and_entities() {
    assert_eq!(to_html("a < b & c > d"), "<p>a &lt; b &amp; c &gt; d</p>");
    assert_eq!(to_html("\"quotes\" stay"), "<p>\"quotes\" stay</p>");
    // Existing entities are preserved in normal text.
    assert_eq!(
        to_html("&copy; 2026 &amp; &lt;tag&gt;"),
        "<p>&copy; 2026 &amp; &lt;tag&gt;</p>"
    );
    assert_eq!(to_html("&#169; &#xA9;"), "<p>&#169; &#xA9;</p>");
    // A bare ampersand is escaped.
    assert_eq!(to_html("AT&T"), "<p>AT&amp;T</p>");
    assert_eq!(to_html("a & b"), "<p>a &amp; b</p>");
}

#[test]
fn inline_raw_html_passes_through() {
    assert_eq!(
        to_html("Hello <b>world</b> and <em>friends</em>"),
        "<p>Hello <b>world</b> and <em>friends</em></p>"
    );
    assert_eq!(
        to_html("A <br/> and <span class=\"x\">span</span>"),
        "<p>A <br/> and <span class=\"x\">span</span></p>"
    );
    // Tags inside code spans are escaped.
    assert_eq!(to_html("`<b>`"), "<p><code>&lt;b&gt;</code></p>");
}

// ---------------------------------------------------------------------------
// Blocks: code, quotes, lists, rules, raw HTML
// ---------------------------------------------------------------------------

#[test]
fn fenced_code_blocks_pinned() {
    assert_eq!(
        to_html("```rust\nfn main() {}\n```"),
        "<pre><code class=\"language-rust\">fn main() {}\n</code></pre>"
    );
    assert_eq!(
        to_html("```\nplain text\n```"),
        "<pre><code>plain text\n</code></pre>"
    );
    assert_eq!(
        to_html("```python extra info\nprint(1)\n```"),
        "<pre><code class=\"language-python\">print(1)\n</code></pre>"
    );
    // Tilde fences work too.
    assert_eq!(
        to_html("~~~js\nlet x = 1;\n~~~"),
        "<pre><code class=\"language-js\">let x = 1;\n</code></pre>"
    );
}

#[test]
fn fenced_code_content_is_escaped_and_not_parsed() {
    assert_eq!(
        to_html("```\nif a < b && c > d { \"x\" }\n```"),
        "<pre><code>if a &lt; b &amp;&amp; c &gt; d { \"x\" }\n</code></pre>"
    );
    assert_eq!(
        to_html("```\n**not bold** & [not](link)\n```"),
        "<pre><code>**not bold** &amp; [not](link)\n</code></pre>"
    );
    // Empty fenced block.
    assert_eq!(to_html("```\n```"), "<pre><code></code></pre>");
    // A longer closing fence closes a shorter opening fence.
    assert_eq!(to_html("```\ncode\n````"), "<pre><code>code\n</code></pre>");
    // Unclosed fence runs to the end of the document.
    assert_eq!(
        to_html("```rust\nfn main() {}\n"),
        "<pre><code class=\"language-rust\">fn main() {}\n</code></pre>"
    );
}

#[test]
fn indented_code_blocks() {
    assert_eq!(
        to_html("    let x = 1;\n    let y = 2;"),
        "<pre><code>let x = 1;\nlet y = 2;\n</code></pre>"
    );
    assert_eq!(
        to_html("    a < b && c > d"),
        "<pre><code>a &lt; b &amp;&amp; c &gt; d\n</code></pre>"
    );
    // A tab counts as one indentation level.
    assert_eq!(
        to_html("\tindented by tab"),
        "<pre><code>indented by tab\n</code></pre>"
    );
    // Blank lines inside the block are kept; trailing blank lines are dropped.
    assert_eq!(
        to_html("    line one\n\n    line two"),
        "<pre><code>line one\n\nline two\n</code></pre>"
    );
    // A paragraph followed by an indented line starts a code block.
    assert_eq!(
        to_html("text\n\n    code"),
        "<p>text</p>\n<pre><code>code\n</code></pre>"
    );
}

#[test]
fn blockquotes() {
    assert_eq!(
        to_html("> quoted **bold**"),
        "<blockquote>\n<p>quoted <strong>bold</strong></p>\n</blockquote>"
    );
    assert_eq!(
        to_html("> line one\n> line two"),
        "<blockquote>\n<p>line one\nline two</p>\n</blockquote>"
    );
    assert_eq!(
        to_html("> # Head\n>\n> Para"),
        "<blockquote>\n<h1>Head</h1>\n<p>Para</p>\n</blockquote>"
    );
    assert_eq!(
        to_html(">> nested"),
        "<blockquote>\n<blockquote>\n<p>nested</p>\n</blockquote>\n</blockquote>"
    );
    assert_eq!(to_html(">"), "<blockquote>\n</blockquote>");
    // A blockquote ends at the first line without `>`.
    assert_eq!(
        to_html("> quote\nafter"),
        "<blockquote>\n<p>quote</p>\n</blockquote>\n<p>after</p>"
    );
}

#[test]
fn unordered_and_ordered_lists_pinned() {
    assert_eq!(to_html("- a\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
    assert_eq!(
        to_html("1. one\n2. two"),
        "<ol>\n<li>one</li>\n<li>two</li>\n</ol>"
    );
    assert_eq!(
        to_html("* star\n+ plus\n- dash"),
        "<ul>\n<li>star</li>\n<li>plus</li>\n<li>dash</li>\n</ul>"
    );
    assert_eq!(
        to_html("- **bold** item\n- item with [link](/x)"),
        "<ul>\n<li><strong>bold</strong> item</li>\n<li>item with <a href=\"/x\">link</a></li>\n</ul>"
    );
    assert_eq!(to_html("-"), "<p>-</p>");
    assert_eq!(
        to_html("1. first\n1. second\n1. third"),
        "<ol>\n<li>first</li>\n<li>second</li>\n<li>third</li>\n</ol>"
    );
}

#[test]
fn list_edge_cases() {
    // Blank lines between items keep the list going.
    assert_eq!(to_html("- a\n\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
    // A list ends at a blank line followed by a different block.
    assert_eq!(
        to_html("- a\n- b\n\nParagraph"),
        "<ul>\n<li>a</li>\n<li>b</li>\n</ul>\n<p>Paragraph</p>"
    );
    // A heading after a list starts a new block.
    assert_eq!(
        to_html("- a\n# Head"),
        "<ul>\n<li>a</li>\n</ul>\n<h1>Head</h1>"
    );
    // Ordered and unordered lists do not merge.
    assert_eq!(
        to_html("- a\n1. b"),
        "<ul>\n<li>a</li>\n</ul>\n<ol>\n<li>b</li>\n</ol>"
    );
    // Continuation lines are inline text joined by a newline.
    assert_eq!(
        to_html("- first line\n  second line\n- next"),
        "<ul>\n<li>first line\nsecond line</li>\n<li>next</li>\n</ul>"
    );
    // Lazy continuation of an item's text.
    assert_eq!(
        to_html("- item text\ncontinued lazily"),
        "<ul>\n<li>item text\ncontinued lazily</li>\n</ul>"
    );
    // Nested markers are flattened into sibling items.
    assert_eq!(to_html("- a\n  - b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
    // Not a list: the marker needs a following space.
    assert_eq!(to_html("-not a list"), "<p>-not a list</p>");
    assert_eq!(to_html("2.5 is a number"), "<p>2.5 is a number</p>");
    // A `)` delimiter is accepted for ordered items.
    assert_eq!(to_html("1) one"), "<ol>\n<li>one</li>\n</ol>");
    // Empty items.
    assert_eq!(to_html("- \n- b"), "<ul>\n<li></li>\n<li>b</li>\n</ul>");
}

#[test]
fn horizontal_rules() {
    assert_eq!(to_html("---"), "<hr>");
    assert_eq!(to_html("***"), "<hr>");
    assert_eq!(to_html("___"), "<hr>");
    assert_eq!(to_html("- - -"), "<hr>");
    assert_eq!(to_html("  ***  "), "<hr>");
    assert_eq!(to_html("----"), "<hr>");
    // Fewer than three markers is not a rule.
    assert_eq!(to_html("--"), "<p>--</p>");
    // A rule between paragraphs becomes its own block.
    assert_eq!(
        to_html("above\n\n---\n\nbelow"),
        "<p>above</p>\n<hr>\n<p>below</p>"
    );
    // A rule interrupts a paragraph.
    assert_eq!(to_html("above\n---"), "<p>above</p>\n<hr>");
}

#[test]
fn raw_html_blocks_pass_through() {
    assert_eq!(
        to_html("<div class=\"box\">\n  <p>raw</p>\n</div>"),
        "<div class=\"box\">\n  <p>raw</p>\n</div>"
    );
    assert_eq!(
        to_html("<div>\nraw *not em*\n</div>\n\nAfter"),
        "<div>\nraw *not em*\n</div>\n<p>After</p>"
    );
    assert_eq!(
        to_html("<!-- a comment -->\n<p>x</p>"),
        "<!-- a comment -->\n<p>x</p>"
    );
    // A closing tag at line start is raw too.
    assert_eq!(to_html("</div>"), "</div>");
    // An autolink at line start is not treated as an HTML block.
    assert_eq!(
        to_html("<https://example.com>"),
        "<p><a href=\"https://example.com\">https://example.com</a></p>"
    );
}

// ---------------------------------------------------------------------------
// Tables
// ---------------------------------------------------------------------------

#[test]
fn tables_are_off_by_default() {
    let input = "| Name | Age |\n| --- | --- |\n| Alice | 30 |";
    assert_eq!(
        to_html(input),
        "<p>| Name | Age |\n| --- | --- |\n| Alice | 30 |</p>"
    );
    assert!(!to_html(input).contains("<table>"));
    assert!(!Markdown::new()
        .tables(false)
        .render(input)
        .contains("<table>"));
}

#[test]
fn pipe_table_pinned_output() {
    let input = "| Name | Age |\n| --- | --- |\n| Alice | 30 |\n| Bob | 7 |";
    assert_eq!(
        tables(input),
        "<table>\n<thead>\n<tr>\n<th>Name</th>\n<th>Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>Alice</td>\n<td>30</td>\n</tr>\n<tr>\n<td>Bob</td>\n<td>7</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn pipe_table_alignments() {
    let input =
        "| Left | Center | Right | Default |\n| :--- | :---: | ---: | --- |\n| a | b | c | d |";
    let expected = "<table>\n<thead>\n<tr>\n<th align=\"left\">Left</th>\n<th align=\"center\">Center</th>\n<th align=\"right\">Right</th>\n<th>Default</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">a</td>\n<td align=\"center\">b</td>\n<td align=\"right\">c</td>\n<td>d</td>\n</tr>\n</tbody>\n</table>";
    assert_eq!(tables(input), expected);
}

#[test]
fn pipe_table_without_outer_pipes_and_without_body() {
    assert_eq!(
        tables("Name | Age\n--- | ---:\nAlice | 30"),
        "<table>\n<thead>\n<tr>\n<th>Name</th>\n<th align=\"right\">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>Alice</td>\n<td align=\"right\">30</td>\n</tr>\n</tbody>\n</table>"
    );
    assert_eq!(
        tables("| A | B |\n| --- | --- |"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n</table>"
    );
}

#[test]
fn pipe_table_cells_inline_escaped_and_ragged() {
    // Inline markup and entities in cells.
    assert_eq!(
        tables("| A | B |\n| --- | --- |\n| **bold** | a < b |"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td><strong>bold</strong></td>\n<td>a &lt; b</td>\n</tr>\n</tbody>\n</table>"
    );
    // An escaped pipe stays inside a cell and renders as a literal pipe.
    assert_eq!(
        tables("| A | B |\n| --- | --- |\n| x \\| y | z |"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>x | y</td>\n<td>z</td>\n</tr>\n</tbody>\n</table>"
    );
    // Extra cells are dropped; missing cells are padded with empty cells.
    assert_eq!(
        tables("| A | B |\n| --- | --- |\n| 1 | 2 | 3 |\n| only |"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n<tr>\n<td>only</td>\n<td></td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn pipe_table_detection_edge_cases() {
    // Delimiter cell count must match the header cell count.
    assert_eq!(
        tables("| A | B |\n| --- |\n| 1 | 2 |"),
        "<p>| A | B |\n| --- |\n| 1 | 2 |</p>"
    );
    // Invalid delimiter cells are not tables.
    assert_eq!(
        tables("| A | B |\n| --- | nope |"),
        "<p>| A | B |\n| --- | nope |</p>"
    );
    // A table ends at a blank line.
    assert_eq!(
        tables("| A |\n| --- |\n| 1 |\n\nText"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n<p>Text</p>"
    );
    // A table ends at a line without a pipe.
    assert_eq!(
        tables("| A |\n| --- |\n| 1 |\nnot a row"),
        "<table>\n<thead>\n<tr>\n<th>A</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n<p>not a row</p>"
    );
    // Single-column table with outer pipes.
    assert_eq!(
        tables("| Only |\n| :---: |\n| x |"),
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Only</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"center\">x</td>\n</tr>\n</tbody>\n</table>"
    );
    // Table between other blocks.
    assert_eq!(
        tables("# T\n\n| A |\n| --- |\n| 1 |\n\nAfter"),
        "<h1>T</h1>\n<table>\n<thead>\n<tr>\n<th>A</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n</tr>\n</tbody>\n</table>\n<p>After</p>"
    );
}

// ---------------------------------------------------------------------------
// Combinations
// ---------------------------------------------------------------------------

#[test]
fn combined_document() {
    let input = "# Release notes\n\nA **small** release with `code`.\n\n- fast\n- tested\n\n> Quote with [link](/docs).\n\n```rust\nlet ok = true;\n```\n";
    let expected = "<h1>Release notes</h1>\n<p>A <strong>small</strong> release with <code>code</code>.</p>\n<ul>\n<li>fast</li>\n<li>tested</li>\n</ul>\n<blockquote>\n<p>Quote with <a href=\"/docs\">link</a>.</p>\n</blockquote>\n<pre><code class=\"language-rust\">let ok = true;\n</code></pre>";
    assert_eq!(to_html(input), expected);
}

#[test]
fn builder_is_reusable_and_cloneable() {
    let md = Markdown::new().tables(true);
    let first = md.render("| A |\n| --- |\n| 1 |");
    let second = md.clone().render("| A |\n| --- |\n| 1 |");
    assert_eq!(first, second);
    assert!(first.contains("<table>"));
    assert_eq!(Markdown::default(), Markdown::new());
    assert!(!Markdown::default()
        .render("| A |\n| --- |\n| 1 |")
        .contains("<table>"));
}

#[test]
fn deep_blockquotes_are_bounded_without_stack_overflow() {
    let input = format!("{}x", ">".repeat(5000));
    let html = to_html(&input);
    assert!(html.contains('x'));
    assert!(html.starts_with("<blockquote>\n"));
    assert_eq!(html.matches("<blockquote>").count(), 64);
    assert!(html.contains("&gt;"));
}

#[test]
fn deep_inline_links_and_emphasis_are_bounded_without_stack_overflow() {
    let depth = 200;
    let links = format!("{}x{}", "[".repeat(depth), "](u)".repeat(depth));
    let html = to_html(&links);
    assert!(html.contains('x'));
    assert!(html.matches("<a href=\"u\">").count() <= 64);

    let emphasis = format!("{}x{}", "*".repeat(5000), "*".repeat(5000));
    let html = to_html(&emphasis);
    assert!(html.contains('x'));
    assert!(html.len() > 5000);
}
