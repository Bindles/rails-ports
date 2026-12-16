use meta_tags::MetaTags;

#[test]
fn empty_title_and_site_name_are_ignored() {
    assert_eq!(MetaTags::new().title("").render(), "");
    assert_eq!(MetaTags::new().site_name("").render(), "");
    assert_eq!(MetaTags::new().title("").site_name("").full_title(), None);
    assert_eq!(
        MetaTags::new()
            .title("")
            .site_name("Bindles")
            .full_title()
            .as_deref(),
        Some("Bindles")
    );
    assert_eq!(
        MetaTags::new().title("").site_name("Bindles").render(),
        "<title>Bindles</title>"
    );
    assert_eq!(
        MetaTags::new()
            .title("Hello")
            .site_name("")
            .full_title()
            .as_deref(),
        Some("Hello")
    );
    assert_eq!(
        MetaTags::new().title("Hello").site_name("").render(),
        "<title>Hello</title>"
    );
    assert_eq!(
        MetaTags::new()
            .title("Hello")
            .site_name("Bindles")
            .full_title()
            .as_deref(),
        Some("Hello | Bindles")
    );
}

#[test]
fn keywords_empty_slice_removes_keyword_tag() {
    let html = MetaTags::new().keywords(&["rust", "axum"]).render();
    assert_eq!(html, "<meta name=\"keywords\" content=\"rust, axum\">");
    assert_eq!(MetaTags::new().keywords(&[]).render(), "");
    let replaced = MetaTags::new()
        .keywords(&["a", "b"])
        .keywords(&["x"])
        .render();
    assert_eq!(replaced, "<meta name=\"keywords\" content=\"x\">");
    let escaped = MetaTags::new().keywords(&["a&b", "<x>"]).render();
    assert_eq!(
        escaped,
        "<meta name=\"keywords\" content=\"a&amp;b, &lt;x&gt;\">"
    );
}

#[test]
fn scalar_builders_replace_previous_values() {
    let html = MetaTags::new()
        .title("one")
        .title("two")
        .site_name("old")
        .site_name("new")
        .description("old desc")
        .description("new desc")
        .canonical("https://old.test")
        .canonical("https://new.test")
        .robots("index")
        .robots("noindex");
    let rendered = html.render();
    assert_eq!(
        rendered,
        "<title>two | new</title>\n<meta name=\"description\" content=\"new desc\">\n<meta name=\"robots\" content=\"noindex\">\n<link rel=\"canonical\" href=\"https://new.test\">"
    );
    assert!(!rendered.contains("old"));
    assert!(!rendered.contains("one"));
}

#[test]
fn every_rendered_position_escapes_html() {
    let html = MetaTags::new()
        .title("T & <'\" >")
        .site_name("S & <'\" >")
        .description("D & <'\" >")
        .keywords(&["K & <'\" >"])
        .robots("R & <'\" >")
        .canonical("https://example.test/?a=1&b='\"<>")
        .open_graph("og:&<", "V & <'\" >")
        .twitter("tw:&<", "W & <'\" >")
        .render();
    let expected_escaped = "&amp; &lt;&#x27;&quot; &gt;";
    assert!(html.contains(&format!(
        "<title>T {} | S {}</title>",
        expected_escaped, expected_escaped
    )));
    assert!(html.contains(&format!("content=\"D {}\"", expected_escaped)));
    assert!(html.contains(&format!("content=\"K {}\"", expected_escaped)));
    assert!(html.contains(&format!("content=\"R {}\"", expected_escaped)));
    assert!(html.contains("href=\"https://example.test/?a=1&amp;b=&#x27;&quot;&lt;&gt;\""));
    assert!(html.contains(&format!(
        "property=\"og:&amp;&lt;\" content=\"V {}\"",
        expected_escaped
    )));
    assert!(html.contains(&format!(
        "name=\"tw:&amp;&lt;\" content=\"W {}\"",
        expected_escaped
    )));
    assert!(!html.contains("T & <"));
    assert!(!html.contains("og:&<"));
}

