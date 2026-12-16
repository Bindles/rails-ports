use friendly_id::{FriendlyIdError, SlugHistory, Slugger};

fn taken(values: &[&str]) -> Vec<String> {
    values
        .iter()
        .map(std::string::ToString::to_string)
        .collect()
}

// ---------------------------------------------------------------------------
// Slugger::slugify
// ---------------------------------------------------------------------------

#[test]
fn slugify_plain_and_punctuation() {
    let slugger = Slugger::new();
    assert_eq!(slugger.slugify("Hello, World!"), "hello-world");
    assert_eq!(slugger.slugify("Hello   World"), "hello-world");
    assert_eq!(slugger.slugify("  padded  text  "), "padded-text");
    assert_eq!(slugger.slugify("UPPER CASE"), "upper-case");
    assert_eq!(slugger.slugify("foo_bar"), "foo-bar");
    assert_eq!(slugger.slugify("foo/bar"), "foo-bar");
    assert_eq!(slugger.slugify("foo-bar"), "foo-bar");
    assert_eq!(slugger.slugify("foo---bar"), "foo-bar");
    assert_eq!(slugger.slugify("v1.2.3"), "v1-2-3");
}

#[test]
fn slugify_empty_and_punctuation_only() {
    let slugger = Slugger::new();
    assert_eq!(slugger.slugify(""), "");
    assert_eq!(slugger.slugify("   \t\n "), "");
    assert_eq!(slugger.slugify("!!! --- ???"), "");
    // deunicode transliterates emoji and other symbols to ASCII words.
    assert_eq!(slugger.slugify("💥💥"), "boom-boom");
}

#[test]
fn slugify_transliterates_unicode() {
    let slugger = Slugger::new();
    assert_eq!(slugger.slugify("Café Münster"), "cafe-munster");
    assert_eq!(slugger.slugify("Naïve résumé"), "naive-resume");
    assert_eq!(slugger.slugify("Übermäßig"), "ubermassig");
    assert_eq!(slugger.slugify("Crème brûlée"), "creme-brulee");
}

#[test]
fn slugify_custom_separator() {
    assert_eq!(
        Slugger::new().separator("_").slugify("Hello, World!"),
        "hello_world"
    );
    assert_eq!(
        Slugger::new().separator("--").slugify("Hello World Again"),
        "hello--world--again"
    );
    // An empty separator falls back to "-".
    assert_eq!(
        Slugger::new().separator("").slugify("Hello World"),
        "hello-world"
    );
}

#[test]
fn slugify_max_length_word_boundary() {
    let slugger = Slugger::new().max_length(12);
    // "hello-world" is 11 chars and fits; "hello-world-again" is truncated at
    // the separator boundary.
    assert_eq!(slugger.slugify("Hello World!"), "hello-world");
    assert_eq!(slugger.slugify("Hello World Again"), "hello-world");
    assert_eq!(slugger.slugify("hello-world-again"), "hello-world");
}

#[test]
fn slugify_max_length_trims_cut_at_separator() {
    // 12 chars of "hello-world-again" would be "hello-world-", trailing
    // separator is removed.
    let slugger = Slugger::new().max_length(12);
    assert_eq!(slugger.slugify("hello-world-again"), "hello-world");
    // 8 chars: cut would be "one-two-", trailing separator trimmed.
    let slugger = Slugger::new().max_length(8);
    assert_eq!(slugger.slugify("one-two-three"), "one-two");
    // 10 chars: "hello" fits, "world" does not fit in the remaining 4 chars,
    // so the partial word is dropped rather than cut mid-word.
    let slugger = Slugger::new().max_length(10);
    assert_eq!(slugger.slugify("hello-world-again"), "hello");
    assert_eq!(slugger.slugify("ab-cdefghijkl"), "ab");
}

#[test]
fn slugify_max_length_hard_cuts_single_long_word() {
    let slugger = Slugger::new().max_length(8);
    assert_eq!(slugger.slugify("Supercalifragilistic"), "supercal");
    let slugger = Slugger::new().max_length(5);
    assert_eq!(slugger.slugify("hello-world"), "hello");
    assert_eq!(slugger.slugify("Hello, World!"), "hello");
    let slugger = Slugger::new().max_length(4);
    assert_eq!(slugger.slugify("hello-world"), "hell");
    assert_eq!(slugger.slugify("a-b-c"), "a-b");
}

