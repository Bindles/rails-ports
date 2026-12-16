use nanoid::{
    format_custom, nanoid, nanoid_custom, nanoid_with_size, NanoidError, DEFAULT_ALPHABET,
    DEFAULT_SIZE,
};

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn default_constants() {
    assert_eq!(DEFAULT_SIZE, 21);
    let chars: Vec<char> = DEFAULT_ALPHABET.chars().collect();
    assert_eq!(chars.len(), 64);
    let mut unique = chars.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 64);
    assert_eq!(
        DEFAULT_ALPHABET,
        "_-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
    );
    assert!(DEFAULT_ALPHABET.starts_with("_-0123456789"));
    assert!(DEFAULT_ALPHABET.ends_with("ABCDEFGHIJKLMNOPQRSTUVWXYZ"));
}

#[test]
fn format_custom_maps_bytes_to_default_alphabet() {
    // 64-character alphabet: the mask is 63 and every byte is accepted.
    assert_eq!(
        format_custom(DEFAULT_ALPHABET, 4, &[0, 1, 2, 63]).unwrap(),
        "_-0Z"
    );
    assert_eq!(format_custom(DEFAULT_ALPHABET, 2, &[62, 63]).unwrap(), "YZ");
    assert_eq!(format_custom(DEFAULT_ALPHABET, 1, &[2]).unwrap(), "0");
    assert_eq!(
        format_custom(DEFAULT_ALPHABET, 3, &[11, 12, 37]).unwrap(),
        "9az"
    );
    // Extra bytes after reaching size are ignored.
    assert_eq!(
        format_custom(DEFAULT_ALPHABET, 2, &[0, 1, 2, 3]).unwrap(),
        "_-"
    );
}

#[test]
fn format_custom_applies_mask_and_skips_out_of_range_indices() {
    // Alphabet of 3 characters: next power of two is 4, mask is 3.
    assert_eq!(format_custom("abc", 4, &[0, 1, 2, 3, 0]).unwrap(), "abca");
    assert_eq!(format_custom("abc", 3, &[0, 1, 2, 3, 0]).unwrap(), "abc");
    assert_eq!(format_custom("abc", 3, &[3, 7, 0, 1, 3, 2]).unwrap(), "abc");
    // Alphabet of 10 characters: next power of two is 16, mask is 15.
    assert_eq!(
        format_custom("0123456789", 3, &[0, 9, 10, 15, 1]).unwrap(),
        "091"
    );
    // Alphabet of 5 characters: next power of two is 8, mask is 7.
    assert_eq!(
        format_custom("abcde", 5, &[0, 1, 2, 3, 4]).unwrap(),
        "abcde"
    );
    assert_eq!(format_custom("abcde", 1, &[5, 6, 7, 4]).unwrap(), "e");
    // Alphabet of 33 characters: mask 63, bytes 33..=63 are rejected.
    let alpha33: String = ('a'..='z').chain('A'..='G').collect();
    assert_eq!(alpha33.chars().count(), 33);
    assert_eq!(format_custom(&alpha33, 2, &[32, 33, 63, 0]).unwrap(), "Ga");
}

#[test]
fn format_custom_power_of_two_boundaries() {
    // 2 characters: mask 1, so bytes 0..=3 map to indices 0 and 1.
    assert_eq!(format_custom("ab", 4, &[0, 1, 2, 3]).unwrap(), "abab");
    // 4 characters: mask 3, every 2-bit value is valid.
    assert_eq!(format_custom("abcd", 4, &[0, 1, 2, 3]).unwrap(), "abcd");
    // 16 characters: mask 15.
    let hex = "0123456789abcdef";
    assert_eq!(format_custom(hex, 4, &[0, 1, 15, 10]).unwrap(), "01fa");
    // 57 characters (above 32): mask 63, indices 57..=63 are rejected.
    let alpha57 = "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    assert_eq!(alpha57.chars().count(), 57);
    assert_eq!(format_custom(alpha57, 2, &[56, 57, 63, 0]).unwrap(), "z2");
}

