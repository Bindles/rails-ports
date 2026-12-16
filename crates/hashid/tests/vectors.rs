//! Reference vectors from the official Hashids implementations
//! (hashids.js v2.3.0 test suite and BigInt output) plus edge cases.

use hashid::{Hashids, HashidsError};

fn codec(salt: &str, min_length: usize, alphabet: &str) -> Hashids {
    Hashids::new(salt, min_length, alphabet).expect("valid codec parameters")
}

const CUSTOM_PARAMS_ALPHABET: &str = "xzal86grmb4jhysfoqp3we7291kuct5iv0nd";

/// Official hashids.js `default-params.test.ts` vectors (no salt, min 0,
/// default alphabet).
#[test]
fn official_default_params_vectors() {
    let hashids = codec("", 0, "");
    let vectors: &[(&str, &[u64])] = &[
        ("gY", &[0]),
        ("jR", &[1]),
        ("R8ZN0", &[928_728]),
        ("o2fXhV", &[1, 2, 3]),
        ("jRfMcP", &[1, 0, 0]),
        ("jQcMcW", &[0, 0, 1]),
        ("gYcxcr", &[0, 0, 0]),
        ("gLpmopgO6", &[1_000_000_000_000]),
        ("lEW77X7g527", &[9_007_199_254_740_991]),
        ("BrtltWt2tyt1tvt7tJt2t1tD", &[5; 12]),
        (
            "G6XOnGQgIpcVcXcqZ4B8Q8B9y",
            &[10_000_000_000, 0, 0, 0, 999_999_999_999_999],
        ),
        (
            "5KoLLVL49RLhYkppOplM6piwWNNANny8N",
            &[9_007_199_254_740_991; 3],
        ),
        (
            "BPg3Qx5f8VrvQkS16wpmwIgj9Q4Jsr93gqx",
            &[
                1_000_000_001,
                1_000_000_002,
                1_000_000_003,
                1_000_000_004,
                1_000_000_005,
            ],
        ),
        (
            "1wfphpilsMtNumCRFRHXIDSqT2UPcWf1hZi3s7tN",
            &[
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
            ],
        ),
    ];

    for (expected_id, numbers) in vectors {
        assert_eq!(
            hashids.encode(numbers).unwrap(),
            *expected_id,
            "encode {numbers:?}"
        );
        assert_eq!(
            hashids.decode(expected_id).unwrap(),
            *numbers,
            "decode {expected_id}"
        );
        let single = hashids.encode_one(numbers[0]).unwrap();
        assert_eq!(hashids.decode_one(&single).unwrap(), numbers[0]);
    }
}

/// Official hashids.js `custom-params.test.ts` vectors (salt
/// "this is my salt", min length 30, custom alphabet).
#[test]
fn official_custom_params_vectors() {
    let hashids = codec("this is my salt", 30, CUSTOM_PARAMS_ALPHABET);
    let vectors: &[(&str, &[u64])] = &[
        ("nej1m3d5a6yn875e7gr9kbwpqol02q", &[0]),
        ("dw1nqdp92yrajvl9v6k3gl5mb0o8ea", &[1]),
        ("onqr0bk58p642wldq14djmw21ygl39", &[928_728]),
        ("18apy3wlqkjvd5h1id7mn5ore2d06b", &[1, 2, 3]),
        ("o60edky1ng3vl9hbfavwr5pa2q8mb9", &[1, 0, 0]),
        ("o60edky1ng3vlqfbfp4wr5pa2q8mb9", &[0, 0, 1]),
        ("qek2a08gpl575efrfd7yomj9dwbr63", &[0, 0, 0]),
        ("m3d5a6yn875rae8y81a94gr9kbwpqo", &[1_000_000_000_000]),
        ("1q3y98ln48w96kpo0wgk314w5mak2d", &[9_007_199_254_740_991]),
        ("op7qrcdc3cgc2c0cbcrcoc5clce4d6", &[5; 12]),
        (
            "5430bd2jo0lxyfkfjfyojej5adqdy4",
            &[10_000_000_000, 0, 0, 0, 999_999_999_999_999],
        ),
        (
            "aa5kow86ano1pt3e1aqm239awkt9pk380w9l3q6",
            &[9_007_199_254_740_991; 3],
        ),
        (
            "mmmykr5nuaabgwnohmml6dakt00jmo3ainnpy2mk",
            &[
                1_000_000_001,
                1_000_000_002,
                1_000_000_003,
                1_000_000_004,
                1_000_000_005,
            ],
        ),
        (
            "w1hwinuwt1cbs6xwzafmhdinuotpcosrxaz0fahl",
            &[
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
            ],
        ),
    ];

    for (expected_id, numbers) in vectors {
        let id = hashids.encode(numbers).unwrap();
        assert_eq!(id, *expected_id, "encode {numbers:?}");
        assert!(id.chars().count() >= 30, "min length not enforced for {id}");
        assert_eq!(
            hashids.decode(expected_id).unwrap(),
            *numbers,
            "decode {expected_id}"
        );
    }
}

