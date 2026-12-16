use dotenv::{load_dotenv, parse_str, parse_str_with_env, DotenvError};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn parse(input: &str) -> BTreeMap<String, String> {
    parse_str(input).unwrap()
}

fn is_malformed_at(error: &DotenvError, expected_line: usize) -> bool {
    matches!(
        error,
        DotenvError::MalformedLine { line, .. } if *line == expected_line
    )
}

fn temp_file(tag: &str, bytes: &[u8]) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "python-ports-dotenv-{}-{}-{}",
        std::process::id(),
        tag,
        unique
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.env");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn empty_and_blank_inputs() {
    assert!(parse("").is_empty());
    assert!(parse("   \n\t\n\n").is_empty());
    assert!(parse("# only a comment\n   # another\n").is_empty());
}

#[test]
fn simple_pairs_and_duplicates() {
    let env = parse("FOO=bar\nBAZ=qux\nFOO=last\n");
    assert_eq!(env["FOO"], "last");
    assert_eq!(env["BAZ"], "qux");
    assert_eq!(env.len(), 2);
}

#[test]
fn missing_value_and_empty_values() {
    let env = parse("EMPTY=\nALSO = \n");
    assert_eq!(env["EMPTY"], "");
    assert_eq!(env["ALSO"], "");
    // A trailing key with no '=' is still an error.
    let err = parse_str("OK=1\nLAST").unwrap_err();
    assert!(is_malformed_at(&err, 2));
}

#[test]
fn crlf_comments_and_blank_lines() {
    let env = parse("# heading\r\n\r\n  # indented comment\r\nA = 1\r\nB = two\r\nC=three # inline\r\n\ttabbed=4\r\n");
    assert_eq!(env["A"], "1");
    assert_eq!(env["B"], "two");
    assert_eq!(env["C"], "three");
    assert_eq!(env["tabbed"], "4");
    assert_eq!(env.len(), 4);
}

#[test]
fn export_prefix_and_key_named_export() {
    let env = parse(
        "export FOO=bar\nexport\tTABBED=1\n  export  SPACED = 2\nexport=literal\nexportFOO=3\n",
    );
    assert_eq!(env["FOO"], "bar");
    assert_eq!(env["TABBED"], "1");
    assert_eq!(env["SPACED"], "2");
    assert_eq!(env["export"], "literal");
    assert_eq!(env["exportFOO"], "3");
    assert_eq!(env.len(), 5);
}

#[test]
fn keys_are_trimmed_and_allow_dots_dashes_digits() {
    let env = parse("APP_NAME = demo\napp.port=8080\n_private=1\n");
    assert_eq!(env["APP_NAME"], "demo");
    assert_eq!(env["app.port"], "8080");
    assert_eq!(env["_private"], "1");
    assert_eq!(env.len(), 3);

    for bad in ["1ABC=x", "BAD KEY=x", "BAD:KEY=x", "=x"] {
        let err = parse_str(bad).unwrap_err();
        assert!(is_malformed_at(&err, 1), "input {bad:?}");
    }
}

#[test]
fn unquoted_comments_and_escapes() {
    let env = parse("A=foo # comment\nB=foo#not-comment\nC= # comment after space\nD=#not-comment\nE=hash\\#literal\nF=price \\$5\n");
    assert_eq!(env["A"], "foo");
    assert_eq!(env["B"], "foo#not-comment");
    assert_eq!(env["C"], "");
    assert_eq!(env["D"], "#not-comment");
    assert_eq!(env["E"], "hash#literal");
    assert_eq!(env["F"], "price $5");
}

#[test]
fn single_quoted_values_are_literal() {
    let env = parse(
        "A='hello world # not a comment'\nB='line\\nnot-newline'\nC='$NOT_INTERPOLATED and ${ALSO}'\nD='  padded  '\n",
    );
    assert_eq!(env["A"], "hello world # not a comment");
    assert_eq!(env["B"], "line\\nnot-newline");
    assert_eq!(env["C"], "$NOT_INTERPOLATED and ${ALSO}");
    assert_eq!(env["D"], "  padded  ");
}

#[test]
fn single_quoted_multiline_and_trailing_comment() {
    let env = parse("A='first\nsecond\nthird' # trailing comment\nB=''\n");
    assert_eq!(env["A"], "first\nsecond\nthird");
    assert_eq!(env["B"], "");
    // Two adjacent single-quoted strings are not concatenated; the second
    // quote pair is trailing junk after the first closing quote.
    let err = parse_str("C='it''s'\n").unwrap_err();
    assert!(is_malformed_at(&err, 1));
}

#[test]
fn double_quoted_escapes() {
    let env = parse("A=\"line1\\nline2\\tindent\\r\\n\"\nB=\"quote \\\" and slash \\\\\"\nC=\"dollar \\$5 and \\$HOME\"\nD=\"unknown \\q stays\"\n");
    assert_eq!(env["A"], "line1\nline2\tindent\r\n");
    assert_eq!(env["B"], "quote \" and slash \\");
    assert_eq!(env["C"], "dollar $5 and $HOME");
    assert_eq!(env["D"], "unknown \\q stays");
}

