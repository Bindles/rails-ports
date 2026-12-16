use view_component::{escape_html, render_collection, Attributes, Component};

#[test]
fn placeholders_in_content_are_not_expanded_again() {
    let card = Component::new("<p>{{content}}</p>")
        .slot("title", "T")
        .content("{{slot:title}} & {{content}}");
    assert_eq!(card.render(), "<p>{{slot:title}} &amp; {{content}}</p>");
}

#[test]
fn placeholders_in_slots_are_not_expanded_by_other_slots() {
    let card = Component::new("[{{slot:a}}][{{slot:b}}]")
        .attribute("data-note", "{{slot:a}}")
        .slot("a", "{{slot:b}} & {{attributes}}")
        .slot("b", "B");
    assert_eq!(card.render(), "[{{slot:b}} &amp; {{attributes}}][B]");
}

#[test]
fn placeholders_in_attribute_values_are_not_expanded() {
    let card = Component::new("<div{{attributes}}>{{content}}</div>")
        .attribute("title", "{{content}} & {{attributes}}")
        .content("X");
    assert_eq!(
        card.render(),
        "<div title=\"{{content}} &amp; {{attributes}}\">X</div>"
    );
}

#[test]
fn repeated_placeholders_render_every_occurrence() {
    let card = Component::new("{{slot:x}}-{{slot:x}}-{{content}}-{{content}}")
        .slot("x", "1")
        .content("2");
    assert_eq!(card.render(), "1-1-2-2");
    let attrs = Component::new("<b{{attributes}}{{attributes}}>")
        .attribute("id", "a")
        .attribute("class", "b");
    assert_eq!(
        attrs.render(),
        "<b id=\"a\" class=\"b\" id=\"a\" class=\"b\">"
    );
}

#[test]
fn unknown_and_malformed_placeholders_stay_unchanged() {
    let template = "{{unknown}}|{{slot:missing}}|{{unclosed|{{}}|{{slot:}}|{{content}}";
    let card = Component::new(template).slot("", "empty").content("body");
    assert_eq!(
        card.render(),
        "{{unknown}}|{{slot:missing}}|{{unclosed|{{}}|empty|body"
    );
    let edge = Component::new("tail{{");
    assert_eq!(edge.render(), "tail{{");
}

#[test]
fn attributes_keep_order_and_replace_in_place() {
    let attrs = Attributes::new()
        .attribute("id", "first")
        .attribute("class", "card")
        .attribute("id", "second");
    assert_eq!(attrs.render(), " id=\"second\" class=\"card\"");
    assert_eq!(attrs.get("id"), Some("second"));
    assert_eq!(attrs.get("class"), Some("card"));
    assert_eq!(attrs.get("missing"), None);
    assert_eq!(Attributes::default().render(), "");
}

#[test]
fn escape_html_covers_special_characters_and_keeps_unicode() {
    assert_eq!(escape_html("&<>\"'é\t\n"), "&amp;&lt;&gt;&quot;&#x27;é\t\n");
    assert_eq!(escape_html(""), "");
    let rendered = Component::new("<p>{{content}}</p>").content("café & <tea>");
    assert_eq!(rendered.render(), "<p>café &amp; &lt;tea&gt;</p>");
}

#[test]
fn attribute_get_returns_raw_value_while_render_escapes_it() {
    let raw = "a < b & \"c\" 'd'";
    let attrs = Attributes::new().attribute("title", raw);
    assert_eq!(attrs.get("title"), Some(raw));
    assert_eq!(
        attrs.render(),
        " title=\"a &lt; b &amp; &quot;c&quot; &#x27;d&#x27;\""
    );
}

#[test]
fn template_is_unchanged_and_render_is_repeatable() {
    let template = "<article{{attributes}}>{{slot:title}}{{content}}</article>";
    let card = Component::new(template)
        .attribute("id", "post-1")
        .slot("title", "Hello")
        .content("Body");
    assert_eq!(card.template(), template);
    let first = card.render();
    let second = card.render();
    assert_eq!(first, second);
    assert_eq!(first, "<article id=\"post-1\">HelloBody</article>");
    assert_eq!(card.clone(), card);
}

#[test]
fn collection_handles_empty_and_preserves_order() {
    let empty: [i32; 0] = [];
    assert_eq!(render_collection(&empty, |_| Component::new("x")), "");
    let items = ["one", "two", "three"];
    let html = render_collection(&items, |item| {
        Component::new("<li id=\"{{slot:id}}\">{{content}}</li>")
            .slot("id", *item)
            .content(format!("item {item}"))
    });
    assert_eq!(
        html,
        "<li id=\"one\">item one</li><li id=\"two\">item two</li><li id=\"three\">item three</li>"
    );
}

#[test]
fn multiple_slots_default_content_and_slot_overwrite() {
    let card = Component::new("{{slot:a}}|{{slot:b}}|{{content}}|{{slot:a}}")
        .slot("a", "old")
        .slot("a", "new");
    assert_eq!(card.render(), "new|{{slot:b}}||new");
    let with_b = card.clone().slot("b", "<b>").content("main & <more>");
    assert_eq!(with_b.render(), "new|&lt;b&gt;|main &amp; &lt;more&gt;|new");
}

#[test]
fn braces_in_ordinary_text_and_empty_template_are_preserved() {
    assert_eq!(Component::new("").render(), "");
    assert_eq!(
        Component::new("{ single } {{{{ }}}}").render(),
        "{ single } {{{{ }}}}"
    );
    let card = Component::new("prefix {{content}} suffix {{slot:x")
        .slot("x", "unused")
        .content("<ok>");
    assert_eq!(card.render(), "prefix &lt;ok&gt; suffix {{slot:x");
}