#[test]
fn slugify_max_length_zero_and_oversized_limit() {
    let zero = Slugger::new().max_length(0);
    assert_eq!(zero.slugify("Hello World"), "");
    assert_eq!(zero.slugify(""), "");

    let wide = Slugger::new().max_length(100);
    assert_eq!(wide.slugify("Hello World"), "hello-world");
}

#[test]
fn slugify_max_length_with_custom_separator() {
    let slugger = Slugger::new().separator("_").max_length(12);
    assert_eq!(slugger.slugify("alpha beta gamma"), "alpha_beta");
    assert_eq!(slugger.slugify("Sin_City"), "sin_city");
}

// ---------------------------------------------------------------------------
// Slugger::reserved / is_reserved
// ---------------------------------------------------------------------------

#[test]
fn reserved_words_match_trimmed_and_case_insensitively() {
    let slugger = Slugger::new().reserved(&["new", "Create", "ADMIN"]);
    assert!(slugger.is_reserved("new"));
    assert!(slugger.is_reserved("NEW"));
    assert!(slugger.is_reserved("  CrEaTe  "));
    assert!(slugger.is_reserved("admin"));
    assert!(!slugger.is_reserved("new-post"));
    assert!(!slugger.is_reserved(""));
    assert!(!slugger.is_reserved("news"));
}

#[test]
fn reserved_words_are_normalized_through_parameterize() {
    let slugger = Slugger::new().reserved(&["New Post", "!!!"]);
    assert!(slugger.is_reserved("new-post"));
    assert!(slugger.is_reserved("  NEW-POST  "));
    // is_reserved checks a slug, not raw text.
    assert!(!slugger.is_reserved("New Post"));
    // Punctuation-only reserved words normalize to "" and are ignored.
    assert!(!slugger.is_reserved(""));
}

#[test]
fn reserved_respects_custom_separator() {
    let slugger = Slugger::new().separator("_").reserved(&["New Post"]);
    assert!(slugger.is_reserved("new_post"));
    assert!(!slugger.is_reserved("new-post"));
}

#[test]
fn slugify_does_not_apply_reserved_words() {
    let slugger = Slugger::new().reserved(&["new"]);
    assert_eq!(slugger.slugify("New"), "new");
    assert_eq!(slugger.slugify("Admin"), "admin");
}

// ---------------------------------------------------------------------------
// Slugger::unique
// ---------------------------------------------------------------------------

#[test]
fn unique_returns_base_when_available() {
    let slugger = Slugger::new();
    assert_eq!(slugger.unique("Hello World", &[]), "hello-world");
    assert_eq!(
        slugger.unique("Hello World", &taken(&["other"])),
        "hello-world"
    );
    assert_eq!(slugger.unique("Café Münster", &[]), "cafe-munster");
}

#[test]
fn unique_avoids_reserved_words() {
    let slugger = Slugger::new().reserved(&["new", "create"]);
    assert_eq!(slugger.unique("New", &[]), "new-2");
    assert_eq!(slugger.unique("create", &[]), "create-2");
    assert_eq!(slugger.unique("New Post", &[]), "new-post");
    // A reserved slug that would itself collide also advances the sequence.
    assert_eq!(slugger.unique("New", &taken(&["new-2"])), "new-3");

    let phrased = Slugger::new().reserved(&["New Post"]);
    assert_eq!(phrased.unique("New Post", &[]), "new-post-2");
}

#[test]
fn unique_collisions_append_sequence_from_two() {
    let slugger = Slugger::new();
    assert_eq!(
        slugger.unique("Hello World", &taken(&["hello-world"])),
        "hello-world-2"
    );
    assert_eq!(
        slugger.unique("Hello World", &taken(&["hello-world", "hello-world-2"])),
        "hello-world-3"
    );
    assert_eq!(
        slugger.unique(
            "Hello World",
            &taken(&["hello-world", "hello-world-2", "hello-world-3"])
        ),
        "hello-world-4"
    );
    // Skip taken values: the first free counter wins.
    assert_eq!(
        slugger.unique(
            "Hello World",
            &taken(&["hello-world", "hello-world-2", "hello-world-4"])
        ),
        "hello-world-3"
    );
}

#[test]
fn unique_taken_comparison_trims_and_ignores_case() {
    let slugger = Slugger::new();
    assert_eq!(
        slugger.unique("Hello World", &taken(&["  Hello-World  "])),
        "hello-world-2"
    );
    assert_eq!(
        slugger.unique("Hello World", &taken(&["HELLO-WORLD"])),
        "hello-world-2"
    );
}