/// Salted vectors generated with hashids.js v2.3.0 (salt "this is my salt",
/// default min length and alphabet).
#[test]
fn salted_reference_vectors() {
    let hashids = codec("this is my salt", 0, "");
    let vectors: &[(&str, &[u64])] = &[
        ("5x", &[0]),
        ("NkK9", &[12345]),
        ("laHquq", &[1, 2, 3]),
        ("aBMswoO2UB3Sj", &[683, 94108, 123, 5]),
        ("yy5rrkrgDjr", &[9_007_199_254_740_991]),
        (
            "wN7yyQy4kxyhZ6QQYQRKoQh9766O6WBp6",
            &[9_007_199_254_740_991; 3],
        ),
        (
            "BaHXulhnt6c7IXT1C6sVFEi4fNSyUPHpu4hPtjcK",
            &[
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
            ],
        ),
        ("n6cLcQc1czcWcwcrczc6cack", &[5; 12]),
        (
            "RWykQX51CkUQUYUenYM6j6Mo7",
            &[10_000_000_000, 0, 0, 0, 999_999_999_999_999],
        ),
        (
            "nxKBEYvS1oe5yjunvjPzjsoa9JwpUbj857P",
            &[
                1_000_000_001,
                1_000_000_002,
                1_000_000_003,
                1_000_000_004,
                1_000_000_005,
            ],
        ),
    ];

    for (expected_id, numbers) in vectors {
        assert_eq!(
            hashids.encode(numbers).unwrap(),
            *expected_id,
            "encode {numbers:?}"
        );
        assert_eq!(
            hashids.decode(expected_id).unwrap(),
            *numbers,
            "decode {expected_id}"
        );
    }
}

/// Vectors with custom salts, including spaces, punctuation and emoji.
#[test]
fn salt_edge_vectors() {
    assert_eq!(codec("   ", 0, "").encode(&[1, 2, 3]).unwrap(), "r3tRCe");
    assert_eq!(
        codec(
            "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]",
            0,
            "",
        )
        .encode(&[1, 2, 3])
        .unwrap(),
        "wkHqf8"
    );
    assert_eq!(
        codec("`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]", 0, "")
            .encode(&[1, 2, 3])
            .unwrap(),
        "LdhdHy"
    );
    assert_eq!(
        codec("🤺👩‍🦳🛁👩🏻🦷🤦‍♂️🐁☝🏼✍🏾👉🏽🇸🇰❤️🍭", 0, "")
            .encode(&[1, 2, 3])
            .unwrap(),
        "vdCeT4"
    );
    assert_eq!(
        codec("this is my pepper", 0, "").encode(&[12345]).unwrap(),
        "ZqOB"
    );
    assert!(codec("this is my pepper", 0, "").decode("NkK9").is_err());
}

