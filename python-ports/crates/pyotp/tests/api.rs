use pyotp::{random_base32, Algorithm, Hotp, PyotpError, Totp};

/// Base32 of "Hello!".
const SECRET: &str = "JBSWY3DPEE";

fn assert_error_type<T: std::error::Error>() {}

#[test]
fn error_type_implements_std_error() {
    assert_error_type::<PyotpError>();
}

#[test]
fn base32_secret_is_normalized() {
    let variants = [
        "jbsw y3dp ee======",
        "  JBSW Y3DP\tEE \n",
        "JBSWY3DPEE",
        "jbswy3dpee",
        "==JBSWY3DPEE==",
        "JBSW  Y3DP   EE",
    ];
    for variant in variants {
        let totp = Totp::new(variant).unwrap();
        assert_eq!(totp.secret(), SECRET, "variant {variant:?}");
        assert_eq!(totp.at(0), "914136");
        let hotp = Hotp::new(variant).unwrap();
        assert_eq!(hotp.secret(), SECRET);
        assert_eq!(hotp.at(0), "914136");
    }
}

#[test]
fn base32_accepts_lengths_with_one_to_four_leftover_bits() {
    // 2, 4, 5, 7 and 8 characters leave 2, 4, 1, 3 and 0 bits over.
    for secret in ["AB", "ABCD", "ABCDE", "ABCDEFG", "ABCDEFGH", "MZXW6"] {
        let totp = Totp::new(secret).unwrap();
        assert_eq!(totp.secret(), secret);
        assert_eq!(totp.at(0).len(), 6);
        assert!(Hotp::new(secret).is_ok());
    }
    // 3 characters decode to one byte with seven bits left over.
    assert!(matches!(
        Totp::new("ABC"),
        Err(PyotpError::InvalidBase32(_))
    ));
}

