use std::cell::RefCell;
use titlecase::{titlecase, Titlecase, DEFAULT_SMALL_WORDS};

#[test]
fn pinned_default_outputs() {
    let cases = [
        (
            "Q&A with steve jobs: 'that's what happens in technology'",
            "Q&A With Steve Jobs: 'That's What Happens in Technology'",
        ),
        ("a title and/or string", "A Title and/or String"),
        (
            "a-b end-to-end two-not-three/three-by-four/five-and",
            "A-B End-to-End Two-Not-Three/Three-by-Four/Five-And",
        ),
        (
            "Starting Sub-Phrase With a Small Word: a Trick, Perhaps?",
            "Starting Sub-Phrase With a Small Word: A Trick, Perhaps?",
        ),
        (
            "Sub-Phrase With a Small Word in Quotes: 'a Trick, Perhaps?'",
            "Sub-Phrase With a Small Word in Quotes: 'A Trick, Perhaps?'",
        ),
        (
            "'by the Way, small word at the start but within quotes.'",
            "'By the Way, Small Word at the Start but Within Quotes.'",
        ),
        (
            "Words with all consonants like cnn are acronyms",
            "Words With All Consonants Like CNN Are Acronyms",
        ),
        ("iTunes should be unmolested", "iTunes Should Be Unmolested"),
        (
            "O'Reilly should be untouched",
            "O'Reilly Should Be Untouched",
        ),
        ("my name is o'reilly", "My Name Is O'Reilly"),
        (
            "l'grange l'grange l'Grange l'Grange",
            "l'Grange l'Grange l'Grange l'Grange",
        ),
        ("mac mc MAC MC machine", "Mac Mc MAC MC Machine"),
        ("this v. that", "This v. That"),
        ("this vs. that", "This vs. That"),
        ("this is just an example.com", "This Is Just an example.com"),
        ("this is http://foo.com", "This Is http://foo.com"),
        ("this is a TEST", "This Is a TEST"),
        ("THIS IS A TEST", "This Is a Test"),
        (
            "Mr mr Mrs Ms Mss Dr dr , Mr. and Mrs. Person",
            "Mr Mr Mrs Ms MSS Dr Dr , Mr. And Mrs. Person",
        ),
        (
            "sending UDP packets over PPPoE works great",
            "Sending UDP Packets Over PPPoE Works Great",
        ),
        ("EL NIÑO A ARRIVÉ HIER", "El Niño a Arrivé Hier"),
        ("nothing to be afraid of?", "Nothing to Be Afraid Of?"),
        (
            "\"Nothing to be Afraid of?\"",
            "\"Nothing to Be Afraid Of?\"",
        ),
        ("", ""),
        ("a", "A"),
        ("of", "Of"),
    ];
    for (input, expected) in cases {
        assert_eq!(titlecase(input), expected, "input: {input:?}");
    }
}

#[test]
fn more_pinned_cases_and_recursion() {
    for (input, expected) in [
        ("o'reilly", "O'Reilly"),
        ("O'reilly", "O'Reilly"),
        ("L'Grange", "l'Grange"),
        ("d'artagnan", "d'Artagnan"),
        ("D'artagnan", "d'Artagnan"),
        ("MCCLOY", "McCloy"),
        (
            "this is foo_bar baz-qux quux.com a.b. A.B.",
            "This Is Foo_bar Baz-Qux quux.com a.b. A.B.",
        ),
        ("test.a thing", "test.a Thing"),
        ("foo: a bar", "Foo: A Bar"),
        ("x- a y", "X- A Y"),
        ("test. a thing", "Test. A Thing"),
        ("an apple and a pear", "An Apple and a Pear"),
        ("U.S. policy", "U.S. Policy"),
        ("🚀 launch", "🚀 Launch"),
    ] {
        assert_eq!(titlecase(input), expected, "input: {input:?}");
    }
}

#[test]
fn small_words_edge_option() {
    assert_eq!(titlecase("a title of the book"), "A Title of the Book");
    let lower_edges = Titlecase::new()
        .small_first_last(false)
        .apply("a title of the book");
    assert_eq!(lower_edges, "a Title of the Book");

    let hyphen = Titlecase::new()
        .small_first_last(false)
        .apply("a-b end-to-end two-not-three/three-by-four/five-and");
    assert_eq!(
        hyphen,
        "a-B End-to-End Two-Not-Three/Three-by-Four/Five-and"
    );
}

