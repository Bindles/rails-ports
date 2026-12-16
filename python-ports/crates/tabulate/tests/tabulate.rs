use tabulate::{tabulate, Alignment, Table, TableFormat, TabulateError};

fn rows(data: &[&[&str]]) -> Vec<Vec<String>> {
    data.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_string()).collect())
        .collect()
}

fn sample() -> Vec<Vec<String>> {
    rows(&[&["Alice", "30"], &["Bob", "7"]])
}

fn sample_table(format: TableFormat) -> String {
    Table::new(&sample())
        .headers(&["Name", "Age"])
        .format(format)
        .tabulate()
        .unwrap()
}

const SAMPLE_HEADERS: [&str; 2] = ["Name", "Age"];

const PLAIN: &str = "Name   Age\nAlice   30\nBob      7";
const SIMPLE: &str = "Name   Age\n-----  ---\nAlice   30\nBob      7";
const GITHUB: &str = "| Name  | Age |\n| ----- | --- |\n| Alice |  30 |\n| Bob   |   7 |";
const GRID: &str = "+-------+-----+\n| Name  | Age |\n+-------+-----+\n| Alice |  30 |\n+-------+-----+\n| Bob   |   7 |\n+-------+-----+";
const PIPE: &str = "| Name  | Age |\n| :---- | --: |\n| Alice |  30 |\n| Bob   |   7 |";
const HTML: &str = "<table>\n<thead>\n<tr>\n<th align=\"left\">Name</th>\n<th align=\"right\">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">Alice</td>\n<td align=\"right\">30</td>\n</tr>\n<tr>\n<td align=\"left\">Bob</td>\n<td align=\"right\">7</td>\n</tr>\n</tbody>\n</table>";

