# tabulate

Plain-text and HTML tables with headers, alignment and numeric detection,
shaped like Python's `tabulate` package.

**Ports:** tabulate (PyPI: `tabulate`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
tabulate = { path = "../python-ports/crates/tabulate" }
```

Dependencies: none.

## Quick start

```rust
use tabulate::{tabulate, Alignment, Table, TableFormat};

fn main() {
    let rows = vec![
        vec!["Alice".to_string(), "30".to_string()],
        vec!["Bob".to_string(), "7".to_string()],
    ];

    // Free function, default Plain format.
    assert_eq!(
        tabulate(&rows, Some(&["Name", "Age"])).unwrap(),
        "Name   Age\nAlice   30\nBob      7"
    );

    // Builder with a format and alignment overrides.
    let out = Table::new(&rows)
        .headers(&["Name", "Age"])
        .format(TableFormat::Pipe)
        .align(Alignment::Center)
        .tabulate()
        .unwrap();
    assert_eq!(
        out,
        "| Name  | Age |\n| :---: | :-: |\n| Alice | 30  |\n|  Bob  |  7  |"
    );

    // Headerless GitHub table, rendered as Markdown.
    let markdown = Table::new(&rows)
        .format(TableFormat::Github)
        .align_columns(&[Alignment::Left, Alignment::Right])
        .tabulate()
        .unwrap();
    assert_eq!(markdown, "| Alice | 30 |\n| Bob   |  7 |");
}
```

## API

| Item | Description |
|---|---|
| `TableFormat` | `Plain` (default), `Simple`, `Github`, `Grid`, `Pipe`, `Html`. Derives `Copy`, `Clone`, `Eq`, `Hash`, `Default`. |
| `Alignment` | `Left`, `Right`, `Center`. |
| `TabulateError` | `ColumnCountMismatch { row, expected, got }` (1-based data row number) and `InvalidFormat(String)` (reserved; not produced by built-in formats). Implements `Display` and `std::error::Error`. |
| `Table::new(&[Vec<String>])` | Create a table from data rows; the table owns a copy. `Table::default()` is an empty table. |
| `.headers(&[&str])` | Set header cells. An empty slice removes headers. |
| `.format(TableFormat)` | Choose the output format (default `Plain`). |
| `.align(Alignment)` | Override every column's alignment and clear earlier per-column overrides. |
| `.align_columns(&[Alignment])` | Per-column overrides; shorter lists leave the remaining columns to `.align` or detection. Extra entries are ignored. Replaces the previous list. |
| `.tabulate() -> Result<String, TabulateError>` | Render, or report the first row-width mismatch. |
| `tabulate(rows, headers)` | Free function: default `Plain` format. `headers: Option<&[&str]>`; `None` or `&[]` means no headers. |

## Behaviour

### Input and errors

- Every row must have the same number of cells as the headers (when present)
  or the first data row. The first mismatch is returned as
  `ColumnCountMismatch { row, expected, got }`, where `row` is the 1-based
  data row number (`1` is the first row in the input).
- Validation runs for every format, including `Html`, before rendering.
- A table with zero columns renders as `""`: no rows and no headers, an empty
  header slice, or rows with zero cells. Header-only tables render the header
  normally.

### Widths and padding

- Width is the maximum `chars().count()` of the header cell and all data cells
  in that column. Widths count Unicode scalar values, not bytes and not
  terminal display columns.
- Each cell is padded with spaces to its column width using the column
  alignment:
  - `Left`: text then spaces (`"Name "` for width 5, `"Bob  "` for width 5).
  - `Right`: spaces then text (`" 30"`, `"  7"` for width 3).
  - `Center`: half the padding on the left, the rest on the right (odd padding
    puts the extra space on the right).
- Header cells use the column alignment but are not considered when detecting
  numeric columns.
- Text-format lines keep their padding, including trailing spaces when the
  last column is left- or center-aligned and shorter than its width. Lines are
  joined with `\n`; no trailing newline is added.

### Numeric detection

- A column is right-aligned by default when it has at least one non-empty data
  cell and every non-empty data cell parses as an `i64` or a finite `f64`.
- Leading `+`/`-`, decimals, exponents, `.5` and `5.` are accepted;
  surrounding spaces, underscores, thousands separators, hex, `NaN`, `inf` and
  overflow (`1e999`) are not numbers.
- Empty cells are ignored. A column whose data cells are all empty, or that
  has no data rows, is left-aligned.
- Headers never affect detection: `Age` with values `30` and `7` is
  right-aligned; a numeric-looking header above text data stays left-aligned.

### Formats

For `headers = ["Name", "Age"]`, `rows = [["Alice", "30"], ["Bob", "7"]]`
(widths 5 and 3; Name left, Age numeric right):

| Format | Output |
|---|---|
| `Plain` | `Name   Age`<br>`Alice   30`<br>`Bob      7` |
| `Simple` | `Name   Age`<br>`-----  ---`<br>`Alice   30`<br>`Bob      7` |
| `Github` | `\| Name  \| Age \|`<br>`\| ----- \| --- \|`<br>`\| Alice \|  30 \|`<br>`\| Bob   \|   7 \|` |
| `Grid` | `+-------+-----+`<br>`\| Name  \| Age \|`<br>`+-------+-----+`<br>`\| Alice \|  30 \|`<br>`+-------+-----+`<br>`\| Bob   \|   7 \|`<br>`+-------+-----+` |
| `Pipe` | `\| Name  \| Age \|`<br>`\| :---- \| --: \|`<br>`\| Alice \|  30 \|`<br>`\| Bob   \|   7 \|` |
| `Html` | `<table>` with `<thead>`/`<tbody>`, one `<th>`/`<td>` per line carrying `align="left\|right\|center"`, and cell text escaped for `&`, `<`, `>`, `"` |

- `Plain`: header line (if any) and data lines, no separator.
- `Simple`: like `Plain`, with a dash line under the header. Without headers
  there is no dash line.
- `Github`: every row is `"| " + padded cells joined by " | " + " |"`; with
  headers, a dash separator line follows the header. Without headers there is
  no separator.
- `Grid`: a full grid. A border is `"+"` plus `width + 2` dashes per column
  joined by `"+"`. With headers: border, header, border, then each data row
  followed by a border. Without headers: border, first row, border, second
  row, border, and so on.
- `Pipe`: rows and headers like `Github`, with separator cells of exactly the
  column width: Left `:` + `-`×(width−1), Right `-`×(width−1) + `:`, Center
  `:` + `-`×(width−2) + `:` (width 1 is `:` for every alignment; width 0 is
  empty). The separator appears only with headers.
- `Html`: `<thead>` only when headers are present, `<tbody>` only when there
  are data rows, and an `align` attribute on every `<th>` and `<td>`. Only
  `&`, `<`, `>`, `"` are escaped (`'` is left as is); cell text is not padded.
  Text formats never escape cell text.

### Alignment overrides

- `.align(a)` sets the alignment for every column and clears any per-column
  list.
- `.align_columns(&[...])` sets entries for the first columns; columns beyond
  the list use `.align` (if set) or detection. Extra entries are ignored.
  Calling it again replaces the list.
- A column with an explicit override never uses detection.

## Divergences and limits from Python `tabulate`

- Only the six formats above. There are no custom format strings, user-defined
  line separators, ANSI colour handling, float formatting (`floatfmt`),
  integer formatting, missing-value strings, multiline rows or automatic
  `bytes`/`str` handling. Header cells are always `&str`; data cells are
  always `String`.
- `.headers(&[])` means "no headers" (Python treats an empty header sequence
  as no headers too, but here it is also equivalent to `None`).
- Detection ignores the header cell; a header-only table is left-aligned.
- `InvalidFormat` exists in the error enum for API stability but built-in
  formats never return it.
- Widths use scalar counts, so wide CJK characters and emoji count as one
  column and combining marks as separate columns.
- Newlines embedded in a cell are emitted verbatim in text formats and inside
  HTML cell content; they do not start a new table row.
- No trailing newline is added, and text-format padding is not trimmed.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/tabulate cargo test -p tabulate --all-features --locked --offline
```

The suite (36 integration tests plus 3 doctests) pins the output of all six
formats for the sample table, covers headerless and header-only tables, empty
and zero-width tables, `Table::default` and free-function empty-header slices,
all alignment overrides and their interaction, mismatch errors and their row
numbers, HTML escaping, numeric detection edge cases, Pipe marker widths, grid
borders, single-column tables, Unicode and emoji widths, trailing padding, and
builder copy semantics.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/tabulate
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/tabulate
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/tabulate-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
