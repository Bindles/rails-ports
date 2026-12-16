#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Markdown to HTML conversion shaped like Python-Markdown's core syntax.
//!
//! [`Markdown`] is a small builder; [`to_html`] is a shortcut with default
//! settings. Supported blocks: fenced code blocks (backticks or tildes),
//! ATX headings, thematic breaks, blockquotes, unordered and ordered lists,
//! pipe tables (opt-in with [`Markdown::tables`]), indented code blocks, raw
//! HTML blocks and paragraphs. Supported inline markup: backslash escapes,
//! code spans, images, links, autolinks, strong and emphasis, and raw inline
//! HTML. The crate depends on `markupsafe` for attribute escaping.
//!
//! ```
//! use markdown::{to_html, Markdown};
//!
//! assert_eq!(to_html("# Hello"), "<h1>Hello</h1>");
//! assert_eq!(
//!     to_html("Hello **world** and *you*"),
//!     "<p>Hello <strong>world</strong> and <em>you</em></p>"
//! );
//! assert_eq!(
//!     to_html("```rust\nfn main() {}\n```"),
//!     "<pre><code class=\"language-rust\">fn main() {}\n</code></pre>"
//! );
//!
//! let html = Markdown::new().tables(true).render(
//!     "| Name | Age |\n| --- | ---: |\n| Alice | 30 |",
//! );
//! assert!(html.starts_with("<table>\n<thead>\n<tr>\n<th>Name</th>"));
//! ```
//!
//! # Output rules
//!
//! - Blocks are joined with a single newline; there is no trailing newline
//!   and empty input gives an empty string.
//! - Lines are normalized from `\r\n` and `\r` to `\n` before parsing.
//! - Text and code content escape `&`, `<` and `>` only. Attribute values
//!   (URLs, titles, alt text, code language) are escaped with
//!   [`markupsafe::escape`], which also escapes quotes.
//! - Existing entities in normal text (`&amp;`, `&#169;`, `&#xA9;`) are kept
//!   as written. Code spans and code blocks escape every `&`, so an entity in
//!   code is shown literally.
//! - Raw HTML passes through unchanged, both as a block (a line starting with
//!   `<tag`, `</tag`, `<!` or `<?` until the next blank line) and inline (for
//!   example `<b>`). This crate does not sanitize HTML; clean untrusted
//!   output with a sanitizer such as the `bleach` crate in this workspace.
//!
//! # Limits and divergences from Python-Markdown
//!
//! - No reference-style links or images, no footnotes, no definition lists,
//!   no setext headings, no strikethrough, no tables of contents and no
//!   extensions beyond GFM pipe tables.
//! - Lists are flat: nested lists are not built, indented markers become
//!   sibling items, continuation lines are rendered as inline text joined by
//!   newlines, and `<ol>` has no `start` attribute.
//! - Blockquotes do not take lazy continuation lines; every line needs `>`.
//! - Indented code blocks are recognized only at the top level.
//! - Emphasis markers nest for simple cases only (`**a *b* c**` works);
//!   runs of three or more markers are not special-cased.
//! - Link destinations cannot contain spaces unless written as `<...>`, and
//!   titles must be quoted with `"` or `'`.
//! - Pipe table cells are split on unescaped `|`; `\|` puts a literal pipe in
//!   a cell. Extra cells in a body row are dropped and missing cells are
//!   filled with empty strings.
//! - No smart punctuation, no code highlighting and no HTML sanitizing.
//! - Nesting is capped at 64 levels for blockquotes and for inline link labels
//!   and emphasis. Deeper markers are rendered as escaped literal text instead
//!   of recursing, so untrusted input cannot exhaust the stack.

/// Maximum recursive nesting depth for blockquotes and inline containers.
const MAX_NESTING_DEPTH: usize = 64;

/// Converts Markdown to HTML.
///
/// Defaults to the core syntax without pipe tables. Chain
/// [`Markdown::tables`] to enable GFM pipe tables.
///
/// ```
/// use markdown::Markdown;
///
/// let md = Markdown::new();
/// assert_eq!(md.render("- a\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
/// assert_eq!(
///     Markdown::new().tables(true).render("| a | b |\n| --- | --- |\n| 1 | 2 |"),
///     "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Markdown {
    tables: bool,
}

impl Markdown {
    /// Creates a converter with pipe tables disabled.
    pub fn new() -> Markdown {
        Markdown { tables: false }
    }