fn html_aligns(cells: &[&str]) -> String {
    // One cell per row: each entry becomes a single-column data row.
    let data: Vec<Vec<String>> = cells.iter().map(|cell| vec![(*cell).to_string()]).collect();
    Table::new(&data)
        .headers(&["H"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap()
}

fn is_right(cells: &[&str]) -> bool {
    let html = html_aligns(cells);
    html.contains("<td align=\"right\">") && !html.contains("<td align=\"left\">")
}

fn is_left(cells: &[&str]) -> bool {
    let html = html_aligns(cells);
    html.contains("<td align=\"left\">") && !html.contains("<td align=\"right\">")
}

#[test]
fn pinned_plain() {
    assert_eq!(sample_table(TableFormat::Plain), PLAIN);
    assert_eq!(tabulate(&sample(), Some(&SAMPLE_HEADERS)).unwrap(), PLAIN);
    assert_eq!(
        tabulate(&sample(), Some(&[])).unwrap(),
        "Alice  30\nBob     7"
    );
    assert_eq!(tabulate(&sample(), None).unwrap(), "Alice  30\nBob     7");
}

#[test]
fn pinned_simple() {
    assert_eq!(sample_table(TableFormat::Simple), SIMPLE);
}

#[test]
fn pinned_github() {
    assert_eq!(sample_table(TableFormat::Github), GITHUB);
}

#[test]
fn pinned_grid() {
    assert_eq!(sample_table(TableFormat::Grid), GRID);
}

#[test]
fn pinned_pipe() {
    assert_eq!(sample_table(TableFormat::Pipe), PIPE);
}

#[test]
fn pinned_html() {
    assert_eq!(sample_table(TableFormat::Html), HTML);
}

#[test]
fn default_format_is_plain() {
    assert_eq!(TableFormat::default(), TableFormat::Plain);
    let out = Table::new(&sample())
        .headers(&["Name", "Age"])
        .tabulate()
        .unwrap();
    assert_eq!(out, PLAIN);
    assert_eq!(
        Table::new(&sample()).tabulate().unwrap(),
        "Alice  30\nBob     7"
    );
    assert_eq!(Table::default().tabulate().unwrap(), "");
}

#[test]
fn no_headers_all_formats() {
    // Without headers the Age column is only as wide as "30" (2 chars).
    let data = sample();
    let t = |format| Table::new(&data).format(format).tabulate().unwrap();

    assert_eq!(t(TableFormat::Plain), "Alice  30\nBob     7");
    assert_eq!(t(TableFormat::Simple), "Alice  30\nBob     7");
    assert_eq!(t(TableFormat::Github), "| Alice | 30 |\n| Bob   |  7 |");
    assert_eq!(t(TableFormat::Pipe), "| Alice | 30 |\n| Bob   |  7 |");
    assert_eq!(
        t(TableFormat::Grid),
        "+-------+----+\n| Alice | 30 |\n+-------+----+\n| Bob   |  7 |\n+-------+----+"
    );
    assert_eq!(
        t(TableFormat::Html),
        "<table>\n<tbody>\n<tr>\n<td align=\"left\">Alice</td>\n<td align=\"right\">30</td>\n</tr>\n<tr>\n<td align=\"left\">Bob</td>\n<td align=\"right\">7</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn header_only_all_formats() {
    // No data rows: numeric detection has nothing to inspect, so both columns
    // are left-aligned. Widths come from the headers alone: 4 and 3.
    let t = |format| {
        Table::new(&[])
            .headers(&["Name", "Age"])
            .format(format)
            .tabulate()
            .unwrap()
    };

    assert_eq!(t(TableFormat::Plain), "Name  Age");
    assert_eq!(t(TableFormat::Simple), "Name  Age\n----  ---");
    assert_eq!(t(TableFormat::Github), "| Name | Age |\n| ---- | --- |");
    assert_eq!(
        t(TableFormat::Grid),
        "+------+-----+\n| Name | Age |\n+------+-----+"
    );
    assert_eq!(t(TableFormat::Pipe), "| Name | Age |\n| :--- | :-- |");
    assert_eq!(
        t(TableFormat::Html),
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Name</th>\n<th align=\"left\">Age</th>\n</tr>\n</thead>\n</table>"
    );
}

#[test]
fn header_only_with_explicit_alignment() {
    let table = |format, aligns: &[Alignment]| {
        Table::new(&[])
            .headers(&["Name", "Age"])
            .format(format)
            .align_columns(aligns)
            .tabulate()
            .unwrap()
    };
    assert_eq!(
        table(TableFormat::Pipe, &[Alignment::Left, Alignment::Center]),
        "| Name | Age |\n| :--- | :-: |"
    );
    assert_eq!(
        table(TableFormat::Pipe, &[Alignment::Right, Alignment::Right]),
        "| Name | Age |\n| ---: | --: |"
    );
    assert_eq!(
        table(TableFormat::Html, &[Alignment::Center, Alignment::Right]),
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Name</th>\n<th align=\"right\">Age</th>\n</tr>\n</thead>\n</table>"
    );
    assert_eq!(
        table(TableFormat::Plain, &[Alignment::Right, Alignment::Left]),
        "Name  Age"
    );
}

#[test]
fn empty_tables_render_empty_string_for_all_formats() {
    for format in [
        TableFormat::Plain,
        TableFormat::Simple,
        TableFormat::Github,
        TableFormat::Grid,
        TableFormat::Pipe,
        TableFormat::Html,
    ] {
        assert_eq!(tabulate(&[], None).unwrap(), "");
        assert_eq!(
            Table::new(&[]).format(format).tabulate().unwrap(),
            "",
            "empty table in {format:?}"
        );
        assert_eq!(
            Table::new(&[])
                .headers(&[])
                .format(format)
                .tabulate()
                .unwrap(),
            "",
            "empty headers in {format:?}"
        );
        // Zero columns with data rows also renders empty.
        let zero_cols = rows(&[&[], &[]]);
        assert_eq!(
            Table::new(&zero_cols).format(format).tabulate().unwrap(),
            "",
            "zero-column table in {format:?}"
        );
    }
    assert_eq!(Table::new(&rows(&[&[]])).tabulate().unwrap(), "");
    assert_eq!(
        Table::new(&rows(&[&[], &["x"]]))
            .headers(&["A", "B"])
            .tabulate(),
        Err(TabulateError::ColumnCountMismatch {
            row: 1,
            expected: 2,
            got: 0
        })
    );
}

#[test]
fn center_alignment_override() {
    let center = |format| {
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .format(format)
            .align(Alignment::Center)
            .tabulate()
            .unwrap()
    };
    assert_eq!(
        center(TableFormat::Plain),
        "Name   Age\nAlice  30 \n Bob    7 "
    );
    assert_eq!(
        center(TableFormat::Simple),
        "Name   Age\n-----  ---\nAlice  30 \n Bob    7 "
    );
    assert_eq!(
        center(TableFormat::Pipe),
        "| Name  | Age |\n| :---: | :-: |\n| Alice | 30  |\n|  Bob  |  7  |"
    );
    assert_eq!(
        center(TableFormat::Grid),
        "+-------+-----+\n| Name  | Age |\n+-------+-----+\n| Alice | 30  |\n+-------+-----+\n|  Bob  |  7  |\n+-------+-----+"
    );
    assert_eq!(
        center(TableFormat::Html),
        "<table>\n<thead>\n<tr>\n<th align=\"center\">Name</th>\n<th align=\"center\">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"center\">Alice</td>\n<td align=\"center\">30</td>\n</tr>\n<tr>\n<td align=\"center\">Bob</td>\n<td align=\"center\">7</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn left_alignment_override() {
    let left = |format| {
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .format(format)
            .align(Alignment::Left)
            .tabulate()
            .unwrap()
    };
    assert_eq!(
        left(TableFormat::Plain),
        "Name   Age\nAlice  30 \nBob    7  "
    );
    assert_eq!(
        left(TableFormat::Github),
        "| Name  | Age |\n| ----- | --- |\n| Alice | 30  |\n| Bob   | 7   |"
    );
    assert_eq!(
        left(TableFormat::Pipe),
        "| Name  | Age |\n| :---- | :-- |\n| Alice | 30  |\n| Bob   | 7   |"
    );
    assert_eq!(
        left(TableFormat::Html),
        "<table>\n<thead>\n<tr>\n<th align=\"left\">Name</th>\n<th align=\"left\">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">Alice</td>\n<td align=\"left\">30</td>\n</tr>\n<tr>\n<td align=\"left\">Bob</td>\n<td align=\"left\">7</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn right_alignment_override() {
    let right = |format| {
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .format(format)
            .align(Alignment::Right)
            .tabulate()
            .unwrap()
    };
    assert_eq!(
        right(TableFormat::Plain),
        " Name  Age\nAlice   30\n  Bob    7"
    );
    assert_eq!(
        right(TableFormat::Simple),
        " Name  Age\n-----  ---\nAlice   30\n  Bob    7"
    );
    assert_eq!(
        right(TableFormat::Github),
        "|  Name | Age |\n| ----- | --- |\n| Alice |  30 |\n|   Bob |   7 |"
    );
    assert_eq!(
        right(TableFormat::Grid),
        "+-------+-----+\n|  Name | Age |\n+-------+-----+\n| Alice |  30 |\n+-------+-----+\n|   Bob |   7 |\n+-------+-----+"
    );
    assert_eq!(
        right(TableFormat::Pipe),
        "|  Name | Age |\n| ----: | --: |\n| Alice |  30 |\n|   Bob |   7 |"
    );
    assert_eq!(
        right(TableFormat::Html),
        "<table>\n<thead>\n<tr>\n<th align=\"right\">Name</th>\n<th align=\"right\">Age</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"right\">Alice</td>\n<td align=\"right\">30</td>\n</tr>\n<tr>\n<td align=\"right\">Bob</td>\n<td align=\"right\">7</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn align_columns_per_column_and_shorter_list() {
    let plain = |table: Table| table.format(TableFormat::Plain).tabulate().unwrap();

    // Only column 0 overridden; column 1 stays auto (Right for Age).
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Right]),
    );
    assert_eq!(out, " Name  Age\nAlice   30\n  Bob    7");

    // Column 0 explicit Left, column 1 Center.
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Left, Alignment::Center]),
    );
    assert_eq!(out, "Name   Age\nAlice  30 \nBob     7 ");

    // Only column 0 Center; column 1 stays auto (Right).
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Center]),
    );
    assert_eq!(out, "Name   Age\nAlice   30\n Bob     7");

    // Extra entries beyond the number of columns are ignored.
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Center, Alignment::Left, Alignment::Right]),
    );
    assert_eq!(out, "Name   Age\nAlice  30 \n Bob   7  ");
}