#[test]
fn unique_empty_text_falls_back_to_record() {
    let slugger = Slugger::new();
    assert_eq!(slugger.unique("", &[]), "record");
    assert_eq!(slugger.unique("   ", &[]), "record");
    assert_eq!(slugger.unique("!!!", &[]), "record");
    assert_eq!(slugger.unique("", &taken(&["record"])), "record-2");
    assert_eq!(
        slugger.unique("", &taken(&["record", "record-2"])),
        "record-3"
    );
}

#[test]
fn unique_custom_separator_in_collision_suffix() {
    let slugger = Slugger::new().separator("_");
    assert_eq!(slugger.unique("Hello World", &[]), "hello_world");
    assert_eq!(
        slugger.unique("Hello World", &taken(&["hello_world"])),
        "hello_world_2"
    );
    assert_eq!(
        slugger.unique("Hello World", &taken(&["hello_world", "hello_world_2"])),
        "hello_world_3"
    );
}

#[test]
fn unique_with_max_length_shortens_base_for_suffix() {
    // Base is exactly 10 chars, suffix "-2" needs 2, so the base is hard-cut
    // to 8 chars and the result is exactly 10.
    let slugger = Slugger::new().max_length(10);
    assert_eq!(slugger.slugify("abcdefghij klmnop"), "abcdefghij");
    assert_eq!(
        slugger.unique("abcdefghij klmnop", &taken(&["abcdefghij"])),
        "abcdefgh-2"
    );
    assert_eq!("abcdefgh-2".chars().count(), 10);
}

#[test]
fn unique_with_max_length_prefers_word_boundary_when_shortening() {
    // max 12: base "hello-world" (11) fits; with suffix "-2" the base gets 10
    // chars, which cannot hold "world" whole, so it backs off to "hello".
    let slugger = Slugger::new().max_length(12);
    assert_eq!(slugger.slugify("Hello World"), "hello-world");
    assert_eq!(
        slugger.unique("Hello World", &taken(&["hello-world"])),
        "hello-2"
    );
    assert_eq!("hello-2".chars().count(), 7);
}

#[test]
fn unique_with_tight_max_length_keeps_only_the_suffix() {
    // max 5, base "abcde": base gets 3 chars -> "abc" + "-2".
    let five = Slugger::new().max_length(5);
    assert_eq!(five.unique("abcdefghij", &[]), "abcde");
    assert_eq!(five.unique("abcdefghij", &taken(&["abcde"])), "abc-2");
    assert_eq!("abc-2".chars().count(), 5);

    // max 3, base "abc": suffix "-2" fits with a 1-char base.
    let three = Slugger::new().max_length(3);
    assert_eq!(three.unique("abcdefghij", &taken(&["abc"])), "a-2");

    // max 2: no room for a base plus "-2", so the numeric suffix is used.
    let two = Slugger::new().max_length(2);
    assert_eq!(two.unique("abcdefghij", &[]), "ab");
    assert_eq!(two.unique("abcdefghij", &taken(&["ab"])), "2");
    assert_eq!(two.unique("abcdefghij", &taken(&["ab", "2"])), "3");

    // max 1: "2" is the documented example.
    let one = Slugger::new().max_length(1);
    assert_eq!(one.unique("abcdefghij", &[]), "a");
    assert_eq!(one.unique("abcdefghij", &taken(&["a"])), "2");
    assert_eq!(one.unique("abcdefghij", &taken(&["a", "2"])), "3");

    // max 0 always yields "".
    let zero = Slugger::new().max_length(0);
    assert_eq!(zero.unique("abcdefghij", &[]), "");
    assert_eq!(zero.unique("", &[]), "");
}

#[test]
fn unique_with_max_length_never_exceeds_limit() {
    let slugger = Slugger::new().max_length(7);
    let mut taken_slugs: Vec<String> = Vec::new();
    for _ in 0..20 {
        let slug = slugger.unique("Alpha Beta Gamma", &taken_slugs);
        assert!(
            slug.chars().count() <= 7,
            "slug {slug:?} exceeds max_length"
        );
        assert!(!slug.is_empty());
        assert!(!taken_slugs.contains(&slug));
        taken_slugs.push(slug);
    }
    assert_eq!(taken_slugs.len(), 20);
}

