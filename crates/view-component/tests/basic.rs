use view_component::{escape_html, render_collection, Attributes, Component};

#[test]
fn escapes_html_text_and_attributes() {
    assert_eq!(
        escape_html("<a href=\"x\">Tom & Jerry's</a>"),
        "&lt;a href=&quot;x&quot;&gt;Tom &amp; Jerry&#x27;s&lt;/a&gt;"
    );
    let attrs = Attributes::new()
        .attribute("id", "post-1")
        .attribute("title", "a & b")
        .attribute("id", "post-2");
    assert_eq!(attrs.get("id"), Some("post-2"));
    assert_eq!(attrs.get("missing"), None);
    assert_eq!(attrs.render(), " id=\"post-2\" title=\"a &amp; b\"");
}

#[test]
fn renders_content_slots_and_attributes() {
    let card = Component::new(
        "<article{{attributes}}><h2>{{slot:title}}</h2><p>{{content}}</p></article>",
    )
    .attribute("id", "post-1")
    .slot("title", "Hello & <welcome>")
    .content("Body <b>text</b>");
    assert_eq!(
        card.template(),
        "<article{{attributes}}><h2>{{slot:title}}</h2><p>{{content}}</p></article>"
    );
    assert_eq!(
        card.render(),
        "<article id=\"post-1\"><h2>Hello &amp; &lt;welcome&gt;</h2><p>Body &lt;b&gt;text&lt;/b&gt;</p></article>"
    );
    let empty = Component::new("<p>{{content}}</p>");
    assert_eq!(empty.render(), "<p></p>");
}

#[test]
fn renders_collections_in_order() {
    let items = ["one", "two"];
    let html = render_collection(&items, |item| {
        Component::new("<li>{{content}}</li>").content(*item)
    });
    assert_eq!(html, "<li>one</li><li>two</li>");
}