#[test]
fn align_and_align_columns_interaction() {
    let plain = |table: Table| table.format(TableFormat::Plain).tabulate().unwrap();

    // Per-column entries take precedence over the all-column alignment.
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align(Alignment::Center)
            .align_columns(&[Alignment::Right]),
    );
    assert_eq!(out, " Name  Age\nAlice  30 \n  Bob   7 ");

    // A later .align() clears earlier per-column entries.
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Right])
            .align(Alignment::Center),
    );
    assert_eq!(out, "Name   Age\nAlice  30 \n Bob    7 ");

    // A later .align_columns() replaces the earlier list.
    let out = plain(
        Table::new(&sample())
            .headers(&["Name", "Age"])
            .align_columns(&[Alignment::Right, Alignment::Center])
            .align_columns(&[Alignment::Left, Alignment::Center]),
    );
    assert_eq!(out, "Name   Age\nAlice  30 \nBob     7 ");
}

#[test]
fn column_count_mismatch_errors() {
    let err = Table::new(&rows(&[&["Alice", "30"], &["Bob", "7", "x"]]))
        .headers(&["Name", "Age"])
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 2,
            expected: 2,
            got: 3
        }
    );
    assert_eq!(err.to_string(), "row 2 has 3 columns, expected 2");

    // First data row wrong when headers are present.
    let err = Table::new(&rows(&[&["Alice"]]))
        .headers(&["Name", "Age"])
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 1,
            expected: 2,
            got: 1
        }
    );

    // Headers define the column count even when the first row has more cells.
    let err = Table::new(&rows(&[&["Alice", "30"]]))
        .headers(&["Name"])
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 1,
            expected: 1,
            got: 2
        }
    );

    // Without headers, the first data row defines the count.
    let err = Table::new(&rows(&[&["Alice", "30"], &["Bob"]]))
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 2,
            expected: 2,
            got: 1
        }
    );
    let err = tabulate(&rows(&[&["a", "b"], &["c", "d"], &["e", "f", "g"]]), None).unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 3,
            expected: 2,
            got: 3
        }
    );

    // The error is returned for every format, including Html, and for empty
    // data supplied against headers.
    let err = Table::new(&rows(&[&["Alice", "30"], &["Bob", "7", "x"]]))
        .headers(&["Name", "Age"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 2,
            expected: 2,
            got: 3
        }
    );
    let err = Table::new(&rows(&[&[]]))
        .headers(&["Name"])
        .tabulate()
        .unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 1,
            expected: 1,
            got: 0
        }
    );

    // Zero-column tables validate row widths too.
    let err = Table::new(&rows(&[&[], &["x"]])).tabulate().unwrap_err();
    assert_eq!(
        err,
        TabulateError::ColumnCountMismatch {
            row: 2,
            expected: 0,
            got: 1
        }
    );

    // Headers with zero rows never mismatch.
    assert!(Table::new(&[]).headers(&["A", "B"]).tabulate().is_ok());
}