    /// Enables or disables GFM pipe tables (disabled by default).
    pub fn tables(mut self, enabled: bool) -> Markdown {
        self.tables = enabled;
        self
    }

    /// Renders `input` to HTML.
    pub fn render(&self, input: &str) -> String {
        let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines: Vec<&str> = normalized.split('\n').collect();
        // A trailing newline ends the last line; it does not add a blank line.
        if normalized.ends_with('\n') {
            lines.pop();
        }
        self.render_blocks(&lines)
    }

    fn render_blocks(&self, lines: &[&str]) -> String {
        self.render_blocks_depth(lines, 0)
    }

    fn render_blocks_depth(&self, lines: &[&str], depth: usize) -> String {
        let mut blocks: Vec<String> = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if is_blank(line) {
                i += 1;
                continue;
            }

            if let Some((marker, run, info, indent)) = fence_open(line) {
                let mut content: Vec<String> = Vec::new();
                let mut j = i + 1;
                let mut closed = false;
                while j < lines.len() {
                    if fence_close(lines[j], marker, run) {
                        closed = true;
                        break;
                    }
                    let mut content_line = lines[j];
                    let mut stripped = 0;
                    while stripped < indent && content_line.starts_with(' ') {
                        content_line = &content_line[1..];
                        stripped += 1;
                    }
                    content.push(content_line.to_string());
                    j += 1;
                }
                let next = if closed { j + 1 } else { j };
                let mut html = String::from("<pre><code");
                let language = info.split_whitespace().next().unwrap_or("");
                if !language.is_empty() {
                    html.push_str(" class=\"language-");
                    html.push_str(&escape_attrib(language));
                    html.push('"');
                }
                html.push('>');
                if !content.is_empty() {
                    html.push_str(&escape_cdata(&content.join("\n")));
                    html.push('\n');
                }
                html.push_str("</code></pre>");
                blocks.push(html);
                i = next;
                continue;
            }

            if let Some((level, content)) = heading(line) {
                let rendered = render_inline(&content);
                blocks.push(format!("<h{level}>{rendered}</h{level}>"));
                i += 1;
                continue;
            }

            if is_hr(line) {
                blocks.push("<hr>".to_string());
                i += 1;
                continue;
            }

            if depth < MAX_NESTING_DEPTH && blockquote_content(line).is_some() {
                let mut inner: Vec<&str> = Vec::new();
                let mut j = i;
                while j < lines.len() {
                    if let Some(rest) = blockquote_content(lines[j]) {
                        inner.push(rest);
                        j += 1;
                    } else {
                        break;
                    }
                }
                let rendered = self.render_blocks_depth(&inner, depth + 1);
                if rendered.is_empty() {
                    blocks.push("<blockquote>\n</blockquote>".to_string());
                } else {
                    blocks.push(format!("<blockquote>\n{rendered}\n</blockquote>"));
                }
                i = j;
                continue;
            }

            if unordered_item(line).is_some() || ordered_item(line).is_some() {
                let ordered = ordered_item(line).is_some();
                let (html, next) = self.parse_list(lines, i, ordered);
                blocks.push(html);
                i = next;
                continue;
            }

            if self.tables {
                if let Some((html, next)) = self.parse_table(lines, i) {
                    blocks.push(html);
                    i = next;
                    continue;
                }
            }

            if is_indented_code(line) {
                let mut code_lines: Vec<&str> = Vec::new();
                let mut j = i;
                while j < lines.len() {
                    if is_blank(lines[j]) {
                        let mut k = j;
                        let mut blanks = 0;
                        while k < lines.len() && is_blank(lines[k]) {
                            blanks += 1;
                            k += 1;
                        }
                        if k < lines.len() && is_indented_code(lines[k]) {
                            code_lines.extend(std::iter::repeat_n("", blanks));
                            j = k;
                        } else {
                            break;
                        }
                    } else if is_indented_code(lines[j]) {
                        code_lines.push(strip_code_indent(lines[j]));
                        j += 1;
                    } else {
                        break;
                    }
                }
                while code_lines.last() == Some(&"") {
                    code_lines.pop();
                }
                let content = code_lines.join("\n");
                if content.is_empty() {
                    blocks.push("<pre><code></code></pre>".to_string());
                } else {
                    blocks.push(format!(
                        "<pre><code>{}\n</code></pre>",
                        escape_cdata(&content)
                    ));
                }
                i = j;
                continue;
            }

            if html_block_start(line) {
                let mut raw: Vec<&str> = Vec::new();
                let mut j = i;
                while j < lines.len() && !is_blank(lines[j]) {
                    raw.push(lines[j]);
                    j += 1;
                }
                blocks.push(raw.join("\n"));
                i = j;
                continue;
            }

            let mut para: Vec<&str> = Vec::new();
            let mut j = i;
            while j < lines.len() && !is_blank(lines[j]) {
                if !para.is_empty() && self.starts_block_at(lines, j) {
                    break;
                }
                para.push(lines[j]);
                j += 1;
            }
            blocks.push(self.render_paragraph(&para));
            i = j;
        }
        blocks.join("\n")
    }

    fn starts_block_at(&self, lines: &[&str], index: usize) -> bool {
        let line = lines[index];
        if is_blank(line)
            || fence_open(line).is_some()
            || heading(line).is_some()
            || is_hr(line)
            || blockquote_content(line).is_some()
            || unordered_item(line).is_some()
            || ordered_item(line).is_some()
            || is_indented_code(line)
            || html_block_start(line)
        {
            return true;
        }
        self.tables && self.is_table_start(lines, index)
    }

    fn parse_list(&self, lines: &[&str], start: usize, ordered: bool) -> (String, usize) {
        let mut items: Vec<String> = Vec::new();
        let mut i = start;
        loop {
            let first = if ordered {
                ordered_item(lines[i])
            } else {
                unordered_item(lines[i])
            };
            let Some(first) = first else {
                break;
            };
            let mut text = first.trim_end_matches([' ', '\t']).to_string();
            i += 1;

            let mut finished = false;
            loop {
                if i >= lines.len() {
                    finished = true;
                    break;
                }
                let line = lines[i];
                if is_blank(line) {
                    let mut k = i;
                    while k < lines.len() && is_blank(lines[k]) {
                        k += 1;
                    }
                    if k < lines.len() && item_matches(lines[k], ordered) {
                        i = k;
                        break;
                    }
                    i = k;
                    finished = true;
                    break;
                }
                if item_matches(line, ordered) {
                    break;
                }
                if line.starts_with("  ") || line.starts_with('\t') {
                    // Continuation text; nested blocks and nested lists are not built.
                    let cont = line.trim();
                    if !cont.is_empty() {
                        text.push('\n');
                        text.push_str(cont);
                    }
                    i += 1;
                    continue;
                }
                if self.starts_block_at(lines, i) {
                    finished = true;
                    break;
                }
                text.push('\n');
                text.push_str(line.trim_end_matches([' ', '\t']));
                i += 1;
            }

            items.push(text.trim_end_matches('\n').to_string());
            if finished || i >= lines.len() || !item_matches(lines[i], ordered) {
                break;
            }
        }

        let tag = if ordered { "ol" } else { "ul" };
        let mut html = format!("<{tag}>\n");
        for item in &items {
            html.push_str("<li>");
            html.push_str(&render_inline(item));
            html.push_str("</li>\n");
        }
        html.push_str(&format!("</{tag}>"));
        (html, i)
    }

    fn is_table_start(&self, lines: &[&str], index: usize) -> bool {
        if index + 1 >= lines.len() {
            return false;
        }
        let header_line = lines[index];
        if is_blank(header_line) || !has_unescaped_pipe(header_line) {
            return false;
        }
        if fence_open(header_line).is_some()
            || heading(header_line).is_some()
            || is_hr(header_line)
            || blockquote_content(header_line).is_some()
            || unordered_item(header_line).is_some()
            || ordered_item(header_line).is_some()
            || is_indented_code(header_line)
            || html_block_start(header_line)
        {
            return false;
        }
        let Some(alignments) = delimiter_alignments(lines[index + 1]) else {
            return false;
        };
        let header = split_table_row(header_line);
        !header.is_empty() && header.len() == alignments.len()
    }

    fn parse_table(&self, lines: &[&str], start: usize) -> Option<(String, usize)> {
        if !self.is_table_start(lines, start) {
            return None;
        }
        let header = split_table_row(lines[start]);
        let alignments = delimiter_alignments(lines[start + 1])?;
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut j = start + 2;
        while j < lines.len() {
            let line = lines[j];
            if is_blank(line) || !has_unescaped_pipe(line) {
                break;
            }
            if fence_open(line).is_some()
                || heading(line).is_some()
                || is_hr(line)
                || blockquote_content(line).is_some()
                || unordered_item(line).is_some()
                || ordered_item(line).is_some()
                || is_indented_code(line)
                || html_block_start(line)
            {
                break;
            }
            let mut row = split_table_row(line);
            row.resize(header.len(), String::new());
            rows.push(row);
            j += 1;
        }

        let mut html = String::from("<table>\n<thead>\n<tr>\n");
        for (index, cell) in header.iter().enumerate() {
            html.push_str("<th");
            if let Some(alignment) = alignments[index] {
                html.push_str(&format!(" align=\"{}\"", alignment.as_str()));
            }
            html.push('>');
            html.push_str(&render_inline(cell));
            html.push_str("</th>\n");
        }
        html.push_str("</tr>\n</thead>");
        if !rows.is_empty() {
            html.push_str("\n<tbody>\n");
            for row in &rows {
                html.push_str("<tr>\n");
                for (index, cell) in row.iter().enumerate() {
                    html.push_str("<td");
                    if let Some(alignment) = alignments[index] {
                        html.push_str(&format!(" align=\"{}\"", alignment.as_str()));
                    }
                    html.push('>');
                    html.push_str(&render_inline(cell));
                    html.push_str("</td>\n");
                }
                html.push_str("</tr>\n");
            }
            html.push_str("</tbody>");
        }
        html.push_str("\n</table>");
        Some((html, j))
    }

    fn render_paragraph(&self, para: &[&str]) -> String {
        let mut out = String::from("<p>");
        for (index, line) in para.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            let trailing_spaces = line.chars().rev().take_while(|c| *c == ' ').count();
            let hard_break = trailing_spaces >= 2 && index + 1 < para.len();
            let content = line.trim_end_matches(' ');
            out.push_str(&render_inline(content));
            if hard_break {
                out.push_str("<br>");
            }
        }
        out.push_str("</p>");
        out
    }
}

