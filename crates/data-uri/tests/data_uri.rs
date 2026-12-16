use data_uri::{DataUri, DataUriError};

fn param(key: &str, value: &str) -> (String, String) {
    (key.to_string(), value.to_string())
}

#[test]
fn parses_plain_percent_encoded_text() {
    let uri = DataUri::parse("data:,Hello%2C%20World!").unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert_eq!(uri.charset(), None);
    assert!(uri.parameters().is_empty());
    assert!(!uri.is_base64());
    assert_eq!(uri.data(), b"Hello, World!");
    assert_eq!(uri.text().as_deref(), Some("Hello, World!"));
    assert_eq!(uri.len(), 13);
    assert!(!uri.is_empty());
}

#[test]
fn parses_charset_and_utf8_percent_bytes() {
    let input = "data:text/plain;charset=utf-8,Hello%20W%C3%B6rld";
    let uri = DataUri::parse(input).unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert_eq!(uri.charset(), Some("utf-8"));
    assert_eq!(uri.text().as_deref(), Some("Hello Wörld"));
    assert_eq!(uri.data(), "Hello Wörld".as_bytes());
    assert_eq!(uri.to_uri(), input);
}

#[test]
fn quoted_charset_roundtrips() {
    let uri = DataUri::parse("data:text/plain;charset=\"utf-8;x\",hi").unwrap();
    assert_eq!(uri.charset(), Some("utf-8;x"));
    assert_eq!(uri.text().as_deref(), Some("hi"));
    let canonical = uri.to_uri();
    assert_eq!(canonical, "data:text/plain;charset=\"utf-8;x\",hi");
    assert_eq!(DataUri::parse(&canonical).unwrap(), uri);
}

#[test]
fn media_type_and_charset_are_lowercased() {
    let uri = DataUri::parse("data:TEXT/PLAIN;Charset=UTF-8,hi").unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert_eq!(uri.charset(), Some("utf-8"));
    assert_eq!(uri.text().as_deref(), Some("hi"));
}

#[test]
fn parameters_keep_order_and_roundtrip() {
    let uri = DataUri::parse("data:text/html;charset=utf-8;page=1;lang=en,<b>hi</b>").unwrap();
    assert_eq!(uri.media_type(), "text/html");
    assert_eq!(uri.charset(), Some("utf-8"));
    assert_eq!(uri.parameters(), &[param("page", "1"), param("lang", "en")]);
    assert_eq!(uri.data(), b"<b>hi</b>");

    let canonical = uri.to_uri();
    assert_eq!(
        canonical,
        "data:text/html;charset=utf-8;page=1;lang=en,%3Cb%3Ehi%3C%2Fb%3E"
    );
    assert_eq!(DataUri::parse(&canonical).unwrap(), uri);
}

