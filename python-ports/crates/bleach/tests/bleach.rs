use bleach::{clean, Cleaner};

fn strip_clean(html: &str) -> String {
    Cleaner::new().strip(true).clean(html)
}

#[test]
fn empty_and_plain_text() {
    assert_eq!(clean(""), "");
    assert_eq!(clean("plain text"), "plain text");
    assert_eq!(clean("héllo — 世界"), "héllo — 世界");
    assert_eq!(
        clean("line one\nline two\ttabbed"),
        "line one\nline two\ttabbed"
    );
}

#[test]
fn every_default_tag_is_allowed() {
    let tags = [
        "a",
        "abbr",
        "acronym",
        "b",
        "blockquote",
        "code",
        "em",
        "i",
        "li",
        "ol",
        "strong",
        "ul",
    ];
    for tag in tags {
        let html = format!("<{tag}>x</{tag}>");
        assert_eq!(clean(&html), html, "default tag {tag}");
        let upper = format!(
            "<{}>x</{}>",
            tag.to_ascii_uppercase(),
            tag.to_ascii_uppercase()
        );
        assert_eq!(clean(&upper), html, "uppercase default tag {tag}");
    }
    assert_eq!(
        clean("<ul><li>a</li><li>b</li></ul>"),
        "<ul><li>a</li><li>b</li></ul>"
    );
    assert_eq!(
        clean("<blockquote><b>quoted</b> <em>text</em></blockquote>"),
        "<blockquote><b>quoted</b> <em>text</em></blockquote>"
    );
}

#[test]
fn disallowed_tags_escape_or_strip() {
    assert_eq!(clean("<div>hello</div>"), "&lt;div&gt;hello&lt;/div&gt;");
    assert_eq!(strip_clean("<div>hello</div>"), "hello");
    assert_eq!(
        clean("<div class=\"box\">hi</div>"),
        "&lt;div class=\"box\"&gt;hi&lt;/div&gt;"
    );
    assert_eq!(strip_clean("<div class=\"box\">hi</div>"), "hi");
    assert_eq!(clean("<p>text</p>"), "&lt;p&gt;text&lt;/p&gt;");
    assert_eq!(strip_clean("<span>a</span> <script>x</script> b"), "a  b");
    assert_eq!(
        strip_clean("<div><b>keep</b> <i>this</i></div>"),
        "<b>keep</b> <i>this</i>"
    );
    assert_eq!(clean("</div>"), "&lt;/div&gt;");
    assert_eq!(strip_clean("</div>"), "");
}

#[test]
fn allowed_tags_are_balanced() {
    assert_eq!(clean("<b><i>x</b>"), "<b><i>x</i></b>");
    assert_eq!(clean("<b><i>x</b>y</i>"), "<b><i>x</i></b>y");
    assert_eq!(clean("<b>unclosed"), "<b>unclosed</b>");
    assert_eq!(clean("<b>bold <i>italic"), "<b>bold <i>italic</i></b>");
    assert_eq!(clean("</b>"), "");
    assert_eq!(clean("<b>x</b></i>"), "<b>x</b>");
    assert_eq!(clean("<b><b>nested</b></b>"), "<b><b>nested</b></b>");
    assert_eq!(clean("<i><b>x</i>"), "<i><b>x</b></i>");
    assert_eq!(clean("<a>unclosed"), "<a>unclosed</a>");
    assert_eq!(clean("<b></b>"), "<b></b>");
}

#[test]
fn default_href_protocols() {
    let kept = [
        "<a href=\"https://example.com\">x</a>",
        "<a href=\"http://example.com/path?q=1#frag\">x</a>",
        "<a href=\"mailto:me@example.com\">x</a>",
        "<a href=\"/relative/path\">x</a>",
        "<a href=\"#section\">x</a>",
        "<a href=\"?page=2\">x</a>",
        "<a href=\"page.html\">x</a>",
        "<a href=\"//cdn.example.com/app.js\">x</a>",
        "<a href=\"\">x</a>",
        "<a href=\"https://example.com/?a=1&amp;b=2\">x</a>",
    ];
    for html in kept {
        assert_eq!(clean(html), html, "should keep {html}");
    }
    assert_eq!(
        clean("<a href=\"https://example.com/?a=1&b=2\">x</a>"),
        "<a href=\"https://example.com/?a=1&amp;b=2\">x</a>"
    );
}

