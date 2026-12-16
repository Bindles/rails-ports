use email_address::{EmailAddress, EmailAddressError, Provider};
use std::str::FromStr;

fn parse(input: &str) -> EmailAddress {
    EmailAddress::parse(input).unwrap_or_else(|err| panic!("expected `{input}` to parse: {err}"))
}

fn parse_err(input: &str) -> EmailAddressError {
    match EmailAddress::parse(input) {
        Ok(address) => panic!("expected `{input}` to fail, got {address}"),
        Err(err) => err,
    }
}

#[test]
fn plain_address_fields() {
    let email = parse("user@example.com");
    assert_eq!(email.original(), "user@example.com");
    assert_eq!(email.local(), "user");
    assert_eq!(email.mailbox(), "user");
    assert_eq!(email.tag(), None);
    assert_eq!(email.domain(), "example.com");
    assert_eq!(email.tld(), "com");
    assert_eq!(email.sld(), "example");
    assert_eq!(email.provider(), Provider::Unknown);
    assert_eq!(email.canonical(), "user@example.com");
    assert_eq!(email.redact(), "u***@example.com");
    assert_eq!(email.to_string(), "user@example.com");
}

#[test]
fn outer_whitespace_is_trimmed() {
    let email = parse("  \t user@example.com \r\n ");
    assert_eq!(email.original(), "user@example.com");
    assert_eq!(email.domain(), "example.com");
}

#[test]
fn local_case_is_preserved_and_domain_is_lowercased() {
    let email = parse("User.Name@Example.COM");
    assert_eq!(email.original(), "User.Name@example.com");
    assert_eq!(email.local(), "User.Name");
    assert_eq!(email.domain(), "example.com");
    assert_eq!(email.to_string(), "User.Name@example.com");
    assert_eq!(email.canonical(), "user.name@example.com");
    assert_eq!(email.redact(), "U***@example.com");
}

#[test]
fn plus_tag_splits_mailbox_and_tag() {
    let email = parse("user+tag@example.com");
    assert_eq!(email.local(), "user+tag");
    assert_eq!(email.mailbox(), "user");
    assert_eq!(email.tag(), Some("tag"));
    assert_eq!(email.canonical(), "user@example.com");
    assert_eq!(email.to_string(), "user+tag@example.com");
}

#[test]
fn only_the_first_plus_splits() {
    let email = parse("user+a+b@example.com");
    assert_eq!(email.mailbox(), "user");
    assert_eq!(email.tag(), Some("a+b"));
    assert_eq!(email.local(), "user+a+b");
}

#[test]
fn empty_tag_is_allowed() {
    let email = parse("user+@example.com");
    assert_eq!(email.local(), "user+");
    assert_eq!(email.mailbox(), "user");
    assert_eq!(email.tag(), Some(""));
    assert_eq!(email.canonical(), "user@example.com");
    assert_eq!(email.to_string(), "user+@example.com");
}

#[test]
fn dotted_local_is_allowed() {
    let email = parse("first.last@example.com");
    assert_eq!(email.mailbox(), "first.last");
    assert_eq!(email.tag(), None);
    assert_eq!(email.canonical(), "first.last@example.com");
}

#[test]
fn all_atext_characters_are_allowed() {
    let local = "a!#$%&'*+-/=?^_`{|}~";
    let email = parse(&format!("{local}@example.com"));
    assert_eq!(email.local(), local);
    assert_eq!(email.mailbox(), "a!#$%&'*");
    assert_eq!(email.tag(), Some("-/=?^_`{|}~"));
}

#[test]
fn unicode_local_part_is_allowed() {
    let email = parse("用户@example.com");
    assert_eq!(email.local(), "用户");
    assert_eq!(email.mailbox(), "用户");
    assert_eq!(email.domain(), "example.com");
    assert_eq!(email.canonical(), "用户@example.com");
    assert_eq!(email.redact(), "用***@example.com");
    assert_eq!(email.to_string(), "用户@example.com");
}

#[test]
fn accented_local_part_is_allowed_and_lowercased_in_canonical() {
    let email = parse("JOSÉ+promo@Example.com");
    assert_eq!(email.local(), "JOSÉ+promo");
    assert_eq!(email.mailbox(), "JOSÉ");
    assert_eq!(email.tag(), Some("promo"));
    assert_eq!(email.canonical(), "josé@example.com");
    assert_eq!(email.redact(), "J***@example.com");
}

#[test]
fn tld_and_sld_are_the_last_two_labels() {
    let email = parse("user@mail.example.co.uk");
    assert_eq!(email.domain(), "mail.example.co.uk");
    assert_eq!(email.tld(), "uk");
    assert_eq!(email.sld(), "co");
    assert_eq!(email.provider(), Provider::Unknown);
}

