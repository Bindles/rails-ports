use html_entities::{decode, decode_attribute, encode, encode_non_ascii, lookup};

#[test]
fn named_entities_decode_and_unknown_stay() {
    assert_eq!(
        decode("&lt;b&gt;Tom &amp; Jerry&lt;/b&gt;"),
        "<b>Tom & Jerry</b>"
    );
    assert_eq!(decode("Caf&eacute; &copy; 2026"), "Café © 2026");
    assert_eq!(decode("&nope; &amp"), "&nope; &amp");
    assert_eq!(decode("&AMP; &LT; &QUOT;"), "& < \"");
    assert_eq!(decode_attribute("&quot;hi&quot;"), "\"hi\"");
}

#[test]
fn numeric_entities_decode_decimal_hex_and_optional_semicolon() {
    assert_eq!(decode("&#65;&#x42;&#X43;"), "ABC");
    assert_eq!(decode("&amp;&#38;&#x26;"), "&&&");
    assert_eq!(decode("&#128512;"), "😀");
    assert_eq!(decode("&#65"), "A");
    assert_eq!(decode("&#x1f600"), "😀");
    assert_eq!(decode("&#; &#x; &#xZZ;"), "&#; &#x; &#xZZ;");
    assert_eq!(decode("&#12a;"), "\u{000C}a;");
    assert_eq!(
        decode("&#999999999999999999999999999999;"),
        "&#999999999999999999999999999999;"
    );
}

#[test]
fn numeric_entities_handle_invalid_code_points_and_c1_range() {
    assert_eq!(decode("&#0;"), "\u{FFFD}");
    assert_eq!(decode("&#xD800;"), "\u{FFFD}");
    assert_eq!(decode("&#x110000;"), "\u{FFFD}");
    assert_eq!(decode("&#146;"), "’");
    assert_eq!(decode("&#x80;"), "€");
    assert_eq!(decode("&#x99;"), "™");
    assert_eq!(decode("&#x81;"), "\u{0081}");
}

#[test]
fn encoding_escapes_markup_and_preserves_unicode() {
    assert_eq!(encode("<&>\"'"), "&lt;&amp;&gt;&quot;&#39;");
    assert_eq!(encode("Café ☃"), "Café ☃");
    assert_eq!(
        encode_non_ascii("<&>\"' Café ☃ 😀"),
        "&lt;&amp;&gt;&quot;&#39; Caf&#xE9; &#x2603; &#x1F600;"
    );
}

#[test]
fn decode_then_encode_roundtrips_plain_text() {
    let text = "Fish & chips < £5";
    let encoded = encode(text);
    assert_eq!(encoded, "Fish &amp; chips &lt; £5");
    assert_eq!(decode(&encoded), text);
}

#[test]
fn entities_are_not_decoded_twice() {
    assert_eq!(decode("&amp;lt;"), "&lt;");
    assert_eq!(decode("&amp;amp;"), "&amp;");
}

#[test]
fn lookup_is_case_sensitive_and_exact() {
    assert_eq!(lookup("amp"), Some('&'));
    assert_eq!(lookup("eacute"), Some('é'));
    assert_eq!(lookup("euro"), Some('€'));
    assert_eq!(decode("&euro;"), "€");
    assert_eq!(lookup("Eacute"), Some('É'));
    assert_eq!(lookup("eacute;"), None);
    assert_eq!(lookup("Aacute"), Some('Á'));
    assert_eq!(lookup("doesnotexist"), None);
}

#[test]
fn ampersand_edge_cases_do_not_panic_or_loop() {
    assert_eq!(decode("&"), "&");
    assert_eq!(decode("&&&"), "&&&");
    assert_eq!(decode("&#"), "&#");
    assert_eq!(decode("&#x"), "&#x");
    assert_eq!(decode("a & b"), "a & b");
    assert_eq!(decode("😀&amp;😀"), "😀&😀");
}

#[test]
fn numeric_parsing_edges_and_large_unicode_encoding() {
    assert_eq!(decode("&#x00000041;&#x00000042"), "AB");
    assert_eq!(decode("&#xFFFFFFFF;"), "\u{FFFD}");
    assert_eq!(decode("&#x1FFFFFFFF;"), "&#x1FFFFFFFF;");
    assert_eq!(decode("&notit; &lt;script&gt;"), "&notit; <script>");
    assert_eq!(decode("&#x0D;&#10;&#9;"), "\r\n\t");
    assert_eq!(decode("&#x7F;"), "\u{7f}");
    assert_eq!(encode_non_ascii("é😀a&b"), "&#xE9;&#x1F600;a&amp;b");
    let long = "é".repeat(3_000);
    assert_eq!(encode_non_ascii(&long), "&#xE9;".repeat(3_000));
    assert_eq!(
        decode("&amp;&AMP;&lt;&LT;&gt;&GT;&quot;&QUOT;"),
        "&&<<>>\"\""
    );
}
