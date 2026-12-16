use slugify::{slugify, Slugify};

#[test]
fn default_pinned_examples() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("  Hello, World!  "), "hello-world");
    assert_eq!(slugify("Café Münster"), "cafe-munster");
    assert_eq!(slugify("  Café   Münster  "), "cafe-munster");
    assert_eq!(slugify("Hello World"), "hello-world");
    assert_eq!(slugify("hello world"), "hello-world");
    assert_eq!(slugify("HELLO WORLD"), "hello-world");
}

#[test]
fn empty_and_punctuation_only() {
    assert_eq!(slugify(""), "");
    assert_eq!(slugify("   \t\n  "), "");
    assert_eq!(slugify("!!!"), "");
    assert_eq!(slugify("---___---"), "");
    assert_eq!(slugify(", . ; :"), "");
    assert_eq!(slugify("-"), "");
    assert_eq!(slugify("hello"), "hello");
    assert_eq!(slugify("!!a!!"), "a");
    assert_eq!(slugify("a---b"), "a-b");
    assert_eq!(slugify("a -_- b"), "a-b");
    assert_eq!(slugify("  --Hello??  World!!  "), "hello-world");
    assert_eq!(slugify("hello\tworld\nfoo"), "hello-world-foo");
}

#[test]
fn unicode_transliteration() {
    assert_eq!(slugify("Café Münster"), "cafe-munster");
    assert_eq!(slugify("Лошадиная фамилия"), "loshadinaia-familiia");
    assert_eq!(slugify("Straße"), "strasse");
    assert_eq!(slugify("naïve résumé"), "naive-resume");
    assert_eq!(slugify("Æther"), "aether");
    assert_eq!(slugify("Crème brûlée"), "creme-brulee");
}

#[test]
fn emoji_follow_deunicode() {
    assert_eq!(slugify("Hello 😀 World"), "hello-grinning-world");
    assert_eq!(slugify("Love ♥ Rust"), "love-hearts-rust");
    assert_eq!(slugify("🚀"), "rocket");
    assert_eq!(slugify("😀"), "grinning");
    // Emoji are never alphanumeric, even when Unicode is allowed.
    assert_eq!(
        Slugify::new().allow_unicode(true).slugify("Hello 😀 World"),
        "hello-world"
    );
    assert_eq!(Slugify::new().allow_unicode(true).slugify("😀"), "");
}

#[test]
fn allow_unicode() {
    let unicode = Slugify::new().allow_unicode(true);
    assert_eq!(unicode.slugify("Café Münster"), "café-münster");
    assert_eq!(unicode.slugify("中文 测试"), "中文-测试");
    assert_eq!(unicode.slugify("Привет Мир"), "привет-мир");
    assert_eq!(unicode.slugify("Straße & Café"), "straße-café");
    assert_eq!(unicode.slugify("CAFÉ"), "café");
    assert_eq!(unicode.slugify("a—b"), "a-b");
    assert_eq!(unicode.slugify("Hello, 世界!"), "hello-世界");
    assert_eq!(unicode.slugify("  "), "");
    assert_eq!(
        Slugify::new()
            .allow_unicode(true)
            .lowercase(false)
            .slugify("Café Münster"),
        "Café-Münster"
    );
}

#[test]
fn lowercase_false() {
    let keep = Slugify::new().lowercase(false);
    assert_eq!(keep.slugify("Hello World"), "Hello-World");
    assert_eq!(keep.slugify("HTML Tidy"), "HTML-Tidy");
    // Transliteration still runs, only lowercasing is skipped.
    assert_eq!(keep.slugify("Café"), "Cafe");
    assert_eq!(
        Slugify::new()
            .allow_unicode(true)
            .lowercase(false)
            .slugify("Straße"),
        "Straße"
    );
}

#[test]
fn separators() {
    assert_eq!(
        Slugify::new().separator("_").slugify("Hello World"),
        "hello_world"
    );
    assert_eq!(
        Slugify::new().separator(".").slugify("Hello World"),
        "hello.world"
    );
    assert_eq!(
        Slugify::new().separator("").slugify("Hello World"),
        "helloworld"
    );
    assert_eq!(
        Slugify::new().separator("--").slugify("Hello World"),
        "hello--world"
    );
    assert_eq!(
        Slugify::new().separator("_").slugify("Hello, World!"),
        "hello_world"
    );
    assert_eq!(
        Slugify::new().separator(" ").slugify("Hello, World!"),
        "hello world"
    );
    assert_eq!(
        Slugify::new()
            .separator("_")
            .allow_unicode(true)
            .slugify("Café Münster"),
        "café_münster"
    );
    assert_eq!(slugify("Hello World"), "hello-world");
    // Empty separators never leave leading or doubled output.
    assert_eq!(Slugify::new().separator("").slugify("  a, b; c  "), "abc");
}

