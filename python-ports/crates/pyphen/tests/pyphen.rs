use pyphen::{language_fallback, Hyphenator, PyphenError};

fn assert_invalid_dictionary(result: Result<Hyphenator, PyphenError>, line: Option<&str>) {
    match result {
        Err(PyphenError::InvalidDictionary(message)) => {
            if let Some(expected) = line {
                assert!(
                    message.contains(expected),
                    "expected {message:?} to contain {expected:?}"
                );
            }
        }
        other => panic!("expected InvalidDictionary, got {other:?}"),
    }
}

#[test]
fn curated_list_matches_contract_pins() {
    let hy = Hyphenator::english_us();
    let expected: &[(&str, &[usize])] = &[
        ("absolutely", &[2, 4, 8]),
        ("algorithm", &[2, 4]),
        ("applications", &[2, 5, 7]),
        ("beautiful", &[4, 6]),
        ("between", &[2]),
        ("browser", &[5]),
        ("business", &[4]),
        ("computation", &[3, 5, 7]),
        ("computer", &[3, 6]),
        ("conversation", &[3, 6, 8]),
        ("development", &[2, 5, 7]),
        ("dictionary", &[3, 6]),
        ("different", &[3, 6]),
        ("documentation", &[3, 4, 7, 9]),
        ("example", &[2, 4]),
        ("format", &[3]),
        ("formatting", &[3, 6]),
        ("function", &[4]),
        ("generation", &[3, 5, 6]),
        ("hyphenation", &[2, 6]),
        ("implementation", &[2, 5, 8, 10]),
        ("important", &[2, 5]),
        ("information", &[2, 5, 7]),
        ("international", &[2, 5, 7, 11]),
        ("keyboard", &[3]),
        ("language", &[3]),
        ("localization", &[2, 5, 8]),
        ("module", &[3]),
        ("number", &[3]),
        ("package", &[4]),
        ("programming", &[3, 7]),
        ("representation", &[3, 5, 8, 10]),
        ("software", &[4]),
        ("table", &[2]),
        ("telephone", &[4]),
        ("testing", &[4]),
        ("title", &[2]),
        ("together", &[2, 6]),
        ("tomorrow", &[2, 5]),
        ("transformation", &[5, 8, 10]),
        ("understand", &[2, 5]),
        ("unicode", &[3]),
        ("version", &[3]),
        ("weather", &[5]),
        ("wonderful", &[3, 6]),
        ("yesterday", &[3, 6]),
    ];
    for &(word, positions) in expected {
        assert_eq!(hy.positions(word), positions, "word {word}");
        assert_eq!(hy.positions(&word.to_uppercase()), positions, "word {word}");
    }
    assert_eq!(hy.positions("project"), Vec::<usize>::new());
    assert_eq!(hy.positions("python"), Vec::<usize>::new());
    assert_eq!(hy.positions("rust"), Vec::<usize>::new());
    assert_eq!(hy.positions("string"), Vec::<usize>::new());

    assert_eq!(
        hy.positions("internationalization"),
        vec![2, 5, 7, 11, 13, 16]
    );
    assert_eq!(hy.positions("configuration"), vec![3, 6, 7, 9]);
    assert_eq!(hy.positions("database"), vec![4]);
    assert_eq!(hy.positions("understanding"), vec![2, 5, 10]);
    assert_eq!(hy.positions("simple"), vec![3]);
}

#[test]
fn pinned_builtin_examples() {
    let hy = Hyphenator::english_us();
    assert_eq!(hy.left_min(), 2);
    assert_eq!(hy.right_min(), 2);
    assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
    assert_eq!(hy.inserted("hyphenation", "-"), "hy-phen-ation");
    assert_eq!(
        hy.iterate("hyphenation"),
        vec![
            ("hyphen".to_string(), "ation".to_string()),
            ("hy".to_string(), "phenation".to_string()),
        ]
    );
    assert_eq!(
        hy.wrap("hyphenation", 8, "-"),
        Some(("hyphen-".to_string(), "ation".to_string()))
    );
    assert_eq!(
        hy.wrap("hyphenation", 7, "-"),
        Some(("hyphen-".to_string(), "ation".to_string()))
    );
    assert_eq!(
        hy.wrap("hyphenation", 6, "-"),
        Some(("hy-".to_string(), "phenation".to_string()))
    );
    assert_eq!(hy.wrap("hyphenation", 1, "-"), None);
    assert_eq!(hy.positions("HyPhenation"), vec![2, 6]);
    assert_eq!(hy.inserted("HyPhenation", "-"), "Hy-Phen-ation");
    assert_eq!(hy.positions("computer"), vec![3, 6]);
    assert_eq!(hy.positions("module"), vec![3]);
    assert_eq!(hy.inserted("hyphenation", "--"), "hy--phen--ation");
    assert_eq!(
        hy.wrap("hyphenation", 8, "--"),
        Some(("hyphen--".to_string(), "ation".to_string()))
    );
    assert_eq!(
        hy.wrap("hyphenation", 7, "--"),
        Some(("hy--".to_string(), "phenation".to_string()))
    );
}

