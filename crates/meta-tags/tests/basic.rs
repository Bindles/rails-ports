use meta_tags::MetaTags;

#[test]
fn renders_every_tag_group() {
    let html = MetaTags::new()
        .title("Hello")
        .site_name("Bindles")
        .description("A port")
        .keywords(&["rust", "axum"])
        .robots("index,follow")
        .canonical("https://example.test/posts/1")
        .open_graph("og:title", "Hello")
        .open_graph("og:type", "article")
        .twitter("twitter:card", "summary")
        .render();
    assert_eq!(
        html,
        "<title>Hello | Bindles</title>\n<meta name=\"description\" content=\"A port\">\n<meta name=\"keywords\" content=\"rust, axum\">\n<meta name=\"robots\" content=\"index,follow\">\n<link rel=\"canonical\" href=\"https://example.test/posts/1\">\n<meta property=\"og:title\" content=\"Hello\">\n<meta property=\"og:type\" content=\"article\">\n<meta name=\"twitter:card\" content=\"summary\">"
    );
}

#[test]
fn full_title_handles_missing_parts() {
    assert_eq!(MetaTags::new().full_title(), None);
    assert_eq!(
        MetaTags::new().title("Hello").full_title().as_deref(),
        Some("Hello")
    );
    assert_eq!(
        MetaTags::new()
            .title("Hello")
            .site_name("Bindles")
            .full_title()
            .as_deref(),
        Some("Hello | Bindles")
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
        MetaTags::new().site_name("Bindles").full_title().as_deref(),
        Some("Bindles")
    );
    assert_eq!(MetaTags::new().render(), "");
}

#[test]
fn escapes_values_and_overwrites_open_graph() {
    let html = MetaTags::new()
        .title("Tom & Jerry's <Show>")
        .description("Say \"hi\"")
        .open_graph("og:title", "old")
        .open_graph("og:image", "https://img.test/a.png?x=1&y=2")
        .open_graph("og:title", "new")
        .render();
    assert!(html.starts_with("<title>Tom &amp; Jerry&#x27;s &lt;Show&gt;</title>"));
    assert!(html.contains("content=\"Say &quot;hi&quot;\""));
    assert!(html.contains("og:title\" content=\"new\""));
    assert!(!html.contains("old"));
    assert!(html.contains("content=\"https://img.test/a.png?x=1&amp;y=2\""));
    let title_pos = html.find("og:title").unwrap();
    let image_pos = html.find("og:image").unwrap();
    assert!(title_pos < image_pos);
}

#[test]
fn removes_fields_by_key() {
    let mut tags = MetaTags::new()
        .title("Hello")
        .site_name("Site")
        .description("Desc")
        .keywords(&["a", "b"])
        .robots("noindex")
        .canonical("https://example.test")
        .open_graph("og:type", "article")
        .twitter("twitter:card", "summary");
    assert!(tags.remove("description"));
    assert!(!tags.remove("description"));
    assert!(tags.remove("keywords"));
    assert!(tags.remove("og:type"));
    assert!(!tags.remove("og:type"));
    assert!(tags.remove("twitter:card"));
    assert!(tags.remove("robots"));
    assert!(tags.remove("canonical"));
    assert!(tags.remove("title"));
    assert!(tags.remove("site_name"));
    assert!(!tags.remove("unknown"));
    assert_eq!(tags.render(), "");
}