#[test]
fn provider_detection() {
    let cases = [
        ("gmail.com", Provider::Gmail),
        ("googlemail.com", Provider::Gmail),
        ("outlook.com", Provider::Outlook),
        ("hotmail.com", Provider::Outlook),
        ("live.com", Provider::Outlook),
        ("msn.com", Provider::Outlook),
        ("yahoo.com", Provider::Yahoo),
        ("yahoo.co.uk", Provider::Yahoo),
        ("yahoo.fr", Provider::Yahoo),
        ("icloud.com", Provider::ICloud),
        ("me.com", Provider::ICloud),
        ("mac.com", Provider::ICloud),
        ("protonmail.com", Provider::Protonmail),
        ("proton.me", Provider::Protonmail),
        ("aol.com", Provider::Aol),
        ("hey.com", Provider::Hey),
        ("fastmail.com", Provider::Fastmail),
        ("fastmail.fm", Provider::Fastmail),
        ("example.com", Provider::Unknown),
        ("notgmail.com", Provider::Unknown),
        ("gmail.com.evil.example", Provider::Unknown),
        ("yahoo.example.com", Provider::Yahoo),
    ];
    for (domain, expected) in cases {
        assert_eq!(
            parse(&format!("user@{domain}")).provider(),
            expected,
            "domain {domain}"
        );
    }
}

#[test]
fn provider_names_and_display() {
    let cases = [
        (Provider::Gmail, "gmail"),
        (Provider::Outlook, "outlook"),
        (Provider::Yahoo, "yahoo"),
        (Provider::ICloud, "icloud"),
        (Provider::Protonmail, "protonmail"),
        (Provider::Aol, "aol"),
        (Provider::Hey, "hey"),
        (Provider::Fastmail, "fastmail"),
        (Provider::Unknown, "unknown"),
    ];
    for (provider, name) in cases {
        assert_eq!(provider.name(), name);
        assert_eq!(provider.to_string(), name);
    }
}

#[test]
fn gmail_canonical_removes_dots_and_tag() {
    assert_eq!(
        parse("Jane.Doe+promo@googlemail.com").canonical(),
        "janedoe@googlemail.com"
    );
    assert_eq!(parse("J.Doe+tag@GMAIL.com").canonical(), "jdoe@gmail.com");
    assert_eq!(
        parse("  Jane.Doe+promo@googlemail.com  ").original(),
        "Jane.Doe+promo@googlemail.com"
    );
}

#[test]
fn yahoo_canonical_keeps_dots_and_drops_tag() {
    assert_eq!(
        parse("Jane.Doe+promo@yahoo.com").canonical(),
        "jane.doe@yahoo.com"
    );
}

#[test]
fn unknown_provider_canonical_drops_tag_and_lowercases() {
    assert_eq!(
        parse("User.Name+Tag@Example.com").canonical(),
        "user.name@example.com"
    );
}

#[test]
fn redact_uses_first_mailbox_character() {
    assert_eq!(parse("user@example.com").redact(), "u***@example.com");
    assert_eq!(parse("John.Doe+x@example.com").redact(), "J***@example.com");
    assert_eq!(parse("用户@example.com").redact(), "用***@example.com");
}

#[test]
fn display_and_from_str_roundtrip() {
    let email = EmailAddress::from_str("  User.Name+Tag@Example.COM ").unwrap();
    assert_eq!(email.to_string(), "User.Name+Tag@example.com");
    assert_eq!(email.original(), email.to_string());
    let reparsed = parse(&email.to_string());
    assert_eq!(reparsed, email);
}

#[test]
fn local_and_address_length_boundaries() {
    let local64 = "a".repeat(64);
    let email = parse(&format!("{local64}@example.com"));
    assert_eq!(email.local().len(), 64);

    // 64-byte local + '@' + 189-byte domain = 254 bytes: allowed.
    let domain189 = format!(
        "{}.{}.{}.com",
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(57)
    );
    assert_eq!(domain189.len(), 189);
    let email = parse(&format!("{local64}@{domain189}"));
    assert_eq!(email.original().len(), 254);

    assert_eq!(
        parse_err(&format!("{}@example.com", "a".repeat(65))),
        EmailAddressError::LocalTooLong { length: 65 }
    );

    // 64-byte local + '@' + 190-byte valid domain = 255 bytes: too long.
    let domain190 = format!(
        "{}.{}.{}.com",
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(58)
    );
    assert_eq!(domain190.len(), 190);
    assert_eq!(
        parse_err(&format!("{local64}@{domain190}")),
        EmailAddressError::AddressTooLong { length: 255 }
    );
}

#[test]
fn empty_inputs() {
    assert_eq!(parse_err(""), EmailAddressError::Empty);
    assert_eq!(parse_err("   \t\n "), EmailAddressError::Empty);
}

