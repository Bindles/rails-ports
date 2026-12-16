use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use chrono::{TimeZone, Utc};
use mail::{decode_encoded_words, parse_addresses, Address, MailError, Message};

fn build(headers: &[&str], body: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for header in headers {
        raw.extend_from_slice(header.as_bytes());
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(b"\r\n");
    raw.extend_from_slice(body);
    raw
}

fn multipart_body(boundary: &str, parts: &[Vec<u8>]) -> Vec<u8> {
    let mut body = Vec::new();
    for part in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(part);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

fn part(headers: &[&str], body: &[u8]) -> Vec<u8> {
    build(headers, body)
}

#[test]
fn simple_text_mail() {
    let raw = b"From: Alice <alice@example.com>\r\n\
                To: bob@example.com\r\n\
                Subject: Hello\r\n\
                Date: Tue, 15 Dec 2026 10:30:00 +0200\r\n\
                Message-ID: <abc123@example.com>\r\n\
                \r\n\
                Hi Bob!\r\n";
    let message = Message::parse(raw).unwrap();
    assert_eq!(message.subject().as_deref(), Some("Hello"));

    let from = message.from();
    assert_eq!(from.len(), 1);
    assert_eq!(from[0].name.as_deref(), Some("Alice"));
    assert_eq!(from[0].address, "alice@example.com");

    let to = message.to();
    assert_eq!(to.len(), 1);
    assert_eq!(to[0].name, None);
    assert_eq!(to[0].address, "bob@example.com");

    assert!(message.cc().is_empty());
    assert!(message.bcc().is_empty());
    assert!(message.reply_to().is_empty());
    assert_eq!(
        message.date(),
        Utc.with_ymd_and_hms(2026, 12, 15, 8, 30, 0).single()
    );
    assert_eq!(message.message_id(), Some("<abc123@example.com>"));
    assert_eq!(message.text_body().as_deref(), Some("Hi Bob!\r\n"));
    assert_eq!(message.html_body(), None);
    assert!(message.attachments().is_empty());

    assert_eq!(message.parts().len(), 1);
    let only = &message.parts()[0];
    assert_eq!(only.content_type, "text/plain");
    assert_eq!(only.charset.as_deref(), Some("us-ascii"));
    assert_eq!(only.content_transfer_encoding, None);
    assert_eq!(only.content_disposition, None);
    assert_eq!(only.filename, None);
    assert_eq!(only.content_id, None);
    assert_eq!(only.body, b"Hi Bob!\r\n");
    assert_eq!(only.decoded_body().unwrap(), b"Hi Bob!\r\n");
    assert_eq!(only.headers.get("content-type"), None);

    assert_eq!(message.headers().get("subject"), Some("Hello"));
    assert_eq!(message.headers().len(), 5);
    assert!(!message.headers().is_empty());
}

#[test]
fn headers_unfold_and_lookup() {
    let raw = b"Subject: Hello\r\n world\r\n\
                X-List: one\r\n\
                X-List: two\r\n\
                Received: from a\r\n\tby b\r\n   with c\r\n\
                X-Case-Key: Value\r\n\
                \r\n\
                body";
    let message = Message::parse(raw).unwrap();
    assert_eq!(message.subject().as_deref(), Some("Hello world"));

    let headers = message.headers();
    assert_eq!(headers.get("x-list"), Some("one"));
    assert_eq!(headers.all("X-LIST"), vec!["one", "two"]);
    assert_eq!(headers.get("received"), Some("from a by b with c"));
    assert_eq!(headers.get("x-case-key"), Some("Value"));
    assert_eq!(headers.get("missing"), None);
    assert!(headers.all("missing").is_empty());
    assert_eq!(headers.len(), 5);

    let names: Vec<&str> = headers.iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        vec!["Subject", "X-List", "X-List", "Received", "X-Case-Key"]
    );
    let values: Vec<&str> = headers.iter().map(|(_, value)| value).collect();
    assert_eq!(values[1], "one");
    assert_eq!(values[2], "two");
}

#[test]
fn lf_only_input() {
    let raw = b"Subject: LF\nFrom: a@b.com\nX-Folded: first\n\tsecond\n\nBody line\n";
    let message = Message::parse(raw).unwrap();
    assert_eq!(message.subject().as_deref(), Some("LF"));
    assert_eq!(message.from()[0].address, "a@b.com");
    assert_eq!(message.headers().get("x-folded"), Some("first second"));
    assert_eq!(message.text_body().as_deref(), Some("Body line\n"));
}

#[test]
fn empty_body_and_headers_only() {
    let message = Message::parse(b"Subject: Only headers\r\n").unwrap();
    assert_eq!(message.subject().as_deref(), Some("Only headers"));
    assert_eq!(message.text_body().as_deref(), Some(""));
    assert_eq!(message.parts().len(), 1);
    assert!(message.parts()[0].body.is_empty());

    let message = Message::parse(b"Subject: Empty\r\n\r\n").unwrap();
    assert_eq!(message.text_body().as_deref(), Some(""));
    assert_eq!(message.html_body(), None);
    assert!(message.attachments().is_empty());

    let message = Message::parse(b"").unwrap();
    assert!(message.headers().is_empty());
    assert_eq!(message.subject(), None);
    assert_eq!(message.text_body().as_deref(), Some(""));
}

#[test]
fn headers_without_colon_is_an_error() {
    let err = Message::parse(b"From alice@example.com\r\nSubject: x\r\n\r\nbody").unwrap_err();
    match err {
        MailError::MalformedHeader(line) => assert_eq!(line, "From alice@example.com"),
        other => panic!("unexpected error: {other:?}"),
    }

    assert!(matches!(
        Message::parse(b"Bad Name: x\r\n\r\n").unwrap_err(),
        MailError::MalformedHeader(_)
    ));
    assert!(matches!(
        Message::parse(b" orphaned continuation\r\n\r\n").unwrap_err(),
        MailError::MalformedHeader(_)
    ));
}

#[test]
fn rfc2047_subjects() {
    let cases: [(&str, &str); 6] = [
        ("=?UTF-8?B?Q2Fmw6kgbWVudQ==?=", "Café menu"),
        ("=?utf-8?Q?Hello_World=21?=", "Hello World!"),
        ("=?UTF-8?Q?Hello_?= =?UTF-8?Q?World?=", "Hello World"),
        (
            "Re: [Ticket] =?utf-8?B?Q2Fmw6k=?= (urgent)",
            "Re: [Ticket] Café (urgent)",
        ),
        ("=?ISO-8859-1?B?Q2Fm6Q==?=", "Café"),
        ("=?windows-1252?Q?=80_100?=", "€ 100"),
    ];
    for (encoded, expected) in cases {
        let raw = format!("Subject: {encoded}\r\n\r\nbody");
        let message = Message::parse(raw.as_bytes()).unwrap();
        assert_eq!(
            message.subject().as_deref(),
            Some(expected),
            "input: {encoded}"
        );
    }

    let raw = b"Subject: =?utf-8?b?SGVsbG8=?=\r\n\r\n";
    assert_eq!(
        Message::parse(raw).unwrap().subject().as_deref(),
        Some("Hello")
    );

    // Malformed encoded words stay literal.
    let raw = b"Subject: =?utf-8?B?!!!?= and =?text\r\n\r\n";
    assert_eq!(
        Message::parse(raw).unwrap().subject().as_deref(),
        Some("=?utf-8?B?!!!?= and =?text")
    );
}

#[test]
fn decode_encoded_words_direct() {
    assert_eq!(decode_encoded_words("plain text"), "plain text");
    assert_eq!(decode_encoded_words("=?utf-8?Q?a?=b=?utf-8?Q?c?="), "abc");
    assert_eq!(
        decode_encoded_words("=?utf-8?Q?one?=\t=?utf-8?Q?two?="),
        "onetwo"
    );
    assert_eq!(decode_encoded_words("  =?utf-8?Q?Hi?="), "  Hi");
    assert_eq!(decode_encoded_words("=?utf-8?Q?Hi?=  "), "Hi  ");
    assert_eq!(decode_encoded_words("=?utf-8?Q?=E2=82=AC?="), "€");
    assert_eq!(decode_encoded_words("A =?utf-8?Q?B_C?= D"), "A B C D");
    // Lowercase hex and invalid = sequences in Q words.
    assert_eq!(decode_encoded_words("=?utf-8?Q?caf=c3=a9?="), "café");
    assert_eq!(decode_encoded_words("=?utf-8?Q?a=ZZb?="), "a=ZZb");
}

#[test]
fn parse_addresses_variants() {
    assert_eq!(
        parse_addresses("alice@example.com"),
        vec![Address {
            name: None,
            address: "alice@example.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("Alice <alice@example.com>"),
        vec![Address {
            name: Some("Alice".into()),
            address: "alice@example.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("\"Doe, John\" <john@example.com>"),
        vec![Address {
            name: Some("Doe, John".into()),
            address: "john@example.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("\"Doe \\\"Johnny\\\"\" <john@example.com>"),
        vec![Address {
            name: Some("Doe \"Johnny\"".into()),
            address: "john@example.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("john@example.com (John Doe)"),
        vec![Address {
            name: None,
            address: "john@example.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("John (the dev) Doe <j@x.com>"),
        vec![Address {
            name: Some("John Doe".into()),
            address: "j@x.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("a@x.com (outer (nested) comment)"),
        vec![Address {
            name: None,
            address: "a@x.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("John   Doe <j@x.com>"),
        vec![Address {
            name: Some("John Doe".into()),
            address: "j@x.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("Jörg Müller <j@x.com>"),
        vec![Address {
            name: Some("Jörg Müller".into()),
            address: "j@x.com".into()
        }]
    );
    assert_eq!(
        parse_addresses("<a@b.com>"),
        vec![Address {
            name: None,
            address: "a@b.com".into()
        }]
    );

    let many = parse_addresses("Alice <a@x.com>, Bob <b@y.com>, carol@z.com");
    assert_eq!(many.len(), 3);
    assert_eq!(many[1].name.as_deref(), Some("Bob"));
    assert_eq!(many[2].address, "carol@z.com");

    let encoded = parse_addresses("=?UTF-8?B?SsO2cmc=?= <jorg@example.com>");
    assert_eq!(encoded[0].name.as_deref(), Some("Jörg"));
    assert_eq!(encoded[0].address, "jorg@example.com");

    let comma_word = parse_addresses("=?utf-8?Q?Doe,_John?= <j@x.com>, jane@y.com");
    assert_eq!(comma_word.len(), 2);
    assert_eq!(comma_word[0].name.as_deref(), Some("Doe, John"));
    assert_eq!(comma_word[1].address, "jane@y.com");

    let sparse = parse_addresses("a@x.com, , , b@y.com");
    assert_eq!(sparse.len(), 2);

    assert!(parse_addresses("").is_empty());
    assert!(parse_addresses("   ").is_empty());
}

#[test]
fn parse_addresses_groups_best_effort() {
    let team = parse_addresses("Team: a@x.com, b@y.com;");
    assert_eq!(team.len(), 2);
    assert_eq!(team[0].address, "a@x.com");
    assert_eq!(team[1].address, "b@y.com");

    assert!(parse_addresses("Undisclosed:;").is_empty());

    let mixed = parse_addresses("Team: Alice <a@x.com>; carol@z.com");
    assert_eq!(mixed.len(), 2);
    assert_eq!(mixed[0].name.as_deref(), Some("Alice"));
    assert_eq!(mixed[1].address, "carol@z.com");
}

#[test]
fn address_display() {
    let named = Address {
        name: Some("Alice".into()),
        address: "a@x.com".into(),
    };
    assert_eq!(named.to_string(), "Alice <a@x.com>");

    let bare = Address {
        name: None,
        address: "a@x.com".into(),
    };
    assert_eq!(bare.to_string(), "a@x.com");

    let empty_name = Address {
        name: Some(String::new()),
        address: "a@x.com".into(),
    };
    assert_eq!(empty_name.to_string(), "a@x.com");
}

#[test]
fn message_address_headers() {
    let raw = build(
        &[
            "From: Alice <alice@example.com>, Bob <bob@example.com>",
            "To: carol@example.com",
            "Cc: =?UTF-8?B?SsO2cmc=?= <jorg@example.com>, Dave <dave@example.com>",
            "Bcc: hidden@example.com",
            "Reply-To: Reply <reply@example.com>",
            "Subject: Addresses",
        ],
        b"body",
    );
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.from().len(), 2);
    assert_eq!(message.from()[0].name.as_deref(), Some("Alice"));
    assert_eq!(message.from()[1].address, "bob@example.com");

    assert_eq!(message.to().len(), 1);
    assert_eq!(message.cc().len(), 2);
    assert_eq!(message.cc()[0].name.as_deref(), Some("Jörg"));
    assert_eq!(message.cc()[1].name.as_deref(), Some("Dave"));
    assert_eq!(message.bcc()[0].address, "hidden@example.com");
    assert_eq!(message.reply_to()[0].name.as_deref(), Some("Reply"));
}

#[test]
fn date_parsing() {
    let date = |value: &str| {
        let raw = format!("Date: {value}\r\n\r\nbody");
        Message::parse(raw.as_bytes()).unwrap().date()
    };

    assert_eq!(
        date("Tue, 15 Dec 2026 10:30:00 +0200"),
        Utc.with_ymd_and_hms(2026, 12, 15, 8, 30, 0).single()
    );
    assert_eq!(
        date("Tue, 15 Dec 2026 10:30:00 +0000 (UTC)"),
        Utc.with_ymd_and_hms(2026, 12, 15, 10, 30, 0).single()
    );
    assert_eq!(
        date("Tue, 15 Dec 2026 10:30:00 -0500 (Eastern Standard Time)"),
        Utc.with_ymd_and_hms(2026, 12, 15, 15, 30, 0).single()
    );
    assert_eq!(
        date("Tue,  15 Dec  2026 10:30:00 +0000"),
        Utc.with_ymd_and_hms(2026, 12, 15, 10, 30, 0).single()
    );
    assert_eq!(
        date("Tue, 15 Dec 2026 10:30:00 GMT"),
        Utc.with_ymd_and_hms(2026, 12, 15, 10, 30, 0).single()
    );
    assert_eq!(date("not a date"), None);
    assert_eq!(date(""), None);
}

#[test]
fn message_id_absent_and_trimmed() {
    let message = Message::parse(b"Subject: x\r\n\r\nbody").unwrap();
    assert_eq!(message.message_id(), None);

    let message = Message::parse(b"Message-ID:   <id@host>  \r\n\r\n").unwrap();
    assert_eq!(message.message_id(), Some("<id@host>"));
}

#[test]
fn multipart_alternative() {
    let plain = part(
        &["Content-Type: text/plain; charset=utf-8"],
        b"Plain version",
    );
    let html = part(
        &["Content-Type: text/html; charset=\"UTF-8\""],
        b"<p>HTML <b>version</b></p>",
    );
    let body = {
        let mut body = b"Preamble text\r\n".to_vec();
        body.extend_from_slice(&multipart_body("==abc==", &[plain, html]));
        body.extend_from_slice(b"Epilogue\r\n");
        body
    };
    let raw = build(
        &[
            "From: a@example.com",
            "Subject: Multi",
            "MIME-Version: 1.0",
            "Content-Type: multipart/alternative; boundary=\"==abc==\"",
        ],
        &body,
    );
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.subject().as_deref(), Some("Multi"));
    assert_eq!(message.text_body().as_deref(), Some("Plain version"));
    assert_eq!(
        message.html_body().as_deref(),
        Some("<p>HTML <b>version</b></p>")
    );
    assert!(message.attachments().is_empty());
    assert_eq!(message.parts().len(), 2);
    assert_eq!(message.parts()[0].content_type, "text/plain");
    assert_eq!(message.parts()[0].charset.as_deref(), Some("utf-8"));
    assert_eq!(message.parts()[1].content_type, "text/html");
    assert_eq!(message.parts()[1].charset.as_deref(), Some("utf-8"));
}

#[test]
fn multipart_mixed_with_base64_attachment() {
    let pdf: &[u8] = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\nbinary\x00data\xFF";
    let mut encoded = STANDARD.encode(pdf);
    // Fold the base64 into short lines as real mailers do.
    let mut folded = String::new();
    while encoded.len() > 20 {
        folded.push_str(&encoded[..20]);
        folded.push_str("\r\n");
        encoded = encoded[20..].to_string();
    }
    folded.push_str(&encoded);

    let text = part(
        &["Content-Type: text/plain; charset=utf-8"],
        b"See attached.",
    );
    let attachment_headers = [
        "Content-Type: application/pdf; name=\"ignored.pdf\"",
        "Content-Transfer-Encoding: base64",
        "Content-Disposition: attachment; filename=\"report.pdf\"",
        "Content-ID: <file1@example>",
    ];
    let mut att = build(&attachment_headers, folded.as_bytes());
    // build() appends no trailing newline and multipart_body adds CRLF before
    // the next boundary; keep the attachment body as-is.
    att.truncate(att.len());
    let body = multipart_body("b1", &[text, att]);
    let raw = build(
        &[
            "From: a@example.com",
            "Content-Type: multipart/mixed; boundary=\"b1\"",
        ],
        &body,
    );
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("See attached."));
    assert_eq!(message.html_body(), None);
    assert_eq!(message.parts().len(), 2);

    let attachment = &message.parts()[1];
    assert_eq!(attachment.content_type, "application/pdf");
    assert_eq!(
        attachment.content_transfer_encoding.as_deref(),
        Some("base64")
    );
    assert_eq!(
        attachment.content_disposition.as_deref(),
        Some("attachment")
    );
    assert_eq!(attachment.filename.as_deref(), Some("report.pdf"));
    assert_eq!(attachment.content_id.as_deref(), Some("<file1@example>"));
    assert_eq!(attachment.decoded_body().unwrap(), pdf);
    // application/pdf has no charset, so text() falls back to lossy UTF-8.
    assert_eq!(
        attachment.text().as_deref(),
        Some("%PDF-1.4\n%\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\nbinary\0data\u{FFFD}")
    );

    let attachments = message.attachments();
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].filename.as_deref(), Some("report.pdf"));
}

#[test]
fn attachment_filename_encoded_and_name_fallback() {
    let first = part(
        &[
            "Content-Type: application/pdf; name=\"fallback.bin\"",
            "Content-Disposition: attachment; filename=\"=?UTF-8?Q?r=C3=A9sum=C3=A9.pdf?=\"",
        ],
        b"one",
    );
    let second = part(
        &["Content-Type: application/octet-stream; name=\"data.bin\""],
        b"two",
    );
    let third = part(
        &[
            "Content-Type: text/plain",
            "Content-Disposition: attachment; filename=\"a \\\"b\\\".txt\"",
        ],
        b"three",
    );
    let body = multipart_body("files", &[first, second, third]);
    let raw = build(
        &["Content-Type: multipart/mixed; boundary=\"files\""],
        &body,
    );
    let message = Message::parse(&raw).unwrap();
    let parts = message.parts();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0].filename.as_deref(), Some("résumé.pdf"));
    assert_eq!(parts[0].content_disposition.as_deref(), Some("attachment"));
    assert_eq!(parts[1].filename.as_deref(), Some("data.bin"));
    assert_eq!(parts[1].content_disposition, None);
    assert_eq!(parts[2].filename.as_deref(), Some("a \"b\".txt"));
    assert_eq!(message.attachments().len(), 3);
    // Every part has a filename, so no part counts as the body.
    assert_eq!(message.text_body(), None);
}

#[test]
fn attachment_disposition_skips_text_body() {
    let attached_text = part(
        &[
            "Content-Type: text/plain",
            "Content-Disposition: attachment; filename=\"notes.txt\"",
        ],
        b"attached text",
    );
    let inline_text = part(&["Content-Type: text/plain"], b"real body");
    let body = multipart_body("b", &[attached_text, inline_text]);
    let raw = build(&["Content-Type: multipart/mixed; boundary=b"], &body);
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("real body"));
    assert_eq!(message.attachments().len(), 1);
    assert_eq!(message.attachments()[0].body, b"attached text");

    // Inline disposition with a filename still counts as an attachment.
    let inline_named = part(
        &[
            "Content-Type: text/plain; name=\"inline.txt\"",
            "Content-Disposition: inline; filename=\"inline.txt\"",
        ],
        b"inline named",
    );
    let body = multipart_body("b", &[inline_named]);
    let raw = build(&["Content-Type: multipart/mixed; boundary=b"], &body);
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.text_body(), None);
    assert_eq!(message.attachments().len(), 1);
    assert_eq!(
        message.attachments()[0].content_disposition.as_deref(),
        Some("inline")
    );
}

#[test]
fn nested_multipart_flattens_leaves_in_order() {
    let png: &[u8] = b"\x89PNG\r\n\x1a\nfake-png-bytes";
    let png_b64 = STANDARD.encode(png);
    let outer_text = part(&["Content-Type: text/plain"], b"Plain outer");
    let alt = {
        let body = multipart_body(
            "alt",
            &[
                part(&["Content-Type: text/plain"], b"Plain alt"),
                part(&["Content-Type: text/html"], b"<p>Html alt</p>"),
            ],
        );
        build(
            &["Content-Type: multipart/alternative; boundary=\"alt\""],
            &body,
        )
    };
    let related = {
        let html = part(&["Content-Type: text/html"], b"<img src=\"cid:img1\">");
        let image = build(
            &[
                "Content-Type: image/png; name=\"pic.png\"",
                "Content-Transfer-Encoding: base64",
                "Content-Disposition: inline; filename=\"pic.png\"",
                "Content-ID: <img1@example>",
            ],
            png_b64.as_bytes(),
        );
        let body = multipart_body("rel", &[html, image]);
        build(
            &["Content-Type: multipart/related; boundary=\"rel\""],
            &body,
        )
    };
    let body = multipart_body("outer", &[outer_text, alt, related]);
    let raw = build(
        &[
            "Subject: Nested",
            "Content-Type: multipart/mixed; boundary=\"outer\"",
        ],
        &body,
    );
    let message = Message::parse(&raw).unwrap();
    let types: Vec<&str> = message
        .parts()
        .iter()
        .map(|part| part.content_type.as_str())
        .collect();
    assert_eq!(
        types,
        vec![
            "text/plain",
            "text/plain",
            "text/html",
            "text/html",
            "image/png"
        ]
    );
    assert_eq!(message.text_body().as_deref(), Some("Plain outer"));
    assert_eq!(message.html_body().as_deref(), Some("<p>Html alt</p>"));
    assert_eq!(message.attachments().len(), 1);
    let image = message.attachments()[0];
    assert_eq!(image.content_id.as_deref(), Some("<img1@example>"));
    assert_eq!(image.decoded_body().unwrap(), png);
}

#[test]
fn quoted_printable_body() {
    let raw = build(
        &[
            "Content-Type: text/plain; charset=utf-8",
            "Content-Transfer-Encoding: quoted-printable",
        ],
        b"Caf=C3=A9 =\r\nline one=\r\ntwo\r\nsoft=20break =ZZ =3d\nLF soft=\nbreak",
    );
    let message = Message::parse(&raw).unwrap();
    let body = message.parts()[0].body.clone();
    assert!(body.windows(3).any(|window| window == b"=\r\n"));
    assert_eq!(
        message.text_body().as_deref(),
        Some("Café line onetwo\r\nsoft break =ZZ =\nLF softbreak")
    );
}

#[test]
fn charsets_iso_8859_1_and_windows_1252() {
    let latin = build(
        &["Content-Type: text/plain; charset=ISO-8859-1"],
        b"Caf\xE9",
    );
    let message = Message::parse(&latin).unwrap();
    assert_eq!(message.parts()[0].charset.as_deref(), Some("iso-8859-1"));
    assert_eq!(message.text_body().as_deref(), Some("Café"));

    let cp1252 = build(
        &["Content-Type: text/plain; charset=windows-1252"],
        b"\x80 100 \x93hi\x94 \x99",
    );
    let message = Message::parse(&cp1252).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("€ 100 “hi” ™"));

    let utf8 = build(
        &["Content-Type: text/plain; charset=\"UTF-8\""],
        "naïve".as_bytes(),
    );
    let message = Message::parse(&utf8).unwrap();
    assert_eq!(message.parts()[0].charset.as_deref(), Some("utf-8"));
    assert_eq!(message.text_body().as_deref(), Some("naïve"));
}

#[test]
fn charset_defaults_and_unknown_charset() {
    // Default text/plain charset is us-ascii; high bytes are lossy.
    let default = build(&[], b"Caf\xE9");
    let message = Message::parse(&default).unwrap();
    assert_eq!(message.parts()[0].charset.as_deref(), Some("us-ascii"));
    assert_eq!(message.text_body().as_deref(), Some("Caf\u{FFFD}"));

    let explicit_ascii = build(&["Content-Type: text/plain; charset=us-ascii"], b"plain");
    let message = Message::parse(&explicit_ascii).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("plain"));

    let unknown = build(
        &["Content-Type: text/plain; charset=x-made-up"],
        "café".as_bytes(),
    );
    let message = Message::parse(&unknown).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("café"));
}

#[test]
fn base64_decoding_and_invalid_base64() {
    let good = build(
        &[
            "Content-Type: text/plain; charset=utf-8",
            "Content-Transfer-Encoding: base64",
        ],
        b"SGVs\r\nbG8g\r\nV29ybGQ=",
    );
    let message = Message::parse(&good).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("Hello World"));

    // Unpadded base64 is tolerated.
    let unpadded = build(
        &[
            "Content-Type: text/plain",
            "Content-Transfer-Encoding: base64",
        ],
        b"SGVsbG8",
    );
    let message = Message::parse(&unpadded).unwrap();
    assert_eq!(message.text_body().as_deref(), Some("Hello"));

    let bad = build(
        &[
            "Content-Type: text/plain",
            "Content-Transfer-Encoding: base64",
        ],
        b"!!!not-base64!!!",
    );
    let message = Message::parse(&bad).unwrap();
    let part = &message.parts()[0];
    assert!(matches!(
        part.decoded_body(),
        Err(MailError::InvalidBase64(_))
    ));
    assert_eq!(part.text(), None);
    assert_eq!(message.text_body(), None);
}

#[test]
fn identity_transfer_encodings_keep_raw_bytes() {
    for encoding in ["7bit", "8bit", "binary", "7BIT"] {
        let raw = build(
            &[
                "Content-Type: application/octet-stream",
                &format!("Content-Transfer-Encoding: {encoding}"),
            ],
            b"\x00\xFFraw",
        );
        let message = Message::parse(&raw).unwrap();
        let part = &message.parts()[0];
        assert_eq!(
            part.content_transfer_encoding.as_deref(),
            Some(encoding.to_ascii_lowercase().as_str())
        );
        assert_eq!(part.decoded_body().unwrap(), b"\x00\xFFraw");
    }
}

#[test]
fn content_type_params_and_fallbacks() {
    let raw = build(
        &["Content-Type: text/plain; charset=\"UTF-8\"; format=flowed; x-a=\"b;c\""],
        b"body",
    );
    let message = Message::parse(&raw).unwrap();
    let part = &message.parts()[0];
    assert_eq!(part.content_type, "text/plain");
    assert_eq!(part.charset.as_deref(), Some("utf-8"));

    // Invalid content type falls back to text/plain.
    let raw = build(&["Content-Type: garbage"], b"body");
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.parts()[0].content_type, "text/plain");
    assert_eq!(message.parts()[0].charset.as_deref(), Some("us-ascii"));

    // Non-text types have no default charset.
    let raw = build(&["Content-Type: application/json"], b"{}");
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.parts()[0].content_type, "application/json");
    assert_eq!(message.parts()[0].charset, None);

    // Header type and subtype are normalized to lowercase.
    let raw = build(&["Content-Type: TEXT/HTML; Charset=UTF-8"], b"<p>x</p>");
    let message = Message::parse(&raw).unwrap();
    assert_eq!(message.parts()[0].content_type, "text/html");
    assert_eq!(message.html_body().as_deref(), Some("<p>x</p>"));
}

