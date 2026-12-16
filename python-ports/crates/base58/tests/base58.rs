use base58::{
    decode, decode_with_alphabet, encode, encode_with_alphabet, is_valid, Base58Error,
    BITCOIN_ALPHABET,
};

#[test]
fn bitcoin_reference_vectors() {
    assert_eq!(encode(b""), "");
    assert_eq!(decode("").unwrap(), Vec::<u8>::new());
    assert_eq!(encode(b"hello world"), "StV1DL6CwTryKyV");
    assert_eq!(decode("StV1DL6CwTryKyV").unwrap(), b"hello world");
    assert_eq!(encode(b"Hello World"), "JxF12TrwUP45BMd");
    assert_eq!(decode("JxF12TrwUP45BMd").unwrap(), b"Hello World");
    assert_eq!(encode(b"abc"), "ZiCa");
}

#[test]
fn all_byte_values_roundtrip() {
    let all: Vec<u8> = (0u8..=255).collect();
    let encoded = encode(&all);
    assert_eq!(decode(&encoded).unwrap(), all);
    let zeros = vec![0u8; 40];
    assert_eq!(encode(&zeros), "1".repeat(40));
    assert_eq!(decode(&"1".repeat(40)).unwrap(), zeros);
}

#[test]
fn leading_zero_bytes_map_to_leading_ones() {
    assert_eq!(encode(&[0, 0, 1]), "112");
    assert_eq!(decode("112").unwrap(), vec![0, 0, 1]);
    assert_eq!(encode(&[0, 0, 0]), "111");
    assert_eq!(decode("111").unwrap(), vec![0, 0, 0]);
    assert_eq!(encode(&[0, 1, 2]), "15T");
    assert_eq!(decode("15T").unwrap(), vec![0, 1, 2]);
}

#[test]
fn invalid_characters_report_position() {
    assert_eq!(
        decode("0"),
        Err(Base58Error::InvalidCharacter {
            character: '0',
            index: 0
        })
    );
    assert_eq!(
        decode("StV0"),
        Err(Base58Error::InvalidCharacter {
            character: '0',
            index: 3
        })
    );
    assert_eq!(
        decode("abcO"),
        Err(Base58Error::InvalidCharacter {
            character: 'O',
            index: 3
        })
    );
    assert_eq!(
        decode("abc "),
        Err(Base58Error::InvalidCharacter {
            character: ' ',
            index: 3
        })
    );
    assert_eq!(
        decode("é1"),
        Err(Base58Error::InvalidCharacter {
            character: 'é',
            index: 0
        })
    );
    assert!(!is_valid("0OIl"));
    assert!(is_valid("StV1DL6CwTryKyV"));
    assert!(is_valid("112"));
}

#[test]
fn custom_alphabet_roundtrip_and_difference() {
    let ripple = "rpshnaf39wBUDNEGHJKLM4PQRST7VWXYZ2bcdeCg65jkm8oFqi1tuvAxyz";
    let encoded = encode_with_alphabet(b"hello world", ripple).unwrap();
    assert_ne!(encoded, encode(b"hello world"));
    assert_eq!(
        decode_with_alphabet(&encoded, ripple).unwrap(),
        b"hello world"
    );
    let zeros = encode_with_alphabet(&[0, 0, 5], ripple).unwrap();
    assert!(zeros.starts_with("rr"));
    assert_eq!(decode_with_alphabet(&zeros, ripple).unwrap(), vec![0, 0, 5]);
}

#[test]
fn alphabet_validation_errors() {
    assert!(matches!(
        encode_with_alphabet(b"x", "a"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        encode_with_alphabet(b"x", ""),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        encode_with_alphabet(b"x", "aba"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        encode_with_alphabet(b"x", "ab c"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        encode_with_alphabet(b"x", "ab\n"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        encode_with_alphabet(b"x", "aé"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(matches!(
        decode_with_alphabet("a", "a"),
        Err(Base58Error::InvalidAlphabet(_))
    ));
    assert!(format!("{}", Base58Error::InvalidAlphabet("bad".into())).contains("bad"));
}

#[test]
fn large_leading_zeros_and_binary_inputs_roundtrip() {
    let input = vec![0, 0, 0, 255, 0, 128, 1, 0];
    let encoded = encode(&input);
    assert!(encoded.starts_with("111"));
    assert_eq!(decode(&encoded).unwrap(), input);
    assert_eq!(BITCOIN_ALPHABET.chars().count(), 58);
}
