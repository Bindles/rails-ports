use markupsafe::{escape, Markup};

#[test]
fn escape_each_special_character() {
    assert_eq!(escape("&").as_str(), "&amp;");
    assert_eq!(escape("<").as_str(), "&lt;");
    assert_eq!(escape(">").as_str(), "&gt;");
    assert_eq!(escape("\"").as_str(), "&#34;");
    assert_eq!(escape("'").as_str(), "&#39;");
}

#[test]
fn escape_replaces_all_in_one_pass() {
    let raw = "<b>\"Tom\" & 'Jerry'</b>";
    assert_eq!(
        escape(raw).as_str(),
        "&lt;b&gt;&#34;Tom&#34; &amp; &#39;Jerry&#39;&lt;/b&gt;"
    );
    assert_eq!(Markup::escape(raw), escape(raw));
}

#[test]
fn escape_does_not_double_escape_its_own_output() {
    // One pass: the ampersands of the entities are not escaped again.
    let once = escape("a & b < c").as_str().to_owned();
    assert_eq!(once, "a &amp; b &lt; c");
    assert!(!once.contains("&amp;amp;"));
    assert!(!once.contains("&amp;lt;"));
}

#[test]
fn escaping_already_escaped_text_double_escapes() {
    assert_eq!(escape("&amp;").as_str(), "&amp;amp;");
    assert_eq!(escape("&lt;").as_str(), "&amp;lt;");
}

#[test]
fn plain_text_is_unchanged() {
    assert_eq!(escape("").as_str(), "");
    assert_eq!(escape("Hello, World! 123").as_str(), "Hello, World! 123");
    assert_eq!(escape("caf\u{e9} \u{2603}").as_str(), "caf\u{e9} \u{2603}");
}

#[test]
fn unicode_text_is_preserved_around_escapes() {
    assert_eq!(
        escape("\u{4f60}\u{597d} <\u{4e16}\u{754c}>").as_str(),
        "\u{4f60}\u{597d} &lt;\u{4e16}\u{754c}&gt;"
    );
}

#[test]
fn escape_silent_maps_none_to_empty() {
    assert_eq!(Markup::escape_silent(None), Markup::default());
    assert_eq!(Markup::escape_silent(None).as_str(), "");
    assert!(Markup::escape_silent(None).is_empty());
    assert_eq!(Markup::escape_silent(Some("")).as_str(), "");
    assert_eq!(Markup::escape_silent(Some("a<b")).as_str(), "a&lt;b");
}

#[test]
fn new_keeps_html_verbatim() {
    let raw = Markup::new("<b>bold</b> &amp; <i>italic</i>");
    assert_eq!(raw.as_str(), "<b>bold</b> &amp; <i>italic</i>");
    assert_eq!(raw.to_string(), "<b>bold</b> &amp; <i>italic</i>");
}

#[test]
fn default_is_empty_markup() {
    let empty = Markup::default();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.as_str(), "");
    assert_eq!(empty, Markup::new(""));
}

#[test]
fn push_str_escapes_and_push_markup_keeps_html() {
    let mut out = Markup::new("<p>");
    out.push_str("a < b & c > d");
    out.push_markup(&Markup::new("<br>"));
    out.push_str("'\"");
    out.push_markup(&Markup::new("</p>"));
    assert_eq!(out.as_str(), "<p>a &lt; b &amp; c &gt; d<br>&#39;&#34;</p>");
}

#[test]
fn push_str_on_empty_markup_escapes() {
    let mut out = Markup::default();
    out.push_str("<script>alert('x')</script>");
    assert_eq!(
        out.as_str(),
        "&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;"
    );
    assert!(!out.as_str().contains("<script>"));
}

#[test]
fn push_markup_appends_raw_even_when_it_looks_dangerous() {
    let mut out = Markup::new("a");
    out.push_markup(&Markup::new(" & <b>b</b>"));
    assert_eq!(out.as_str(), "a & <b>b</b>");
}

#[test]
fn join_inserts_separator_verbatim() {
    let items = [
        Markup::escape("a&b"),
        Markup::new("<i>c</i>"),
        Markup::new(""),
    ];
    assert_eq!(
        Markup::join(&items, &Markup::new(", ")).as_str(),
        "a&amp;b, <i>c</i>, "
    );
    assert_eq!(
        Markup::join(&items, &Markup::new("<br>")).as_str(),
        "a&amp;b<br><i>c</i><br>"
    );
}