#[test]
fn parses_base64_png_header() {
    let input = "data:image/png;base64,iVBORw0KGgo=";
    let uri = DataUri::parse(input).unwrap();
    assert_eq!(uri.media_type(), "image/png");
    assert!(uri.is_base64());
    assert_eq!(
        uri.data(),
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
    );
    assert_eq!(uri.len(), 8);
    assert_eq!(uri.to_uri(), input);
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn base64_ignores_whitespace_and_accepts_missing_padding() {
    let spaced = DataUri::parse("data:text/plain;base64,SGVs\nbG8=\r\n").unwrap();
    assert_eq!(spaced.text().as_deref(), Some("Hello"));

    let unpadded = DataUri::parse("data:text/plain;base64,SGVsbG8").unwrap();
    assert_eq!(unpadded.text().as_deref(), Some("Hello"));
    assert_eq!(unpadded.to_uri(), "data:text/plain;base64,SGVsbG8=");
}

#[test]
fn base64_decode_rejects_garbage() {
    assert_eq!(
        DataUri::parse("data:text/plain;base64,!!!!"),
        Err(DataUriError::InvalidBase64)
    );
    assert_eq!(
        DataUri::parse("data:text/plain;base64,SG=VsbG8"),
        Err(DataUriError::InvalidBase64)
    );
}

#[test]
fn default_media_type_is_text_plain() {
    let uri = DataUri::parse("data:;base64,SGVsbG8=").unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert_eq!(uri.charset(), None);
    assert!(uri.is_base64());
    assert_eq!(uri.text().as_deref(), Some("Hello"));

    let from_base = DataUri::parse("data:;base64,SGVsbG8=").unwrap();
    assert_eq!(DataUri::parse(&from_base.to_uri()).unwrap(), from_base);
}

#[test]
fn empty_payload_is_allowed() {
    let uri = DataUri::parse("data:,").unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert!(!uri.is_base64());
    assert!(uri.is_empty());
    assert_eq!(uri.len(), 0);
    assert_eq!(uri.data(), b"");
    assert_eq!(uri.text().as_deref(), Some(""));
    assert_eq!(uri.to_uri(), "data:text/plain,");
}

#[test]
fn scheme_and_base64_keyword_are_case_insensitive() {
    let uri = DataUri::parse("DATA:text/plain;BASE64,SGVsbG8=").unwrap();
    assert_eq!(uri.media_type(), "text/plain");
    assert!(uri.is_base64());
    assert_eq!(uri.text().as_deref(), Some("Hello"));
}

#[test]
fn missing_prefix_is_reported() {
    assert_eq!(DataUri::parse(""), Err(DataUriError::MissingPrefix));
    assert_eq!(DataUri::parse("data"), Err(DataUriError::MissingPrefix));
    assert_eq!(
        DataUri::parse("http://example.com"),
        Err(DataUriError::MissingPrefix)
    );
    assert_eq!(
        DataUri::parse(" data:text/plain,hi"),
        Err(DataUriError::MissingPrefix)
    );
}

#[test]
fn missing_comma_is_reported() {
    assert_eq!(DataUri::parse("data:"), Err(DataUriError::MissingComma));
    assert_eq!(
        DataUri::parse("data:text/plain"),
        Err(DataUriError::MissingComma)
    );
}

#[test]
fn invalid_headers_are_reported() {
    let bad_headers = [
        "data:text,abc",
        "data:/plain,abc",
        "data:text/,abc",
        "data:text/plain/extra,abc",
        "data:te xt/plain,abc",
        "data:text/plain;=x,abc",
        "data:text/plain;foo,abc",
        "data:text/plain;charset=,abc",
        "data:text/plain;charset=\"\",abc",
        "data:text/plain;bad key=x,abc",
    ];
    for input in bad_headers {
        match DataUri::parse(input) {
            Err(DataUriError::InvalidHeader(_)) => {}
            other => panic!("expected InvalidHeader for {input:?}, got {other:?}"),
        }
    }
}

#[test]
fn invalid_percent_escapes_are_reported() {
    for input in [
        "data:text/plain,%ZZ",
        "data:text/plain,%2",
        "data:text/plain,abc%",
        "data:text/plain,%G0",
    ] {
        assert_eq!(
            DataUri::parse(input),
            Err(DataUriError::InvalidPercentEscape),
            "input {input:?}"
        );
    }
}

#[test]
fn empty_header_segments_are_skipped() {
    let uri = DataUri::parse("data:text/plain;;base64,SGk=").unwrap();
    assert!(uri.is_base64());
    assert_eq!(uri.text().as_deref(), Some("Hi"));
}

#[test]
fn from_bytes_builds_a_base64_uri() {
    let uri = DataUri::from_bytes("IMAGE/PNG", &[1, 2, 3, 4]).unwrap();
    assert_eq!(uri.media_type(), "image/png");
    assert_eq!(uri.charset(), None);
    assert!(uri.parameters().is_empty());
    assert!(uri.is_base64());
    assert_eq!(uri.data(), &[1, 2, 3, 4]);
    assert_eq!(uri.to_uri(), "data:image/png;base64,AQIDBA==");
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);

    let defaulted = DataUri::from_bytes("", b"hi").unwrap();
    assert_eq!(defaulted.media_type(), "text/plain");
    assert_eq!(defaulted.text().as_deref(), Some("hi"));
}

#[test]
fn from_bytes_rejects_parameters_and_bad_types() {
    assert!(matches!(
        DataUri::from_bytes("text/plain;charset=utf-8", b"x"),
        Err(DataUriError::InvalidHeader(_))
    ));
    assert!(matches!(
        DataUri::from_bytes("noslash", b"x"),
        Err(DataUriError::InvalidHeader(_))
    ));
}