#[test]
fn double_quoted_multiline_and_line_numbers_after_it() {
    let env = parse("A=\"first\nsecond\"\nB=2\n");
    assert_eq!(env["A"], "first\nsecond");
    assert_eq!(env["B"], "2");

    let err = parse_str("A=\"first\nsecond\"\nB=2\nnot a pair\n").unwrap_err();
    assert!(is_malformed_at(&err, 4), "unexpected error: {err:?}");
}

#[test]
fn double_quoted_trailing_comment_and_junk() {
    let env = parse("A=\"ok\" # fine\nB=\"ok\"#also fine\n");
    assert_eq!(env["A"], "ok");
    assert_eq!(env["B"], "ok");

    let err = parse_str("A=\"ok\" junk\n").unwrap_err();
    assert!(is_malformed_at(&err, 1), "unexpected error: {err:?}");
    assert!(err.to_string().contains("after closing quote"));
}

#[test]
fn interpolation_earlier_definitions_and_braces() {
    let env = parse("HOST=localhost\nPORT=8080\nURL=http://${HOST}:${PORT}/$HOST-$PORT\n");
    assert_eq!(env["URL"], "http://localhost:8080/localhost-8080");
}

#[test]
fn interpolation_uses_env_map_and_local_definition_wins() {
    let mut process = BTreeMap::new();
    process.insert("HOST".to_string(), "from-env".to_string());
    process.insert("ONLY_ENV".to_string(), "env-value".to_string());
    let env = parse_str_with_env(
        "HOST=local\nA=$HOST\nB=${ONLY_ENV}\nC=${MISSING}\nD=$MISSING\n",
        &process,
    )
    .unwrap();
    assert_eq!(env["HOST"], "local");
    assert_eq!(env["A"], "local");
    assert_eq!(env["B"], "env-value");
    assert_eq!(env["C"], "");
    assert_eq!(env["D"], "");
}

#[test]
fn interpolation_inside_double_quotes_but_not_single_quotes() {
    let env =
        parse("NAME=World\nA=\"Hello $NAME\"\nB=\"${NAME}!\"\nC='Hello $NAME'\nD=\"\\$NAME\"\n");
    assert_eq!(env["A"], "Hello World");
    assert_eq!(env["B"], "World!");
    assert_eq!(env["C"], "Hello $NAME");
    assert_eq!(env["D"], "$NAME");
}

#[test]
fn dollar_without_name_is_literal() {
    let env = parse("A=\"cost $5\"\nB=\"trailing $\"\nC=\"${BAD} after\"\n");
    assert_eq!(env["A"], "cost $5");
    assert_eq!(env["B"], "trailing $");
    // ${BAD} is a valid reference to a missing variable: it expands to empty.
    assert_eq!(env["C"], " after");
}

#[test]
fn dollar_literal_cases() {
    let env = parse("A=price$5\nB=end$\nC=\"$ and $1 and $_\"\n");
    assert_eq!(env["A"], "price$5");
    assert_eq!(env["B"], "end$");
    // `$_` is a valid name ([A-Za-z_][A-Za-z0-9_]*) for a missing variable, so it expands to empty.
    assert_eq!(env["C"], "$ and $1 and ");
}

#[test]
fn interpolation_single_pass_uses_resolved_earlier_values() {
    let env = parse("A=one\nB=$A-two\nC=$B-three\n");
    assert_eq!(env["B"], "one-two");
    assert_eq!(env["C"], "one-two-three");

    // A later duplicate updates what following lines see, but earlier values
    // already captured the older definition.
    let env = parse("A=first\nB=$A\nA=second\nC=$A\n");
    assert_eq!(env["B"], "first");
    assert_eq!(env["C"], "second");
}

#[test]
fn env_values_are_not_interpolated() {
    let mut process = BTreeMap::new();
    process.insert("RAW".to_string(), "$HOME".to_string());
    let env = parse_str_with_env("A=$RAW\n", &process).unwrap();
    assert_eq!(env["A"], "$HOME");
}

#[test]
fn malformed_variable_names_are_interpolation_errors() {
    for input in [
        "A=${}\n",
        "A=${1BAD}\n",
        "A=${BAD-NAME}\n",
        "A=${BAD:-default}\n",
        "A=${UNTERMINATED\n",
        "A=\"x ${UNTERMINATED\"\n",
        "A=${BAD NAME}\n",
    ] {
        let err = parse_str(input).unwrap_err();
        assert!(
            matches!(err, DotenvError::Interpolation(_)),
            "input {input:?} gave {err:?}"
        );
    }
}

#[test]
fn malformed_lines_report_line_numbers() {
    let err = parse_str("OK=1\nNOVALUE\n").unwrap_err();
    assert!(is_malformed_at(&err, 2));

    let err = parse_str("OK=1\n=missing-key\n").unwrap_err();
    assert!(is_malformed_at(&err, 2));
    assert!(err.to_string().contains("invalid key"));

    let err = parse_str("OK=1\n1BAD=key\n").unwrap_err();
    assert!(is_malformed_at(&err, 2));

    let err = parse_str("OK=1\nBAD KEY=value\n").unwrap_err();
    assert!(is_malformed_at(&err, 2));

    let err = parse_str("OK=1\nBAD:KEY=value\n").unwrap_err();
    assert!(is_malformed_at(&err, 2));

    let err = parse_str("OK=1\n\nexport\n").unwrap_err();
    assert!(is_malformed_at(&err, 3));
}