#[test]
fn minima_builders_and_boundaries() {
    let hy = Hyphenator::english_us();
    assert_eq!(hy.clone().left(3).positions("hyphenation"), vec![6]);
    assert_eq!(hy.clone().right(6).positions("hyphenation"), vec![2]);
    assert_eq!(
        hy.clone().left(99).positions("hyphenation"),
        Vec::<usize>::new()
    );
    assert_eq!(hy.clone().left(99).positions("x"), Vec::<usize>::new());
    assert_eq!(hy.positions(""), Vec::<usize>::new());
    assert_eq!(hy.positions("x"), Vec::<usize>::new());
    assert_eq!(hy.positions("project"), Vec::<usize>::new());
    assert_eq!(hy.inserted("project", "-"), "project");
    assert_eq!(hy.iterate("project"), Vec::<(String, String)>::new());
    assert_eq!(hy.wrap("project", 100, "-"), None);
    let custom = Hyphenator::english_us().left(3).right(6);
    assert_eq!(custom.left_min(), 3);
    assert_eq!(custom.right_min(), 6);
    assert_eq!(custom.positions("hyphenation"), Vec::<usize>::new());
    assert_eq!(
        Hyphenator::english_us()
            .left(2)
            .right(2)
            .positions("hyphenation"),
        vec![2, 6]
    );
}

#[test]
fn custom_dictionary_engine() {
    let dic = "UTF-8\n% comment line\nLEFTHYPHENMIN 2\nRIGHTHYPHENMIN 2\nhy3ph\nen3a\n";
    let hy = Hyphenator::from_dic(dic).expect("valid custom dictionary");
    assert_eq!(hy.left_min(), 2);
    assert_eq!(hy.right_min(), 2);
    assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
    assert_eq!(hy.inserted("hyphenation", "-"), "hy-phen-ation");
    assert_eq!(
        hy.iterate("hyphenation"),
        vec![
            ("hyphen".to_string(), "ation".to_string()),
            ("hy".to_string(), "phenation".to_string()),
        ]
    );
    assert_eq!(
        hy.wrap("hyphenation", 8, "-"),
        Some(("hyphen-".to_string(), "ation".to_string()))
    );
    assert_eq!(
        hy.wrap("hyphenation", 6, "-"),
        Some(("hy-".to_string(), "phenation".to_string()))
    );
    assert_eq!(hy.positions("computer"), Vec::<usize>::new());
    assert_eq!(hy.positions("HyPhenation"), vec![2, 6]);
    assert_eq!(hy.clone().left(3).positions("hyphenation"), vec![6]);
    assert_eq!(hy.clone().right(6).positions("hyphenation"), vec![2]);
}

#[test]
fn zero_offsets_and_duplicate_override() {
    let dictionary = "UTF-8\n0hy3ph\nen3a\n";
    let hy = Hyphenator::from_dic(dictionary).expect("zero padded patterns parse");
    assert_eq!(hy.positions("hyphenation"), vec![2, 6]);

    let override_dic = "UTF-8\nhy3ph\nen3a\nhy2ph\n";
    let override_hy = Hyphenator::from_dic(override_dic).expect("duplicate pattern overrides");
    assert_eq!(override_hy.positions("hyphenation"), vec![6]);

    let comments_only = "UTF-8\n% comment\n# another\nLEFTHYPHENMIN 2\nRIGHTHYPHENMIN 2\n";
    assert_invalid_dictionary(Hyphenator::from_dic(comments_only), None);
}

#[test]
fn hex_escapes_and_unicode_character_indices() {
    let dic = "UTF-8\n^^e93x\n";
    let hy = Hyphenator::from_dic(dic).expect("hex escape pattern");
    assert_eq!(hy.positions("aéxample"), vec![2]);
    assert_eq!(hy.positions("AÉxample"), vec![2]);
    assert_eq!(hy.inserted("aéxample", "-"), "aé-xample");
    assert_eq!(
        hy.iterate("aéxample"),
        vec![("aé".to_string(), "xample".to_string())]
    );
    assert_eq!(
        hy.wrap("aéxample", 3, "-"),
        Some(("aé-".to_string(), "xample".to_string()))
    );
    assert_eq!(hy.wrap("aéxample", 2, "-"), None);
    assert_eq!(hy.positions("axample"), Vec::<usize>::new());

    let upper_hex = "UTF-8\n^^E93x\n";
    let upper_hy = Hyphenator::from_dic(upper_hex).expect("uppercase hex digits escape");
    assert_eq!(upper_hy.positions("aéxample"), vec![2]);
}