#[test]
fn from_text_uses_base64_utf8_bytes() {
    let uri = DataUri::from_text("text/plain", "héllo").unwrap();
    assert!(uri.is_base64());
    assert_eq!(uri.data(), "héllo".as_bytes());
    assert_eq!(uri.text().as_deref(), Some("héllo"));
    assert_eq!(uri.to_uri(), "data:text/plain;base64,aMOpbGxv");
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn text_is_lossy_for_invalid_utf8() {
    let uri = DataUri::from_bytes("application/octet-stream", &[0xFF, 0xFE]).unwrap();
    assert_eq!(uri.text().as_deref(), Some("\u{FFFD}\u{FFFD}"));
}

#[test]
fn display_matches_to_uri() {
    let uri = DataUri::parse("data:text/plain,hello%20there").unwrap();
    assert_eq!(format!("{uri}"), uri.to_uri());
}

#[test]
fn parameter_order_is_canonicalized_with_charset_first() {
    let uri = DataUri::parse("data:text/plain;foo=1;charset=utf-8;bar=2,x").unwrap();
    assert_eq!(uri.parameters(), &[param("foo", "1"), param("bar", "2")]);
    assert_eq!(uri.to_uri(), "data:text/plain;charset=utf-8;foo=1;bar=2,x");
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn parameter_values_needing_quotes_roundtrip() {
    let uri = DataUri::parse("data:text/plain;note=\"a;b, c\";x=1,hi").unwrap();
    assert_eq!(
        uri.parameters(),
        &[param("note", "a;b, c"), param("x", "1")]
    );
    assert_eq!(uri.to_uri(), "data:text/plain;note=\"a;b, c\";x=1,hi");
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn escaped_quotes_in_parameter_values_roundtrip() {
    let uri = DataUri::parse("data:text/plain;note=\"say \\\"hi\\\"\",x").unwrap();
    assert_eq!(uri.parameters(), &[param("note", "say \"hi\"")]);
    assert_eq!(uri.to_uri(), "data:text/plain;note=\"say \\\"hi\\\"\",x");
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn duplicate_non_charset_parameters_are_kept_in_order() {
    let uri = DataUri::parse("data:text/plain;a=1;a=2,x").unwrap();
    assert_eq!(uri.parameters(), &[param("a", "1"), param("a", "2")]);
    assert_eq!(uri.to_uri(), "data:text/plain;a=1;a=2,x");
}

#[test]
fn last_charset_wins_and_is_lowercased() {
    let uri = DataUri::parse("data:text/plain;charset=ISO-8859-1;charset=UTF-8,x").unwrap();
    assert_eq!(uri.charset(), Some("utf-8"));
    assert!(uri.parameters().is_empty());
}

#[test]
fn percent_encoding_keeps_unreserved_bytes_only() {
    let uri = DataUri::parse("data:text/plain,AZaz09-_.~%20%2F%3F%25").unwrap();
    assert_eq!(uri.text().as_deref(), Some("AZaz09-_.~ /?%"));
    assert_eq!(uri.to_uri(), "data:text/plain,AZaz09-_.~%20%2F%3F%25");
}

#[test]
fn binary_roundtrip_through_percent_encoding() {
    let input = "data:application/octet-stream;base64,AAECAwQFBgcICQ==";
    let uri = DataUri::parse(input).unwrap();
    assert_eq!(uri.data(), &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    assert_eq!(DataUri::parse(&uri.to_uri()).unwrap(), uri);
}

#[test]
fn base64_rejects_excess_or_misplaced_padding() {
    for input in [
        "data:text/plain;base64,====",
        "data:text/plain;base64,SGVsbG8==",
        "data:text/plain;base64,SGVsbG8===",
        "data:text/plain;base64,SG=sbG8",
    ] {
        assert_eq!(
            DataUri::parse(input),
            Err(DataUriError::InvalidBase64),
            "{input}"
        );
    }

    // Partial padding is still accepted when it does not exceed the required
    // amount; missing padding remains accepted as well.
    let partial = DataUri::parse("data:text/plain;base64,SGVsbA=").unwrap();
    assert_eq!(partial.text().as_deref(), Some("Hell"));
    let missing = DataUri::parse("data:text/plain;base64,SGVsbA").unwrap();
    assert_eq!(missing.text().as_deref(), Some("Hell"));
}