#[test]
fn unique_empty_text_with_max_length_truncates_fallback() {
    let slugger = Slugger::new().max_length(3);
    assert_eq!(slugger.slugify("record"), "rec");
    assert_eq!(slugger.unique("", &[]), "rec");
    assert_eq!(slugger.unique("!!!", &[]), "rec");
    assert_eq!(slugger.unique("", &taken(&["rec"])), "r-2");
}

#[test]
fn unique_exhausted_tiny_space_returns_empty_instead_of_looping() {
    let slugger = Slugger::new().max_length(1);
    let all_digits = taken(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a"]);
    assert_eq!(slugger.unique("abc", &all_digits), "");
}

#[test]
fn default_slugger_equals_new() {
    assert_eq!(Slugger::default(), Slugger::new());
    assert_eq!(Slugger::default().slugify("Hello World"), "hello-world");
}

// ---------------------------------------------------------------------------
// SlugHistory
// ---------------------------------------------------------------------------

#[test]
fn history_create_find_and_current() {
    let mut history = SlugHistory::new();
    assert_eq!(history.current(1), None);
    assert_eq!(history.find("hello-world"), None);

    assert_eq!(history.create(1, "Hello World"), "hello-world");
    assert_eq!(history.find("hello-world"), Some(1));
    assert_eq!(history.current(1), Some("hello-world"));
    assert_eq!(history.current(2), None);
    assert_eq!(history.find("missing"), None);
}

#[test]
fn history_create_duplicates_get_sequence_suffixes() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Hello World"), "hello-world");
    assert_eq!(history.create(2, "Hello World"), "hello-world-2");
    assert_eq!(history.create(3, "hello world"), "hello-world-3");
    assert_eq!(history.find("hello-world"), Some(1));
    assert_eq!(history.find("hello-world-2"), Some(2));
    assert_eq!(history.find("hello-world-3"), Some(3));
    assert_eq!(history.current(1), Some("hello-world"));
    assert_eq!(history.current(2), Some("hello-world-2"));
    assert_eq!(history.current(3), Some("hello-world-3"));
}

#[test]
fn history_create_empty_text_uses_record_fallback() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, ""), "record");
    assert_eq!(history.create(2, "!!!"), "record-2");
    assert_eq!(history.find("record"), Some(1));
    assert_eq!(history.find("record-2"), Some(2));
}

#[test]
fn history_change_keeps_old_slug_resolvable() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Hello World"), "hello-world");
    assert_eq!(
        history.change(1, "Goodbye World"),
        Ok("goodbye-world".into())
    );
    assert_eq!(history.current(1), Some("goodbye-world"));
    assert_eq!(history.find("goodbye-world"), Some(1));
    assert_eq!(
        history.find("hello-world"),
        Some(1),
        "old slug still resolves"
    );

    // A new record cannot reuse the historical slug.
    assert_eq!(history.create(2, "Hello World"), "hello-world-2");
    assert_eq!(history.find("hello-world-2"), Some(2));
}

#[test]
fn history_change_same_text_or_same_slug_is_noop() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Hello World"), "hello-world");
    assert_eq!(history.change(1, "Hello World"), Ok("hello-world".into()));
    assert_eq!(history.change(1, "HELLO WORLD!"), Ok("hello-world".into()));
    assert_eq!(history.current(1), Some("hello-world"));

    // A normal change after a no-op still works.
    assert_eq!(history.change(1, "Fresh Start"), Ok("fresh-start".into()));
    assert_eq!(history.find("hello-world"), Some(1));
    assert_eq!(history.find("fresh-start"), Some(1));
}

#[test]
fn history_change_multiple_times_keeps_all_old_slugs() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "First"), "first");
    assert_eq!(history.change(1, "Second"), Ok("second".into()));
    assert_eq!(history.change(1, "Third"), Ok("third".into()));
    assert_eq!(history.current(1), Some("third"));
    assert_eq!(history.find("first"), Some(1));
    assert_eq!(history.find("second"), Some(1));
    assert_eq!(history.find("third"), Some(1));
}

