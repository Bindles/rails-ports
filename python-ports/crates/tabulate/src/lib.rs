#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Plain-text and HTML tables with headers, alignment and numeric detection,
//! shaped like Python's `tabulate` package.
//!
//! The crate exposes a small builder, [`Table`], and a convenience function,
//! [`tabulate`]. It has no dependencies and never panics on user input:
//! malformed tables come back as [`TabulateError`].
//!
//! ```
//! use tabulate::{tabulate, Table, TableFormat};
//!
//! let rows = vec![
//!     vec!["Alice".to_string(), "30".to_string()],
//!     vec!["Bob".to_string(), "7".to_string()],
//! ];
//!
//! // Free function: default format is `Plain`.
//! assert_eq!(
//!     tabulate(&rows, Some(&["Name", "Age"])).unwrap(),
//!     "Name   Age\nAlice   30\nBob      7"
//! );
//!
//! // Builder: choose another format.
//! let github = Table::new(&rows)
//!     .headers(&["Name", "Age"])
//!     .format(TableFormat::Github)
//!     .tabulate()
//!     .unwrap();
//! assert_eq!(
//!     github,
//!     "| Name  | Age |\n| ----- | --- |\n| Alice |  30 |\n| Bob   |   7 |"
//! );
//! ```
//!
//! # Formats
//!
//! | Format | Shape |
//! |---|---|
//! | [`TableFormat::Plain`] | Header and data lines only, columns joined by two spaces. |
//! | [`TableFormat::Simple`] | Like `Plain`, with a dash line under the header. |
//! | [`TableFormat::Github`] | Pipe-delimited rows, header, and a dash separator line. |
//! | [`TableFormat::Grid`] | A full ASCII grid with `+---+` borders between every row. |
//! | [`TableFormat::Pipe`] | Like `Github`, with alignment markers (`:--`, `--:`, `:-:`) in the separator. |
//! | [`TableFormat::Html`] | `<table>` markup with `align` attributes and escaped cell text. |
//!
//! # Alignment
//!
//! Each column is aligned independently. Without explicit alignment, a column
//! is right-aligned when it has at least one non-empty data cell and every
//! non-empty data cell parses as an `i64` or a finite `f64` (optional leading
//! `+`/`-`, no surrounding spaces); otherwise it is left-aligned. Headers are
//! padded with the column alignment but are not used for numeric detection.
//! Empty cells are ignored; a column with no data rows, or only empty cells,
//! is left-aligned.
//!
//! [`Table::align`] overrides the alignment of every column and clears any
//! per-column overrides. [`Table::align_columns`] sets per-column overrides
//! and leaves the other columns to the all-column alignment or detection.
//!
//! # Limits and divergences from Python `tabulate`
//!
//! - Only the six formats above exist. There are no custom format strings,
//!   line separators, ANSI colour handling or `bytes`/`str` auto-width magic.
//!   [`TabulateError::InvalidFormat`] is reserved for format configuration
//!   errors and is not produced by the built-in formats.
//! - Widths are measured in Unicode scalar values (`char` count), not display
//!   columns; wide East Asian characters and emoji count as one column.
//! - Text lines keep the padding spaces produced by cell alignment, including
//!   trailing spaces on the last column. Lines are joined with `\n` and no
//!   trailing newline is added.
//! - Cell text is emitted verbatim in text formats; only `Html` escapes
//!   `&`, `<`, `>` and `"`. Newlines inside cells are not turned into
//!   multi-line rows.
//! - A table with zero columns (no headers and no rows, or rows with zero
//!   cells) renders as the empty string. An empty header slice (`&[]`) means
//!   "no headers".
//! - `Plain` and `Simple` join columns with two spaces; `Github` and `Pipe`
//!   wrap every row in `| ... |`; `Grid` draws a border before the header,
//!   after the header, after every data row, and as the bottom border.

use std::fmt;

