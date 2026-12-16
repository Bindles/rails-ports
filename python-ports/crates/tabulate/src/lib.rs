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
            Some(headers.iter().map(|cell| (*cell).to_string()).collect())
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
            for (col, cell) in headers.iter().enumerate() {
                if let Some(width) = widths.get_mut(col) {
                    *width = (*width).max(display_width(cell));
                }
            }
        }
        for row in &self.rows {
            for (col, cell) in row.iter().enumerate() {
                if let Some(width) = widths.get_mut(col) {
                    *width = (*width).max(display_width(cell));
                }
            }
        }

        let aligns = self.resolve_alignments(ncols);

        let lines = match self.format {
            TableFormat::Plain => self.render_plain(&widths, &aligns),
            TableFormat::Simple => self.render_simple(&widths, &aligns),
            TableFormat::Github => self.render_github(&widths, &aligns),
            TableFormat::Grid => self.render_grid(&widths, &aligns),
            TableFormat::Pipe => self.render_pipe(&widths, &aligns),
            TableFormat::Html => self.render_html(&aligns),
        };
        Ok(lines.join("\n"))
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

    /// Pad a row's cells to the column widths using the column alignments.
    fn padded_cells(
        &self,
        cells: &[String],
        widths: &[usize],
        aligns: &[Alignment],
    ) -> Vec<String> {
        cells
            .iter()
            .enumerate()
            .map(|(col, cell)| {
                let width = widths.get(col).copied().unwrap_or(0);
                let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                pad_cell(cell, width, align)
            })
            .collect()
    }

    /// Pad the header cells, if any, to the column widths.
    fn padded_header(&self, widths: &[usize], aligns: &[Alignment]) -> Option<Vec<String>> {
        self.headers
            .as_ref()
            .map(|headers| self.padded_cells(headers, widths, aligns))
    }

    /// `Plain`: header line (optional) and data lines, no separator.
    fn render_plain(&self, widths: &[usize], aligns: &[Alignment]) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(header) = self.padded_header(widths, aligns) {
            lines.push(header.join("  "));
        }
        for row in &self.rows {
            lines.push(self.padded_cells(row, widths, aligns).join("  "));
        }
        lines
    }

    /// `Simple`: like `Plain`, with a dash line under the header.
    fn render_simple(&self, widths: &[usize], aligns: &[Alignment]) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(header) = self.padded_header(widths, aligns) {
            lines.push(header.join("  "));
            let separator: Vec<String> = widths.iter().map(|width| "-".repeat(*width)).collect();
            lines.push(separator.join("  "));
        }
        for row in &self.rows {
            lines.push(self.padded_cells(row, widths, aligns).join("  "));
        }
        lines
    }

    /// `Github`: pipe-delimited rows and a dash separator under the header.
    fn render_github(&self, widths: &[usize], aligns: &[Alignment]) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(header) = self.padded_header(widths, aligns) {
            lines.push(bar_line(&header));
            let separator: Vec<String> = widths.iter().map(|width| "-".repeat(*width)).collect();
            lines.push(bar_line(&separator));
        }
        for row in &self.rows {
            lines.push(bar_line(&self.padded_cells(row, widths, aligns)));
        }
        lines
    }

    /// `Grid`: full grid with borders around every row.
    fn render_grid(&self, widths: &[usize], aligns: &[Alignment]) -> Vec<String> {
        let border = grid_border(widths);
        let mut lines = vec![border.clone()];
        if let Some(header) = self.padded_header(widths, aligns) {
            lines.push(bar_line(&header));
            lines.push(border.clone());
        }
        for row in &self.rows {
            lines.push(bar_line(&self.padded_cells(row, widths, aligns)));
            lines.push(border.clone());
        }
        lines
    }

    /// `Pipe`: like `Github`, with alignment markers in the separator.
    fn render_pipe(&self, widths: &[usize], aligns: &[Alignment]) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(header) = self.padded_header(widths, aligns) {
            lines.push(bar_line(&header));
            let separator: Vec<String> = widths
                .iter()
                .enumerate()
                .map(|(col, width)| {
                    let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                    pipe_marker(*width, align)
                })
                .collect();
            lines.push(bar_line(&separator));
        }
        for row in &self.rows {
            lines.push(bar_line(&self.padded_cells(row, widths, aligns)));
        }
        lines
    }

    /// `Html`: `<table>` markup with `align` attributes and escaped text.
    fn render_html(&self, aligns: &[Alignment]) -> Vec<String> {
        let mut lines = vec!["<table>".to_string()];
        if let Some(headers) = &self.headers {
            lines.push("<thead>".to_string());
            lines.push("<tr>".to_string());
            for (col, header) in headers.iter().enumerate() {
                let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                lines.push(format!(
                    "<th align=\"{}\">{}</th>",
                    align.name(),
                    escape_html(header)
                ));
            }
            lines.push("</tr>".to_string());
            lines.push("</thead>".to_string());
        }
        if !self.rows.is_empty() {
            lines.push("<tbody>".to_string());
            for row in &self.rows {
                lines.push("<tr>".to_string());
                for (col, cell) in row.iter().enumerate() {
                    let align = aligns.get(col).copied().unwrap_or(Alignment::Left);
                    lines.push(format!(
                        "<td align=\"{}\">{}</td>",
                        align.name(),
                        escape_html(cell)
                    ));
                }
                lines.push("</tr>".to_string());
            }
            lines.push("</tbody>".to_string());
        }
        lines.push("</table>".to_string());
        lines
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
    text.chars().count()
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

/// Pad `cell` to `width` characters according to `align`.
fn pad_cell(cell: &str, width: usize, align: Alignment) -> String {
    let padding = width.saturating_sub(display_width(cell));
    if padding == 0 {
        return cell.to_string();
    }
    let mut out = String::with_capacity(cell.len() + padding);
    match align {
        Alignment::Left => {
            out.push_str(cell);
            out.push_str(&" ".repeat(padding));
        }
        Alignment::Right => {
            out.push_str(&" ".repeat(padding));
            out.push_str(cell);
        }
        Alignment::Center => {
            let left = padding / 2;
            let right = padding - left;
            out.push_str(&" ".repeat(left));
            out.push_str(cell);
            out.push_str(&" ".repeat(right));
        }
    }
    out
}

/// Wrap cells as a pipe-delimited row: `"| " + cells.join(" | ") + " |"`.
fn bar_line(cells: &[String]) -> String {
    format!("| {} |", cells.join(" | "))
}

/// Border for `Grid`: `+` plus `width + 2` dashes per column, joined by `+`.
fn grid_border(widths: &[usize]) -> String {
    let mut border = String::from("+");
    for width in widths {
        border.push_str(&"-".repeat(width + 2));
        border.push('+');
    }
    border
}

/// Separator cell for `Pipe`, exactly `width` characters long.
fn pipe_marker(width: usize, align: Alignment) -> String {
    if width == 0 {
        return String::new();
    }
    match align {
        Alignment::Left => format!(":{}", "-".repeat(width - 1)),
        Alignment::Right => format!("{}:", "-".repeat(width - 1)),
        Alignment::Center => {
            if width == 1 {
                ":".to_string()
            } else {
                format!(":{}:", "-".repeat(width - 2))
            }
        }
    }
}

/// Escape text for HTML cell content: `&`, `<`, `>`, `"`.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}