#[test]
fn malformed_dictionaries_return_errors() {
    assert_invalid_dictionary(Hyphenator::from_dic(""), None);
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\n"), None);
    assert_invalid_dictionary(Hyphenator::from_dic("hy3ph\n"), None);
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\nhy0ph\n"), None);
    assert_invalid_dictionary(
        Hyphenator::from_dic("UTF-8\n% comment\n^^e\n"),
        Some("line 3"),
    );
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\n^^zzx\n"), Some("line 2"));
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\nhyph/a=b\n"), Some("line 2"));
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\nfoo=bar\n"), Some("line 2"));
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\n12a\n"), Some("line 2"));
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\n3\n"), Some("line 2"));
    assert_invalid_dictionary(Hyphenator::from_dic("UTF-8\nhy ph\n"), Some("line 2"));
}

#[test]
fn language_helpers_and_errors() {
    for tag in ["en", "en_US", "en-GB", " EN_us ", "en_us"] {
        assert_eq!(language_fallback(tag), Some("en_US"), "tag {tag}");
        let hy = Hyphenator::for_language(tag).expect("English tag accepted");
        assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
    }
    for tag in ["enigma", "en_", "en-", "english", "e"] {
        assert_eq!(language_fallback(tag), None, "tag {tag}");
        assert!(
            matches!(
                Hyphenator::for_language(tag),
                Err(PyphenError::UnsupportedLanguage(_))
            ),
            "tag {tag}"
        );
    }
    assert_eq!(language_fallback("fr"), None);
    assert_eq!(language_fallback(""), None);
    assert_eq!(language_fallback("de_DE"), None);
    assert_eq!(
        Hyphenator::for_language("fr").expect_err("French not bundled"),
        PyphenError::UnsupportedLanguage("fr".to_string())
    );
    assert_eq!(
        Hyphenator::for_language(" xx ").expect_err("unknown tag preserves input"),
        PyphenError::UnsupportedLanguage(" xx ".to_string())
    );
}

#[test]
fn unicode_lowercasing_uses_string_context() {
    let hy = Hyphenator::from_dic("UTF-8\nο1ς\n").expect("valid Greek dictionary");
    let hy = hy.left(1).right(1);
    assert_eq!(hy.positions("ΟΣ"), vec![1]);
    assert_eq!(hy.positions("ος"), vec![1]);
}

#[test]
fn overlapping_patterns_and_minima_fast_paths() {
    let hy = Hyphenator::from_dic("UTF-8\na1b\nb1c\n").expect("valid overlapping dictionary");
    let wide = hy.clone().left(1).right(1);
    assert_eq!(hy.positions("abc"), Vec::<usize>::new());
    assert_eq!(hy.positions("ab"), Vec::<usize>::new());
    assert_eq!(wide.positions("ab"), vec![1]);
    assert_eq!(wide.positions("abc"), vec![1, 2]);
    assert_eq!(wide.positions("ABC"), vec![1, 2]);
    assert_eq!(wide.inserted("abc", "-"), "a-b-c");
    assert_eq!(
        wide.iterate("abc"),
        vec![
            ("ab".to_string(), "c".to_string()),
            ("a".to_string(), "bc".to_string()),
        ]
    );
    assert_eq!(
        wide.wrap("abc", 3, "-"),
        Some(("ab-".to_string(), "c".to_string()))
    );
    assert_eq!(
        wide.wrap("abc", 2, "-"),
        Some(("a-".to_string(), "bc".to_string()))
    );
    assert_eq!(wide.wrap("abc", 1, "-"), None);
}

#[test]
fn zero_minima_and_crlf_dictionary_parsing() {
    let hy = Hyphenator::english_us().left(0).right(0);
    assert_eq!(hy.left_min(), 0);
    assert_eq!(hy.right_min(), 0);
    // Positions remain strictly between characters even with zero minima.
    assert_eq!(hy.positions("hyphenation"), vec![2, 6]);
    assert_eq!(hy.positions("x"), Vec::<usize>::new());

    let crlf = "UTF-8\r\n% comment\r\nLEFTHYPHENMIN 5\r\nRIGHTHYPHENMIN 6\r\nhy3ph\r\nen3a\r\n";
    let custom = Hyphenator::from_dic(crlf).expect("CRLF dictionary parses");
    // Header minima lines are ignored; defaults stay at 2/2 until set.
    assert_eq!(custom.left_min(), 2);
    assert_eq!(custom.right_min(), 2);
    assert_eq!(custom.positions("hyphenation"), vec![2, 6]);
    assert_eq!(
        custom.clone().left(0).right(0).positions("hyphenation"),
        vec![2, 6]
    );
}