#[test]
fn invalid_secrets_return_invalid_base32() {
    let bad_inputs = [
        "",
        "   ",
        "====",
        "= = =",
        "\t\n",
        "A",
        "ABC",
        "ABCDEF",
        "ABC1",
        "ABC0",
        "ABC8",
        "ABC!",
        "ÄBC",
        "JBSW-Y3DP",
        "JBSWY3DP_EE",
    ];
    for bad in bad_inputs {
        let err = Totp::new(bad).unwrap_err();
        assert!(
            matches!(err, PyotpError::InvalidBase32(_)),
            "input {bad:?} gave {err:?}"
        );
        let hotp_err = Hotp::new(bad).unwrap_err();
        assert!(
            matches!(hotp_err, PyotpError::InvalidBase32(_)),
            "input {bad:?} gave {hotp_err:?}"
        );
    }

    let err = Totp::new("ABC!").unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid base32 secret: invalid character '!'"
    );
    let err = Totp::new("").unwrap_err();
    assert!(err.to_string().contains("empty"));
    let err = Totp::new("A").unwrap_err();
    assert!(err.to_string().contains("truncated"));
    match Totp::new("ABC").unwrap_err() {
        PyotpError::InvalidBase32(reason) => assert!(reason.contains("truncated")),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn totp_builder_validates_digits() {
    for digits in [0u32, 1, 5, 11, 12, 100, u32::MAX] {
        assert_eq!(
            Totp::builder(SECRET).digits(digits).build().unwrap_err(),
            PyotpError::InvalidDigits(digits)
        );
        assert_eq!(
            Hotp::builder(SECRET).digits(digits).build().unwrap_err(),
            PyotpError::InvalidDigits(digits)
        );
    }
    assert_eq!(
        PyotpError::InvalidDigits(5).to_string(),
        "invalid number of digits: 5 (must be 6 to 10)"
    );

    for digits in 6..=10u32 {
        let totp = Totp::builder(SECRET).digits(digits).build().unwrap();
        assert_eq!(totp.digits(), digits);
        let code = totp.at(0);
        assert_eq!(code.len(), digits as usize);
        assert!(code.bytes().all(|b| b.is_ascii_digit()));
        assert!(totp.verify(&code, 0));

        let hotp = Hotp::builder(SECRET).digits(digits).build().unwrap();
        let code = hotp.at(0);
        assert_eq!(code.len(), digits as usize);
        assert!(hotp.verify(&code, 0));
    }
}

#[test]
fn builders_validate_period_and_secret() {
    let err = Totp::builder(SECRET).interval(0).build().unwrap_err();
    assert_eq!(err, PyotpError::InvalidPeriod(0));
    assert_eq!(
        err.to_string(),
        "invalid time period: 0 (must be at least 1 second)"
    );

    let one_second = Totp::builder(SECRET).interval(1).build().unwrap();
    assert_eq!(one_second.interval(), 1);
    assert_eq!(one_second.at(0), "914136");
    assert_eq!(one_second.at(1), "945916");

    let huge = Totp::builder(SECRET).interval(u64::MAX).build().unwrap();
    assert_eq!(huge.interval(), u64::MAX);
    assert_eq!(huge.at(12_345), "914136");
    assert_eq!(huge.at(u64::MAX), "945916");

    assert!(matches!(
        Totp::builder("not-base32!").build(),
        Err(PyotpError::InvalidBase32(_))
    ));
    assert!(matches!(
        Hotp::builder("not-base32!").build(),
        Err(PyotpError::InvalidBase32(_))
    ));

    // Documented validation order: digits, interval, secret.
    assert_eq!(
        Totp::builder("not-base32!").digits(4).build().unwrap_err(),
        PyotpError::InvalidDigits(4)
    );
    assert_eq!(
        Totp::builder("not-base32!")
            .interval(0)
            .build()
            .unwrap_err(),
        PyotpError::InvalidPeriod(0)
    );
    assert_eq!(
        Hotp::builder("not-base32!").digits(12).build().unwrap_err(),
        PyotpError::InvalidDigits(12)
    );
}

#[test]
fn defaults_and_accessors() {
    let totp = Totp::new(SECRET).unwrap();
    assert_eq!(totp.digits(), 6);
    assert_eq!(totp.interval(), 30);
    assert_eq!(totp.algorithm(), Algorithm::Sha1);
    assert_eq!(totp.secret(), SECRET);

    let custom = Totp::builder(SECRET)
        .digits(8)
        .interval(60)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(custom.digits(), 8);
    assert_eq!(custom.interval(), 60);
    assert_eq!(custom.algorithm(), Algorithm::Sha512);
    assert_eq!(custom.secret(), SECRET);
    assert_ne!(custom, totp);

    let hotp = Hotp::new(SECRET).unwrap();
    assert_eq!(hotp.digits(), 6);
    assert_eq!(hotp.algorithm(), Algorithm::Sha1);
    assert_eq!(hotp.secret(), SECRET);

    let hotp_custom = Hotp::builder(SECRET)
        .digits(9)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(hotp_custom.digits(), 9);
    assert_eq!(hotp_custom.algorithm(), Algorithm::Sha256);
    assert_eq!(hotp_custom.secret(), SECRET);

    assert_eq!(Algorithm::Sha1.name(), "SHA1");
    assert_eq!(Algorithm::Sha256.name(), "SHA256");
    assert_eq!(Algorithm::Sha512.name(), "SHA512");
}

#[test]
fn totp_verify_accepts_only_exact_fresh_codes() {
    let totp = Totp::new(SECRET).unwrap();
    // The time step is 30 seconds: counter 0 covers 0..=29, counter 1 30..=59.
    assert!(totp.verify("914136", 0));
    assert!(totp.verify("914136", 29));
    assert!(!totp.verify("914136", 30));
    assert!(totp.verify("945916", 30));
    assert!(totp.verify("945916", 59));
    assert!(!totp.verify("945916", 0));
    assert!(!totp.verify("945916", 60));

    // Surrounding whitespace is trimmed.
    assert!(totp.verify(" 914136 ", 0));
    assert!(totp.verify("\t914136\n", 0));
    assert!(totp.verify("\r\n 945916\t", 30));

    // Wrong content, wrong length, non-digits and interior whitespace fail.
    for bad in [
        "",
        " ",
        "914137",
        "945917",
        "91413",
        "9141360",
        "91413x",
        "x14136",
        "914 136",
        "+91413",
        "-14136",
        "914136914136",
        "９１４１３６",
    ] {
        assert!(!totp.verify(bad, 0), "code {bad:?} must fail");
    }

    // Custom digits: an 8-digit generator rejects the 6-digit suffix.
    let eight = Totp::builder(SECRET)
        .digits(8)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(eight.at(59), "39816591");
    assert!(eight.verify("39816591", 59));
    assert!(eight.verify(" 39816591\n", 59));
    assert!(!eight.verify("816591", 59));
    assert!(!eight.verify("39816591", 60));
    assert!(!eight.verify("3981659x", 59));
}

#[test]
fn hotp_verify_checks_code_shape_and_counter() {
    let hotp = Hotp::new("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ").unwrap();
    assert!(hotp.verify("755224", 0));
    assert!(hotp.verify(" 755224 ", 0));
    assert!(hotp.verify("\t520489\r\n", 9));
    assert!(!hotp.verify("755224", 1));
    assert!(!hotp.verify("287082", 0));
    assert!(!hotp.verify("755225", 0));
    assert!(!hotp.verify("75522", 0));
    assert!(!hotp.verify("7552240", 0));
    assert!(!hotp.verify("75522x", 0));
    assert!(!hotp.verify("", 0));
    assert!(!hotp.verify("   ", 0));

    let sha512 = Hotp::builder(SECRET)
        .digits(10)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(sha512.at(42), "1062105340");
    assert!(sha512.verify("1062105340", 42));
    assert!(!sha512.verify("1062105340", 0));
    assert!(!sha512.verify("062105340", 42));
    assert!(!sha512.verify("106210534x", 42));
}

#[test]
fn provisioning_uri_defaults() {
    let totp = Totp::new(SECRET).unwrap();
    assert_eq!(
        totp.provisioning_uri("alice@example.com", None),
        "otpauth://totp/alice%40example.com?secret=JBSWY3DPEE"
    );
    assert_eq!(
        totp.provisioning_uri("alice@example.com", Some("Acme")),
        "otpauth://totp/Acme%3Aalice%40example.com?secret=JBSWY3DPEE&issuer=Acme"
    );
    // An empty issuer is ignored in the label and in the query.
    assert_eq!(
        totp.provisioning_uri("alice", Some("")),
        "otpauth://totp/alice?secret=JBSWY3DPEE"
    );
    // The normalized secret is used even when the input was padded or lowercase.
    let padded = Totp::new("jbsw y3dp ee======").unwrap();
    assert_eq!(
        padded.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE"
    );
}

#[test]
fn provisioning_uri_parameter_order_and_omissions() {
    let totp = Totp::new(SECRET).unwrap();
    assert_eq!(
        totp.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE"
    );
    assert_eq!(
        totp.provisioning_uri("alice", Some("Acme")),
        "otpauth://totp/Acme%3Aalice?secret=JBSWY3DPEE&issuer=Acme"
    );

    let digits_only = Totp::builder(SECRET).digits(8).build().unwrap();
    assert_eq!(
        digits_only.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE&digits=8"
    );

    let period_only = Totp::builder(SECRET).interval(60).build().unwrap();
    assert_eq!(
        period_only.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE&period=60"
    );

    let sha256_only = Totp::builder(SECRET)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(
        sha256_only.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE&algorithm=SHA256"
    );

    let sha512_only = Totp::builder(SECRET)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(
        sha512_only.provisioning_uri("alice", None),
        "otpauth://totp/alice?secret=JBSWY3DPEE&algorithm=SHA512"
    );

    let full = Totp::builder(SECRET)
        .digits(8)
        .interval(60)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(
        full.provisioning_uri("alice", Some("Acme")),
        "otpauth://totp/Acme%3Aalice?secret=JBSWY3DPEE&issuer=Acme&algorithm=SHA256&digits=8&period=60"
    );

    let full512 = Totp::builder(SECRET)
        .digits(10)
        .interval(45)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(
        full512.provisioning_uri("bob", None),
        "otpauth://totp/bob?secret=JBSWY3DPEE&algorithm=SHA512&digits=10&period=45"
    );

    // Explicitly setting the default values still omits them.
    let explicit_defaults = Totp::builder(SECRET)
        .digits(6)
        .interval(30)
        .algorithm(Algorithm::Sha1)
        .build()
        .unwrap();
    assert_eq!(
        explicit_defaults.provisioning_uri("alice", Some("Acme")),
        "otpauth://totp/Acme%3Aalice?secret=JBSWY3DPEE&issuer=Acme"
    );
}

#[test]
fn provisioning_uri_percent_encoding() {
    let totp = Totp::new(SECRET).unwrap();

    // Unreserved characters A-Za-z0-9-_.~ pass through unchanged.
    assert_eq!(
        totp.provisioning_uri("aZ09-_.~", None),
        "otpauth://totp/aZ09-_.~?secret=JBSWY3DPEE"
    );

    // Spaces, slashes, plus, '?' and '=' in the name.
    assert_eq!(
        totp.provisioning_uri("Bob Smith/Dev+ops?x=1", None),
        "otpauth://totp/Bob%20Smith%2FDev%2Bops%3Fx%3D1?secret=JBSWY3DPEE"
    );

    // UTF-8 bytes are percent-encoded; ':' joins issuer and name as %3A.
    assert_eq!(
        totp.provisioning_uri("José", Some("R&D 100%")),
        "otpauth://totp/R%26D%20100%25%3AJos%C3%A9?secret=JBSWY3DPEE&issuer=R%26D%20100%25"
    );

    // Colon, '@' and quotes in the name.
    assert_eq!(
        totp.provisioning_uri("a:b@c\"d", None),
        "otpauth://totp/a%3Ab%40c%22d?secret=JBSWY3DPEE"
    );

    // The custom issuer is encoded in both label and query value.
    let eight = Totp::builder(SECRET).digits(8).build().unwrap();
    assert_eq!(
        eight.provisioning_uri("user name", Some("Big Corp/IT")),
        "otpauth://totp/Big%20Corp%2FIT%3Auser%20name?secret=JBSWY3DPEE&issuer=Big%20Corp%2FIT&digits=8"
    );
}

#[test]
fn random_base32_rejects_invalid_lengths() {
    assert_eq!(random_base32(0).unwrap_err(), PyotpError::InvalidLength);
    assert_eq!(random_base32(1025).unwrap_err(), PyotpError::InvalidLength);
    assert_eq!(
        random_base32(usize::MAX).unwrap_err(),
        PyotpError::InvalidLength
    );
    assert_eq!(
        PyotpError::InvalidLength.to_string(),
        "invalid length for random_base32 (must be 1 to 1024)"
    );
}

#[test]
fn random_base32_returns_requested_alphabet_characters() {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    for length in [1usize, 2, 3, 7, 16, 32, 33, 64, 100, 1024] {
        let secret = random_base32(length).unwrap();
        assert_eq!(secret.len(), length, "length {length}");
        assert!(
            secret.bytes().all(|byte| ALPHABET.contains(&byte)),
            "unexpected character in {secret:?}"
        );
    }
    let first = random_base32(32).unwrap();
    let second = random_base32(32).unwrap();
    assert_ne!(first, second);
    assert_eq!(random_base32(1024).unwrap().len(), 1024);
}

#[test]
fn random_base32_secrets_work_with_totp() {
    // Lengths whose base32 form has no truncated trailing group.
    for length in [2usize, 4, 5, 7, 8, 10, 15, 16, 20, 24, 32, 40, 64] {
        let secret = random_base32(length).unwrap();
        let totp = Totp::new(&secret).unwrap();
        let code = totp.at(1_700_000_000);
        assert_eq!(code.len(), 6);
        assert!(totp.verify(&code, 1_700_000_000));
    }

    // A one-character secret decodes to zero bytes and is rejected.
    let one = random_base32(1).unwrap();
    assert!(matches!(Totp::new(&one), Err(PyotpError::InvalidBase32(_))));
    // So is a three-character secret (truncated group).
    let three = random_base32(3).unwrap();
    assert!(matches!(
        Totp::new(&three),
        Err(PyotpError::InvalidBase32(_))
    ));
}

#[test]
fn unicode_surrounding_whitespace_is_trimmed_and_drift_window_works() {
    let totp = Totp::new(SECRET).unwrap();
    assert!(totp.verify("\u{00a0}914136\u{3000}", 0));
    assert!(!totp.verify("914\u{00a0}136", 0));

    // README drift-window pattern: check the current step and its neighbours.
    let now = 30u64;
    let step = totp.interval();
    let accepted = [-1i64, 0, 1].iter().any(|offset| {
        let time = if *offset < 0 {
            now.saturating_sub(step)
        } else {
            now + step * (*offset as u64)
        };
        totp.verify("914136", time)
    });
    assert!(
        accepted,
        "code from the previous step is accepted inside the window"
    );
    assert!(!totp.verify("914136", now));
}