/// Output format for [`Table::format`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TableFormat {
    /// Header and data lines without separators or borders. This is the default.
    #[default]
    Plain,
    /// Like [`TableFormat::Plain`], with a dash line under the header.
    Simple,
    /// GitHub-flavoured pipe rows with a dash separator under the header.
    Github,
    /// Full ASCII grid with `+---+` borders around every row.
    Grid,
    /// Pipe rows whose separator cells carry alignment markers (`:--`, `--:`, `:-:`).
    Pipe,
    /// `<table>` markup with `align` attributes and escaped cell text.
    Html,
}

/// Column alignment used for padding and for `align` attributes in HTML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Alignment {
    /// Pad after the cell text.
    Left,
    /// Pad before the cell text.
    Right,
    /// Pad on both sides; when the padding is odd, the extra space goes on the right.
    Center,
}

impl Alignment {
    /// Lowercase name used in HTML `align` attributes and in Pipe markers.
    fn name(self) -> &'static str {
        match self {
            Alignment::Left => "left",
            Alignment::Right => "right",
            Alignment::Center => "center",
        }
    }
}

/// Errors returned by [`Table::tabulate`] and [`tabulate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabulateError {
    /// A data row has a different number of cells than the headers or the
    /// first data row. `row` is the 1-based data row number (`1` is the first
    /// row in the input).
    ColumnCountMismatch {
        /// 1-based data row number of the offending row.
        row: usize,
        /// Number of columns defined by the headers or the first data row.
        expected: usize,
        /// Number of cells found in the offending row.
        got: usize,
    },
    /// Reserved for format configuration errors. The built-in formats never
    /// return this variant.
    InvalidFormat(String),
}

impl fmt::Display for TabulateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TabulateError::ColumnCountMismatch { row, expected, got } => {
                write!(f, "row {row} has {got} columns, expected {expected}")
            }
            TabulateError::InvalidFormat(message) => {
                write!(f, "invalid table format: {message}")
            }
        }
    }
}

impl std::error::Error for TabulateError {}

/// A table builder and renderer.
///
/// Rows are cell strings. The default format is [`TableFormat::Plain`], and
/// without explicit alignment each column is detected as numeric (right) or
/// text (left). See the [crate docs](crate) for the full rules.
///
/// ```
/// use tabulate::{Alignment, Table, TableFormat};
///
/// let rows = vec![
///     vec!["Alice".to_string(), "30".to_string()],
///     vec!["Bob".to_string(), "7".to_string()],
/// ];
/// let out = Table::new(&rows)
///     .headers(&["Name", "Age"])
///     .format(TableFormat::Simple)
///     .tabulate()
///     .unwrap();
/// assert_eq!(out, "Name   Age\n-----  ---\nAlice   30\nBob      7");
///
/// let centered = Table::new(&rows)
///     .headers(&["Name", "Age"])
///     .format(TableFormat::Pipe)
///     .align(Alignment::Center)
///     .tabulate()
///     .unwrap();
/// assert_eq!(
///     centered,
///     "| Name  | Age |\n| :---: | :-: |\n| Alice | 30  |\n|  Bob  |  7  |"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Table {
    rows: Vec<Vec<String>>,
    headers: Option<Vec<String>>,
    format: TableFormat,
    align_all: Option<Alignment>,
    align_columns: Vec<Alignment>,
}

impl Table {
    /// Create a table from data rows. The table owns a copy of the rows.
    pub fn new(rows: &[Vec<String>]) -> Table {
        Table {
            rows: rows.to_vec(),
            headers: None,
            format: TableFormat::Plain,
            align_all: None,
            align_columns: Vec::new(),
        }
    }

    /// Set the header cells. An empty slice removes any header.
    pub fn headers(mut self, headers: &[&str]) -> Table {
        self.headers = if headers.is_empty() {
            None
        } else {
            let mut owned = Vec::with_capacity(headers.len());
            owned.extend(headers.iter().map(|cell| (*cell).to_string()));
            Some(owned)
        };
        self
    }