#[test]
fn small_words_custom_list() {
    assert_eq!(
        Titlecase::new().small_words(&["foo"]).apply("a foo bar"),
        "A foo Bar"
    );
    assert_eq!(
        Titlecase::new()
            .small_words(&[])
            .apply("a title of the book"),
        "A Title Of The Book"
    );
    assert_eq!(
        Titlecase::new()
            .small_words(&["Custom."])
            .apply("a custom word"),
        "A custom Word"
    );
    assert_eq!(DEFAULT_SMALL_WORDS.len(), 21);
    assert!(DEFAULT_SMALL_WORDS.contains(&"v."));
    assert!(DEFAULT_SMALL_WORDS.contains(&"vs."));
}

#[test]
fn blank_lines_default_and_preserved() {
    let input = "Line number one\n\nand Line three\n";
    assert_eq!(titlecase(input), "Line Number One\nAnd Line Three\n");
    assert_eq!(
        Titlecase::new().preserve_blank_lines(true).apply(input),
        "Line Number One\n\nAnd Line Three\n"
    );

    let complex = "\n\nLeading blank\n\n\nMulti-blank\n\n\n\n\nTrailing Blank\n\n";
    assert_eq!(
        Titlecase::new().preserve_blank_lines(true).apply(complex),
        "\n\nLeading Blank\n\n\nMulti-Blank\n\n\n\n\nTrailing Blank\n\n"
    );
    assert_eq!(
        titlecase(complex),
        "\nLeading Blank\nMulti-Blank\nTrailing Blank\n"
    );

    let crlf = "one\r\n\r\ntwo\r\n";
    assert_eq!(
        Titlecase::new().preserve_blank_lines(true).apply(crlf),
        "One\n\nTwo\n"
    );
    assert_eq!(titlecase(crlf), "One\nTwo\n");
}

#[test]
fn space_normalisation() {
    let normalised = Titlecase::new().normalise_space_characters(true);
    assert_eq!(normalised.apply("text\twith\ttabs"), "Text With Tabs");
    assert_eq!(normalised.apply("a  b"), "A  B");
    assert_eq!(normalised.apply("a\t\tb"), "A  B");
    assert_eq!(
        normalised.apply("Text\u{00a0}With\u{00a0}Nonbreaking\u{00a0}Spaces"),
        "Text With Nonbreaking Spaces"
    );
    assert_eq!(normalised.apply("  a  b  "), "  a  B  ");

    assert_eq!(titlecase("Text\tWith\tTabs"), "Text\tWith\tTabs");
    assert_eq!(
        titlecase("Text\u{00a0}With\u{00a0}Nonbreaking\u{00a0}Spaces"),
        "Text\u{00a0}With\u{00a0}Nonbreaking\u{00a0}Spaces"
    );
    assert_eq!(titlecase("a\t\tb"), "A\t\tB");
}

#[test]
fn callback_overrides_and_immutability() {
    assert_eq!(
        titlecase("a simple tcp and udp wrapper"),
        "A Simple TCP and Udp Wrapper"
    );
    let with_callback = Titlecase::new().apply_with("a simple tcp and udp wrapper", |word, _| {
        if word.eq_ignore_ascii_case("udp") {
            Some("UDP".to_string())
        } else {
            None
        }
    });
    assert_eq!(with_callback, "A Simple TCP and UDP Wrapper");

    let immutable_edges = Titlecase::new().apply_with("hello world", |word, _| match word {
        "hello" => Some("hello".to_string()),
        "world" => Some("world".to_string()),
        _ => None,
    });
    assert_eq!(immutable_edges, "hello world");

    let empty_falls_through =
        Titlecase::new().apply_with("hello world", |_, _| Some(String::new()));
    assert_eq!(empty_falls_through, "Hello World");

    let seen: RefCell<Vec<(String, bool)>> = RefCell::new(Vec::new());
    let logged = Titlecase::new().apply_with("HELLO  WORLD", |word, all_caps| {
        seen.borrow_mut().push((word.to_string(), all_caps));
        None
    });
    assert_eq!(logged, "Hello  World");
    assert_eq!(
        *seen.borrow(),
        vec![
            ("HELLO".to_string(), true),
            (String::new(), true),
            ("WORLD".to_string(), true),
        ]
    );
}

#[test]
fn punctuation_quotes_and_odd_inputs_do_not_panic() {
    assert_eq!(titlecase("   "), "   ");
    assert_eq!(titlecase("---"), "---");
    assert_eq!(titlecase("?!."), "?!.");
    assert_eq!(titlecase("2lmc Spool"), "2lmc Spool");
    assert_eq!(
        titlecase("2lmc Spool: 'gruber on OmniFocus and vapo(u)rware'"),
        "2lmc Spool: 'Gruber on OmniFocus and Vapo(u)rware'"
    );
    assert_eq!(titlecase("this is v. that"), "This Is v. That");
}