#[test]
fn open_graph_and_twitter_update_in_place_and_preserve_order() {
    let html = MetaTags::new()
        .open_graph("og:a", "1")
        .open_graph("og:b", "2")
        .open_graph("og:a", "3")
        .twitter("twitter:b", "x")
        .twitter("twitter:a", "y")
        .twitter("twitter:b", "z")
        .render();
    assert_eq!(
        html,
        "<meta property=\"og:a\" content=\"3\">\n<meta property=\"og:b\" content=\"2\">\n<meta name=\"twitter:b\" content=\"z\">\n<meta name=\"twitter:a\" content=\"y\">"
    );
}

#[test]
fn remove_requires_exact_known_keys() {
    let mut tags = MetaTags::new()
        .title("Hello")
        .site_name("Site")
        .description("Desc")
        .keywords(&["a"])
        .robots("index")
        .canonical("https://example.test")
        .open_graph("og:title", "Hello")
        .twitter("twitter:card", "summary");
    assert!(!tags.remove("og:"));
    assert!(!tags.remove("twitter:"));
    assert!(!tags.remove("og:missing"));
    assert!(!tags.remove("twitter:missing"));
    assert!(!tags.remove("OG:title"));
    assert!(!tags.remove("open_graph"));
    assert!(!tags.remove("unknown"));
    assert!(tags.remove("keywords"));
    assert!(!tags.remove("keywords"));
    assert!(!tags.remove("keywords"));
    assert_eq!(
        tags.render(),
        "<title>Hello | Site</title>\n<meta name=\"description\" content=\"Desc\">\n<meta name=\"robots\" content=\"index\">\n<link rel=\"canonical\" href=\"https://example.test\">\n<meta property=\"og:title\" content=\"Hello\">\n<meta name=\"twitter:card\" content=\"summary\">"
    );
}

#[test]
fn single_field_pages_render_only_their_tag() {
    assert_eq!(
        MetaTags::new().site_name("Solo").render(),
        "<title>Solo</title>"
    );
    assert_eq!(
        MetaTags::new().description("D").render(),
        "<meta name=\"description\" content=\"D\">"
    );
    assert_eq!(
        MetaTags::new().keywords(&["k"]).render(),
        "<meta name=\"keywords\" content=\"k\">"
    );
    assert_eq!(
        MetaTags::new().robots("noindex").render(),
        "<meta name=\"robots\" content=\"noindex\">"
    );
    assert_eq!(
        MetaTags::new().canonical("https://example.test").render(),
        "<link rel=\"canonical\" href=\"https://example.test\">"
    );
    assert_eq!(
        MetaTags::new().open_graph("og:type", "website").render(),
        "<meta property=\"og:type\" content=\"website\">"
    );
    assert_eq!(
        MetaTags::new().twitter("twitter:card", "summary").render(),
        "<meta name=\"twitter:card\" content=\"summary\">"
    );
}

#[test]
fn removing_title_or_site_falls_back_to_remaining_part() {
    let mut tags = MetaTags::new().title("Hello").site_name("Bindles");
    assert!(tags.remove("title"));
    assert_eq!(tags.full_title().as_deref(), Some("Bindles"));
    assert!(tags.remove("site_name"));
    assert_eq!(tags.full_title(), None);
    assert_eq!(tags.render(), "");

    let mut tags = MetaTags::new().title("Hello").site_name("Bindles");
    assert!(tags.remove("site_name"));
    assert_eq!(tags.full_title().as_deref(), Some("Hello"));
    assert_eq!(tags.render(), "<title>Hello</title>");
}

#[test]
fn default_new_and_clone_behave_independently() {
    let base = MetaTags::default();
    assert_eq!(base, MetaTags::new());
    assert_eq!(base.render(), "");
    let mut cloned = base.clone();
    assert!(!cloned.remove("title"));
    let updated = cloned.title("Hello");
    assert_eq!(updated.full_title().as_deref(), Some("Hello"));
    assert_eq!(base.full_title(), None);
}

#[test]
fn empty_values_still_set_and_render_optional_tags() {
    let html = MetaTags::new()
        .description("")
        .canonical("")
        .robots("")
        .open_graph("og:title", "")
        .twitter("twitter:card", "")
        .render();
    assert_eq!(
        html,
        "<meta name=\"description\" content=\"\">\n<meta name=\"robots\" content=\"\">\n<link rel=\"canonical\" href=\"\">\n<meta property=\"og:title\" content=\"\">\n<meta name=\"twitter:card\" content=\"\">"
    );
}