/// Converts Markdown to HTML with default settings (no tables).
///
/// Equivalent to `Markdown::new().render(input)`.
///
/// ```
/// assert_eq!(markdown::to_html("**bold**"), "<p><strong>bold</strong></p>");
/// ```
pub fn to_html(input: &str) -> String {
    Markdown::new().render(input)
}

// ---------------------------------------------------------------------------
// Block helpers
// ---------------------------------------------------------------------------

fn leading_spaces(line: &str) -> usize {
    line.bytes().take_while(|b| *b == b' ').count()
}

fn strip_up_to_three_spaces(line: &str) -> &str {
    let count = leading_spaces(line).min(3);
    &line[count..]
}

fn is_blank(line: &str) -> bool {
    line.chars().all(|c| c == ' ' || c == '\t')
}

fn is_hr(line: &str) -> bool {
    let trimmed = strip_up_to_three_spaces(line).trim_end_matches([' ', '\t']);
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !matches!(first, '-' | '*' | '_') {
        return false;
    }
    let mut count = 1;
    for ch in chars {
        if ch == first {
            count += 1;
        } else if ch != ' ' && ch != '\t' {
            return false;
        }
    }
    count >= 3
}

fn heading(line: &str) -> Option<(usize, String)> {
    let trimmed = strip_up_to_three_spaces(line);
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let mut content = rest.trim().to_string();
    if content.ends_with('#') {
        let trailing = content.chars().rev().take_while(|c| *c == '#').count();
        let before_len = content.len() - trailing;
        if before_len == 0 {
            content.clear();
        } else if content[..before_len].ends_with(' ') || content[..before_len].ends_with('\t') {
            content = content[..before_len].trim_end().to_string();
        }
    }
    Some((hashes, content))
}