#[test]
fn format_custom_returns_not_enough_random_bytes() {
    assert_eq!(
        format_custom("abc", 3, &[0, 1]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    assert_eq!(
        format_custom("abc", 1, &[3, 7]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    assert_eq!(
        format_custom("0123456789", 3, &[0, 10, 15]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    assert_eq!(
        format_custom(DEFAULT_ALPHABET, 1, &[]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    assert_eq!(
        format_custom("abcde", 2, &[5, 6, 7, 0]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
}

#[test]
fn format_custom_empty_alphabet_and_zero_size() {
    assert_eq!(format_custom("", 0, &[]), Err(NanoidError::EmptyAlphabet));
    assert_eq!(
        format_custom("", 5, &[1, 2, 3]),
        Err(NanoidError::EmptyAlphabet)
    );
    assert_eq!(format_custom("abc", 0, &[]), Ok(String::new()));
    assert_eq!(format_custom("abc", 0, &[0, 1]), Ok(String::new()));
    assert_eq!(nanoid_custom("", 0), Err(NanoidError::EmptyAlphabet));
    assert_eq!(nanoid_custom("abc", 0), Ok(String::new()));
    assert_eq!(nanoid_with_size(0), "");
}

#[test]
fn format_custom_single_character_alphabet() {
    assert_eq!(format_custom("x", 2, &[255, 7]).unwrap(), "xx");
    assert_eq!(format_custom("x", 1, &[128]).unwrap(), "x");
    assert_eq!(
        format_custom("x", 2, &[128]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
}

#[test]
fn format_custom_unicode_alphabet_uses_character_positions() {
    // Three multi-byte characters: indices 0, 1, 2 and rejections at index 3.
    assert_eq!(format_custom("αβγ", 3, &[2, 7, 1, 0]).unwrap(), "γβα");
    assert_eq!(format_custom("αβγ", 1, &[2]).unwrap(), "γ");
    assert_eq!(
        format_custom("αβγ", 4, &[2, 7, 1, 0]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    assert_eq!(format_custom("é", 3, &[1, 2, 3]).unwrap(), "ééé");
    // A 5-character unicode alphabet: mask 7, indices 5..=7 rejected.
    assert_eq!(format_custom("αβγδε", 1, &[4, 5, 6, 7]).unwrap(), "ε");
    assert_eq!(
        format_custom("αβγδε", 2, &[4, 5, 6, 7]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
}

#[test]
fn nanoid_uses_default_size_and_alphabet() {
    let id = nanoid();
    assert_eq!(id.chars().count(), 21);
    assert_eq!(id.len(), 21);
    assert!(id.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
    let other = nanoid();
    assert_ne!(id, other);
}

#[test]
fn nanoid_with_size_lengths_and_membership() {
    for size in [1usize, 2, 8, 21, 64, 500] {
        let id = nanoid_with_size(size);
        assert_eq!(id.chars().count(), size);
        assert_eq!(id.len(), size);
        assert!(id.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
    }
    let a = nanoid_with_size(16);
    let b = nanoid_with_size(16);
    assert_ne!(a, b);
}

#[test]
fn nanoid_custom_alphabets() {
    let digits = nanoid_custom("0123456789", 50).unwrap();
    assert_eq!(digits.len(), 50);
    assert!(digits.chars().all(|c| c.is_ascii_digit()));

    let binary = nanoid_custom("01", 200).unwrap();
    assert_eq!(binary.len(), 200);
    assert!(binary.chars().all(|c| c == '0' || c == '1'));

    let alpha57 = "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let id = nanoid_custom(alpha57, 22).unwrap();
    assert_eq!(id.chars().count(), 22);
    assert!(id.chars().all(|c| alpha57.contains(c)));

    let unicode = "αβγδαβγδ".chars().take(5).collect::<String>();
    assert_eq!(unicode.chars().count(), 5);
    let id = nanoid_custom(&unicode, 12).unwrap();
    assert_eq!(id.chars().count(), 12);
    assert!(id.chars().all(|c| unicode.contains(c)));

    assert_eq!(nanoid_custom("x", 7).unwrap(), "xxxxxxx");
    assert_eq!(nanoid_custom(DEFAULT_ALPHABET, 0).unwrap(), "");
    assert_eq!(nanoid_custom("", 5), Err(NanoidError::EmptyAlphabet));
}

#[test]
fn nanoid_custom_covers_alphabet_and_sizes() {
    let id = nanoid_custom(DEFAULT_ALPHABET, 1000).unwrap();
    assert_eq!(id.len(), 1000);
    let mut distinct: Vec<char> = id.chars().collect();
    distinct.sort_unstable();
    distinct.dedup();
    // With 1000 draws over 64 characters, seeing fewer than 20 distinct
    // characters has negligible probability.
    assert!(
        distinct.len() >= 20,
        "only {} distinct characters",
        distinct.len()
    );

    let big = nanoid_custom(DEFAULT_ALPHABET, 10_000).unwrap();
    assert_eq!(big.len(), 10_000);
    assert!(big.chars().all(|c| DEFAULT_ALPHABET.contains(c)));
}

#[test]
fn errors_display_and_trait() {
    assert_error_trait::<NanoidError>();
    assert_eq!(
        NanoidError::EmptyAlphabet.to_string(),
        "alphabet must not be empty"
    );
    assert_eq!(
        NanoidError::NotEnoughRandomBytes.to_string(),
        "not enough random bytes to produce the requested id"
    );
    assert_ne!(
        NanoidError::EmptyAlphabet,
        NanoidError::NotEnoughRandomBytes
    );
    let err = format_custom("", 1, &[0]).unwrap_err();
    assert_eq!(err, NanoidError::EmptyAlphabet);
}

#[test]
fn format_custom_rejection_runs_early_stop_and_exhaustion() {
    // Alphabet of 3 uses mask 3; bytes 3 and 255 are rejected.
    assert_eq!(format_custom("abc", 2, &[3, 255, 0, 1, 2]).unwrap(), "ab");
    assert_eq!(
        format_custom("abc", 2, &[3, 255, 0]),
        Err(NanoidError::NotEnoughRandomBytes)
    );
    // Size zero succeeds without consuming bytes, except for an empty alphabet.
    assert_eq!(format_custom("abc", 0, &[]).unwrap(), "");
    assert_eq!(format_custom("abc", 0, &[3, 255]).unwrap(), "");
    assert_eq!(format_custom("", 0, &[0]), Err(NanoidError::EmptyAlphabet));
    // One-character alphabet accepts every byte.
    assert_eq!(
        format_custom("x", 5, &[0, 127, 255, 128, 1]).unwrap(),
        "xxxxx"
    );
    // ASCII fast path handles every byte value for the default 64-char alphabet.
    let all: Vec<u8> = (0u8..=255).collect();
    let rendered = format_custom(DEFAULT_ALPHABET, 256, &all).unwrap();
    assert_eq!(rendered.len(), 256);
    for byte in 0u8..=255 {
        assert_eq!(
            rendered.as_bytes()[usize::from(byte)],
            DEFAULT_ALPHABET.as_bytes()[usize::from(byte) & 63]
        );
    }
    // Non-ASCII alphabet preserves characters and counts scalar values.
    let unicode = "aéβ😀";
    assert_eq!(
        format_custom(unicode, 4, &[0, 1, 2, 3, 63, 0]).unwrap(),
        "aéβ😀"
    );
    // For alphabets longer than 256, byte values only reach the first 256 entries.
    let long: String = (0u32..300)
        .map(|index| char::from_u32(0x100 + index).unwrap())
        .collect();
    let produced = format_custom(&long, 1, &[255]).unwrap();
    assert_eq!(produced, char::from_u32(0x1ff).unwrap().to_string());
}