#[test]
fn idempotent_for_title_cased_examples() {
    for input in [
        "Q&A with steve jobs: 'that's what happens in technology'",
        "a-b end-to-end two-not-three/three-by-four/five-and",
        "Words with all consonants like cnn are acronyms",
        "iTunes should be unmolested",
        "mac mc MAC MC machine",
        "nothing to be afraid of?",
        "el niño a arrivé hier",
        "Mr mr Mrs Ms Mss Dr dr , Mr. and Mrs. Person",
    ] {
        let once = titlecase(input);
        assert_eq!(titlecase(&once), once, "input: {input:?}");
    }
}

#[test]
fn subphrase_case_and_options_match_python() {
    for (input, expected) in [
        ("x: TOKYO", "X: TOKYO"),
        ("v. AT&T", "V. AT&T"),
        ("x: AT&T", "X: AT&T"),
        ("x: toKYO", "X: ToKYO"),
        ("foo: the bar", "Foo: The Bar"),
        ("\n", "\n"),
        ("a\n", "A\n"),
    ] {
        assert_eq!(titlecase(input), expected, "input: {input:?}");
    }

    let no_edges = Titlecase::new().small_first_last(false);
    assert_eq!(no_edges.apply("foo: a bar"), "Foo: A Bar");
    assert_eq!(no_edges.apply("Starting: a Trick"), "Starting: A Trick");
    assert_eq!(no_edges.apply("a title of the book"), "a Title of the Book");

    let callback_apple = Titlecase::new().apply_with("x: apple", |word, _| {
        if word == "apple" {
            Some("apple".to_string())
        } else {
            None
        }
    });
    assert_eq!(callback_apple, "X: Apple");
    let callback_of = Titlecase::new().apply_with("x: of", |word, _| {
        if word == "of" {
            Some("of".to_string())
        } else {
            None
        }
    });
    assert_eq!(callback_of, "X: Of");
}

#[test]
fn default_matches_new() {
    let builder = Titlecase::default();
    assert_eq!(
        builder.apply("iTunes should be unmolested"),
        titlecase("iTunes should be unmolested")
    );
    assert_eq!(
        Titlecase::new().apply("Q&A with steve jobs"),
        "Q&A With Steve Jobs"
    );
}

#[test]
fn fast_paths_keep_pinned_edge_outputs() {
    for (input, expected) in [
        (
            "o'reilly's A'S a'' l'école O'REILLY",
            "O'Reilly's A'S A'' l'École O'REILLY",
        ),
        (
            "I'm a little teapot: short and stout.",
            "I'm a Little Teapot: Short and Stout.",
        ),
        ("foo---bar a/b//c end-to-end", "Foo---Bar A/b//c End-to-End"),
        ("élan: ÉLÉPHANT à l'école", "Élan: ÉLÉPHANT À l'École"),
        (
            "Mr. and Mrs. Dr. Mss mr mrs ms dr",
            "Mr. And Mrs. Dr. MSS Mr Mrs Ms Dr",
        ),
    ] {
        assert_eq!(titlecase(input), expected, "input: {input:?}");
    }
    let custom = Titlecase::new().small_words(&["the", "the.", "of."]);
    assert_eq!(custom.apply("the of a"), "The of A");
    assert_eq!(
        Titlecase::new()
            .preserve_blank_lines(true)
            .apply("a\r\nb\r\n\r\nc"),
        "A\nB\n\nC"
    );
}

#[test]
fn small_word_list_normalization_and_mixed_case_callback_flags() {
    let normalized = Titlecase::new()
        .small_words(&["", "the", "THE", "the.", "Of"])
        .small_first_last(false);
    assert_eq!(normalized.apply("the of cat"), "the of Cat");

    let seen = RefCell::new(Vec::new());
    let out = Titlecase::new().apply_with("iPhone and TCP", |word, all_caps| {
        seen.borrow_mut().push((word.to_string(), all_caps));
        None
    });
    assert_eq!(out, "iPhone and TCP");
    assert_eq!(
        *seen.borrow(),
        vec![
            ("iPhone".to_string(), false),
            ("and".to_string(), false),
            ("TCP".to_string(), false),
        ]
    );

    let spaced = Titlecase::new()
        .normalise_space_characters(true)
        .apply("co-op\tand\u{00a0}more");
    assert_eq!(spaced, "Co-Op and More");
    assert_eq!(Titlecase::new().apply(""), "");
}
