use accept_language::{AcceptLanguage, Language};

fn lang(tag: &str, quality: f32) -> Language {
    Language {
        tag: tag.to_string(),
        quality,
    }
}

#[test]
fn parses_and_orders_by_quality() {
    let header = AcceptLanguage::parse("en-US,en;q=0.9,fr;q=0.8");
    assert_eq!(
        header.languages(),
        &[lang("en-US", 1.0), lang("en", 0.9), lang("fr", 0.8)]
    );
    assert_eq!(
        header.user_preferred_languages(),
        vec!["en-US".to_string(), "en".to_string(), "fr".to_string()]
    );
}

#[test]
fn default_quality_is_one_and_whitespace_is_trimmed() {
    let header = AcceptLanguage::parse("  de ; q=0.5 , es ");
    assert_eq!(header.languages(), &[lang("es", 1.0), lang("de", 0.5)]);
}

#[test]
fn equal_qualities_keep_header_order() {
    let header = AcceptLanguage::parse("fr;q=0.5, de;q=0.5, en;q=0.5");
    assert_eq!(
        header.user_preferred_languages(),
        vec!["fr".to_string(), "de".to_string(), "en".to_string()]
    );
}

#[test]
fn zero_quality_is_listed_but_never_preferred() {
    let header = AcceptLanguage::parse("fr;q=0,en;q=0.5,de;q=0");
    assert_eq!(
        header.languages(),
        &[lang("en", 0.5), lang("fr", 0.0), lang("de", 0.0)]
    );
    assert_eq!(header.preferred_languages(), vec![lang("en", 0.5)]);
    assert_eq!(header.user_preferred_languages(), vec!["en".to_string()]);
}

#[test]
fn invalid_quality_values_become_zero() {
    let header = AcceptLanguage::parse("a;q=abc,b;q=2,c;q=-0.5,d;q=0.5,e;q=NaN,f;q=0.25,g;q=");
    assert_eq!(
        header.user_preferred_languages(),
        vec!["d".to_string(), "f".to_string()]
    );
    assert_eq!(
        header.languages(),
        &[
            lang("d", 0.5),
            lang("f", 0.25),
            lang("a", 0.0),
            lang("b", 0.0),
            lang("c", 0.0),
            lang("e", 0.0),
            lang("g", 0.0),
        ]
    );
}

#[test]
fn q_key_is_case_insensitive_and_spacing_is_allowed() {
    let header = AcceptLanguage::parse("en; Q = 0.7 ; level=3");
    assert_eq!(header.languages(), &[lang("en", 0.7)]);
}

#[test]
fn only_the_first_q_parameter_is_used() {
    let header = AcceptLanguage::parse("en;q=0.4;q=0.9");
    assert_eq!(header.languages(), &[lang("en", 0.4)]);
}

#[test]
fn entry_without_q_value_uses_default() {
    let header = AcceptLanguage::parse("en;q");
    assert_eq!(header.languages(), &[lang("en", 1.0)]);
}

#[test]
fn invalid_tags_are_skipped() {
    let header =
        AcceptLanguage::parse("en/US,english!, en--US, , -en, en-, OK;q=0.8, pt_BR;q=0.7, ,fr");
    assert_eq!(
        header.languages(),
        &[lang("fr", 1.0), lang("OK", 0.8), lang("pt-BR", 0.7)]
    );
}

#[test]
fn underscores_are_normalized_and_case_is_kept() {
    let header = AcceptLanguage::parse("zh_Hant_TW;q=0.9,EN_gb;q=0.8");
    assert_eq!(
        header.languages(),
        &[lang("zh-Hant-TW", 0.9), lang("EN-gb", 0.8)]
    );
}

#[test]
fn duplicate_tags_are_removed_case_insensitively_keeping_first() {
    let header = AcceptLanguage::parse("fr;q=0.5, FR;q=0.5, en;q=0.4");
    assert_eq!(header.languages().len(), 3);
    assert_eq!(
        header.user_preferred_languages(),
        vec!["fr".to_string(), "en".to_string()]
    );

    let header = AcceptLanguage::parse("en-US, EN-us;q=0.9");
    assert_eq!(header.user_preferred_languages(), vec!["en-US".to_string()]);
}

#[test]
fn wildcard_parses_and_is_preferred() {
    let header = AcceptLanguage::parse("*;q=0.5, en;q=0.8");
    assert_eq!(header.languages(), &[lang("en", 0.8), lang("*", 0.5)]);
    assert_eq!(
        header.user_preferred_languages(),
        vec!["en".to_string(), "*".to_string()]
    );
}

#[test]
fn empty_header_and_default_have_no_preferences() {
    let parsed = AcceptLanguage::parse("   ,  , ");
    assert!(parsed.languages().is_empty());
    assert!(parsed.preferred_languages().is_empty());
    assert!(parsed.user_preferred_languages().is_empty());
    assert_eq!(parsed.compatible_language_from(&["en"]), None);

    let default = AcceptLanguage::default();
    assert!(default.languages().is_empty());
    assert_eq!(default.compatible_language_from(&["en"]), None);
}

#[test]
fn compatible_prefers_exact_match_over_prefix() {
    let header = AcceptLanguage::parse("en-US");
    assert_eq!(
        header.compatible_language_from(&["en", "en-US"]).as_deref(),
        Some("en-US")
    );
}