fn fence_open(line: &str) -> Option<(char, usize, &str, usize)> {
    let indent = leading_spaces(line);
    if indent > 3 {
        return None;
    }
    let trimmed = &line[indent..];
    let first = trimmed.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let run = trimmed.chars().take_while(|c| *c == first).count();
    if run < 3 {
        return None;
    }
    let info = &trimmed[run..];
    if first == '`' && info.contains('`') {
        return None;
    }
    Some((first, run, info.trim(), indent))
}

fn fence_close(line: &str, marker: char, min_run: usize) -> bool {
    let trimmed = strip_up_to_three_spaces(line).trim_end_matches([' ', '\t']);
    let run = trimmed.chars().take_while(|c| *c == marker).count();
    run >= min_run && run == trimmed.chars().count()
}

fn blockquote_content(line: &str) -> Option<&str> {
    let trimmed = strip_up_to_three_spaces(line);
    let rest = trimmed.strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

fn unordered_item(line: &str) -> Option<&str> {
    let trimmed = strip_up_to_three_spaces(line);
    let marker = trimmed.chars().next()?;
    if !matches!(marker, '-' | '*' | '+') {
        return None;
    }
    let rest = &trimmed[marker.len_utf8()..];
    if rest.starts_with(' ') || rest.starts_with('\t') {
        Some(rest.trim_start_matches([' ', '\t']))
    } else {
        None
    }
}

fn ordered_item(line: &str) -> Option<&str> {
    let trimmed = strip_up_to_three_spaces(line);
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let rest = &trimmed[digits..];
    let delimiter = rest.chars().next()?;
    if delimiter != '.' && delimiter != ')' {
        return None;
    }
    let after = &rest[delimiter.len_utf8()..];
    if after.starts_with(' ') || after.starts_with('\t') {
        Some(after.trim_start_matches([' ', '\t']))
    } else {
        None
    }
}

fn item_matches(line: &str, ordered: bool) -> bool {
    if ordered {
        ordered_item(line).is_some()
    } else {
        unordered_item(line).is_some()
    }
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

fn strip_code_indent(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix('\t') {
        rest
    } else {
        line.strip_prefix("    ").unwrap_or(line)
    }
}

fn looks_like_autolink_at_start(line: &str) -> bool {
    let Some(end) = line.find('>') else {
        return false;
    };
    let inner = &line[1..end];
    if inner.is_empty() || inner.chars().any(char::is_whitespace) {
        return false;
    }
    let rest = inner
        .strip_prefix("https://")
        .or_else(|| inner.strip_prefix("http://"));
    match rest {
        Some(rest) => !rest.is_empty(),
        None => inner.strip_prefix("mailto:").is_some_and(|r| !r.is_empty()),
    }
}

fn html_block_start(line: &str) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    if !trimmed.starts_with('<') {
        return false;
    }
    if looks_like_autolink_at_start(trimmed) {
        return false;
    }
    let rest = &trimmed[1..];
    if rest.starts_with('!') || rest.starts_with('?') {
        return true;
    }
    if let Some(after_slash) = rest.strip_prefix('/') {
        return after_slash
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic());
    }
    rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alignment {
    Left,
    Right,
    Center,
}

impl Alignment {
    fn as_str(self) -> &'static str {
        match self {
            Alignment::Left => "left",
            Alignment::Right => "right",
            Alignment::Center => "center",
        }
    }
}