    /// Choose the output format. The default is [`TableFormat::Plain`].
    pub fn format(mut self, format: TableFormat) -> Table {
        self.format = format;
        self
    }

    /// Override the alignment of every column.
    ///
    /// This also clears per-column overrides set by an earlier
    /// [`Table::align_columns`] call.
    pub fn align(mut self, align: Alignment) -> Table {
        self.align_all = Some(align);
        self.align_columns.clear();
        self
    }

    /// Set per-column alignment overrides. Columns not listed keep the
    /// all-column alignment (if any) or the detected alignment. Extra entries
    /// beyond the number of columns are ignored. Replaces any previous
    /// per-column list.
    pub fn align_columns(mut self, aligns: &[Alignment]) -> Table {
        self.align_columns = aligns.to_vec();
        self
    }

    /// Render the table, or return an error when the row widths disagree.
    ///
    /// # Errors
    ///
    /// Returns [`TabulateError::ColumnCountMismatch`] for the first data row
    /// whose cell count differs from the headers (when present) or from the
    /// first data row (when there are no headers). Row numbers are 1-based
    /// data row numbers.
    pub fn tabulate(&self) -> Result<String, TabulateError> {
        let ncols = match &self.headers {
            Some(headers) => headers.len(),
            None => self.rows.first().map_or(0, Vec::len),
        };

        for (index, row) in self.rows.iter().enumerate() {
            if row.len() != ncols {
                return Err(TabulateError::ColumnCountMismatch {
                    row: index + 1,
                    expected: ncols,
                    got: row.len(),
                });
            }
        }

        if ncols == 0 {
            return Ok(String::new());
        }

        let mut widths = vec![0usize; ncols];
        if let Some(headers) = &self.headers {
            for (width, cell) in widths.iter_mut().zip(headers) {
                *width = (*width).max(display_width(cell));
            }
        }
        for row in &self.rows {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(display_width(cell));
            }
        }