#[test]
fn disallowed_href_schemes_drop_the_attribute() {
    let dropped = [
        "<a href=\"javascript:alert(1)\">x</a>",
        "<a href=\"JaVaScRiPt:alert(1)\">x</a>",
        "<a href=\"  javascript:alert(1)\">x</a>",
        "<a href=\"\tjavascript:alert(1)\">x</a>",
        "<a href=\"java\nscript:alert(1)\">x</a>",
        "<a href=\"java&#115;cript:alert(1)\">x</a>",
        "<a href=\"javascript&#58;alert(1)\">x</a>",
        "<a href=\"javascript&#x3a;alert(1)\">x</a>",
        "<a href=\"java&#x09;script:alert(1)\">x</a>",
        "<a href=\"&#106;avascript:alert(1)\">x</a>",
        "<a href=\"&#x6a;avascript:alert(1)\">x</a>",
        "<a href=\"jav&#x0A;ascript:alert(1)\">x</a>",
        "<a href=\"java&Tab;script:alert(1)\">x</a>",
        "<a href=\"java&colon;script:alert(1)\">x</a>",
        "<a href=\"\u{0001}javascript:alert(1)\">x</a>",
        "<a href=\"\u{0000}javascript:alert(1)\">x</a>",
        "<a href=\"data:text/html,<script>alert(1)</script>\">x</a>",
        "<a href=\"DATA:text/plain,hello\">x</a>",
        "<a href=\"vbscript:msgbox(1)\">x</a>",
        "<a href=\"ftp://example.com/file\">x</a>",
        "<a href=\"file:///etc/passwd\">x</a>",
    ];
    for html in dropped {
        assert_eq!(clean(html), "<a>x</a>", "should drop href in {html:?}");
    }
    assert_eq!(
        clean("<a href=\"javascript:alert(1)\" title=\"kept\">x</a>"),
        "<a title=\"kept\">x</a>"
    );
}

#[test]
fn attribute_quoting_and_case() {
    assert_eq!(
        clean("<a href='https://example.com' title='Hi'>x</a>"),
        "<a href=\"https://example.com\" title=\"Hi\">x</a>"
    );
    assert_eq!(
        clean("<a href=https://example.com title=Hello>x</a>"),
        "<a href=\"https://example.com\" title=\"Hello\">x</a>"
    );
    assert_eq!(
        clean("<A HREF=\"https://example.com\" TITLE=\"Hi\" ONCLICK=\"alert(1)\" STYLE=\"color:red\">x</A>"),
        "<a href=\"https://example.com\" title=\"Hi\">x</a>"
    );
    assert_eq!(
        clean("<a href=\"x\" title=\"t\" >z</a>"),
        "<a href=\"x\" title=\"t\">z</a>"
    );
    assert_eq!(
        clean("<a href=\"https://example.com\" title>link</a>"),
        "<a href=\"https://example.com\" title=\"\">link</a>"
    );
    assert_eq!(
        clean("<a href=\"x\" title=\"a>b\">link</a>"),
        "<a href=\"x\" title=\"a&gt;b\">link</a>"
    );
    assert_eq!(
        clean("<a href=\"https://example.com\"/>after"),
        "<a href=\"https://example.com\"></a>after"
    );
    assert_eq!(
        clean("<a href=\"https://example.com\" title=\"ok\" />after"),
        "<a href=\"https://example.com\" title=\"ok\"></a>after"
    );
}