fn has_unescaped_pipe(line: &str) -> bool {
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            let _ = chars.next();
        } else if ch == '|' {
            return true;
        }
    }
    false
}

fn ends_with_unescaped_pipe(text: &str) -> bool {
    if !text.ends_with('|') {
        return false;
    }
    let bytes = text.as_bytes();
    let mut backslashes = 0;
    let mut index = bytes.len() - 1;
    while index > 0 && bytes[index - 1] == b'\\' {
        backslashes += 1;
        index -= 1;
    }
    backslashes % 2 == 0
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let trimmed = if ends_with_unescaped_pipe(trimmed) {
        &trimmed[..trimmed.len() - 1]
    } else {
        trimmed
    };
    let mut cells: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = trimmed.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            current.push('\\');
            if let Some(next) = chars.next() {
                current.push(next);
            }
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    cells
}

fn delimiter_alignments(line: &str) -> Option<Vec<Option<Alignment>>> {
    if is_blank(line) {
        return None;
    }
    let cells = split_table_row(line);
    if cells.is_empty() {
        return None;
    }
    let mut alignments = Vec::with_capacity(cells.len());
    for raw in cells {
        let cell = raw.trim();
        if cell.is_empty() {
            return None;
        }
        let left = cell.starts_with(':');
        let right = cell.ends_with(':');
        let mut start = 0;
        let mut end = cell.len();
        if left {
            start = 1;
        }
        if right {
            if end <= start {
                return None;
            }
            end -= 1;
        }
        let core = &cell[start..end];
        if core.is_empty() || !core.chars().all(|ch| ch == '-') {
            return None;
        }
        alignments.push(match (left, right) {
            (true, true) => Some(Alignment::Center),
            (true, false) => Some(Alignment::Left),
            (false, true) => Some(Alignment::Right),
            (false, false) => None,
        });
    }
    Some(alignments)
}