/// Minimum length padding vectors and boundaries.
#[test]
fn min_length_vectors() {
    let vectors: &[(usize, &str, u64)] = &[
        (4, "NkK9", 12345),
        (5, "0NkK9", 12345),
        (6, "0NkK9A", 12345),
        (7, "B0NkK9A", 12345),
        (8, "gB0NV05e", 1),
    ];
    for &(min_length, expected, number) in vectors {
        let hashids = codec("this is my salt", min_length, "");
        let id = hashids.encode_one(number).unwrap();
        assert_eq!(id, expected, "min {min_length} number {number}");
        assert!(id.chars().count() >= min_length);
        assert_eq!(hashids.decode_one(expected).unwrap(), number);
    }

    let hashids = codec("this is my salt", 16, "");
    let id = hashids.encode(&[1, 2, 3]).unwrap();
    assert_eq!(id, "b59LGlaHquq06Dml");
    assert_eq!(hashids.decode(&id).unwrap(), vec![1, 2, 3]);

    let hashids = codec("this is my salt", 30, "");
    let id = hashids.encode(&[45, 434, 1313, 99]).unwrap();
    assert_eq!(id, "woQ2vqjnG7nnhzEsDkiYadKa3O71br");
    assert_eq!(hashids.decode(&id).unwrap(), vec![45, 434, 1313, 99]);

    let hashids = codec("", 100, "");
    let id = hashids.encode_one(1).unwrap();
    assert_eq!(
        id,
        "7qgRLGgV6QYRoBlrkyXZ5A43v2KAyZnxO60XzkL39J4q2VolejRejNmGQBW71gPv58RYDMrpwEO8z9jD0MEmNJqK7nw1xWPpBxkm"
    );
    assert_eq!(id.chars().count(), 100);
    assert_eq!(hashids.decode_one(&id).unwrap(), 1);

    for min_length in [0usize, 1, 2, 10, 33, 999, 1000] {
        let hashids = codec("", min_length, "");
        let id = hashids.encode(&[1, 2, 3]).unwrap();
        assert!(id.chars().count() >= min_length, "min {min_length}");
        assert_eq!(hashids.decode(&id).unwrap(), vec![1, 2, 3]);
    }
}

/// Custom alphabet vectors (hashids.js output) and unicode alphabets.
#[test]
fn custom_alphabet_vectors() {
    assert_eq!(
        codec("this is my salt", 0, "0123456789abcdef")
            .encode_one(1_234_567)
            .unwrap(),
        "b332db5"
    );
    assert_eq!(
        codec("", 0, "0123456789uvwxyz").encode_one(12345).unwrap(),
        "v95w8x"
    );
    assert_eq!(
        codec("salt", 0, "abcdefghijkmnopqrstuvwxyzABCDEF")
            .encode(&[1, 2, 3])
            .unwrap(),
        "dDiotp"
    );
    // "Worst alphabet": 16 characters, 14 of which are separators.
    let worst = codec("", 0, "cCsSfFhHuUiItT01");
    let id = worst.encode(&[1, 2, 3]).unwrap();
    assert_eq!(id, "00h10i00");
    assert_eq!(worst.decode(&id).unwrap(), vec![1, 2, 3]);

    // Whitespace in the alphabet is removed before validation.
    let spaced = codec("", 0, "cCsSfFhH uUiItT01");
    let spaced_id = spaced.encode(&[1, 2, 3]).unwrap();
    assert_eq!(spaced_id, id);
    assert_eq!(spaced.decode(&spaced_id).unwrap(), vec![1, 2, 3]);

    let no_seps = codec("", 0, "abdegjklmnopqrvwxyzABDEGJKLMNOPQRVWXYZ1234567890");
    let id = no_seps.encode(&[1, 2, 3]).unwrap();
    assert_eq!(id, "GAbDdR");
    assert_eq!(no_seps.decode(&id).unwrap(), vec![1, 2, 3]);

    let emoji = codec("", 0, "😀😁😂🤣😃😄😅😆😉😊😋😎😍😘🥰😗😙😚");
    let id = emoji.encode(&[1, 2, 3]).unwrap();
    assert_eq!(id, "😘😆😁😗😂😍");
    assert_eq!(id.chars().count(), 6);
    assert_eq!(emoji.decode(&id).unwrap(), vec![1, 2, 3]);
    assert_eq!(
        emoji.decode_one(&id).unwrap_err(),
        HashidsError::InvalidHash
    );
}