#[test]
fn replacements_are_literal_and_ordered() {
    assert_eq!(
        Slugify::new()
            .replacement("&", "and")
            .slugify("Salt & Pepper"),
        "salt-and-pepper"
    );
    assert_eq!(
        Slugify::new()
            .replacement("@", " at ")
            .slugify("user @ home"),
        "user-at-home"
    );
    // Replacements run in insertion order.
    let chain = Slugify::new()
        .replacement("&", "and")
        .replacement("and", "und");
    assert_eq!(chain.slugify("Salt & Pepper"), "salt-und-pepper");
    let reversed = Slugify::new()
        .replacement("and", "und")
        .replacement("&", "and");
    assert_eq!(reversed.slugify("Salt & Pepper"), "salt-and-pepper");
    assert_eq!(
        Slugify::new()
            .replacement("a", "b")
            .replacement("b", "c")
            .slugify("a"),
        "c"
    );
}

#[test]
fn replacements_run_before_transliteration() {
    assert_eq!(
        Slugify::new().replacement("Café", "coffee").slugify("Café"),
        "coffee"
    );
    assert_eq!(
        Slugify::new()
            .replacement("é", "e")
            .replacement("&", "and")
            .slugify("Café & Tea"),
        "cafe-and-tea"
    );
    assert_eq!(
        Slugify::new().replacement("™", "(TM)").slugify("Acme™"),
        "acme-tm"
    );
    // An empty search string is ignored.
    assert_eq!(
        Slugify::new().replacement("", "x").slugify("Hello"),
        "hello"
    );
    // A replacement may remove a word entirely (replacements are case-sensitive).
    assert_eq!(
        Slugify::new()
            .replacement("world", "")
            .slugify("Hello world"),
        "hello"
    );
    assert_eq!(
        Slugify::new()
            .replacement("world", "")
            .slugify("Hello World"),
        "hello-world"
    );
}

#[test]
fn stopwords_are_whole_tokens() {
    let stops = Slugify::new().stopwords(&["the", "a"]);
    assert_eq!(stops.slugify("The Cat"), "cat");
    assert_eq!(stops.slugify("THE cat"), "cat");
    assert_eq!(stops.slugify("a cat and the dog"), "cat-and-dog");
    assert_eq!(stops.slugify("the"), "");
    assert_eq!(stops.slugify("The   Big\tCat"), "big-cat");
    assert_eq!(stops.slugify("the cat"), "cat");
    // Substrings are not stopwords.
    assert_eq!(
        Slugify::new().stopwords(&["the"]).slugify("theater"),
        "theater"
    );
    // Punctuation attached to a token prevents the whole-token match.
    assert_eq!(
        Slugify::new().stopwords(&["the"]).slugify("the, cat"),
        "the-cat"
    );
    // A later stopwords() call replaces the list.
    assert_eq!(
        Slugify::new()
            .stopwords(&["the"])
            .stopwords(&["a"])
            .slugify("the a cat"),
        "the-cat"
    );
    assert_eq!(Slugify::new().stopwords(&[]).slugify("The Cat"), "the-cat");
}

#[test]
fn stopwords_are_dropped_before_replacements() {
    // "a" is dropped before the replacement could matter.
    let first = Slugify::new().stopwords(&["a"]).replacement("b", "a");
    assert_eq!(first.slugify("a b"), "a");
    // "a" is replaced only after stopword filtering, so it is not dropped.
    let second = Slugify::new().replacement("b", "a").stopwords(&["a"]);
    assert_eq!(second.slugify("a b"), "a");
    // Replacement keys are not filtered as stopwords.
    let third = Slugify::new().stopwords(&["and"]).replacement("&", "and");
    assert_eq!(third.slugify("Salt & Pepper"), "salt-and-pepper");
}

#[test]
fn max_length_zero_or_fitting_is_unchanged() {
    assert_eq!(
        Slugify::new().max_length(0).slugify("Hello World"),
        "hello-world"
    );
    assert_eq!(
        Slugify::new().max_length(50).slugify("Hello World"),
        "hello-world"
    );
    assert_eq!(
        Slugify::new().max_length(11).slugify("hello world"),
        "hello-world"
    );
    assert_eq!(
        Slugify::new().max_length(13).slugify("one two three"),
        "one-two-three"
    );
}

#[test]
fn word_boundary_truncation_pinned_examples() {
    assert_eq!(
        Slugify::new().max_length(9).slugify("one two three"),
        "two-three"
    );
    assert_eq!(
        Slugify::new()
            .max_length(9)
            .save_order(true)
            .slugify("one two three"),
        "one-two"
    );
    assert_eq!(Slugify::new().max_length(4).slugify("Hello World"), "hell");
    assert_eq!(
        Slugify::new()
            .max_length(4)
            .save_order(true)
            .slugify("Hello World"),
        "hell"
    );
}

#[test]
fn word_boundary_default_prefers_longest_words() {
    let default = |max: usize, text: &str| Slugify::new().max_length(max).slugify(text);
    assert_eq!(default(9, "one two three"), "two-three");
    assert_eq!(default(12, "one two three"), "two-three");
    assert_eq!(default(8, "one two three"), "three");
    // "three" alone fits a budget of 7, so shorter words are not added.
    assert_eq!(default(7, "one two three"), "three");
    assert_eq!(default(6, "one two three"), "three");
    assert_eq!(default(5, "one two three"), "three");
    assert_eq!(default(4, "one two three"), "two");
    // Equal-length words: the later word is tried first.
    assert_eq!(default(3, "one two three"), "two");
    assert_eq!(default(2, "one two three"), "on");
    assert_eq!(default(1, "one two three"), "o");
    // Greedy longest-first, skipping words that no longer fit.
    assert_eq!(default(12, "one two three four"), "three-four");
    assert_eq!(default(30, "one two three four"), "one-two-three-four");
}