        let aligns = self.resolve_alignments(ncols);
        let mut out = String::new();
        match self.format {
            TableFormat::Plain => self.render_plain(&mut out, &widths, &aligns),
            TableFormat::Simple => self.render_simple(&mut out, &widths, &aligns),
            TableFormat::Github => self.render_github(&mut out, &widths, &aligns),
            TableFormat::Grid => self.render_grid(&mut out, &widths, &aligns),
            TableFormat::Pipe => self.render_pipe(&mut out, &widths, &aligns),
            TableFormat::Html => self.render_html(&mut out, &aligns),
        }
        Ok(out)
    }

    /// Resolve the effective alignment of every column.
    fn resolve_alignments(&self, ncols: usize) -> Vec<Alignment> {
        (0..ncols)
            .map(|col| {
                self.align_columns
                    .get(col)
                    .copied()
                    .or(self.align_all)
                    .unwrap_or_else(|| self.detect_alignment(col))
            })
            .collect()
    }

    /// Detect whether a column looks numeric using its non-empty data cells.
    fn detect_alignment(&self, col: usize) -> Alignment {
        let mut saw_value = false;
        for row in &self.rows {
            let Some(cell) = row.get(col) else {
                continue;
            };
            if cell.is_empty() {
                continue;
            }
            saw_value = true;
            if !is_number(cell) {
                return Alignment::Left;
            }
        }
        if saw_value {
            Alignment::Right
        } else {
            Alignment::Left
        }
    }

    /// `Plain`: header line (optional) and data lines, no separator.
    fn render_plain(&self, out: &mut String, widths: &[usize], aligns: &[Alignment]) {
        let mut first = true;
        if let Some(headers) = &self.headers {
            write_padded_row(out, headers, widths, aligns, "", "  ", "");
            first = false;
        }
        for row in &self.rows {
            if !first {
                out.push('\n');
            }
            write_padded_row(out, row, widths, aligns, "", "  ", "");
            first = false;
        }
    }

    /// `Simple`: like `Plain`, with a dash line under the header.
    fn render_simple(&self, out: &mut String, widths: &[usize], aligns: &[Alignment]) {
        let mut first = true;
        if let Some(headers) = &self.headers {
            write_padded_row(out, headers, widths, aligns, "", "  ", "");
            out.push('\n');
            write_separator(out, widths, None, "", "  ", "");
            first = false;
        }
        for row in &self.rows {
            if !first {
                out.push('\n');
            }
            write_padded_row(out, row, widths, aligns, "", "  ", "");
            first = false;
        }
    }

    /// `Github`: pipe-delimited rows and a dash separator under the header.
    fn render_github(&self, out: &mut String, widths: &[usize], aligns: &[Alignment]) {
        let mut first = true;
        if let Some(headers) = &self.headers {
            write_padded_row(out, headers, widths, aligns, "| ", " | ", " |");
            out.push('\n');
            write_separator(out, widths, None, "| ", " | ", " |");
            first = false;
        }
        for row in &self.rows {
            if !first {
                out.push('\n');
            }
            write_padded_row(out, row, widths, aligns, "| ", " | ", " |");
            first = false;
        }
    }

    /// `Grid`: full grid with borders around every row.
    fn render_grid(&self, out: &mut String, widths: &[usize], aligns: &[Alignment]) {
        write_grid_border(out, widths);
        if let Some(headers) = &self.headers {
            out.push('\n');
            write_padded_row(out, headers, widths, aligns, "| ", " | ", " |");
            out.push('\n');
            write_grid_border(out, widths);
        }
        for row in &self.rows {
            out.push('\n');
            write_padded_row(out, row, widths, aligns, "| ", " | ", " |");
            out.push('\n');
            write_grid_border(out, widths);
        }
    }

    /// `Pipe`: like `Github`, with alignment markers in the separator.
    fn render_pipe(&self, out: &mut String, widths: &[usize], aligns: &[Alignment]) {
        let mut first = true;
        if let Some(headers) = &self.headers {
            write_padded_row(out, headers, widths, aligns, "| ", " | ", " |");
            out.push('\n');
            write_separator(out, widths, Some(aligns), "| ", " | ", " |");
            first = false;
        }
        for row in &self.rows {
            if !first {
                out.push('\n');
            }
            write_padded_row(out, row, widths, aligns, "| ", " | ", " |");
            first = false;
        }
    }

    /// `Html`: `<table>` markup with `align` attributes and escaped text.
    fn render_html(&self, out: &mut String, aligns: &[Alignment]) {
        out.push_str("<table>");
        if let Some(headers) = &self.headers {
            out.push_str("\n<thead>\n<tr>");
            for (col, header) in headers.iter().enumerate() {
                let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                out.push_str("\n<th align=\"");
                out.push_str(align.name());
                out.push_str("\">");
                push_escaped_html(out, header);
                out.push_str("</th>");
            }
            out.push_str("\n</tr>\n</thead>");
        }
        if !self.rows.is_empty() {
            out.push_str("\n<tbody>");
            for row in &self.rows {
                out.push_str("\n<tr>");
                for (col, cell) in row.iter().enumerate() {
                    let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                    out.push_str("\n<td align=\"");
                    out.push_str(align.name());
                    out.push_str("\">");
                    push_escaped_html(out, cell);
                    out.push_str("</td>");
                }
                out.push_str("\n</tr>");
            }
            out.push_str("\n</tbody>");
        }
        out.push_str("\n</table>");
    }
}