#[test]
fn only_allow_listed_attributes_survive() {
    assert_eq!(
        clean("<a href=\"https://example.com\" target=\"_blank\" rel=\"noopener\" id=\"me\" class=\"c\" data-x=\"1\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    assert_eq!(
        clean("<a onclick=\"alert(1)\" href=\"https://example.com\" style=\"color:red\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    assert_eq!(clean("<b title=\"x\" class=\"y\">y</b>"), "<b>y</b>");
    assert_eq!(
        clean("<a href=\"https://good.example\" href=\"javascript:alert(1)\">x</a>"),
        "<a href=\"https://good.example\">x</a>"
    );
    assert_eq!(
        clean("<a href=\"javascript:alert(1)\" href=\"https://good.example\">x</a>"),
        "<a>x</a>"
    );
}

#[test]
fn attribute_values_are_decoded_and_escaped() {
    assert_eq!(
        clean("<a title=\"Tom &quot;Jerry&quot; &amp; &lt;friends&gt;\">x</a>"),
        "<a title=\"Tom &quot;Jerry&quot; &amp; &lt;friends&gt;\">x</a>"
    );
    assert_eq!(
        clean("<a title=\"Tom & Jerry\">x</a>"),
        "<a title=\"Tom &amp; Jerry\">x</a>"
    );
    assert_eq!(
        clean("<a title='5 < 6 > 2'>x</a>"),
        "<a title=\"5 &lt; 6 &gt; 2\">x</a>"
    );
    assert_eq!(
        clean("<a title=\"single ' quote\">x</a>"),
        "<a title=\"single ' quote\">x</a>"
    );
    assert_eq!(
        clean("<a title=\"café &amp; 世界\">x</a>"),
        "<a title=\"café &amp; 世界\">x</a>"
    );
    assert_eq!(
        clean("<a title=\"&#169; &#xA9; &copy; &bogus; &amp\">x</a>"),
        "<a title=\"© © © &amp;bogus; &amp;\">x</a>"
    );
    assert_eq!(
        clean("<a title=\"<script>alert(1)</script>\">x</a>"),
        "<a title=\"&lt;script&gt;alert(1)&lt;/script&gt;\">x</a>"
    );
}

#[test]
fn comments_are_removed_by_default() {
    assert_eq!(clean("a<!-- comment -->b"), "ab");
    assert_eq!(clean("a<!-- <b>bold</b> -->b"), "ab");
    assert_eq!(clean("<!-- only -->"), "");
    assert_eq!(clean("<b>a<!-- x -->b</b>"), "<b>ab</b>");
    assert_eq!(strip_clean("a<!-- comment -->b"), "ab");
}

#[test]
fn comments_are_escaped_when_configured() {
    let cleaner = Cleaner::new().strip_comments(false);
    assert_eq!(
        cleaner.clean("a<!-- <b>bold</b> -->b"),
        "a&lt;!-- &lt;b&gt;bold&lt;/b&gt; --&gt;b"
    );
    assert_eq!(cleaner.clean("<!-- &amp; -->"), "&lt;!-- &amp; --&gt;");
    assert_eq!(
        cleaner.clone().strip(true).clean("a<!-- c -->b"),
        "a&lt;!-- c --&gt;b"
    );
    assert_eq!(clean("a<!-- oops"), "a&lt;!-- oops");
    assert_eq!(clean("a<!-->b"), "a&lt;!--&gt;b");
    assert_eq!(clean("a<!--->b"), "a&lt;!---&gt;b");
}

#[test]
fn declarations_doctypes_and_processing_instructions() {
    assert_eq!(clean("<!DOCTYPE html>"), "&lt;!DOCTYPE html&gt;");
    assert_eq!(strip_clean("<!DOCTYPE html>"), "");
    assert_eq!(strip_clean("<!DOCTYPE html><b>x</b>"), "<b>x</b>");
    assert_eq!(clean("<?php echo 1; ?>"), "&lt;?php echo 1; ?&gt;");
    assert_eq!(strip_clean("<?php echo 1; ?>"), "");
    assert_eq!(
        clean("<![CDATA[<b>x</b>]]>"),
        "&lt;![CDATA[&lt;b&gt;x&lt;/b&gt;]]&gt;"
    );
    assert_eq!(strip_clean("<![CDATA[<b>x</b>]]>ok"), "ok");
}

#[test]
fn raw_content_elements_when_disallowed() {
    assert_eq!(
        clean("<script>alert(1)</script>"),
        "&lt;script&gt;alert(1)&lt;/script&gt;"
    );
    assert_eq!(
        clean("before<script>alert(1)</script>after"),
        "before&lt;script&gt;alert(1)&lt;/script&gt;after"
    );
    assert_eq!(
        clean("<style>body{}</style>"),
        "&lt;style&gt;body{}&lt;/style&gt;"
    );
    assert_eq!(
        clean("<iframe src=\"https://x\">fallback</iframe>"),
        "&lt;iframe src=\"https://x\"&gt;fallback&lt;/iframe&gt;"
    );
    assert_eq!(
        clean("<object data=\"x\"><param name=\"a\"></object>"),
        "&lt;object data=\"x\"&gt;&lt;param name=\"a\"&gt;&lt;/object&gt;"
    );
    assert_eq!(strip_clean("<script>alert(1)</script>after"), "after");
    assert_eq!(
        strip_clean("before<script>alert(1)</script>after"),
        "beforeafter"
    );
    assert_eq!(
        strip_clean("<SCRIPT TYPE=\"text/javascript\">alert(1)</sCrIpT>ok"),
        "ok"
    );
    assert_eq!(strip_clean("<style>body { color: red; }</style>ok"), "ok");
    assert_eq!(
        strip_clean("<iframe src=\"https://x\">fallback</iframe>ok"),
        "ok"
    );
    assert_eq!(
        strip_clean("<object data=\"x\"><param name=\"a\"></object>ok"),
        "ok"
    );
    assert_eq!(strip_clean("<embed src=\"x\">ok"), "ok");
    assert_eq!(strip_clean("<embed src=\"x\">fallback</embed>ok"), "ok");
    assert_eq!(clean("<embed src=\"x\">ok"), "&lt;embed src=\"x\"&gt;ok");
    assert_eq!(
        clean("<script>if (a < b) { alert(\"x\"); }</script>"),
        "&lt;script&gt;if (a &lt; b) { alert(\"x\"); }&lt;/script&gt;"
    );
    assert_eq!(
        clean("<script><img src=x onerror=alert(1)></script>"),
        "&lt;script&gt;&lt;img src=x onerror=alert(1)&gt;&lt;/script&gt;"
    );
    assert_eq!(clean("a<script>alert(1)"), "a&lt;script&gt;alert(1)");
    assert_eq!(strip_clean("a<script>alert(1)"), "a");
    assert_eq!(
        clean("a<script>alert(1)</script>b</b>"),
        "a&lt;script&gt;alert(1)&lt;/script&gt;b"
    );
}

#[test]
fn raw_content_elements_can_be_explicitly_allowed() {
    let script = Cleaner::new().add_tags(&["script"]);
    assert_eq!(
        script.clean("<script>alert(1)</script>"),
        "<script>alert(1)</script>"
    );
    assert_eq!(
        script
            .clone()
            .strip(true)
            .clean("<script>x</script><div>y</div>"),
        "<script>x</script>y"
    );
    assert_eq!(
        script
            .clone()
            .add_attributes("script", &["src"])
            .clean("<script src=\"/app.js\" onload=\"x\">go()</script>"),
        "<script src=\"/app.js\">go()</script>"
    );
    assert_eq!(
        script.clean("<script src=\"javascript:alert(1)\">x</script>"),
        "<script>x</script>"
    );
    let style = Cleaner::new().strip(true).add_tags(&["style"]);
    assert_eq!(style.clean("<style>b{}</style>"), "<style>b{}</style>");
}

#[test]
fn output_never_contains_active_markup_by_default() {
    let payloads = [
        "<script>alert(1)</script>",
        "<SCRIPT SRC=//x></SCRIPT>",
        "<scr<script>ipt>alert(1)</script>",
        "<img src=x onerror=alert(1)>",
        "<svg/onload=alert(1)>",
        "<a href=\"javascript:alert(1)\">x</a>",
        "<a href=\"jav&#x09;ascript:alert(1)\">x</a>",
        "<a href=\"&#106;avascript:alert(1)\">x</a>",
        "<iframe src=\"javascript:alert(1)\"></iframe>",
        "<div onclick=\"alert(1)\">x</div>",
        "<!--<script>alert(1)</script>-->",
        "<<script>alert(1)</script>",
        "< script>alert(1)</script>",
        "<style>body{background:url(javascript:alert(1))}</style>",
        "<object data=\"javascript:alert(1)\"></object>",
    ];
    for payload in payloads {
        for cleaner in [
            Cleaner::new(),
            Cleaner::new().strip(true),
            Cleaner::new().strip_comments(false),
        ] {
            let out = cleaner.clean(payload);
            let lower = out.to_ascii_lowercase();
            for needle in [
                "<script", "</script", "<iframe", "<object", "<embed", "<style",
            ] {
                assert!(
                    !lower.contains(needle),
                    "payload {payload:?} produced active markup: {out:?}"
                );
            }
        }
    }
    for html in [
        "<a href=\"javascript:alert(1)\">x</a>",
        "<a href=\"JaVaScRiPt:alert(1)\">x</a>",
        "<a href=\"&#106;avascript:alert(1)\">x</a>",
        "<a href=\"java&#x09;script:alert(1)\">x</a>",
        "<a href=\"data:text/html,<script>alert(1)</script>\">x</a>",
    ] {
        assert_eq!(clean(html), "<a>x</a>", "href not dropped in {html}");
    }
}

#[test]
fn text_entities_are_preserved_or_escaped() {
    assert_eq!(clean("Tom & Jerry"), "Tom &amp; Jerry");
    assert_eq!(clean("AT&T"), "AT&amp;T");
    assert_eq!(
        clean("&amp; &lt; &gt; &quot; &#39; &#x27; &nbsp; &copy; &hellip; &mdash;"),
        "&amp; &lt; &gt; &quot; &#39; &#x27; &nbsp; &copy; &hellip; &mdash;"
    );
    assert_eq!(clean("&bogus; &unknown"), "&amp;bogus; &amp;unknown");
    assert_eq!(clean("&amp"), "&amp;amp");
    assert_eq!(clean("&#169; &#xA9;"), "&#169; &#xA9;");
    assert_eq!(clean("a < b && c > d"), "a &lt; b &amp;&amp; c &gt; d");
}

#[test]
fn bare_characters_and_malformed_markup() {
    assert_eq!(clean("1 < 2"), "1 &lt; 2");
    assert_eq!(clean("5 > 3"), "5 &gt; 3");
    assert_eq!(clean("<3 hearts"), "&lt;3 hearts");
    assert_eq!(clean("a < b > c"), "a &lt; b &gt; c");
    assert_eq!(clean("before <b"), "before &lt;b");
    assert_eq!(clean("<a href=\"unterminated"), "&lt;a href=\"unterminated");
    assert_eq!(clean("<b attr=\"x>y</b>"), "&lt;b attr=\"x&gt;y");
    assert_eq!(clean("<!-- unterminated"), "&lt;!-- unterminated");
    assert_eq!(clean("<"), "&lt;");
    assert_eq!(clean("<>"), "&lt;&gt;");
    assert_eq!(clean("</>"), "&lt;/&gt;");
    assert_eq!(clean("<!>"), "&lt;!&gt;");
    assert_eq!(clean("a<\nb"), "a&lt;\nb");
}

#[test]
fn tags_replace_and_add() {
    let only_b = Cleaner::new().tags(&["b"]);
    assert_eq!(
        only_b.clean("<b>x</b><i>y</i>"),
        "<b>x</b>&lt;i&gt;y&lt;/i&gt;"
    );
    let b_and_i = Cleaner::new().tags(&["b"]).add_tags(&["i"]);
    assert_eq!(b_and_i.clean("<b>x</b><i>y</i>"), "<b>x</b><i>y</i>");
    let upper = Cleaner::new().tags(&["DIV"]).add_tags(&["B"]);
    assert_eq!(upper.clean("<div>x</div><b>y</b>"), "<div>x</div><b>y</b>");
    let stripped = Cleaner::new().strip(true).add_tags(&["p"]);
    assert_eq!(stripped.clean("<p>a</p><div>b</div>"), "<p>a</p>b");
    assert_eq!(
        Cleaner::new()
            .strip(true)
            .strip(false)
            .clean("<div>x</div>"),
        "&lt;div&gt;x&lt;/div&gt;"
    );
    assert_eq!(
        Cleaner::new()
            .strip(false)
            .strip(true)
            .clean("<div>x</div>"),
        "x"
    );
}

#[test]
fn custom_attributes() {
    let cleaner = Cleaner::new().attributes("a", &["href", "rel", "title"]);
    assert_eq!(
        cleaner.clean("<a href=\"/x\" rel=\"nofollow\" title=\"t\" target=\"_blank\">x</a>"),
        "<a href=\"/x\" rel=\"nofollow\" title=\"t\">x</a>"
    );
    let added = Cleaner::new()
        .add_attributes("a", &["rel"])
        .add_attributes("a", &["rel", "hreflang"]);
    assert_eq!(
        added.clean("<a href=\"/x\" title=\"t\" rel=\"r\" hreflang=\"en\">x</a>"),
        "<a href=\"/x\" title=\"t\" rel=\"r\" hreflang=\"en\">x</a>"
    );
    let none = Cleaner::new().attributes("a", &[]);
    assert_eq!(none.clean("<a href=\"/x\" title=\"t\">x</a>"), "<a>x</a>");
    let case = Cleaner::new().attributes("A", &["HREF"]);
    assert_eq!(
        case.clean("<a href=\"/x\" title=\"t\">x</a>"),
        "<a href=\"/x\">x</a>"
    );
    let explicit_event = Cleaner::new().attributes("a", &["href", "onclick"]);
    assert_eq!(
        explicit_event.clean("<a href=\"https://example.com\" onclick=\"alert(1)\">x</a>"),
        "<a href=\"https://example.com\" onclick=\"alert(1)\">x</a>"
    );
    let explicit_style = Cleaner::new()
        .add_tags(&["span"])
        .attributes("span", &["style"]);
    assert_eq!(
        explicit_style.clean("<span style=\"color:red\" class=\"x\">y</span>"),
        "<span style=\"color:red\">y</span>"
    );
}

#[test]
fn custom_protocols() {
    let https_only = Cleaner::new().protocols(&["https"]);
    assert_eq!(
        https_only.clean("<a href=\"https://example.com\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    assert_eq!(
        https_only.clean("<a href=\"http://example.com\">x</a>"),
        "<a>x</a>"
    );
    assert_eq!(
        https_only.clean("<a href=\"mailto:a@b.example\">x</a>"),
        "<a>x</a>"
    );
    let with_ftp = Cleaner::new().protocols(&["https", "ftp"]);
    assert_eq!(
        with_ftp.clean("<a href=\"ftp://example.com/file\">x</a>"),
        "<a href=\"ftp://example.com/file\">x</a>"
    );
    assert_eq!(
        with_ftp.clean("<a href=\"https://example.com\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    let upper = Cleaner::new().protocols(&["HTTPS"]);
    assert_eq!(
        upper.clean("<a href=\"https://example.com\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    let data = Cleaner::new().protocols(&["https", "data"]);
    assert_eq!(
        data.clean("<a href=\"data:text/plain,hi\">x</a>"),
        "<a href=\"data:text/plain,hi\">x</a>"
    );
    let last_wins = Cleaner::new().protocols(&["https"]).protocols(&["mailto"]);
    assert_eq!(
        last_wins.clean("<a href=\"https://example.com\">x</a>"),
        "<a>x</a>"
    );
    assert_eq!(
        last_wins.clean("<a href=\"mailto:a@b.example\">x</a>"),
        "<a href=\"mailto:a@b.example\">x</a>"
    );
}

#[test]
fn void_tags_and_self_closing() {
    let void = Cleaner::new()
        .add_tags(&["br", "hr", "img", "input"])
        .attributes("img", &["src", "alt"]);
    assert_eq!(void.clean("<br>"), "<br>");
    assert_eq!(void.clean("<br/>"), "<br>");
    assert_eq!(void.clean("<br />"), "<br>");
    assert_eq!(void.clean("<hr>"), "<hr>");
    assert_eq!(void.clean("<br>a</br>b"), "<br>ab");
    assert_eq!(
        void.clean("<img src=\"https://example.com/a.png\" alt=\"pic\" onerror=\"alert(1)\">"),
        "<img src=\"https://example.com/a.png\" alt=\"pic\">"
    );
    assert_eq!(
        void.clean("<img src=\"javascript:alert(1)\" alt=\"x\">"),
        "<img alt=\"x\">"
    );
    assert_eq!(
        void.clean("<img src=\"/a.png\" alt=\"x\"/>"),
        "<img src=\"/a.png\" alt=\"x\">"
    );
    assert_eq!(void.clean("<input type=\"text\" name=\"q\">"), "<input>");
    let block = Cleaner::new().add_tags(&["div"]);
    assert_eq!(block.clean("<div/>x"), "<div></div>x");
    assert_eq!(block.clean("<div/>"), "<div></div>");
    assert_eq!(void.clean("<br>unclosed <hr>"), "<br>unclosed <hr>");
}

#[test]
fn defaults_display_and_traits() {
    fn assert_traits<T: Send + Sync + Clone + std::fmt::Debug + PartialEq>() {}
    assert_traits::<Cleaner>();
    assert_eq!(Cleaner::default(), Cleaner::new());
    assert_eq!(
        Cleaner::new().to_string(),
        "Cleaner { tags: 12, attributes: 1, protocols: 3, strip: false, strip_comments: true }"
    );
    let custom = Cleaner::new()
        .strip(true)
        .tags(&["b", "b"])
        .protocols(&["https", "HTTPS"]);
    assert_eq!(
        custom.to_string(),
        "Cleaner { tags: 1, attributes: 1, protocols: 1, strip: true, strip_comments: true }"
    );
}

#[test]
fn allow_lists_and_protocol_decoding_fast_paths() {
    let cleaner = Cleaner::new()
        .tags(&["a", "b", "i", "b"])
        .add_tags(&["i", "u"])
        .attributes("a", &["href", "title"])
        .add_attributes("a", &["href", "rel"])
        .protocols(&["HTTPS", "https", "mailto"]);
    assert_eq!(
        cleaner.to_string(),
        "Cleaner { tags: 4, attributes: 1, protocols: 2, strip: false, strip_comments: true }"
    );
    assert_eq!(
        cleaner.clean("<b>x</b><i>y</i><u>z</u>"),
        "<b>x</b><i>y</i><u>z</u>"
    );
    assert_eq!(
        cleaner.clean("<a href=\"h&#116;tps://example.com\">x</a>"),
        "<a href=\"https://example.com\">x</a>"
    );
    assert_eq!(
        cleaner.clean("<a href=\"java&#x09;script:alert(1)\">x</a>"),
        "<a>x</a>"
    );
    let duplicate = Cleaner::new().attributes("a", &["href"]);
    assert_eq!(
        duplicate.clean("<a href=\"javascript:1\" href=\"https://ok\">x</a>"),
        "<a>x</a>"
    );
    let attr = Cleaner::new().attributes("a", &["title"]);
    assert_eq!(
        attr.clean("<a title=\"plain &amp; <tag> &quot;x&quot; &unknown;\">x</a>"),
        "<a title=\"plain &amp; &lt;tag&gt; &quot;x&quot; &amp;unknown;\">x</a>"
    );
    let upper = Cleaner::new().attributes("A", &["HREF", "TITLE"]);
    assert_eq!(
        upper.clean("<a HREF=\"https://example.com\" title=\"x\">x</a>"),
        "<a href=\"https://example.com\" title=\"x\">x</a>"
    );
}

#[test]
fn long_numeric_entities_are_decoded_and_preserved() {
    // Text preserves numeric references of any digit length.
    assert_eq!(clean("&#000000065;"), "&#000000065;");
    assert_eq!(clean("&#x000000041;"), "&#x000000041;");

    // Attribute values decode the whole reference, including leading zeros.
    assert_eq!(
        clean(r#"<a title="&#000000065; &#x000000041; &#0000000000000000000000065;">x</a>"#),
        "<a title=\"A A A\">x</a>"
    );

    // Long references cannot hide a disallowed URL scheme.
    assert_eq!(
        clean(r#"<a href="java&#0000000099;cript:alert(1)">x</a>"#),
        "<a>x</a>"
    );
    assert_eq!(
        clean(r#"<a href="&#x00000006a;avascript:alert(1)">x</a>"#),
        "<a>x</a>"
    );

    // Out-of-range code points saturate to the replacement character.
    assert_eq!(
        clean(r#"<a title="&#99999999999999999999; &#xFFFFFFFFFFFF;">x</a>"#),
        "<a title=\"\u{fffd} \u{fffd}\">x</a>"
    );
}