#[test]
fn history_change_conflicting_slug_of_another_record() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Alpha"), "alpha");
    assert_eq!(history.create(2, "Beta"), "beta");
    assert_eq!(history.create(3, "Alpha"), "alpha-2");

    // Changing record 2 to "Alpha" collides with record 1, and "-2" is taken
    // by record 3, so it gets "-3".
    assert_eq!(history.change(2, "Alpha"), Ok("alpha-3".into()));
    assert_eq!(history.current(2), Some("alpha-3"));
    assert_eq!(history.find("alpha"), Some(1));
    assert_eq!(history.find("alpha-2"), Some(3));
    assert_eq!(history.find("alpha-3"), Some(2));
    assert_eq!(
        history.find("beta"),
        Some(2),
        "record 2's old slug survives"
    );
}

#[test]
fn history_change_own_slug_can_still_be_reused() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Post"), "post");
    assert_eq!(history.create(2, "Post"), "post-2");
    // Record 2 changing to a fresh title that happens to need its own slug's
    // base: "post" is taken by record 1, so it gets "post-3".
    assert_eq!(history.change(2, "Post"), Ok("post-2".into()));

    // Record 2 changes away and back: "post-2" is historical and must not be
    // reused by another record, while record 2 itself uses normal uniqueness
    // against other records' slugs.
    assert_eq!(history.change(2, "New Title"), Ok("new-title".into()));
    assert_eq!(history.create(3, "Post"), "post-3");
    assert_eq!(history.find("post-2"), Some(2));
    assert_eq!(history.current(2), Some("new-title"));
}

#[test]
fn history_change_unknown_record_errors() {
    let mut history = SlugHistory::new();
    assert_eq!(
        history.change(99, "Anything"),
        Err(FriendlyIdError::UnknownRecord(99))
    );
    assert_eq!(history.current(99), None);
    assert_eq!(history.find("anything"), None);

    let error = FriendlyIdError::UnknownRecord(99);
    assert_eq!(error.to_string(), "unknown record: 99");
    let _: &dyn std::error::Error = &error;
}

#[test]
fn history_custom_slugger_is_used_and_exposed() {
    let slugger = Slugger::new().separator("_").reserved(&["admin"]);
    let mut history = SlugHistory::with_slugger(slugger);
    assert!(history.slugger().is_reserved("admin"));
    assert_eq!(history.slugger().slugify("Hello World"), "hello_world");
    assert_eq!(history.create(1, "Admin"), "admin_2");
    assert_eq!(history.create(2, "Admin"), "admin_3");
    assert_eq!(history.create(3, "Hello World"), "hello_world");
    assert_eq!(history.create(4, "Hello World"), "hello_world_2");
    assert_eq!(history.find("admin_2"), Some(1));
    assert_eq!(history.find("hello_world_2"), Some(4));
}

#[test]
fn history_default_matches_new() {
    let mut history = SlugHistory::default();
    assert_eq!(history.create(1, "Hello World"), "hello-world");
    assert_eq!(history.find("hello-world"), Some(1));
}

#[test]
fn history_works_with_max_length_slugger() {
    let slugger = Slugger::new().max_length(10);
    let mut history = SlugHistory::with_slugger(slugger);
    assert_eq!(history.create(1, "Hello World Again"), "hello");
    assert_eq!(history.create(2, "Hello World Again"), "hello-2");
    // Changing to text whose slug is still the record's current slug is a
    // no-op, even with a tight limit.
    assert_eq!(history.change(1, "Hello There"), Ok("hello".into()));
    // A genuinely new slug is still generated within the limit.
    assert_eq!(
        history.change(2, "Greetings Universe"),
        Ok("greetings".into())
    );
    assert_eq!(history.find("hello-2"), Some(2));
    assert_eq!(history.find("greetings"), Some(2));
    assert_eq!(history.current(2), Some("greetings"));
}

#[test]
fn history_create_existing_id_replaces_current_and_keeps_history() {
    let mut history = SlugHistory::new();
    assert_eq!(history.create(1, "Hello"), "hello");
    assert_eq!(history.create(1, "World"), "world");
    assert_eq!(history.current(1), Some("world"));
    assert_eq!(history.find("hello"), Some(1));
    assert_eq!(history.find("world"), Some(1));
}

#[test]
fn multibyte_separator_counts_characters_for_limits() {
    let slugger = Slugger::new().separator("·").max_length(6);
    assert_eq!(slugger.slugify("ab cd ef"), "ab·cd");
    assert_eq!("ab·cd".chars().count(), 5);
    assert_eq!(slugger.unique("ab cd ef", &taken(&["ab·cd"])), "ab·2");

    let tight = Slugger::new().separator("·").max_length(4);
    assert_eq!(tight.slugify("ab cd ef"), "ab");
}