#[test]
fn error_display_and_traits() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<TabulateError>();

    let clone = TabulateError::ColumnCountMismatch {
        row: 4,
        expected: 3,
        got: 1,
    }
    .clone();
    assert_eq!(clone.to_string(), "row 4 has 1 columns, expected 3");
    let invalid = TabulateError::InvalidFormat("weird".to_string());
    assert_eq!(invalid.to_string(), "invalid table format: weird");
    assert_ne!(clone, invalid);
    assert!(format!("{invalid:?}").contains("InvalidFormat"));
}

#[test]
fn html_escaping_and_attributes() {
    let data = rows(&[&["<b>Tom & \"Jerry\"</b>", "'ok'", "1<2"]]);
    let html = Table::new(&data)
        .headers(&["H<1>", "A&B", "Q\""])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    let expected = "<table>\n<thead>\n<tr>\n<th align=\"left\">H&lt;1&gt;</th>\n<th align=\"left\">A&amp;B</th>\n<th align=\"left\">Q&quot;</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">&lt;b&gt;Tom &amp; &quot;Jerry&quot;&lt;/b&gt;</td>\n<td align=\"left\">'ok'</td>\n<td align=\"left\">1&lt;2</td>\n</tr>\n</tbody>\n</table>";
    assert_eq!(html, expected);
    assert!(!html.contains("<b>"));
    assert!(!html.contains("&amp;amp;"));
    // Single quotes are not escaped.
    assert!(html.contains("'ok'"));
    // Amp first: a literal "&lt;" in input must become "&amp;lt;".
    let data = rows(&[&["&lt;"]]);
    let html = Table::new(&data)
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert!(html.contains("&amp;lt;"));
    // Text formats do not escape cell text.
    let plain = Table::new(&data)
        .format(TableFormat::Plain)
        .tabulate()
        .unwrap();
    assert_eq!(plain, "&lt;");
}