#[test]
fn multipart_missing_boundary_is_an_error() {
    let raw = b"Content-Type: multipart/mixed\r\n\r\n--x\r\n\r\nbody\r\n--x--\r\n";
    assert_eq!(Message::parse(raw).unwrap_err(), MailError::MissingBoundary);

    let raw = b"Content-Type: multipart/mixed; boundary=\"\"\r\n\r\n--x\r\n\r\n";
    assert_eq!(Message::parse(raw).unwrap_err(), MailError::MissingBoundary);
}

#[test]
fn multipart_missing_closing_boundary_is_an_error() {
    let raw = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n\
                --b\r\nContent-Type: text/plain\r\n\r\nHello\r\n";
    match Message::parse(raw).unwrap_err() {
        MailError::InvalidMultipart(message) => assert!(message.contains("closing")),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn multipart_with_no_parts_is_valid() {
    let raw = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n--b--\r\n";
    let message = Message::parse(raw).unwrap();
    assert!(message.parts().is_empty());
    assert_eq!(message.text_body(), None);
    assert_eq!(message.html_body(), None);
    assert!(message.attachments().is_empty());
}

#[test]
fn multipart_child_with_bad_header_is_an_error() {
    let raw = b"Content-Type: multipart/mixed; boundary=b\r\n\r\n\
                --b\r\nNot a header\r\n\r\nbody\r\n--b--\r\n";
    assert!(matches!(
        Message::parse(raw).unwrap_err(),
        MailError::MalformedHeader(_)
    ));
}

#[test]
fn headers_cloned_into_leaf_part() {
    let raw = build(
        &[
            "From: sender@example.com",
            "Content-Type: text/plain; charset=utf-8",
            "Content-Transfer-Encoding: 8bit",
        ],
        b"hello",
    );
    let message = Message::parse(&raw).unwrap();
    let part = &message.parts()[0];
    assert_eq!(part.headers.get("from"), Some("sender@example.com"));
    assert_eq!(
        part.headers.get("content-type"),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(part.content_transfer_encoding.as_deref(), Some("8bit"));
    assert_eq!(part.text().as_deref(), Some("hello"));
}

#[test]
fn duplicate_headers_empty_continuations_and_invalid_media_types() {
    let raw = b"X-Tag: one\r\nX-Tag: two\r\nSubject: folded\r\n \r\n\tline\r\n\r\nbody";
    let message = Message::parse(raw).unwrap();
    assert_eq!(message.headers().all("x-tag"), vec!["one", "two"]);
    assert_eq!(message.headers().len(), 3);
    assert_eq!(message.subject().as_deref(), Some("folded line"));
    assert_eq!(message.text_body().as_deref(), Some("body"));

    for value in [
        "Content-Type: text/plain/extra; charset=utf-8",
        "Content-Type: text/; charset=utf-8",
        "Content-Type: /plain; charset=utf-8",
        "Content-Type: text/pl\u{1}ain; charset=utf-8",
    ] {
        let raw = build(&[value], b"body");
        let message = Message::parse(&raw).unwrap();
        assert_eq!(message.parts()[0].content_type, "text/plain", "{value}");
        assert_eq!(message.parts()[0].charset.as_deref(), Some("utf-8"));
        assert_eq!(message.text_body().as_deref(), Some("body"));
    }
}

#[test]
fn quoted_address_names_malformed_encoded_words_and_qp_passthrough() {
    let parsed = parse_addresses(
        "\"Doe, \\\"John\\\"\" (comment) <john@example.com>, Team: (x) a@x.com; b@y.com",
    );
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[0].name.as_deref(), Some("Doe, \"John\""));
    assert_eq!(parsed[0].address, "john@example.com");
    assert_eq!(parsed[1].address, "a@x.com");
    assert_eq!(parsed[2].address, "b@y.com");

    assert_eq!(
        decode_encoded_words("=?UTF-8?B?%%%?= ok"),
        "=?UTF-8?B?%%%?= ok"
    );
    assert_eq!(decode_encoded_words("=?UTF-8?Z?abc?="), "=?UTF-8?Z?abc?=");

    let raw = build(
        &["Content-Transfer-Encoding: quoted-printable"],
        b"a=ZZb=\r\nc=41",
    );
    assert_eq!(
        Message::parse(&raw).unwrap().text_body().as_deref(),
        Some("a=ZZbcA")
    );
}
