use configparser::{ConfigParser, ConfigParserError};
use std::collections::BTreeSet;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(std::string::ToString::to_string).collect()
}

fn parser(input: &str) -> ConfigParser {
    let mut cfg = ConfigParser::new();
    cfg.read_str(input).unwrap();
    cfg
}

fn interp(error: ConfigParserError) -> (String, String, String) {
    match error {
        ConfigParserError::Interpolation {
            section,
            option,
            message,
        } => (section, option, message),
        other => panic!("expected Interpolation error, got {other:?}"),
    }
}

#[test]
fn parses_sections_and_options() {
    let cfg = parser(
        "[server]\nhost = localhost\nport: 8080\n\n[db]\nurl = postgres://localhost:5432/app\n",
    );
    assert_eq!(cfg.sections(), strings(&["server", "db"]));
    assert!(cfg.has_section("server"));
    assert!(cfg.has_section("db"));
    assert!(!cfg.has_section("missing"));
    assert_eq!(cfg.options("server").unwrap(), strings(&["host", "port"]));
    assert_eq!(
        cfg.get("server", "host").unwrap().as_deref(),
        Some("localhost")
    );
    assert_eq!(cfg.get("server", "port").unwrap().as_deref(), Some("8080"));
    assert_eq!(
        cfg.get("db", "url").unwrap().as_deref(),
        Some("postgres://localhost:5432/app")
    );
    assert_eq!(cfg.get("server", "missing").unwrap(), None);
    assert_eq!(
        cfg.get("missing", "host"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
    assert_eq!(
        cfg.get_raw("missing", "host"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
    assert_eq!(
        cfg.options("missing"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
}

#[test]
fn crlf_comments_and_no_inline_comments() {
    let cfg = parser(
        "[a]\r\n# comment\r\n; other comment\r\n  # indented comment\r\nkey = value # not comment\r\nother: x ; y\r\n",
    );
    assert_eq!(cfg.sections(), strings(&["a"]));
    assert_eq!(
        cfg.get("a", "key").unwrap().as_deref(),
        Some("value # not comment")
    );
    assert_eq!(cfg.get("a", "other").unwrap().as_deref(), Some("x ; y"));
}

#[test]
fn keys_are_lowercased_and_lookups_are_case_insensitive() {
    let cfg = parser(
        "[Sec]\nKEY  =  Value  \nQuoted = \"keep\"\nSingle = 'keep'\nURL = a=b:c\nColon = x:y=z\n",
    );
    assert_eq!(cfg.sections(), strings(&["Sec"]));
    assert!(cfg.options("Sec").unwrap() == strings(&["colon", "key", "quoted", "single", "url"]));
    assert_eq!(cfg.get("Sec", "KEY").unwrap().as_deref(), Some("Value"));
    assert_eq!(cfg.get("Sec", "key").unwrap().as_deref(), Some("Value"));
    assert_eq!(
        cfg.get("Sec", "quoted").unwrap().as_deref(),
        Some("\"keep\"")
    );
    assert_eq!(cfg.get("Sec", "single").unwrap().as_deref(), Some("'keep'"));
    assert_eq!(cfg.get("Sec", "url").unwrap().as_deref(), Some("a=b:c"));
    assert_eq!(cfg.get("Sec", "colon").unwrap().as_deref(), Some("x:y=z"));
    // Section names are case-sensitive.
    assert!(!cfg.has_section("sec"));
    assert_eq!(
        cfg.get("sec", "key"),
        Err(ConfigParserError::NoSection("sec".to_string()))
    );
}

#[test]
fn continuation_lines_join_with_newlines() {
    let cfg = parser(
        "[doc]\n\
         text = first line\n\
         \x20   second line   \n\
         \tthird line\n\
         # comment inside\n\
         ; another comment\n\
         \n\
         \x20   fourth after blank\n\
         last = end\n",
    );
    assert_eq!(
        cfg.get("doc", "text").unwrap().as_deref(),
        Some("first line\nsecond line\nthird line\nfourth after blank")
    );
    assert_eq!(
        cfg.get_raw("doc", "text").unwrap().as_deref(),
        Some("first line\nsecond line\nthird line\nfourth after blank")
    );
    assert_eq!(cfg.get("doc", "last").unwrap().as_deref(), Some("end"));
    assert_eq!(cfg.options("doc").unwrap(), strings(&["last", "text"]));
}

#[test]
fn strict_duplicate_errors() {
    let err = ConfigParser::new()
        .read_str("[a]\nx = 1\nX = 2\n")
        .unwrap_err();
    assert_eq!(
        err,
        ConfigParserError::DuplicateOption {
            section: "a".to_string(),
            option: "x".to_string()
        }
    );

    let err = ConfigParser::new()
        .read_str("[a]\nx = 1\n[a]\ny = 2\n")
        .unwrap_err();
    assert_eq!(err, ConfigParserError::DuplicateSection("a".to_string()));

    let err = ConfigParser::new()
        .read_str("[DEFAULT]\nx = 1\nx = 2\n")
        .unwrap_err();
    assert_eq!(
        err,
        ConfigParserError::DuplicateOption {
            section: "DEFAULT".to_string(),
            option: "x".to_string()
        }
    );

    // `default` is an ordinary, separate section name.
    let cfg = parser("[DEFAULT]\nx = 1\n[default]\nx = 2\n");
    assert_eq!(cfg.sections(), strings(&["default"]));
    assert_eq!(cfg.get("default", "x").unwrap().as_deref(), Some("2"));
    assert_eq!(cfg.get("DEFAULT", "x").unwrap().as_deref(), Some("1"));
}

#[test]
fn parse_error_cases_leave_parser_empty() {
    let cases = [
        "x = 1\n",
        "[a]\njust a line\n",
        "[a]\n= value\n",
        "[a]\n: value\n",
        "[]\n",
        "[ ]\n",
        "[unterminated\n",
        "   continuation\n",
        "[a]\n  indented first key = 1\n",
        "  [indented-section]\n",
        "[a]\nkey\n",
    ];
    for input in cases {
        let mut cfg = ConfigParser::new();
        let err = cfg.read_str(input).unwrap_err();
        assert!(
            matches!(err, ConfigParserError::Parse(_)),
            "input {input:?} gave {err:?}"
        );
        assert!(!err.to_string().is_empty());
        assert!(cfg.sections().is_empty(), "input {input:?} changed parser");
    }
}

#[test]
fn default_inheritance_and_override() {
    let mut cfg =
        parser("[DEFAULT]\ntimeout = 30\nretries = 3\n\n[api]\nhost = example.com\nretries = 5\n");
    assert_eq!(cfg.sections(), strings(&["api"]));
    assert!(!cfg.has_section("DEFAULT"));
    assert!(cfg.has_section("api"));
    assert_eq!(
        cfg.options("api").unwrap(),
        strings(&["host", "retries", "timeout"])
    );
    assert_eq!(
        cfg.options("DEFAULT").unwrap(),
        strings(&["retries", "timeout"])
    );
    assert_eq!(cfg.get("api", "timeout").unwrap().as_deref(), Some("30"));
    assert_eq!(
        cfg.get_raw("api", "timeout").unwrap().as_deref(),
        Some("30")
    );
    assert_eq!(cfg.get("api", "retries").unwrap().as_deref(), Some("5"));
    assert_eq!(cfg.get_raw("api", "retries").unwrap().as_deref(), Some("5"));
    assert_eq!(
        cfg.get("api", "host").unwrap().as_deref(),
        Some("example.com")
    );
    assert_eq!(cfg.get("api", "missing").unwrap(), None);
    assert_eq!(cfg.get_raw("api", "missing").unwrap(), None);
    assert_eq!(cfg.has_option("api", "timeout"), Ok(true));
    assert_eq!(cfg.has_option("api", "missing"), Ok(false));
    assert_eq!(
        cfg.has_option("missing", "x"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
    assert_eq!(
        cfg.get("DEFAULT", "timeout").unwrap().as_deref(),
        Some("30")
    );

    cfg.set("api", "timeout", "60").unwrap();
    assert_eq!(cfg.get("api", "timeout").unwrap().as_deref(), Some("60"));
    assert_eq!(
        cfg.get_raw("api", "timeout").unwrap().as_deref(),
        Some("60")
    );
    assert_eq!(
        cfg.get("DEFAULT", "timeout").unwrap().as_deref(),
        Some("30")
    );
    assert_eq!(
        cfg.options("api").unwrap(),
        strings(&["host", "retries", "timeout"])
    );
}

#[test]
fn interpolation_basic_forms() {
    let cfg = parser(
        "[DEFAULT]\nbase = /srv\nname = app\n\n[paths]\nhome = %(base)s/%(name)s\nliteral = 100%% done\nmixed = %(literal)s and %(home)s\nuppercase = %(BASE)s/x\nescaped_ref = %%(home)s\n",
    );
    assert_eq!(
        cfg.get("paths", "home").unwrap().as_deref(),
        Some("/srv/app")
    );
    assert_eq!(
        cfg.get_raw("paths", "home").unwrap().as_deref(),
        Some("%(base)s/%(name)s")
    );
    assert_eq!(
        cfg.get("paths", "literal").unwrap().as_deref(),
        Some("100% done")
    );
    assert_eq!(
        cfg.get("paths", "mixed").unwrap().as_deref(),
        Some("100% done and /srv/app")
    );
    assert_eq!(
        cfg.get("paths", "uppercase").unwrap().as_deref(),
        Some("/srv/x")
    );
    assert_eq!(
        cfg.get("paths", "escaped_ref").unwrap().as_deref(),
        Some("%(home)s")
    );
    assert_eq!(
        cfg.get_raw("paths", "literal").unwrap().as_deref(),
        Some("100%% done")
    );
}

#[test]
fn interpolation_override_uses_the_section_value() {
    let cfg = parser("[DEFAULT]\na = default-a\nb = %(a)s-b\n\n[sec]\na = section-a\nc = %(b)s\n");
    assert_eq!(cfg.get("sec", "b").unwrap().as_deref(), Some("section-a-b"));
    assert_eq!(cfg.get("sec", "c").unwrap().as_deref(), Some("section-a-b"));
    assert_eq!(
        cfg.get("DEFAULT", "b").unwrap().as_deref(),
        Some("default-a-b")
    );
}

#[test]
fn interpolation_chains_and_repeated_references() {
    let cfg = parser("[s]\na = A\nb = %(a)sB\nc = %(b)sC\nd = %(c)sD-again-%(a)s\n");
    assert_eq!(cfg.get("s", "b").unwrap().as_deref(), Some("AB"));
    assert_eq!(cfg.get("s", "c").unwrap().as_deref(), Some("ABC"));
    assert_eq!(cfg.get("s", "d").unwrap().as_deref(), Some("ABCD-again-A"));
}

#[test]
fn interpolation_errors() {
    let cfg = parser(
        "[s]\nmissing = %(nope)s\nselfref = %(selfref)s\na = %(b)s\nb = %(a)s\nbare = 100%\nnoname = %()s\nnosuffix = %(a)\nwrongchar = %x\nunterminated = %(a\n",
    );

    let (section, option, message) = interp(cfg.get("s", "missing").unwrap_err());
    assert_eq!(section, "s");
    assert_eq!(option, "missing");
    assert!(message.contains("nope"), "message: {message}");

    let (_, option, message) = interp(cfg.get("s", "SELFREF").unwrap_err());
    assert_eq!(option, "selfref");
    assert!(message.contains("cycle"), "message: {message}");

    let (_, option, message) = interp(cfg.get("s", "a").unwrap_err());
    assert_eq!(option, "a");
    assert!(message.contains("cycle"), "message: {message}");

    for option in ["bare", "noname", "nosuffix", "wrongchar", "unterminated"] {
        let error = cfg.get("s", option).unwrap_err();
        assert!(
            matches!(error, ConfigParserError::Interpolation { .. }),
            "option {option} gave {error:?}"
        );
    }

    // Raw access never interpolates.
    assert_eq!(cfg.get_raw("s", "a").unwrap().as_deref(), Some("%(b)s"));
    assert_eq!(
        cfg.get_raw("s", "selfref").unwrap().as_deref(),
        Some("%(selfref)s")
    );

    let text = cfg.get("s", "missing").unwrap_err().to_string();
    assert!(text.contains("interpolation error"));
}

#[test]
fn interpolation_depth_limit() {
    let mut input = String::from("[s]\n");
    for index in 0..11 {
        input.push_str(&format!("k{index} = %(k{})s\n", index + 1));
    }
    input.push_str("k11 = end\n");
    let cfg = parser(&input);

    // k0 -> k1 -> ... -> k11 is 11 nested references: over the limit of 10.
    let (_, option, message) = interp(cfg.get("s", "k0").unwrap_err());
    assert_eq!(option, "k0");
    assert!(message.contains("depth"), "message: {message}");

    // k1 -> ... -> k11 is 10 nested references: allowed.
    assert_eq!(cfg.get("s", "k1").unwrap().as_deref(), Some("end"));
    assert_eq!(cfg.get("s", "k11").unwrap().as_deref(), Some("end"));
}

#[test]
fn typed_integer_getter() {
    let mut cfg = parser(
        "[nums]\nint = 42\nneg = -7\nbase = 10\nderived = %(base)s\nbadint = 3.5\nbadtxt = abc\n",
    );
    cfg.set("nums", "spaced", "  12  ").unwrap();

    assert_eq!(cfg.get_int("nums", "int").unwrap(), Some(42));
    assert_eq!(cfg.get_int("nums", "INT").unwrap(), Some(42));
    assert_eq!(cfg.get_int("nums", "neg").unwrap(), Some(-7));
    assert_eq!(cfg.get_int("nums", "derived").unwrap(), Some(10));
    assert_eq!(cfg.get_int("nums", "spaced").unwrap(), Some(12));
    assert_eq!(cfg.get_int("nums", "missing").unwrap(), None);

    assert_eq!(
        cfg.get_int("nums", "BADINT"),
        Err(ConfigParserError::InvalidValue {
            option: "badint".to_string(),
            value: "3.5".to_string(),
            expected: "integer"
        })
    );
    assert_eq!(
        cfg.get_int("nums", "badtxt"),
        Err(ConfigParserError::InvalidValue {
            option: "badtxt".to_string(),
            value: "abc".to_string(),
            expected: "integer"
        })
    );
    assert_eq!(
        cfg.get_int("missing", "int"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
}

#[test]
fn typed_float_getter() {
    let cfg = parser(
        "[nums]\npi = 3.5\nexp = 1e3\nneg = -0.25\nwhole = 4\nnan = NaN\ninf = inf\ntext = abc\n",
    );
    assert_eq!(cfg.get_float("nums", "pi").unwrap(), Some(3.5));
    assert_eq!(cfg.get_float("nums", "PI").unwrap(), Some(3.5));
    assert_eq!(cfg.get_float("nums", "exp").unwrap(), Some(1000.0));
    assert_eq!(cfg.get_float("nums", "neg").unwrap(), Some(-0.25));
    assert_eq!(cfg.get_float("nums", "whole").unwrap(), Some(4.0));
    assert_eq!(cfg.get_float("nums", "missing").unwrap(), None);

    for option in ["nan", "inf", "text"] {
        let err = cfg.get_float("nums", option).unwrap_err();
        match err {
            ConfigParserError::InvalidValue {
                option: name,
                expected,
                ..
            } => {
                assert_eq!(name, option);
                assert_eq!(expected, "float");
            }
            other => panic!("unexpected error for {option}: {other:?}"),
        }
    }
    assert_eq!(
        cfg.get_float("nums", "TEXT"),
        Err(ConfigParserError::InvalidValue {
            option: "text".to_string(),
            value: "abc".to_string(),
            expected: "float"
        })
    );
}

#[test]
fn typed_bool_getter() {
    let mut cfg = parser(
        "[flags]\na = yes\nb = TRUE\nc = On\nd = 1\ne = no\nf = FALSE\ng = off\nh = 0\nmaybe = perhaps\n",
    );
    cfg.set("flags", "spaced", "  YeS ").unwrap();

    for (option, expected) in [
        ("a", true),
        ("b", true),
        ("c", true),
        ("d", true),
        ("e", false),
        ("f", false),
        ("g", false),
        ("h", false),
        ("spaced", true),
    ] {
        assert_eq!(
            cfg.get_bool("flags", option).unwrap(),
            Some(expected),
            "option {option}"
        );
    }
    assert_eq!(cfg.get_bool("flags", "A").unwrap(), Some(true));
    assert_eq!(cfg.get_bool("flags", "missing").unwrap(), None);
    assert_eq!(
        cfg.get_bool("flags", "MAYBE"),
        Err(ConfigParserError::InvalidValue {
            option: "maybe".to_string(),
            value: "perhaps".to_string(),
            expected: "boolean"
        })
    );
}

#[test]
fn set_creates_overrides_and_keeps_raw_values() {
    let mut cfg = parser("[app]\nname = demo\n");
    cfg.set("app", "NEW_KEY", "v").unwrap();
    assert_eq!(cfg.options("app").unwrap(), strings(&["name", "new_key"]));
    assert_eq!(cfg.get("app", "new_key").unwrap().as_deref(), Some("v"));

    cfg.set("app", "name", "changed").unwrap();
    assert_eq!(cfg.get("app", "name").unwrap().as_deref(), Some("changed"));

    cfg.set("app", "raw", "%(name)s!").unwrap();
    assert_eq!(
        cfg.get_raw("app", "raw").unwrap().as_deref(),
        Some("%(name)s!")
    );
    assert_eq!(cfg.get("app", "raw").unwrap().as_deref(), Some("changed!"));

    assert_eq!(
        cfg.set("missing", "x", "1"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
    assert!(matches!(
        cfg.set("app", "", "v"),
        Err(ConfigParserError::Parse(_))
    ));
    assert_eq!(
        cfg.set("DEFAULT", "x", "1"),
        Err(ConfigParserError::NoSection("DEFAULT".to_string()))
    );

    // Once [DEFAULT] exists, set works on it and the value is inherited.
    let mut cfg = parser("[DEFAULT]\n[app]\nname = demo\n");
    cfg.set("DEFAULT", "timeout", "5").unwrap();
    assert_eq!(cfg.get("app", "timeout").unwrap().as_deref(), Some("5"));
    assert_eq!(
        cfg.get_raw("DEFAULT", "timeout").unwrap().as_deref(),
        Some("5")
    );
}

#[test]
fn add_and_remove_sections() {
    let mut cfg = ConfigParser::new();
    cfg.add_section("alpha").unwrap();
    assert_eq!(cfg.sections(), strings(&["alpha"]));
    assert!(cfg.has_section("alpha"));
    assert!(cfg.options("alpha").unwrap().is_empty());
    assert_eq!(cfg.get("alpha", "x").unwrap(), None);
    cfg.add_section("beta").unwrap();
    assert_eq!(
        cfg.add_section("alpha"),
        Err(ConfigParserError::DuplicateSection("alpha".to_string()))
    );
    assert!(matches!(
        cfg.add_section("DEFAULT"),
        Err(ConfigParserError::Parse(_))
    ));
    assert!(matches!(
        cfg.add_section(""),
        Err(ConfigParserError::Parse(_))
    ));
    assert!(matches!(
        cfg.add_section("   "),
        Err(ConfigParserError::Parse(_))
    ));
    assert_eq!(cfg.sections(), strings(&["alpha", "beta"]));

    assert!(cfg.remove_section("alpha"));
    assert!(!cfg.remove_section("alpha"));
    assert_eq!(cfg.sections(), strings(&["beta"]));

    let mut cfg = parser("[DEFAULT]\nx = 1\n[s]\ny = 2\n");
    assert!(!cfg.remove_section("DEFAULT"));
    assert_eq!(cfg.get("s", "x").unwrap().as_deref(), Some("1"));
    assert_eq!(cfg.get("s", "y").unwrap().as_deref(), Some("2"));
}

#[test]
fn remove_option_behaviour() {
    let mut cfg =
        parser("[DEFAULT]\ntimeout = 30\nretries = 3\n\n[api]\nhost = example.com\nretries = 5\n");
    assert_eq!(cfg.remove_option("api", "timeout"), Ok(false));
    assert_eq!(cfg.get("api", "timeout").unwrap().as_deref(), Some("30"));

    assert_eq!(cfg.remove_option("api", "RETRIES"), Ok(true));
    assert_eq!(cfg.remove_option("api", "retries"), Ok(false));
    assert_eq!(cfg.get("api", "retries").unwrap().as_deref(), Some("3"));

    assert_eq!(
        cfg.remove_option("missing", "x"),
        Err(ConfigParserError::NoSection("missing".to_string()))
    );
    assert_eq!(cfg.remove_option("DEFAULT", "timeout"), Ok(true));
    assert_eq!(cfg.get("api", "timeout").unwrap(), None);
    assert_eq!(cfg.get("DEFAULT", "timeout").unwrap(), None);
}

#[test]
fn default_section_access() {
    let cfg = parser("[DEFAULT]\nshared = yes\n[app]\nname = demo\n");
    assert_eq!(cfg.sections(), strings(&["app"]));
    assert!(!cfg.has_section("DEFAULT"));
    assert_eq!(
        cfg.get("DEFAULT", "shared").unwrap().as_deref(),
        Some("yes")
    );
    assert_eq!(
        cfg.get_raw("DEFAULT", "shared").unwrap().as_deref(),
        Some("yes")
    );
    assert_eq!(cfg.options("DEFAULT").unwrap(), strings(&["shared"]));
    assert_eq!(cfg.has_option("DEFAULT", "shared"), Ok(true));
    assert_eq!(cfg.has_option("DEFAULT", "missing"), Ok(false));
    assert_eq!(cfg.get("DEFAULT", "missing").unwrap(), None);
    assert_eq!(cfg.get("app", "shared").unwrap().as_deref(), Some("yes"));

    let empty = ConfigParser::new();
    assert_eq!(
        empty.options("DEFAULT"),
        Err(ConfigParserError::NoSection("DEFAULT".to_string()))
    );
    assert_eq!(
        empty.get("DEFAULT", "x"),
        Err(ConfigParserError::NoSection("DEFAULT".to_string()))
    );
    assert_eq!(ConfigParser::new(), ConfigParser::default());
}

#[test]
fn write_string_exact() {
    let cfg = parser(
        "[DEFAULT]\ntimeout = 30\ngreeting = hello\n  world\n\n[zeta]\nb = 2\na = 1\n\n[alpha]\nx = 1\n",
    );
    assert_eq!(cfg.sections(), strings(&["zeta", "alpha"]));
    let expected = "[DEFAULT]\n\
                    greeting = hello\n\
                    \x20world\n\
                    timeout = 30\n\
                    \n\
                    [alpha]\n\
                    x = 1\n\
                    \n\
                    [zeta]\n\
                    a = 1\n\
                    b = 2\n";
    assert_eq!(cfg.write_string(), expected);
}

#[test]
fn write_string_empty_and_sorted_sections() {
    assert_eq!(ConfigParser::new().write_string(), "");
    assert_eq!(parser("[DEFAULT]\n").write_string(), "");
    assert_eq!(
        parser("[b]\nx = 1\n\n[a]\n").write_string(),
        "[a]\n\n[b]\nx = 1\n"
    );
    assert_eq!(
        parser("[DEFAULT]\nx = 1\n").write_string(),
        "[DEFAULT]\nx = 1\n"
    );
}

#[test]
fn write_string_round_trip() {
    let cfg = parser(
        "[DEFAULT]\ntimeout = 30\ngreeting = hello\n  world\n\n[zeta]\nb = 2\na = 1\n\n[alpha]\nx = 1\n",
    );
    let text = cfg.write_string();
    let again = parser(&text);

    let before: BTreeSet<String> = cfg.sections().into_iter().collect();
    let after: BTreeSet<String> = again.sections().into_iter().collect();
    assert_eq!(before, after);

    assert_eq!(
        again.options("DEFAULT").unwrap(),
        cfg.options("DEFAULT").unwrap()
    );
    for option in cfg.options("DEFAULT").unwrap() {
        assert_eq!(
            again.get_raw("DEFAULT", &option).unwrap(),
            cfg.get_raw("DEFAULT", &option).unwrap()
        );
        assert_eq!(
            again.get("DEFAULT", &option).unwrap(),
            cfg.get("DEFAULT", &option).unwrap()
        );
    }
    for section in &after {
        assert_eq!(
            again.options(section).unwrap(),
            cfg.options(section).unwrap(),
            "options of {section}"
        );
        for option in cfg.options(section).unwrap() {
            assert_eq!(
                again.get_raw(section, &option).unwrap(),
                cfg.get_raw(section, &option).unwrap(),
                "raw {section}.{option}"
            );
            assert_eq!(
                again.get(section, &option).unwrap(),
                cfg.get(section, &option).unwrap(),
                "resolved {section}.{option}"
            );
        }
    }
    assert_eq!(
        again.get("alpha", "greeting").unwrap().as_deref(),
        Some("hello\nworld")
    );
}

#[test]
fn write_string_round_trip_multiline_and_raw_interpolation() {
    let mut cfg = parser("[s]\nname = demo\n");
    cfg.set("s", "multi", "one\ntwo\nthree").unwrap();
    cfg.set("s", "raw", "%(name)s-%(multi)s").unwrap();
    let text = cfg.write_string();
    assert!(
        text.contains("multi = one\n two\n three\n"),
        "unexpected text:\n{text}"
    );
    let again = parser(&text);
    assert_eq!(
        again.get("s", "multi").unwrap().as_deref(),
        Some("one\ntwo\nthree")
    );
    assert_eq!(
        again.get_raw("s", "raw").unwrap().as_deref(),
        Some("%(name)s-%(multi)s")
    );
    assert_eq!(
        again.get("s", "raw").unwrap().as_deref(),
        Some("demo-one\ntwo\nthree")
    );
}

#[test]
fn read_str_merges_and_parse_is_atomic() {
    let mut cfg = parser("[a]\nx = 1\n");
    cfg.read_str("[b]\ny = 2\n").unwrap();
    assert_eq!(cfg.sections(), strings(&["a", "b"]));
    assert_eq!(cfg.get("b", "y").unwrap().as_deref(), Some("2"));

    assert_eq!(
        cfg.read_str("[a]\nz = 3\n"),
        Err(ConfigParserError::DuplicateSection("a".to_string()))
    );
    assert_eq!(cfg.get("a", "z").unwrap(), None);

    let err = cfg.read_str("[c]\nok = 1\nbroken\n").unwrap_err();
    assert!(matches!(err, ConfigParserError::Parse(_)));
    assert!(!cfg.has_section("c"));
    assert_eq!(cfg.sections(), strings(&["a", "b"]));
    assert_eq!(cfg.get("b", "y").unwrap().as_deref(), Some("2"));

    let mut cfg = parser("[DEFAULT]\na = 1\n[s]\nx = 1\n");
    assert_eq!(
        cfg.read_str("[DEFAULT]\nb = 2\n"),
        Err(ConfigParserError::DuplicateSection("DEFAULT".to_string()))
    );
    assert_eq!(cfg.get("DEFAULT", "b").unwrap(), None);
}

#[test]
fn error_display_and_traits() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<ConfigParserError>();

    let duplicate = ConfigParserError::DuplicateOption {
        section: "s".to_string(),
        option: "x".to_string(),
    };
    assert_eq!(duplicate.clone(), duplicate);
    assert_eq!(duplicate.to_string(), "duplicate option 'x' in section 's'");
    assert_eq!(
        ConfigParserError::DuplicateSection("a".to_string()).to_string(),
        "duplicate section 'a'"
    );
    assert_eq!(
        ConfigParserError::NoSection("a".to_string()).to_string(),
        "no section 'a'"
    );
    assert_eq!(
        ConfigParserError::NoOption {
            section: "s".to_string(),
            option: "o".to_string()
        }
        .to_string(),
        "no option 'o' in section 's'"
    );
    let parse = ConfigParserError::Parse("bad line".to_string());
    assert!(parse.to_string().contains("bad line"));
    let interp = ConfigParserError::Interpolation {
        section: "s".to_string(),
        option: "o".to_string(),
        message: "why".to_string(),
    };
    assert!(interp.to_string().contains("why"));
    let invalid = ConfigParserError::InvalidValue {
        option: "port".to_string(),
        value: "x".to_string(),
        expected: "integer",
    };
    let text = invalid.to_string();
    assert!(text.contains("integer"));
    assert!(text.contains("port"));
    assert!(text.contains("'x'"));
}

#[test]
fn interpolation_errors_propagate_from_typed_getters() {
    let cfg = parser("[s]\nport = %(missing)s\n");
    for error in [
        cfg.get_int("s", "port").unwrap_err(),
        cfg.get_float("s", "port").unwrap_err(),
        cfg.get_bool("s", "port").unwrap_err(),
    ] {
        assert!(matches!(error, ConfigParserError::Interpolation { .. }));
    }
}

#[test]
fn large_round_trip_mixed_content() {
    let input = "[DEFAULT]\n# defaults\nregion = eu-west-1\n\n[service]\nname = api\ntags = one\n  two\n  three\nport = 8080\n\n[worker]\nconcurrency = 4\ndefault_region = %(region)s\n";
    let cfg = parser(input);
    assert_eq!(cfg.sections(), strings(&["service", "worker"]));
    assert_eq!(
        cfg.get("service", "tags").unwrap().as_deref(),
        Some("one\ntwo\nthree")
    );
    assert_eq!(
        cfg.get("worker", "default_region").unwrap().as_deref(),
        Some("eu-west-1")
    );
    let round_tripped = parser(&cfg.write_string());
    assert_eq!(
        round_tripped.get("service", "tags"),
        cfg.get("service", "tags")
    );
    assert_eq!(
        round_tripped.get("worker", "default_region"),
        cfg.get("worker", "default_region")
    );
    assert_eq!(
        round_tripped.get_int("service", "port").unwrap(),
        Some(8080)
    );
    assert_eq!(
        round_tripped.get_int("worker", "concurrency").unwrap(),
        Some(4)
    );
    assert_eq!(
        round_tripped.get("service", "region").unwrap().as_deref(),
        Some("eu-west-1")
    );
}

#[test]
fn set_trims_and_lowercases_option_names() {
    let mut cfg = parser("[app]\nname = demo\n");
    cfg.set("app", "  Display-Name  ", "Demo").unwrap();
    assert_eq!(
        cfg.options("app").unwrap(),
        strings(&["display-name", "name"])
    );
    assert_eq!(
        cfg.get("app", "DISPLAY-NAME").unwrap().as_deref(),
        Some("Demo")
    );
    assert!(matches!(
        cfg.set("app", " \t ", "v"),
        Err(ConfigParserError::Parse(_))
    ));
}

#[test]
fn read_str_adds_default_to_existing_sections() {
    let mut cfg = parser("[app]\nname = demo\n");
    cfg.read_str("[DEFAULT]\ntimeout = 30\n").unwrap();
    assert_eq!(cfg.sections(), strings(&["app"]));
    assert_eq!(cfg.get("app", "timeout").unwrap().as_deref(), Some("30"));
    assert_eq!(
        cfg.get_raw("DEFAULT", "timeout").unwrap().as_deref(),
        Some("30")
    );
    assert_eq!(cfg.options("app").unwrap(), strings(&["name", "timeout"]));
    assert_eq!(
        cfg.read_str("[DEFAULT]\nmore = 1\n"),
        Err(ConfigParserError::DuplicateSection("DEFAULT".to_string()))
    );
    assert_eq!(cfg.get("app", "timeout").unwrap().as_deref(), Some("30"));
}