#[test]
fn numeric_detection_accepts_numbers() {
    assert!(is_right(&["-5", "+3", "10"]));
    assert!(is_right(&["1.5", "-0.25", "+2e3", ".5", "5."]));
    assert!(is_right(&["0", "-0", "+0", "007"]));
    assert!(is_right(&["1e-3", "2E+4", "-3.5e2"]));
    assert!(is_right(&["9223372036854775807", "-9223372036854775808"]));
    // Larger than i64 but still a finite f64.
    assert!(is_right(&["999999999999999999999999999999"]));
}

#[test]
fn numeric_detection_rejects_non_numbers() {
    assert!(is_left(&["1", "x"]));
    assert!(is_left(&[" 42"]));
    assert!(is_left(&["42 "]));
    assert!(is_left(&["1 2"]));
    assert!(is_left(&["1,000"]));
    assert!(is_left(&["1_000"]));
    assert!(is_left(&["0x10"]));
    assert!(is_left(&["+"]));
    assert!(is_left(&["-"]));
    assert!(is_left(&["."]));
    assert!(is_left(&["NaN", "nan"]));
    assert!(is_left(&["inf"]));
    assert!(is_left(&["-inf"]));
    assert!(is_left(&["Infinity"]));
    assert!(is_left(&["1e999"])); // overflows f64 to infinity
    assert!(is_left(&["x"]));
    assert!(is_left(&[""]));
}

#[test]
fn numeric_detection_ignores_empty_cells() {
    assert!(is_right(&["", "42", ""]));
    assert!(is_right(&["", "42", "", "-1.5"]));
    assert!(is_left(&["", "42", "x"]));
    assert!(is_left(&["", ""]));
}