/// Render rows as a table in the default [`TableFormat::Plain`] format.
///
/// `headers` is optional; an empty slice means "no headers". See [`Table`]
/// for the full builder API.
///
/// ```
/// let rows = vec![
///     vec!["Alice".to_string(), "30".to_string()],
///     vec!["Bob".to_string(), "7".to_string()],
/// ];
/// assert_eq!(
///     tabulate::tabulate(&rows, Some(&["Name", "Age"])).unwrap(),
///     "Name   Age\nAlice   30\nBob      7"
/// );
/// assert_eq!(tabulate::tabulate(&rows, None).unwrap(), "Alice  30\nBob     7");
/// ```
///
/// # Errors
///
/// Returns [`TabulateError::ColumnCountMismatch`] when a row has a different
/// cell count than the headers or the first row.
pub fn tabulate(rows: &[Vec<String>], headers: Option<&[&str]>) -> Result<String, TabulateError> {
    let mut table = Table::new(rows);
    if let Some(headers) = headers {
        table = table.headers(headers);
    }
    table.tabulate()
}

/// Display width in Unicode scalar values (`char` count).
fn display_width(text: &str) -> usize {
    if text.is_ascii() {
        text.len()
    } else {
        text.chars().count()
    }
}

/// True when `cell` parses as an `i64` or a finite `f64` with no surrounding
/// spaces.
fn is_number(cell: &str) -> bool {
    if cell.is_empty() {
        return false;
    }
    if cell.parse::<i64>().is_ok() {
        return true;
    }
    match cell.parse::<f64>() {
        Ok(value) => value.is_finite(),
        Err(_) => false,
    }
}

/// Write one padded row of cells with optional framing and separators.
fn write_padded_row(
    out: &mut String,
    cells: &[String],
    widths: &[usize],
    aligns: &[Alignment],
    open: &str,
    separator: &str,
    close: &str,
) {
    out.push_str(open);
    for (col, cell) in cells.iter().enumerate() {
        if col > 0 {
            out.push_str(separator);
        }
        let width = widths.get(col).copied().unwrap_or(0);
        let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
        let padding = width.saturating_sub(display_width(cell));
        match align {
            Alignment::Left => {
                out.push_str(cell);
                push_repeat(out, ' ', padding);
            }
            Alignment::Right => {
                push_repeat(out, ' ', padding);
                out.push_str(cell);
            }
            Alignment::Center => {
                let left = padding / 2;
                push_repeat(out, ' ', left);
                out.push_str(cell);
                push_repeat(out, ' ', padding - left);
            }
        }
    }
    out.push_str(close);
}

/// Write a separator row of dashes or pipe alignment markers.
fn write_separator(
    out: &mut String,
    widths: &[usize],
    aligns: Option<&[Alignment]>,
    open: &str,
    separator: &str,
    close: &str,
) {
    out.push_str(open);
    for (col, &width) in widths.iter().enumerate() {
        if col > 0 {
            out.push_str(separator);
        }
        match aligns {
            Some(aligns) => {
                let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                write_pipe_marker(out, width, align);
            }
            None => push_repeat(out, '-', width),
        }
    }
    out.push_str(close);
}

/// Write a `Grid` border: `+` plus `width + 2` dashes per column, joined by `+`.
fn write_grid_border(out: &mut String, widths: &[usize]) {
    out.push('+');
    for &width in widths {
        push_repeat(out, '-', width + 2);
        out.push('+');
    }
}

/// Write one separator cell for `Pipe`, exactly `width` characters long.
fn write_pipe_marker(out: &mut String, width: usize, align: Alignment) {
    if width == 0 {
        return;
    }
    match align {
        Alignment::Left => {
            out.push(':');
            push_repeat(out, '-', width - 1);
        }
        Alignment::Right => {
            push_repeat(out, '-', width - 1);
            out.push(':');
        }
        Alignment::Center => {
            if width == 1 {
                out.push(':');
            } else {
                out.push(':');
                push_repeat(out, '-', width - 2);
                out.push(':');
            }
        }
    }
}

/// Append `count` copies of `ch` to `out`.
fn push_repeat(out: &mut String, ch: char, count: usize) {
    for _ in 0..count {
        out.push(ch);
    }
}

/// Escape text for HTML cell content directly into `out`: `&`, `<`, `>`, `"`.
fn push_escaped_html(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
}