#[test]
fn compatible_exact_match_is_case_insensitive() {
    let header = AcceptLanguage::parse("EN-us");
    assert_eq!(
        header.compatible_language_from(&["en-US", "en"]).as_deref(),
        Some("en-US")
    );
}

#[test]
fn compatible_falls_back_from_region_to_language() {
    let header = AcceptLanguage::parse("en-US,en;q=0.9,fr;q=0.8");
    assert_eq!(
        header.compatible_language_from(&["fr", "en"]).as_deref(),
        Some("en")
    );
}

#[test]
fn compatible_matches_available_region_from_short_user_tag() {
    let header = AcceptLanguage::parse("en");
    assert_eq!(
        header
            .compatible_language_from(&["en-GB", "en-US"])
            .as_deref(),
        Some("en-GB")
    );
}

#[test]
fn compatible_matches_short_available_from_regional_user_tag() {
    let header = AcceptLanguage::parse("pt-BR");
    assert_eq!(
        header.compatible_language_from(&["pt"]).as_deref(),
        Some("pt")
    );
}

#[test]
fn compatible_chooses_longest_boundary_prefix() {
    let header = AcceptLanguage::parse("zh-Hant-TW");
    assert_eq!(
        header
            .compatible_language_from(&["zh", "zh-Hant"])
            .as_deref(),
        Some("zh-Hant")
    );
}

#[test]
fn compatible_respects_quality_order() {
    let header = AcceptLanguage::parse("fr;q=0.9,en;q=0.8");
    assert_eq!(
        header.compatible_language_from(&["en", "fr"]).as_deref(),
        Some("fr")
    );
}

#[test]
fn compatible_never_matches_zero_quality() {
    let header = AcceptLanguage::parse("fr;q=0,en;q=0.5");
    assert_eq!(
        header.compatible_language_from(&["fr", "en"]).as_deref(),
        Some("en")
    );

    let only_zero = AcceptLanguage::parse("fr;q=0");
    assert_eq!(only_zero.compatible_language_from(&["fr"]), None);
}

#[test]
fn compatible_wildcard_matches_first_available() {
    let header = AcceptLanguage::parse("*");
    assert_eq!(
        header.compatible_language_from(&["de", "en"]).as_deref(),
        Some("de")
    );

    let header = AcceptLanguage::parse("*;q=0.5,fr;q=0.9");
    assert_eq!(
        header.compatible_language_from(&["de", "fr"]).as_deref(),
        Some("fr")
    );
}

#[test]
fn compatible_returns_none_when_nothing_matches() {
    let header = AcceptLanguage::parse("en-US,fr;q=0.8");
    assert_eq!(header.compatible_language_from(&["de", "es"]), None);
    assert_eq!(header.compatible_language_from(&[]), None);
    assert_eq!(header.compatible_language_from(&["", "  "]), None);
    assert_eq!(
        AcceptLanguage::parse("").compatible_language_from(&["en"]),
        None
    );
}

#[test]
fn compatible_requires_a_boundary_and_does_not_match_partial_segments() {
    let header = AcceptLanguage::parse("en");
    assert_eq!(header.compatible_language_from(&["english"]), None);
    assert_eq!(header.compatible_language_from(&["eng"]), None);

    let regional = AcceptLanguage::parse("en-US");
    assert_eq!(regional.compatible_language_from(&["en-GB"]), None);
}

#[test]
fn compatible_normalizes_underscores_on_both_sides() {
    let header = AcceptLanguage::parse("pt_BR");
    assert_eq!(
        header.compatible_language_from(&["pt-br"]).as_deref(),
        Some("pt-br")
    );

    let lower = AcceptLanguage::parse("pt-br");
    assert_eq!(
        lower.compatible_language_from(&["pt_BR"]).as_deref(),
        Some("pt_BR")
    );
}

#[test]
fn compatible_returns_original_available_spelling() {
    let header = AcceptLanguage::parse("en-us");
    assert_eq!(
        header.compatible_language_from(&["EN-US"]).as_deref(),
        Some("EN-US")
    );
}

#[test]
fn compatible_skips_empty_available_entries() {
    let header = AcceptLanguage::parse("fr");
    assert_eq!(
        header.compatible_language_from(&["", "fr-CA"]).as_deref(),
        Some("fr-CA")
    );
}

#[test]
fn wildcard_only_matches_after_higher_quality_tags_fail() {
    let header = AcceptLanguage::parse("fr;q=0.9,en;q=0.8,*;q=0.1");
    assert_eq!(
        header.compatible_language_from(&["de", "en"]).as_deref(),
        Some("en")
    );
    assert_eq!(
        header.compatible_language_from(&["de", "es"]).as_deref(),
        Some("de")
    );
}

#[test]
fn quality_boundaries_are_inclusive_and_out_of_range_is_zero() {
    let header = AcceptLanguage::parse("en;q=1.0,fr;q=1.0001,de;q=0.0,es;q=0.0001");
    assert_eq!(
        header.user_preferred_languages(),
        vec!["en".to_string(), "es".to_string()]
    );
    assert_eq!(header.languages()[0], lang("en", 1.0));
    assert_eq!(header.languages()[1], lang("es", 0.0001));
    assert_eq!(header.languages()[2].quality, 0.0);
    assert_eq!(header.languages()[3].quality, 0.0);
}