#[test]
fn unterminated_quotes_report_the_opening_line() {
    let err = parse_str("A=\"line1\nline2\nline3").unwrap_err();
    assert!(is_malformed_at(&err, 1), "unexpected error: {err:?}");
    assert!(err.to_string().contains("unterminated"));

    let err = parse_str("OK=1\n\nB='start\nmore\nmore").unwrap_err();
    assert!(is_malformed_at(&err, 3), "unexpected error: {err:?}");
}

#[test]
fn interpolation_error_display_is_readable() {
    let err = parse_str("A=${}\n").unwrap_err();
    let text = err.to_string();
    assert!(text.contains("interpolation error"));
    assert!(text.contains("invalid variable name"));
}

#[test]
fn load_dotenv_reads_utf8_file_and_cleans_up() {
    let path = temp_file("ok", b"# file\nexport A=1\nB=\"two ${A}\"\n");
    let env = load_dotenv(&path).unwrap();
    assert_eq!(env["A"], "1");
    assert_eq!(env["B"], "two 1");

    let parent = path.parent().unwrap().to_path_buf();
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&parent);
    assert!(!parent.exists());
}

#[test]
fn load_dotenv_reports_missing_file_as_io_error() {
    let path = std::env::temp_dir().join(format!(
        "python-ports-dotenv-missing-{}-{}.env",
        std::process::id(),
        "not-there"
    ));
    let err = load_dotenv(&path).unwrap_err();
    assert!(matches!(err, DotenvError::Io(_)));
    assert_eq!(
        std::error::Error::source(&err)
            .and_then(|source| source.downcast_ref::<std::io::Error>())
            .map(std::io::Error::kind),
        Some(std::io::ErrorKind::NotFound)
    );
}

#[test]
fn load_dotenv_rejects_invalid_utf8_as_io_invalid_data() {
    let path = temp_file("badutf8", b"A=ok\nB=\xff\xfe\n");
    let err = load_dotenv(&path).unwrap_err();
    let kind = match &err {
        DotenvError::Io(io) => Some(io.kind()),
        _ => None,
    };
    assert_eq!(kind, Some(std::io::ErrorKind::InvalidData));

    let parent = path.parent().unwrap().to_path_buf();
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&parent);
}

#[test]
fn error_trait_and_debug_are_available() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<DotenvError>();

    let malformed = DotenvError::MalformedLine {
        line: 3,
        message: "boom".to_string(),
    };
    assert!(format!("{malformed:?}").contains("MalformedLine"));
    assert_eq!(malformed.to_string(), "malformed line 3: boom");
    assert_eq!(
        DotenvError::Interpolation("bad".to_string()).to_string(),
        "interpolation error: bad"
    );
}

#[test]
fn unicode_values_and_keys() {
    let env = parse("GREETING=\"héllo wörld\"\nPLAIN=café\n");
    assert_eq!(env["GREETING"], "héllo wörld");
    assert_eq!(env["PLAIN"], "café");

    let env = parse("KEY=naïve\n");
    assert_eq!(env["KEY"], "naïve");
}

#[test]
fn parse_str_with_env_matches_documented_map_order() {
    let mut process = BTreeMap::new();
    process.insert("Z".to_string(), "26".to_string());
    process.insert("A".to_string(), "1".to_string());
    let env = parse_str_with_env("B=$Z\nA=override\n", &process).unwrap();
    let keys: Vec<&str> = env.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["A", "B"]);
    assert_eq!(env["A"], "override");
    assert_eq!(env["B"], "26");
}

#[test]
fn helper_map_is_sorted() {
    let m = map(&[("b", "2"), ("a", "1")]);
    let keys: Vec<&str> = m.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["a", "b"]);
}

#[test]
fn multiline_quotes_normalize_crlf_and_preserve_lone_cr() {
    let env = parse("DOUBLE=\"line1\r\nline2\"\r\nSINGLE='x\r\ny'\r\n");
    assert_eq!(env["DOUBLE"], "line1\nline2");
    assert_eq!(env["SINGLE"], "x\ny");

    // A lone CR is not a line separator and stays literal inside quotes.
    let env = parse("A=\"a\rb\"\nB=val\rC=2");
    assert_eq!(env["A"], "a\rb");
    assert_eq!(env["B"], "val\rC=2");
}

#[test]
fn empty_comment_forms_and_uppercase_export() {
    let env = parse("A= # comment\nB=#literal\nC=\t# tab comment\nD=");
    assert_eq!(env["A"], "");
    assert_eq!(env["B"], "#literal");
    assert_eq!(env["C"], "");
    assert_eq!(env["D"], "");

    // `export` is recognized only in lowercase.
    let err = parse_str("EXPORT FOO=bar\n").unwrap_err();
    assert!(is_malformed_at(&err, 1));
}