/// BigInt vectors from hashids.js v2.3.0: values beyond 2^53 up to u64::MAX.
#[test]
fn u64_bigint_vectors() {
    let default = codec("", 0, "");
    let max_hash = default.encode_one(u64::MAX).unwrap();
    assert_eq!(max_hash, "AOo9Ql5nQR1VO");
    assert_eq!(default.decode_one(&max_hash).unwrap(), u64::MAX);

    let two_pow_63 = 9_223_372_036_854_775_808u64;
    let id = default.encode_one(two_pow_63).unwrap();
    assert_eq!(id, "qZ1QEvgn7JYg2");
    assert_eq!(default.decode_one(&id).unwrap(), two_pow_63);

    let salted = codec("this is my salt", 0, "");
    let numbers = [1u64, 9_007_199_254_740_993, u64::MAX];
    let id = salted.encode(&numbers).unwrap();
    assert_eq!(id, "g6Hyr77K7LRv4HgEPw1e3wpKmg");
    assert_eq!(salted.decode(&id).unwrap(), numbers);
}

/// Empty input, round trips for a range of values, and list shapes.
#[test]
fn round_trips() {
    let default = Hashids::default();
    assert_eq!(default.encode(&[]).unwrap(), "");
    assert_eq!(default.decode("").unwrap(), Vec::<u64>::new());
    assert!(default.decode_one("").is_err());

    let numbers: Vec<u64> = vec![
        0,
        1,
        2,
        7,
        8,
        9,
        10,
        41,
        42,
        99,
        100,
        255,
        256,
        1000,
        65535,
        65536,
        1_000_000,
        4_294_967_295,
        4_294_967_296,
        9_007_199_254_740_991,
        9_007_199_254_740_993,
        u64::MAX,
    ];
    for number in &numbers {
        let id = default.encode_one(*number).unwrap();
        assert_eq!(default.decode_one(&id).unwrap(), *number, "number {number}");
        assert!(!id.is_empty());
    }

    let hashids = codec("round trip salt", 12, "");
    let lists: &[&[u64]] = &[
        &[0],
        &[0, 0],
        &[1, 0],
        &[0, 1],
        &[123, 456, 789],
        &[u64::MAX, 0, u64::MAX],
        &[7, 7, 7, 7, 7, 7, 7, 7],
    ];
    for list in lists {
        let id = hashids.encode(list).unwrap();
        assert_eq!(hashids.decode(&id).unwrap(), *list, "list {list:?}");
    }

    // A single-element list encodes the same as encode_one and decodes with decode_one.
    let single = hashids.encode(&[42]).unwrap();
    assert_eq!(single, hashids.encode_one(42).unwrap());
    assert_eq!(hashids.decode_one(&single).unwrap(), 42);
}

/// Salt, minimum length and alphabet change the output and are required to decode.
#[test]
fn codec_settings_change_identity() {
    let plain = codec("", 0, "");
    let salted = codec("this is my salt", 0, "");
    let peppered = codec("this is my pepper", 0, "");
    let padded = codec("", 8, "");
    let custom = codec("", 0, "0123456789abcdefghijklmnop");

    let a = plain.encode_one(12345).unwrap();
    let b = salted.encode_one(12345).unwrap();
    assert_eq!(a, "j0gW");
    assert_eq!(b, "NkK9");
    assert_ne!(a, b);

    let c = peppered.encode_one(12345).unwrap();
    assert_eq!(c, "ZqOB");
    assert!(salted.decode(&c).is_err());
    assert!(peppered.decode(&b).is_err());

    let d = padded.encode_one(12345).unwrap();
    assert!(d.chars().count() >= 8);
    assert!(plain.decode(&d).is_err());

    let e = custom.encode_one(12345).unwrap();
    assert_ne!(e, a);
    assert!(plain.decode(&e).is_err());
    assert_eq!(custom.decode(&e).unwrap(), vec![12345]);

    // Determinism: the same codec settings always produce the same hash.
    assert_eq!(salted.encode(&[1, 2, 3]).unwrap(), "laHquq");
    assert_eq!(
        codec("this is my salt", 0, "").encode(&[1, 2, 3]).unwrap(),
        "laHquq"
    );
    // Clones keep the same settings.
    let cloned = salted.clone();
    assert_eq!(cloned.encode(&[1, 2, 3]).unwrap(), "laHquq");
    assert_eq!(cloned.decode("laHquq").unwrap(), vec![1, 2, 3]);
}