#[test]
fn numeric_detection_ignores_header_and_requires_data() {
    // Header text does not stop a column being right-aligned.
    let html = html_aligns(&["30", "7"]);
    assert!(html.contains("<th align=\"right\">H</th>"));
    assert!(html.contains("<td align=\"right\">30</td>"));
    assert!(html.contains("<td align=\"right\">7</td>"));

    // A numeric-looking header does not make text data right-aligned.
    let data = rows(&[&["abc"]]);
    let html = Table::new(&data)
        .headers(&["123"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert!(html.contains("<th align=\"left\">123</th>"));
    assert!(html.contains("<td align=\"left\">abc</td>"));

    // A numeric-looking header with numeric data is right-aligned.
    let data = rows(&[&["4"]]);
    let html = Table::new(&data)
        .headers(&["123"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert!(html.contains("<th align=\"right\">123</th>"));
    assert!(html.contains("<td align=\"right\">4</td>"));

    // No data rows: even a numeric header stays left.
    let html = Table::new(&[])
        .headers(&["123"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert!(html.contains("<th align=\"left\">123</th>"));

    // All-empty data column: header ignored, column stays left.
    let data = rows(&[&["", ""]]);
    let html = Table::new(&data)
        .headers(&["123", "X"])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert!(html.contains("<th align=\"left\">123</th>"));
    assert_eq!(html.matches("<td align=\"left\">").count(), 2);
}

#[test]
fn mixed_columns_detect_independently() {
    let data = rows(&[&["a", "1", "x"], &["b", "2.5", "3"]]);
    let html = Table::new(&data)
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    let expected = "<table>\n<tbody>\n<tr>\n<td align=\"left\">a</td>\n<td align=\"right\">1</td>\n<td align=\"left\">x</td>\n</tr>\n<tr>\n<td align=\"left\">b</td>\n<td align=\"right\">2.5</td>\n<td align=\"left\">3</td>\n</tr>\n</tbody>\n</table>";
    assert_eq!(html, expected);

    let pipe = Table::new(&data)
        .headers(&["A", "B", "C"])
        .format(TableFormat::Pipe)
        .tabulate()
        .unwrap();
    assert_eq!(
        pipe,
        "| A |   B | C |\n| : | --: | : |\n| a |   1 | x |\n| b | 2.5 | 3 |"
    );
}

#[test]
fn pipe_marker_widths_and_alignments() {
    let header_only = |header: &str, align: Alignment| {
        Table::new(&[])
            .headers(&[header])
            .format(TableFormat::Pipe)
            .align(align)
            .tabulate()
            .unwrap()
    };

    // width 1 -> ":" for every alignment
    for align in [Alignment::Left, Alignment::Right, Alignment::Center] {
        assert_eq!(header_only("A", align), "| A |\n| : |");
    }
    // width 2
    assert_eq!(header_only("AB", Alignment::Left), "| AB |\n| :- |");
    assert_eq!(header_only("AB", Alignment::Right), "| AB |\n| -: |");
    assert_eq!(header_only("AB", Alignment::Center), "| AB |\n| :: |");
    // width 3
    assert_eq!(header_only("ABC", Alignment::Left), "| ABC |\n| :-- |");
    assert_eq!(header_only("ABC", Alignment::Right), "| ABC |\n| --: |");
    assert_eq!(header_only("ABC", Alignment::Center), "| ABC |\n| :-: |");
    // width 4 and 5 center
    assert_eq!(header_only("ABCD", Alignment::Center), "| ABCD |\n| :--: |");
    assert_eq!(
        header_only("ABCDE", Alignment::Center),
        "| ABCDE |\n| :---: |"
    );
    // width 0 -> empty separator cell
    assert_eq!(header_only("", Alignment::Left), "|  |\n|  |");
    assert_eq!(header_only("", Alignment::Center), "|  |\n|  |");
}

#[test]
fn grid_without_headers_single_row_and_no_data() {
    assert_eq!(
        Table::new(&rows(&[&["a"]]))
            .format(TableFormat::Grid)
            .tabulate()
            .unwrap(),
        "+---+\n| a |\n+---+"
    );
    assert_eq!(
        Table::new(&rows(&[&["a", "b"]]))
            .format(TableFormat::Grid)
            .tabulate()
            .unwrap(),
        "+---+---+\n| a | b |\n+---+---+"
    );
    assert_eq!(
        Table::new(&[])
            .headers(&["A"])
            .format(TableFormat::Grid)
            .tabulate()
            .unwrap(),
        "+---+\n| A |\n+---+"
    );
    // Header only with no rows: the grid has no extra row after the header border.
    assert_eq!(
        Table::new(&[])
            .headers(&["A"])
            .format(TableFormat::Grid)
            .tabulate()
            .unwrap(),
        "+---+\n| A |\n+---+"
    );
}

#[test]
fn single_column_with_header() {
    let data = rows(&[&["a"], &["long"]]);
    let out = |format| {
        Table::new(&data)
            .headers(&["h"])
            .format(format)
            .tabulate()
            .unwrap()
    };
    assert_eq!(out(TableFormat::Plain), "h   \na   \nlong");
    assert_eq!(out(TableFormat::Simple), "h   \n----\na   \nlong");
    assert_eq!(
        out(TableFormat::Github),
        "| h    |\n| ---- |\n| a    |\n| long |"
    );
    assert_eq!(
        out(TableFormat::Grid),
        "+------+\n| h    |\n+------+\n| a    |\n+------+\n| long |\n+------+"
    );
    assert_eq!(
        out(TableFormat::Pipe),
        "| h    |\n| :--- |\n| a    |\n| long |"
    );
    assert_eq!(
        out(TableFormat::Html),
        "<table>\n<thead>\n<tr>\n<th align=\"left\">h</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">a</td>\n</tr>\n<tr>\n<td align=\"left\">long</td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn unicode_widths_count_scalar_values() {
    // "é" is one char (two bytes); "aé" is two chars. Columns: 2 and 2.
    let data = rows(&[&["é", "x"], &["aé", "yy"]]);
    assert_eq!(Table::new(&data).tabulate().unwrap(), "é   x \naé  yy");
    assert_eq!(
        Table::new(&data)
            .format(TableFormat::Github)
            .tabulate()
            .unwrap(),
        "| é  | x  |\n| aé | yy |"
    );

    // Headers widen the columns.
    let out = Table::new(&data)
        .headers(&["Key", "V"])
        .format(TableFormat::Simple)
        .tabulate()
        .unwrap();
    assert_eq!(out, "Key  V \n---  --\né    x \naé   yy");

    // Emoji count as one char each: "😀" (1) vs "ab" (2) -> column width 2.
    let data = rows(&[&["😀", "1"], &["ab", "22"]]);
    assert_eq!(Table::new(&data).tabulate().unwrap(), "😀    1\nab  22");
    // Right-aligned numeric column with multibyte header: byte length must not
    // be used for padding.
    let data = rows(&[&["é", "1"]]);
    let out = Table::new(&data)
        .headers(&["ü", "N"])
        .format(TableFormat::Plain)
        .tabulate()
        .unwrap();
    assert_eq!(out, "ü  N\né  1");
}

#[test]
fn trailing_padding_is_kept_and_no_trailing_newline() {
    let data = rows(&[&["Alice"], &["Bob"]]);
    let out = Table::new(&data).tabulate().unwrap();
    assert_eq!(out, "Alice\nBob  ");
    assert!(out.ends_with("  "));
    assert!(!out.ends_with('\n'));

    for format in [
        TableFormat::Plain,
        TableFormat::Simple,
        TableFormat::Github,
        TableFormat::Grid,
        TableFormat::Pipe,
        TableFormat::Html,
    ] {
        let out = sample_table(format);
        assert!(!out.is_empty());
        assert!(!out.starts_with('\n'), "{format:?} starts with newline");
        assert!(!out.ends_with('\n'), "{format:?} ends with newline");
    }
}

#[test]
fn table_copies_rows_and_builder_is_immutable() {
    let mut data = sample();
    let table = Table::new(&data)
        .headers(&["Name", "Age"])
        .format(TableFormat::Github);
    data[0][0] = "Zed".to_string();
    data.push(rows(&[&["Extra", "99"]]).remove(0));
    // The table kept its own copy of the original rows.
    assert_eq!(table.tabulate().unwrap(), GITHUB);

    // Builder methods consume and return the table; the base can be reused.
    let base = Table::new(&sample()).headers(&["Name", "Age"]);
    let simple = base.clone().format(TableFormat::Simple).tabulate().unwrap();
    let pipe = base.clone().format(TableFormat::Pipe).tabulate().unwrap();
    let plain = base.format(TableFormat::Plain).tabulate().unwrap();
    assert_eq!(simple, SIMPLE);
    assert_eq!(pipe, PIPE);
    assert_eq!(plain, PLAIN);
}

#[test]
fn headers_replace_and_empty_headers_remove() {
    let base = Table::new(&sample());
    let with_headers = base.clone().headers(&["Name", "Age"]);
    let replaced = with_headers
        .clone()
        .headers(&["X", "Y"])
        .tabulate()
        .unwrap();
    // Widths: col0 max("X", "Alice") = 5; col1 max("Y", "30") = 2 (numeric).
    assert_eq!(replaced, "X       Y\nAlice  30\nBob     7");
    let removed = with_headers.clone().headers(&[]).tabulate().unwrap();
    assert_eq!(removed, "Alice  30\nBob     7");
    // Empty header list is the same as no headers on the base table.
    assert_eq!(
        base.clone().headers(&[]).tabulate().unwrap(),
        base.tabulate().unwrap()
    );
}

#[test]
fn alignment_columns_lists_replace_each_other() {
    // Calling align_columns twice replaces the earlier list.
    let out = Table::new(&sample())
        .headers(&["Name", "Age"])
        .format(TableFormat::Html)
        .align_columns(&[Alignment::Right, Alignment::Left])
        .align_columns(&[Alignment::Center])
        .tabulate()
        .unwrap();
    // col0 Center, col1 auto (Right for numeric Age).
    assert!(out.contains("<th align=\"center\">Name</th>"));
    assert!(out.contains("<th align=\"right\">Age</th>"));
    assert!(out.contains("<td align=\"center\">Alice</td>"));
    assert!(out.contains("<td align=\"right\">30</td>"));
}

#[test]
fn center_padding_extra_space_goes_right() {
    // Width 5, cell "ab" (2 chars), padding 3 -> 1 left, 2 right.
    let data = rows(&[&["ab"], &["abcde"]]);
    // Both cells text -> left-aligned auto; force center.
    let out = Table::new(&data)
        .format(TableFormat::Plain)
        .align(Alignment::Center)
        .tabulate()
        .unwrap();
    assert_eq!(out, " ab  \nabcde");
    // Width 4, cell "a" (padding 3) -> 1 left, 2 right.
    let data = rows(&[&["a"], &["abcd"]]);
    let out = Table::new(&data)
        .format(TableFormat::Plain)
        .align(Alignment::Center)
        .tabulate()
        .unwrap();
    assert_eq!(out, " a  \nabcd");
}

#[test]
fn cases_with_zero_width_columns() {
    // Empty header and empty data cells give a zero-width column.
    let data = rows(&[&[""], &[""]]);
    assert_eq!(
        Table::new(&data)
            .format(TableFormat::Plain)
            .tabulate()
            .unwrap(),
        "\n"
    );
    assert_eq!(
        Table::new(&data)
            .headers(&[""])
            .format(TableFormat::Plain)
            .tabulate()
            .unwrap(),
        "\n\n"
    );
    let grid = Table::new(&data)
        .headers(&[""])
        .format(TableFormat::Grid)
        .tabulate()
        .unwrap();
    assert_eq!(grid, "+--+\n|  |\n+--+\n|  |\n+--+\n|  |\n+--+");
    let html = Table::new(&data)
        .headers(&[""])
        .format(TableFormat::Html)
        .tabulate()
        .unwrap();
    assert_eq!(
        html,
        "<table>\n<thead>\n<tr>\n<th align=\"left\"></th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\"></td>\n</tr>\n<tr>\n<td align=\"left\"></td>\n</tr>\n</tbody>\n</table>"
    );
}

#[test]
fn direct_renderers_preserve_unicode_and_empty_cells() {
    let data = rows(&[&["", "é"], &["x", ""]]);
    assert_eq!(
        Table::new(&data)
            .format(TableFormat::Plain)
            .tabulate()
            .unwrap(),
        "   é\nx   "
    );
    let centered = Table::new(&data)
        .headers(&["A", "B"])
        .format(TableFormat::Github)
        .align(Alignment::Center)
        .tabulate()
        .unwrap();
    assert_eq!(centered, "| A | B |\n| - | - |\n|   | é |\n| x |   |");
}

#[test]
fn default_table_and_free_function_empty_headers_match_no_headers() {
    assert_eq!(Table::default(), Table::new(&[]));
    assert_eq!(Table::default().tabulate().unwrap(), "");
    assert_eq!(
        Table::default()
            .format(TableFormat::Html)
            .tabulate()
            .unwrap(),
        ""
    );
    let data = sample();
    assert_eq!(
        tabulate(&data, Some(&[])).unwrap(),
        tabulate(&data, None).unwrap()
    );
}