#[test]
fn missing_and_multiple_at_signs() {
    assert_eq!(parse_err("user.example.com"), EmailAddressError::MissingAt);
    assert_eq!(parse_err("user"), EmailAddressError::MissingAt);
    assert_eq!(parse_err("a@b@example.com"), EmailAddressError::MultipleAt);
    assert_eq!(parse_err("a@b@c"), EmailAddressError::MultipleAt);
}

#[test]
fn display_names_comments_and_wrappers_are_invalid_format() {
    assert_eq!(
        parse_err("User Name <user@example.com>"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("<user@example.com>"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("user@example.com (Work)"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("us(er)@example.com"),
        EmailAddressError::InvalidFormat
    );
}

#[test]
fn inner_whitespace_and_control_characters_are_invalid_format() {
    assert_eq!(
        parse_err("user name@example.com"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("user@exa mple.com"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err(" user @example.com "),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("us\ter@example.com"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("us\ner@example.com"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("us\0er@example.com"),
        EmailAddressError::InvalidFormat
    );
}

#[test]
fn empty_local_or_domain() {
    assert_eq!(parse_err("@example.com"), EmailAddressError::EmptyLocal);
    assert_eq!(parse_err("user@"), EmailAddressError::EmptyDomain);
}

#[test]
fn invalid_local_characters_and_dots() {
    for input in [
        "user,name@example.com",
        "\"john\"@example.com",
        "a..b@example.com",
        ".a@example.com",
        "a.@example.com",
        "a+b..c@example.com",
        "+tag@example.com",
        "user:pass@example.com",
        "user[tag]@example.com",
    ] {
        assert_eq!(
            parse_err(input),
            EmailAddressError::InvalidLocal,
            "input {input}"
        );
    }
}

#[test]
fn quoted_local_with_space_is_rejected() {
    // Spaces are rejected before local validation, so a quoted local with a
    // space is InvalidFormat; without a space it is InvalidLocal.
    assert_eq!(
        parse_err("\"john doe\"@example.com"),
        EmailAddressError::InvalidFormat
    );
    assert_eq!(
        parse_err("\"john\"@example.com"),
        EmailAddressError::InvalidLocal
    );
}

#[test]
fn non_ascii_domains_are_rejected() {
    assert_eq!(
        parse_err("user@exämple.com"),
        EmailAddressError::NonAsciiDomain
    );
    assert_eq!(parse_err("user@例え.jp"), EmailAddressError::NonAsciiDomain);
}

#[test]
fn domain_too_long() {
    let labels = format!(
        "{}.{}.{}.{}",
        "a".repeat(63),
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(63)
    );
    assert_eq!(labels.len(), 255);
    assert_eq!(
        parse_err(&format!("u@{labels}")),
        EmailAddressError::DomainTooLong { length: 255 }
    );
}

#[test]
fn malformed_domains() {
    let label64 = format!("{}.com", "a".repeat(64));
    let cases = [
        "user@localhost".to_owned(),
        "user@example".to_owned(),
        "user@.example.com".to_owned(),
        "user@example..com".to_owned(),
        "user@example.com.".to_owned(),
        "user@-example.com".to_owned(),
        "user@example-.com".to_owned(),
        "user@exa_mple.com".to_owned(),
        "user@exa mple.com".to_owned(),
        format!("user@{label64}"),
    ];
    for input in cases {
        let err = parse_err(&input);
        assert!(
            matches!(
                err,
                EmailAddressError::InvalidDomain(_) | EmailAddressError::InvalidFormat
            ),
            "input {input} produced {err:?}"
        );
    }

    // The label-too-long case is specifically InvalidDomain.
    assert!(matches!(
        parse_err(&format!("user@{label64}")),
        EmailAddressError::InvalidDomain(_)
    ));
}

#[test]
fn invalid_tlds() {
    for input in [
        "user@example.c",
        "user@example.12",
        "user@example.c0m",
        "user@127.0.0.1",
        "user@example.c-m",
    ] {
        let err = parse_err(input);
        assert!(
            matches!(err, EmailAddressError::InvalidTld(_)),
            "input {input} produced {err:?}"
        );
    }
}

#[test]
fn error_display_and_std_error_impl() {
    let err = parse_err("user@localhost");
    assert!(!err.to_string().is_empty());
    assert!(err.to_string().contains("domain"));
    let dynamic: &dyn std::error::Error = &err;
    assert!(!dynamic.to_string().is_empty());
    assert_eq!(
        parse_err("user.exampl.com").to_string(),
        "email address is missing '@'"
    );
}

#[test]
fn unicode_local_length_is_measured_in_utf8_bytes() {
    let local32 = "é".repeat(32);
    let email = parse(&format!("{local32}@example.com"));
    assert_eq!(email.local().len(), 64);
    assert_eq!(
        parse_err(&format!("{}@example.com", "é".repeat(33))),
        EmailAddressError::LocalTooLong { length: 66 }
    );
    assert!(matches!(
        parse_err("user@localhost"),
        EmailAddressError::InvalidDomain(_)
    ));
}