/// The inherent `default()` and the `Default` trait agree with empty arguments.
#[test]
fn default_constructors() {
    let inherent = Hashids::default();
    let trait_default = <Hashids as Default>::default();
    let explicit = codec("", 0, "");
    for hashids in [&inherent, &trait_default, &explicit] {
        assert_eq!(hashids.encode_one(12345).unwrap(), "j0gW");
        assert_eq!(hashids.encode(&[1, 2, 3]).unwrap(), "o2fXhV");
    }
}

/// Invalid or tampered hashes return `InvalidHash` and never panic.
#[test]
fn invalid_hashes() {
    let hashids = codec("this is my salt", 0, "");
    let valid = "NkK9";

    assert_eq!(
        hashids.decode("NkK9!").unwrap_err(),
        HashidsError::InvalidHash
    );
    assert_eq!(
        hashids.decode("NkK 9").unwrap_err(),
        HashidsError::InvalidHash
    );
    assert_eq!(
        hashids.decode("NkK9").unwrap(),
        vec![12345],
        "sanity check on the valid hash"
    );
    assert_eq!(
        hashids.decode("NkK9NkK9").unwrap_err(),
        HashidsError::InvalidHash
    );
    assert_eq!(
        hashids.decode("nKk9").unwrap_err(),
        HashidsError::InvalidHash
    );
    assert_eq!(hashids.decode("é").unwrap_err(), HashidsError::InvalidHash);

    // decode_one requires exactly one number.
    let list = hashids.encode(&[1, 2, 3]).unwrap();
    assert_eq!(list, "laHquq");
    assert_eq!(hashids.decode(&list).unwrap(), vec![1, 2, 3]);
    assert_eq!(
        hashids.decode_one(&list).unwrap_err(),
        HashidsError::InvalidHash
    );

    // Every single-character truncation or extension of a valid id must not
    // accidentally panic. Some altered strings can be valid ids for other
    // numbers; if they decode, re-encoding must round-trip.
    for candidate in [
        &valid[..1],
        &valid[..2],
        &valid[..3],
        "NkK9A",
        "ANkK9",
        "NkK9NkK9",
        "00h10i00",
        "j0gW",
    ] {
        if let Ok(numbers) = hashids.decode(candidate) {
            assert_eq!(hashids.encode(&numbers).unwrap(), candidate);
        }
    }

    // Flipping the first character of a valid id must not decode as tampered
    // data: either it is rejected or it is a valid id for other numbers whose
    // re-encode matches.
    for replacement in ['a', 'b', 'c', 'd', '1', '2', 'x', 'Z'] {
        let mut chars: Vec<char> = valid.chars().collect();
        chars[0] = replacement;
        let candidate: String = chars.into_iter().collect();
        if let Ok(numbers) = hashids.decode(&candidate) {
            assert_eq!(hashids.encode(&numbers).unwrap(), candidate);
        }
    }
}