#[test]
fn word_boundary_save_order_keeps_prefix() {
    let ordered = |max: usize, text: &str| {
        Slugify::new()
            .max_length(max)
            .save_order(true)
            .slugify(text)
    };
    assert_eq!(ordered(13, "one two three"), "one-two-three");
    assert_eq!(ordered(12, "one two three"), "one-two");
    assert_eq!(ordered(10, "one two three"), "one-two");
    assert_eq!(ordered(8, "one two three"), "one-two");
    assert_eq!(ordered(7, "one two three"), "one-two");
    // Stops at the first word that does not fit; "three" (5) would fit alone.
    assert_eq!(ordered(5, "one two three"), "one");
    assert_eq!(ordered(3, "one two three"), "one");
    assert_eq!(ordered(2, "one two three"), "on");
    assert_eq!(ordered(12, "one two three four"), "one-two");
}

#[test]
fn word_boundary_false_hard_cuts() {
    let hard = |max: usize, text: &str| {
        Slugify::new()
            .word_boundary(false)
            .max_length(max)
            .slugify(text)
    };
    assert_eq!(hard(4, "Hello World"), "hell");
    assert_eq!(hard(7, "hello world"), "hello-w");
    assert_eq!(hard(6, "hello world"), "hello");
    assert_eq!(hard(5, "hello world"), "hello");
    assert_eq!(hard(1, "hello world"), "h");
    assert_eq!(hard(100, "hello world"), "hello-world");
    assert_eq!(
        Slugify::new()
            .word_boundary(false)
            .separator("_")
            .max_length(9)
            .slugify("Hello World"),
        "hello_wor"
    );
}

#[test]
fn truncation_with_unusual_separators() {
    // Two-character separator.
    let dashdash = Slugify::new().separator("--").max_length(10);
    assert_eq!(dashdash.clone().slugify("one two three"), "two--three");
    assert_eq!(
        dashdash.clone().save_order(true).slugify("one two three"),
        "one--two"
    );
    let hard = Slugify::new()
        .separator("--")
        .word_boundary(false)
        .max_length(7)
        .slugify("Hello World");
    assert_eq!(hard, "hello");
    // Underscore separator: separator width counts toward the budget.
    assert_eq!(
        Slugify::new()
            .separator("_")
            .max_length(9)
            .slugify("one two three"),
        "two_three"
    );
    // Empty separator: the slug is a single word and falls back to a hard cut.
    assert_eq!(
        Slugify::new()
            .separator("")
            .max_length(4)
            .slugify("Hello World"),
        "hell"
    );
}

#[test]
fn builder_chaining_and_defaults() {
    assert_eq!(Slugify::new(), Slugify::default());
    let built = Slugify::new()
        .separator("_")
        .lowercase(false)
        .allow_unicode(true)
        .max_length(20)
        .word_boundary(true)
        .save_order(true)
        .replacement("&", "and")
        .stopwords(&["the"])
        .slugify("The Café & Bar");
    assert_eq!(built, "Café_and_Bar");
    let chained = Slugify::new()
        .replacement("&", "and")
        .allow_unicode(true)
        .stopwords(&["the", "a"])
        .lowercase(true)
        .separator("-")
        .slugify("The Café & Bar");
    assert_eq!(chained, "café-and-bar");
}

#[test]
fn display_shows_configuration() {
    let text = Slugify::new().to_string();
    assert!(text.starts_with("Slugify {"));
    assert!(text.contains("separator: \"-\""));
    assert!(text.contains("allow_unicode: false"));
    assert!(text.contains("lowercase: true"));
    assert!(text.contains("max_length: 0"));
    assert!(text.contains("word_boundary: true"));
    assert!(text.contains("save_order: false"));
}

#[test]
fn alphanumeric_separator_truncates_on_recorded_words() {
    // "box office hours" becomes "boxxofficexhours". Truncation must treat
    // "box" as one word even though the separator is "x".
    let ordered = Slugify::new()
        .separator("x")
        .max_length(10)
        .save_order(true)
        .slugify("box office hours");
    assert_eq!(ordered, "boxxoffice");

    let longest = Slugify::new()
        .separator("x")
        .max_length(10)
        .slugify("box office hours");
    assert_eq!(longest, "boxxoffice");
}

#[test]
fn output_is_always_ascii_without_allow_unicode() {
    let inputs = [
        "Café Münster",
        "Лошадиная фамилия",
        "中文 测试",
        "Hello 😀 World",
        "Æther & Straße",
        "naïve résumé",
    ];
    for input in inputs {
        let slug = slugify(input);
        assert!(slug.is_ascii(), "slug for {input:?} was {slug:?}");
        assert!(
            slug.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "unexpected characters in {slug:?}"
        );
    }
}