// ---------------------------------------------------------------------------
// Escaping
// ---------------------------------------------------------------------------

fn escape_cdata(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_attrib(text: &str) -> String {
    markupsafe::escape(text).to_string()
}

fn push_text_char(ch: char, out: &mut String) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        _ => out.push(ch),
    }
}

fn entity_end(s: &[char], start: usize) -> Option<usize> {
    let mut j = start + 1;
    if j >= s.len() {
        return None;
    }
    if s[j] == '#' {
        j += 1;
        if j >= s.len() {
            return None;
        }
        if s[j] == 'x' || s[j] == 'X' {
            j += 1;
            let digits_start = j;
            while j < s.len() && s[j].is_ascii_hexdigit() && j - digits_start < 6 {
                j += 1;
            }
            if j > digits_start && j < s.len() && s[j] == ';' {
                Some(j + 1)
            } else {
                None
            }
        } else {
            let digits_start = j;
            while j < s.len() && s[j].is_ascii_digit() && j - digits_start < 7 {
                j += 1;
            }
            if j > digits_start && j < s.len() && s[j] == ';' {
                Some(j + 1)
            } else {
                None
            }
        }
    } else if s[j].is_ascii_alphabetic() {
        let name_start = j;
        while j < s.len() && s[j].is_ascii_alphanumeric() && j - name_start < 32 {
            j += 1;
        }
        if j - name_start >= 2 && j < s.len() && s[j] == ';' {
            Some(j + 1)
        } else {
            None
        }
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Inline parsing
// ---------------------------------------------------------------------------

fn render_inline(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    render_inline_chars(&chars)
}

/// Escape inline text without parsing more markup, preserving valid entities.
fn render_plain_inline(s: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        if s[i] == '&' && entity_end(s, i).is_some() {
            out.push('&');
        } else {
            push_text_char(s[i], &mut out);
        }
        i += 1;
    }
    out
}

fn count_run(s: &[char], start: usize, ch: char) -> usize {
    let mut count = 0;
    while start + count < s.len() && s[start + count] == ch {
        count += 1;
    }
    count
}

fn find_backtick_closer(s: &[char], start: usize, run: usize) -> Option<(usize, usize)> {
    let mut j = start;
    while j < s.len() {
        if s[j] == '`' {
            let r = count_run(s, j, '`');
            if r == run {
                return Some((j, r));
            }
            j += r;
        } else {
            j += 1;
        }
    }
    None
}

fn find_emph_closer(s: &[char], start: usize, marker: char, delim_len: usize) -> Option<usize> {
    let mut j = start;
    while j < s.len() {
        let ch = s[j];
        if ch == '\\' {
            j += if j + 1 < s.len() { 2 } else { 1 };
            continue;
        }
        if ch == '`' {
            let run = count_run(s, j, '`');
            if let Some((close, r)) = find_backtick_closer(s, j + run, run) {
                j = close + r;
            } else {
                j += run;
            }
            continue;
        }
        if ch == marker {
            let run = count_run(s, j, marker);
            if delim_len == 2 {
                if run >= 2 {
                    if j > start && !s[j - 1].is_whitespace() {
                        return Some(j);
                    }
                    j += run;
                    continue;
                }
                j += 1;
                continue;
            }
            if run >= 2 {
                j += 2;
                continue;
            }
            if j > start && !s[j - 1].is_whitespace() {
                let after_ok = marker != '_' || !s.get(j + 1).is_some_and(|a| a.is_alphanumeric());
                if after_ok {
                    return Some(j);
                }
            }
            j += 1;
            continue;
        }
        j += 1;
    }
    None
}

fn find_matching_bracket(s: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = open;
    while j < s.len() {
        let ch = s[j];
        if ch == '\\' {
            j += if j + 1 < s.len() { 2 } else { 1 };
            continue;
        }
        if ch == '`' {
            let run = count_run(s, j, '`');
            if let Some((close, r)) = find_backtick_closer(s, j + run, run) {
                j = close + r;
                continue;
            }
            j += run;
            continue;
        }
        if ch == '[' {
            depth += 1;
        } else if ch == ']' {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

fn find_matching_paren(s: &[char], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = open;
    while j < s.len() {
        let ch = s[j];
        if ch == '\\' {
            j += if j + 1 < s.len() { 2 } else { 1 };
            continue;
        }
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

fn parse_link_target(inner: &[char]) -> Option<(String, Option<String>)> {
    let text: String = inner.iter().collect();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some((String::new(), None));
    }
    let (dest, rest): (String, String) = if let Some(after_lt) = trimmed.strip_prefix('<') {
        let end = after_lt.find('>')?;
        (after_lt[..end].to_string(), after_lt[end + 1..].to_string())
    } else {
        match trimmed.find(char::is_whitespace) {
            Some(position) => (
                trimmed[..position].to_string(),
                trimmed[position..].to_string(),
            ),
            None => (trimmed.to_string(), String::new()),
        }
    };
    let rest = rest.trim();
    if rest.is_empty() {
        return Some((dest, None));
    }
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    if rest.chars().count() < 2 || !rest.ends_with(quote) {
        return None;
    }
    let title = rest[1..rest.len() - 1].to_string();
    Some((dest, Some(title)))
}

fn parse_link(s: &[char], open: usize) -> Option<(&[char], String, Option<String>, usize)> {
    if s.get(open) != Some(&'[') {
        return None;
    }
    let close = find_matching_bracket(s, open)?;
    if s.get(close + 1) != Some(&'(') {
        return None;
    }
    let paren = find_matching_paren(s, close + 1)?;
    let (dest, title) = parse_link_target(&s[close + 2..paren])?;
    Some((&s[open + 1..close], dest, title, paren + 1))
}

fn parse_autolink(s: &[char], start: usize) -> Option<(usize, String)> {
    let mut j = start + 1;
    while j < s.len() && s[j] != '>' {
        if s[j].is_whitespace() || s[j] == '<' {
            return None;
        }
        j += 1;
    }
    if j >= s.len() {
        return None;
    }
    let content: String = s[start + 1..j].iter().collect();
    if content.starts_with("http://") || content.starts_with("https://") {
        let after_scheme = content
            .strip_prefix("https://")
            .or_else(|| content.strip_prefix("http://"))
            .unwrap_or("");
        if after_scheme.is_empty() {
            return None;
        }
        let href = escape_attrib(&content);
        let label = escape_cdata(&content);
        return Some((j + 1, format!("<a href=\"{href}\">{label}</a>")));
    }
    if let Some(label_text) = content.strip_prefix("mailto:") {
        if label_text.is_empty() {
            return None;
        }
        let href = escape_attrib(&content);
        let label = escape_cdata(label_text);
        return Some((j + 1, format!("<a href=\"{href}\">{label}</a>")));
    }
    None
}

fn parse_inline_html(s: &[char], start: usize) -> Option<(usize, String)> {
    let mut j = start + 1;
    if j >= s.len() {
        return None;
    }
    let first = s[j];
    if first == '!' {
        let mut k = j + 1;
        while k < s.len() && s[k] != '>' {
            k += 1;
        }
        if k < s.len() {
            let html: String = s[start..=k].iter().collect();
            return Some((k + 1, html));
        }
        return None;
    }
    if first == '?' {
        let mut k = j + 1;
        while k + 1 < s.len() && !(s[k] == '?' && s[k + 1] == '>') {
            k += 1;
        }
        if k + 1 < s.len() {
            let html: String = s[start..=k + 1].iter().collect();
            return Some((k + 2, html));
        }
        return None;
    }
    let closing = first == '/';
    if closing {
        j += 1;
    }
    if j >= s.len() || !s[j].is_ascii_alphabetic() {
        return None;
    }
    let name_start = j;
    while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == '-' || s[j] == '_') {
        j += 1;
    }
    if j == name_start {
        return None;
    }
    if closing {
        let mut k = j;
        while k < s.len() && s[k].is_whitespace() {
            k += 1;
        }
        if k < s.len() && s[k] == '>' {
            let html: String = s[start..=k].iter().collect();
            return Some((k + 1, html));
        }
        return None;
    }
    if j < s.len() && !(s[j] == '>' || s[j] == '/' || s[j].is_whitespace()) {
        return None;
    }
    let mut k = j;
    let mut quote: Option<char> = None;
    while k < s.len() {
        let ch = s[k];
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch == '<' {
                    return None;
                } else if ch == '>' {
                    let html: String = s[start..=k].iter().collect();
                    return Some((k + 1, html));
                }
            }
        }
        k += 1;
    }
    None
}

fn render_inline_chars(s: &[char]) -> String {
    render_inline_chars_depth(s, 0)
}

fn render_inline_chars_depth(s: &[char], depth: usize) -> String {
    if depth >= MAX_NESTING_DEPTH {
        return render_plain_inline(s);
    }
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let ch = s[i];

        if ch == '\\' {
            if i + 1 < s.len() && s[i + 1].is_ascii_punctuation() {
                push_text_char(s[i + 1], &mut out);
                i += 2;
            } else {
                out.push('\\');
                i += 1;
            }
            continue;
        }

        if ch == '`' {
            let run = count_run(s, i, '`');
            if let Some((close, r)) = find_backtick_closer(s, i + run, run) {
                let raw: String = s[i + run..close].iter().collect();
                let mut content = raw.replace('\n', " ");
                if content.len() >= 2
                    && content.starts_with(' ')
                    && content.ends_with(' ')
                    && content.chars().any(|c| c != ' ')
                {
                    content = content[1..content.len() - 1].to_string();
                }
                out.push_str("<code>");
                out.push_str(&escape_cdata(&content));
                out.push_str("</code>");
                i = close + r;
            } else {
                for _ in 0..run {
                    out.push('`');
                }
                i += run;
            }
            continue;
        }

        if ch == '!' && i + 1 < s.len() && s[i + 1] == '[' {
            if let Some((label, dest, title, consumed)) = parse_link(s, i + 1) {
                let alt: String = label.iter().collect();
                out.push_str("<img src=\"");
                out.push_str(&escape_attrib(&dest));
                out.push_str("\" alt=\"");
                out.push_str(&escape_attrib(&alt));
                out.push('"');
                if let Some(title) = title {
                    out.push_str(" title=\"");
                    out.push_str(&escape_attrib(&title));
                    out.push('"');
                }
                out.push('>');
                i = consumed;
                continue;
            }
        }

        if ch == '[' {
            if let Some((label, dest, title, consumed)) = parse_link(s, i) {
                out.push_str("<a href=\"");
                out.push_str(&escape_attrib(&dest));
                out.push('"');
                if let Some(title) = title {
                    out.push_str(" title=\"");
                    out.push_str(&escape_attrib(&title));
                    out.push('"');
                }
                out.push('>');
                out.push_str(&render_inline_chars_depth(label, depth + 1));
                out.push_str("</a>");
                i = consumed;
                continue;
            }
        }

        if ch == '<' {
            if let Some((end, html)) = parse_autolink(s, i) {
                out.push_str(&html);
                i = end;
                continue;
            }
            if let Some((end, html)) = parse_inline_html(s, i) {
                out.push_str(&html);
                i = end;
                continue;
            }
            out.push_str("&lt;");
            i += 1;
            continue;
        }

        if ch == '*' || ch == '_' {
            let run = count_run(s, i, ch);
            let delim_len = if run >= 2 { 2 } else { 1 };
            let prev = if i == 0 { None } else { Some(s[i - 1]) };
            let can_open = ch == '*' || !prev.is_some_and(char::is_alphanumeric);
            if can_open {
                if let Some(close) = find_emph_closer(s, i + delim_len, ch, delim_len) {
                    let inner = &s[i + delim_len..close];
                    let after_close = s.get(close + delim_len).copied();
                    let after_ok = ch == '*' || !after_close.is_some_and(char::is_alphanumeric);
                    if !inner.is_empty() && !inner[0].is_whitespace() && after_ok {
                        let tag = if delim_len == 2 { "strong" } else { "em" };
                        out.push('<');
                        out.push_str(tag);
                        out.push('>');
                        out.push_str(&render_inline_chars_depth(inner, depth + 1));
                        out.push_str("</");
                        out.push_str(tag);
                        out.push('>');
                        i = close + delim_len;
                        continue;
                    }
                }
            }
            for _ in 0..delim_len {
                out.push(ch);
            }
            i += delim_len;
            continue;
        }

        if ch == '&' && entity_end(s, i).is_some() {
            out.push('&');
            i += 1;
            continue;
        }

        push_text_char(ch, &mut out);
        i += 1;
    }
    out
}