/// Alphabet validation.
#[test]
fn invalid_alphabets() {
    // Too short (official bad-input test).
    let err = Hashids::new("", 0, "1234567890").unwrap_err();
    assert!(matches!(err, HashidsError::InvalidAlphabet(_)));
    assert!(err.to_string().contains("16"));
    assert!(Hashids::new("", 0, "abcdefghijklmno").is_err()); // 15 unique chars
    assert!(Hashids::new("", 0, "   ").is_err()); // whitespace removed -> 0 chars

    // Duplicate characters are rejected.
    let dup = Hashids::new("", 0, "abcdefghijklmnopqrstuvwxyza").unwrap_err();
    assert!(matches!(dup, HashidsError::InvalidAlphabet(_)));
    assert!(dup.to_string().contains("duplicate"));
    assert!(Hashids::new("", 0, "cCsSfFhHuUiItT0c").is_err());

    // Spaces are ignored, not an error, when enough characters remain.
    assert!(Hashids::new("", 0, "a cdefghijklmnopqrstuvwxyz").is_ok());
    let spaced = codec("", 0, "a cdefghijklmnopqrstuvwxyz");
    let tight = codec("", 0, "acdefghijklmnopqrstuvwxyz");
    assert_eq!(
        spaced.encode(&[4, 5, 6]).unwrap(),
        tight.encode(&[4, 5, 6]).unwrap()
    );

    // Exactly 16 unique characters is the minimum and works.
    let sixteen = codec("", 0, "abcdefghijklmnop");
    let id = sixteen.encode(&[1, 2, 3]).unwrap();
    assert_eq!(sixteen.decode(&id).unwrap(), vec![1, 2, 3]);

    // Long, punctuation-heavy and unicode alphabets are accepted.
    let punctuation = "`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]";
    assert!(Hashids::new("", 0, punctuation).is_ok());
    let with_digits = format!("{punctuation}abcdefghijklmnopqrstuvwxyz");
    assert!(Hashids::new("", 0, &with_digits).is_ok());

    // Empty alphabet means the default alphabet.
    assert_eq!(codec("", 0, "").encode(&[1, 2, 3]).unwrap(), "o2fXhV");
}

/// Error values expose useful Display text and implement std::error::Error.
#[test]
fn error_display_and_trait() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<HashidsError>();

    let alphabet = HashidsError::InvalidAlphabet("too short".to_string());
    assert_eq!(alphabet.to_string(), "invalid hashids alphabet: too short");
    assert_eq!(
        HashidsError::InvalidHash.to_string(),
        "invalid or tampered hashid"
    );
    // Clone + PartialEq + Eq + Debug are available.
    assert_eq!(alphabet.clone(), alphabet);
    assert!(format!("{:?}", HashidsError::InvalidHash).contains("InvalidHash"));
}

/// Minimum-length padding must not corrupt the round trip for many lengths
/// and list sizes, including alphabets with very few usable characters.
#[test]
fn padding_stress() {
    let cases: &[(&str, usize, &str, &[u64])] = &[
        ("", 0, "", &[0]),
        ("salt", 1, "", &[0, 0]),
        ("salt", 2, "", &[1, 0, 1]),
        ("salt", 3, "", &[u64::MAX]),
        ("salt", 4, "cCsSfFhHuUiItT01", &[9_999_999_999]),
        ("salt", 17, "abcdefghijklmnop", &[1, 2, 3, 4, 5]),
        ("salt", 31, "0123456789abcdef", &[0, 1, 2]),
        ("salt", 64, "", &[123_456_789_012_345]),
        ("long salt with spaces", 42, "", &[1, 2, 3, 4, 5, 6, 7, 8]),
    ];
    for &(salt, min_length, alphabet, numbers) in cases {
        let hashids = codec(salt, min_length, alphabet);
        let id = hashids.encode(numbers).unwrap();
        assert!(
            id.chars().count() >= min_length,
            "case {salt:?}/{min_length}/{alphabet:?}: {id}"
        );
        assert_eq!(hashids.decode(&id).unwrap(), numbers);
        for number in numbers {
            let one = hashids.encode_one(*number).unwrap();
            assert!(one.chars().count() >= min_length);
            assert_eq!(hashids.decode_one(&one).unwrap(), *number);
        }
    }
}

#[test]
fn empty_inputs_and_decode_one_validation() {
    let hashids = codec("", 0, "");
    assert_eq!(hashids.encode(&[]).unwrap(), "");
    assert_eq!(hashids.decode("").unwrap(), Vec::<u64>::new());
    assert_eq!(
        hashids.decode_one("").unwrap_err(),
        HashidsError::InvalidHash
    );

    let one = hashids.encode_one(42).unwrap();
    assert_eq!(hashids.decode_one(&one).unwrap(), 42);
    let many = hashids.encode(&[1, 2]).unwrap();
    assert_eq!(
        hashids.decode_one(&many).unwrap_err(),
        HashidsError::InvalidHash
    );
}