#[test]
fn join_edge_cases() {
    let empty: [Markup; 0] = [];
    assert_eq!(Markup::join(&empty, &Markup::new(", ")), Markup::new(""));
    let single = [Markup::new("only")];
    assert_eq!(
        Markup::join(&single, &Markup::new(", ")),
        Markup::new("only")
    );
    // A separator is trusted HTML and is not escaped.
    let pair = [Markup::new("x"), Markup::new("y")];
    assert_eq!(Markup::join(&pair, &Markup::new(" & ")).as_str(), "x & y");
}

#[test]
fn len_and_is_empty() {
    let empty = Markup::new("");
    assert_eq!(empty.len(), 0);
    assert!(empty.is_empty());
    let text = Markup::new("abc");
    assert_eq!(text.len(), 3);
    assert!(!text.is_empty());
    // Length is the byte length: "é" is two bytes, and an escaped "<" is four.
    assert_eq!(Markup::new("\u{e9}").len(), 2);
    assert_eq!(escape("<").len(), 4);
}

#[test]
fn display_and_as_str_agree() {
    let value = escape("x < y & z");
    assert_eq!(value.to_string(), value.as_str());
    assert_eq!(format!("{value}"), "x &lt; y &amp; z");
    assert_eq!(value.as_ref(), "x &lt; y &amp; z");
}

#[test]
fn into_string_returns_trusted_html() {
    let value = Markup::new("<b>hi</b>");
    assert_eq!(value.into_string(), "<b>hi</b>");
    let escaped = escape("a").into_string();
    assert_eq!(escaped, "a");
}

#[test]
fn equality_and_ordering_follow_content() {
    assert_eq!(Markup::new("a"), escape("a"));
    assert_ne!(Markup::new("<"), escape("<"));
    assert!(Markup::new("a") < Markup::new("b"));
    let mut set = std::collections::BTreeSet::new();
    set.insert(escape("same"));
    set.insert(Markup::new("same"));
    assert_eq!(set.len(), 1);
}

#[test]
fn escaping_is_idempotent_only_via_markup_wrapping() {
    // Re-escaping the escaped string changes it; keeping it in Markup does not.
    let escaped = escape("1 < 2");
    assert_eq!(escaped.as_str(), "1 &lt; 2");
    assert_eq!(escape(escaped.as_str()).as_str(), "1 &amp;lt; 2");
    let wrapped = Markup::new(escaped.as_str());
    assert_eq!(wrapped.as_str(), "1 &lt; 2");
}

#[test]
fn escape_handles_mixed_specials_in_any_order() {
    assert_eq!(escape("'\"&<>").as_str(), "&#39;&#34;&amp;&lt;&gt;");
    assert_eq!(escape("<<>>").as_str(), "&lt;&lt;&gt;&gt;");
    assert_eq!(escape("&;&<").as_str(), "&amp;;&amp;&lt;");
}

#[test]
fn repeated_escaped_appends_and_large_join_match_expected_output() {
    let mut page = Markup::new("");
    for index in 0..100 {
        page.push_str("<tag id=\"x\">");
        if index % 2 == 0 {
            page.push_markup(&Markup::new("&amp;"));
        }
    }
    let mut expected_only_tags = String::new();
    for index in 0..100 {
        expected_only_tags.push_str("&lt;tag id=&#34;x&#34;&gt;");
        if index % 2 == 0 {
            expected_only_tags.push_str("&amp;");
        }
    }
    assert_eq!(page.as_str(), expected_only_tags);

    let items: Vec<Markup> = (0..64).map(|i| Markup::escape(&format!("<{i}>"))).collect();
    let joined = Markup::join(&items, &Markup::new(" & "));
    assert_eq!(joined.as_str().matches(" & ").count(), 63);
    assert!(!joined.as_str().contains("&amp;"));
    assert!(joined.as_str().starts_with("&lt;0&gt;"));
    assert!(joined.as_str().ends_with("&lt;63&gt;"));
    assert_eq!(joined.len(), joined.as_str().len());
}
