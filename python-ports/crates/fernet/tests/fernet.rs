use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::{STANDARD, URL_SAFE, URL_SAFE_NO_PAD};
use base64::Engine as _;
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockDecryptMut, KeyIvInit};
use cbc::Decryptor;
use fernet::{decrypt_any_key, Fernet, FernetError};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Key bytes 0x00..=0x1f: signing key 0x00..=0x0f, encryption key 0x10..=0x1f.
const KEY_0_31: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";
/// Token produced by Python `cryptography` 50.0.2:
/// `Fernet(KEY_0_31).encrypt_at_time(b"hello fernet", 1_700_000_000)`.
const PYTHON_TOKEN: &str = "gAAAAABlU_EAX_iBsiPn1TpZA-Il7FSPVh-uVDyG2a7_omo4F_jSPGH8ghlMgL0fUSmx5xYF0M2gITGv14flWSdvwKPwJtoGiw==";
/// Deterministic token built independently with Python AES-CBC, PKCS#7 and
/// HMAC-SHA256: key KEY_0_31, timestamp 1_700_000_000, IV 0x00..=0x0f,
/// plaintext b"hello fernet".
const DETERMINISTIC_TOKEN: &str = "gAAAAABlU_EAAAECAwQFBgcICQoLDA0OD-N1ypyq0i61kiEg6FywqfLgsEx8vqMpBDw-eovd6yrPsEpUc6RTjtXh_3362dER4w==";
const DETERMINISTIC_TOKEN_UNPADDED: &str = "gAAAAABlU_EAAAECAwQFBgcICQoLDA0OD-N1ypyq0i61kiEg6FywqfLgsEx8vqMpBDw-eovd6yrPsEpUc6RTjtXh_3362dER4w";
const DETERMINISTIC_TS: u64 = 1_700_000_000;
const DETERMINISTIC_PLAINTEXT: &[u8] = b"hello fernet";
const DETERMINISTIC_TAG_HEX: &str =
    "e0b04c7cbea329043c3e7a8bddeb2acfb04a5473a4538ed5e1ff7dfad9d111e3";

fn key_bytes() -> [u8; 32] {
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = index as u8;
    }
    bytes
}

fn fernet_0_31() -> Fernet {
    Fernet::new(KEY_0_31).unwrap()
}

fn decode_token(token: &str) -> Vec<u8> {
    let unpadded = token.trim_end_matches('=');
    URL_SAFE_NO_PAD.decode(unpadded).unwrap()
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).unwrap();
    mac.update(data);
    let bytes = mac.finalize().into_bytes();
    let mut tag = [0u8; 32];
    tag.copy_from_slice(&bytes);
    tag
}

/// Builds a token with a chosen version, timestamp, IV and ciphertext, signed
/// with the signing key (bytes 0..16 of the test key) so only structure or
/// padding checks can reject it.
fn crafted_token(version: u8, timestamp: u64, iv: &[u8; 16], ciphertext: &[u8]) -> String {
    let keys = key_bytes();
    let mut raw = Vec::new();
    raw.push(version);
    raw.extend_from_slice(&timestamp.to_be_bytes());
    raw.extend_from_slice(iv);
    raw.extend_from_slice(ciphertext);
    let tag = hmac_sha256(&keys[..16], &raw);
    raw.extend_from_slice(&tag);
    URL_SAFE.encode(raw)
}

fn assert_error_traits<E: std::error::Error + Send + Sync + 'static>() {}
fn assert_send_sync<T: Send + Sync>() {}

// ---------------------------------------------------------------------------
// Keys
// ---------------------------------------------------------------------------

#[test]
fn test_key_constant_matches_bytes() {
    assert_eq!(KEY_0_31, URL_SAFE.encode(key_bytes()));
    let fernet = fernet_0_31();
    assert_eq!(format!("{fernet:?}"), "Fernet { .. }");
    assert_send_sync::<Fernet>();
    assert_error_traits::<FernetError>();
}

#[test]
fn key_parsing_accepts_padded_and_unpadded() {
    let padded = Fernet::new(KEY_0_31).unwrap();
    let unpadded_key = KEY_0_31.trim_end_matches('=');
    assert_eq!(unpadded_key.len(), 43);
    let unpadded = Fernet::new(unpadded_key).unwrap();

    let token = padded.encrypt_at(b"same key", 100).unwrap();
    assert_eq!(unpadded.decrypt(&token).unwrap(), b"same key");
    let token2 = unpadded.encrypt_at(b"same key", 100).unwrap();
    assert_eq!(padded.decrypt(&token2).unwrap(), b"same key");
}

#[test]
fn key_parsing_rejects_bad_keys() {
    let empty = Fernet::new("").unwrap_err();
    assert!(matches!(empty, FernetError::InvalidKey(_)));
    assert!(empty.to_string().contains("invalid Fernet key"));

    assert!(matches!(
        Fernet::new("not base64 !!"),
        Err(FernetError::InvalidKey(_))
    ));
    assert!(matches!(
        Fernet::new(&format!(" {KEY_0_31}")),
        Err(FernetError::InvalidKey(_))
    ));
    assert!(matches!(
        Fernet::new(&format!("{KEY_0_31}\n")),
        Err(FernetError::InvalidKey(_))
    ));

    // Wrong decoded lengths: 31, 33 and 24 bytes.
    let short = URL_SAFE.encode([0u8; 31]);
    let long = URL_SAFE.encode([0u8; 33]);
    let twenty_four = URL_SAFE.encode([0u8; 24]);
    for key in [&short, &long, &twenty_four] {
        let error = Fernet::new(key).unwrap_err();
        assert!(matches!(error, FernetError::InvalidKey(_)), "key {key}");
        assert!(error.to_string().contains("32 bytes"));
    }

    // Standard base64 (+ and /) is not URL-safe base64.
    let standard = STANDARD.encode([0xfb; 32]);
    assert!(standard.contains('+') || standard.contains('/'));
    assert!(matches!(
        Fernet::new(&standard),
        Err(FernetError::InvalidKey(_))
    ));

    // Over-padded input is rejected.
    assert!(matches!(
        Fernet::new(&format!("{KEY_0_31}=")),
        Err(FernetError::InvalidKey(_))
    ));
}

#[test]
fn generate_key_returns_padded_32_byte_keys() {
    let key = Fernet::generate_key().unwrap();
    assert_eq!(key.len(), 44);
    assert!(key.ends_with('='));
    assert!(key
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '='));
    let decoded = URL_SAFE.decode(&key).unwrap();
    assert_eq!(decoded.len(), 32);

    let fernet = Fernet::new(&key).unwrap();
    let token = fernet.encrypt_at(b"generated key", 1234).unwrap();
    assert_eq!(fernet.decrypt(&token).unwrap(), b"generated key");

    let other = Fernet::generate_key().unwrap();
    assert_ne!(key, other);
    let other_fernet = Fernet::new(&other).unwrap();
    assert_eq!(other_fernet.decrypt(&token), Err(FernetError::InvalidToken));
}

// ---------------------------------------------------------------------------
// Round trips and token layout
// ---------------------------------------------------------------------------

#[test]
fn roundtrip_arbitrary_lengths_and_binary_data() {
    let fernet = fernet_0_31();
    let ts = 1_700_000_123;
    for length in [
        0usize, 1, 2, 15, 16, 17, 31, 32, 33, 63, 64, 65, 1000, 65_537,
    ] {
        let data: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
        let token = fernet.encrypt_at(&data, ts).unwrap();
        assert_eq!(fernet.decrypt(&token).unwrap(), data, "length {length}");
        assert_eq!(
            fernet.decrypt_at(&token, None, 0).unwrap(),
            data,
            "length {length}"
        );
        assert_eq!(fernet.extract_timestamp(&token).unwrap(), ts);
    }

    // Every byte value and NUL bytes survive.
    let all_bytes: Vec<u8> = (0u8..=255).collect();
    let token = fernet.encrypt_at(&all_bytes, ts).unwrap();
    assert_eq!(fernet.decrypt(&token).unwrap(), all_bytes);
    let with_nuls = vec![0u8; 40];
    let token = fernet.encrypt_at(&with_nuls, ts).unwrap();
    assert_eq!(fernet.decrypt(&token).unwrap(), with_nuls);
}

#[test]
fn encryption_uses_a_fresh_random_iv_each_time() {
    let fernet = fernet_0_31();
    let first = fernet.encrypt_at(b"same plaintext", 500).unwrap();
    let second = fernet.encrypt_at(b"same plaintext", 500).unwrap();
    assert_ne!(first, second);
    assert_eq!(fernet.decrypt(&first).unwrap(), b"same plaintext");
    assert_eq!(fernet.decrypt(&second).unwrap(), b"same plaintext");

    let raw_first = decode_token(&first);
    let raw_second = decode_token(&second);
    // IV lives at bytes 9..25. Both IVs differ with overwhelming probability
    // and the ciphertext differs too.
    assert_ne!(&raw_first[9..25], &raw_second[9..25]);
    assert_ne!(
        &raw_first[25..raw_first.len() - 32],
        &raw_second[25..raw_second.len() - 32]
    );
}

#[test]
fn token_layout_matches_the_fernet_spec() {
    let fernet = fernet_0_31();
    let token = fernet
        .encrypt_at(DETERMINISTIC_PLAINTEXT, DETERMINISTIC_TS)
        .unwrap();

    // 12-byte plaintext -> one 16-byte padded block -> 57 + 16 = 73 raw bytes.
    // 73 mod 3 == 1, so the padded base64 string has two '=' characters.
    assert!(token.ends_with("=="));
    assert_eq!(token.len(), 100);
    assert!(token
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '='));
    assert!(!token[..token.len() - 2].contains('='));

    let raw = decode_token(&token);
    assert_eq!(raw.len(), 73);
    assert_eq!(raw[0], 0x80);
    assert_eq!(&raw[1..9], &DETERMINISTIC_TS.to_be_bytes());
    let iv: [u8; 16] = raw[9..25].try_into().unwrap();
    let ciphertext = &raw[25..41];
    let tag = &raw[41..73];
    assert_eq!(tag.len(), 32);

    // Independent check of the HMAC with the first 16 key bytes.
    let keys = key_bytes();
    let expected_tag = hmac_sha256(&keys[..16], &raw[..41]);
    assert_eq!(tag, expected_tag);
    assert_eq!(tag.len(), 32);

    // Independent check of the ciphertext with the last 16 key bytes.
    type Aes128CbcDec = Decryptor<aes::Aes128>;
    let decryptor = Aes128CbcDec::new_from_slices(&keys[16..], &iv).unwrap();
    let decrypted = decryptor
        .decrypt_padded_vec_mut::<Pkcs7>(ciphertext)
        .unwrap();
    assert_eq!(decrypted, DETERMINISTIC_PLAINTEXT);

    // The token IV is not the deterministic IV used by the fixed vector.
    let fixed_iv = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    assert_ne!(iv, fixed_iv);

    // The signing and encryption keys are distinct: swapping halves fails.
    let swapped = [&keys[16..], &keys[..16]].concat();
    let wrong = Fernet::new(&URL_SAFE.encode(swapped)).unwrap();
    assert_eq!(wrong.decrypt(&token), Err(FernetError::InvalidToken));
}

#[test]
fn token_base64_padding_follows_payload_length() {
    let fernet = fernet_0_31();
    // 0..=15 bytes -> 1 ciphertext block -> 73 raw bytes -> 2 padding chars.
    for length in [0usize, 1, 15] {
        let token = fernet.encrypt_at(&vec![b'a'; length], 1).unwrap();
        assert_eq!(token.len() % 4, 0);
        assert!(token.ends_with("=="), "length {length}");
    }
    // 16..=31 bytes -> 2 blocks -> 89 raw bytes -> 1 padding char.
    for length in [16usize, 31] {
        let token = fernet.encrypt_at(&vec![b'a'; length], 1).unwrap();
        assert_eq!(token.len() % 4, 0);
        assert!(
            token.ends_with('=') && !token.ends_with("=="),
            "length {length}"
        );
    }
    // 32..=47 bytes -> 3 blocks -> 105 raw bytes -> no padding.
    for length in [32usize, 47] {
        let token = fernet.encrypt_at(&vec![b'a'; length], 1).unwrap();
        assert_eq!(token.len() % 4, 0);
        assert!(!token.contains('='), "length {length}");
    }
}

// ---------------------------------------------------------------------------
// Interoperability with Python cryptography
// ---------------------------------------------------------------------------

#[test]
fn decrypts_python_cryptography_token() {
    let fernet = fernet_0_31();
    let raw = URL_SAFE.decode(PYTHON_TOKEN).unwrap();
    assert_eq!(raw.len(), 73);
    assert_eq!(raw[0], 0x80);

    assert_eq!(
        fernet.decrypt_at(PYTHON_TOKEN, None, 0).unwrap(),
        DETERMINISTIC_PLAINTEXT
    );
    assert_eq!(
        fernet.extract_timestamp(PYTHON_TOKEN).unwrap(),
        DETERMINISTIC_TS
    );

    // TTL semantics around the boundary: age == ttl is valid, age == ttl + 1
    // is expired.
    assert_eq!(
        fernet
            .decrypt_at(PYTHON_TOKEN, Some(300), DETERMINISTIC_TS + 300)
            .unwrap(),
        DETERMINISTIC_PLAINTEXT
    );
    assert_eq!(
        fernet.decrypt_at(PYTHON_TOKEN, Some(300), DETERMINISTIC_TS + 301),
        Err(FernetError::Expired)
    );
    // Future timestamp relative to `now` is allowed (clock skew).
    assert_eq!(
        fernet
            .decrypt_at(PYTHON_TOKEN, Some(1), DETERMINISTIC_TS - 50)
            .unwrap(),
        DETERMINISTIC_PLAINTEXT
    );

    // Unpadded form of the same token is accepted too.
    let unpadded = PYTHON_TOKEN.trim_end_matches('=');
    assert_eq!(
        fernet.decrypt_at(unpadded, None, 0).unwrap(),
        DETERMINISTIC_PLAINTEXT
    );

    // A different key cannot decrypt the Python token.
    let other = Fernet::new(&URL_SAFE.encode([0x42u8; 32])).unwrap();
    assert_eq!(
        other.decrypt_at(PYTHON_TOKEN, None, 0),
        Err(FernetError::InvalidToken)
    );
}

#[test]
fn decrypts_deterministic_fixed_vector() {
    let fernet = fernet_0_31();
    assert_eq!(
        fernet.decrypt(DETERMINISTIC_TOKEN).unwrap(),
        DETERMINISTIC_PLAINTEXT
    );
    assert_eq!(
        fernet.decrypt(DETERMINISTIC_TOKEN_UNPADDED).unwrap(),
        DETERMINISTIC_PLAINTEXT
    );
    assert_eq!(
        fernet.extract_timestamp(DETERMINISTIC_TOKEN).unwrap(),
        DETERMINISTIC_TS
    );

    let raw = decode_token(DETERMINISTIC_TOKEN);
    assert_eq!(raw.len(), 73);
    assert_eq!(raw[0], 0x80);
    assert_eq!(
        &raw[9..25],
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
    );
    assert_eq!(
        raw[25..41],
        [
            0xe3, 0x75, 0xca, 0x9c, 0xaa, 0xd2, 0x2e, 0xb5, 0x92, 0x21, 0x20, 0xe8, 0x5c, 0xb0,
            0xa9, 0xf2
        ]
    );
    let tag_hex: String = raw[41..73]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(tag_hex, DETERMINISTIC_TAG_HEX);
}

// ---------------------------------------------------------------------------
// Tampering and malformed input
// ---------------------------------------------------------------------------

#[test]
fn tampering_with_any_byte_is_rejected() {
    let fernet = fernet_0_31();
    let token = fernet.encrypt_at(b"tamper me", 1_700_000_000).unwrap();
    let raw = decode_token(&token);
    assert_eq!(raw.len(), 73);

    for index in 0..raw.len() {
        for mask in [0x01u8, 0x80u8] {
            let mut changed = raw.clone();
            changed[index] ^= mask;
            let bad = URL_SAFE.encode(&changed);
            assert_eq!(
                fernet.decrypt_at(&bad, None, 0),
                Err(FernetError::InvalidToken),
                "decrypt accepted tampering at byte {index} mask {mask:#x}"
            );
            assert_eq!(
                fernet.extract_timestamp(&bad),
                Err(FernetError::InvalidToken),
                "extract_timestamp accepted tampering at byte {index} mask {mask:#x}"
            );
        }
    }

    // Tampering in the base64 text itself (change one character) fails too.
    let mut text = token.clone().into_bytes();
    let position = 20;
    text[position] = if text[position] == b'A' { b'B' } else { b'A' };
    let tampered = String::from_utf8(text).unwrap();
    assert_eq!(
        fernet.decrypt_at(&tampered, None, 0),
        Err(FernetError::InvalidToken)
    );
}

#[test]
fn malformed_tokens_are_invalid_not_panics() {
    let fernet = fernet_0_31();
    let plus_token = PYTHON_TOKEN.replace('-', "+");
    let slash_token = PYTHON_TOKEN.replace('_', "/");
    let newline_token = format!("{PYTHON_TOKEN}\n");
    let space_token = format!(" {}", &PYTHON_TOKEN[..20]);
    let junk = "A".repeat(4096);

    let malformed: Vec<&str> = vec![
        "",
        " ",
        "not-base64!",
        "gAAAA",
        "=",
        "====",
        "A===",
        "gA==",
        "AAAA",
        "gAAAAABlU_EA",
        "gAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==",
        &plus_token,
        &slash_token,
        &newline_token,
        &space_token,
        &junk,
    ];
    for token in malformed {
        assert_eq!(
            fernet.decrypt_at(token, None, 0),
            Err(FernetError::InvalidToken),
            "token {token:?}"
        );
        assert_eq!(
            fernet.extract_timestamp(token),
            Err(FernetError::InvalidToken),
            "token {token:?}"
        );
    }

    // Valid base64 but too short / wrong version.
    assert_eq!(
        fernet.decrypt_at(&URL_SAFE_NO_PAD.encode([0x80u8]), None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.decrypt_at(&URL_SAFE.encode(vec![0u8; 73]), None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.extract_timestamp(&URL_SAFE.encode(vec![0u8; 73])),
        Err(FernetError::InvalidToken)
    );
}

fn non_canonical_last_char(encoded: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = encoded.as_bytes();
    let index = bytes
        .iter()
        .rposition(|&byte| byte != b'=')
        .expect("encoded text has a data character");
    let value = ALPHABET
        .iter()
        .position(|&byte| byte == bytes[index])
        .expect("valid base64url alphabet");
    // Canonical inputs for these payload lengths end in a character whose low
    // padding bits are zero; setting one creates a non-canonical encoding that
    // decodes to the same bytes.
    assert_eq!(
        value & 1,
        0,
        "canonical input must have a zero trailing bit"
    );
    let mut out = bytes.to_vec();
    out[index] = ALPHABET[value | 1];
    String::from_utf8(out).expect("alphabet is ASCII")
}

#[test]
fn non_canonical_base64url_trailing_bits_are_rejected() {
    let fernet = fernet_0_31();

    // 32-byte key -> base64url ends with one `=` and has two padding bits.
    let bad_key = non_canonical_last_char(KEY_0_31);
    assert!(matches!(
        Fernet::new(&bad_key),
        Err(FernetError::InvalidKey(_))
    ));
    let unpadded_key = KEY_0_31.trim_end_matches('=');
    let bad_unpadded_key = non_canonical_last_char(unpadded_key);
    assert!(matches!(
        Fernet::new(&bad_unpadded_key),
        Err(FernetError::InvalidKey(_))
    ));

    // 73-byte token -> base64url ends with `==` and has four padding bits.
    let token = fernet.encrypt_at(b"x", 1_700_000_000).unwrap();
    assert!(token.ends_with("=="));
    let bad_token = non_canonical_last_char(&token);
    assert_eq!(
        fernet.decrypt_at(&bad_token, None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.extract_timestamp(&bad_token),
        Err(FernetError::InvalidToken)
    );

    let unpadded_token = token.trim_end_matches('=');
    let bad_unpadded_token = non_canonical_last_char(unpadded_token);
    assert_eq!(
        fernet.decrypt_at(&bad_unpadded_token, None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.extract_timestamp(&bad_unpadded_token),
        Err(FernetError::InvalidToken)
    );
}

#[test]
fn crafted_tokens_with_valid_mac_but_bad_structure_are_rejected() {
    let fernet = fernet_0_31();
    let ts = 1_234_567_890u64;
    let iv = [0x33u8; 16];

    // Wrong version byte, otherwise well-formed and correctly signed.
    let wrong_version = crafted_token(0x81, ts, &iv, &[0u8; 16]);
    assert_eq!(
        fernet.decrypt_at(&wrong_version, None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.extract_timestamp(&wrong_version),
        Err(FernetError::InvalidToken)
    );
    let ancient_version = crafted_token(0x00, ts, &iv, &[0u8; 16]);
    assert_eq!(
        fernet.decrypt_at(&ancient_version, None, 0),
        Err(FernetError::InvalidToken)
    );

    // Correctly signed header but no ciphertext block.
    let no_ciphertext = crafted_token(0x80, ts, &iv, &[]);
    assert_eq!(
        fernet.decrypt_at(&no_ciphertext, None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        fernet.extract_timestamp(&no_ciphertext),
        Err(FernetError::InvalidToken)
    );

    // Ciphertext not a multiple of the AES block size.
    for length in [1usize, 15, 17, 31] {
        let bad_length = crafted_token(0x80, ts, &iv, &vec![0x41u8; length]);
        assert_eq!(
            fernet.decrypt_at(&bad_length, None, 0),
            Err(FernetError::InvalidToken),
            "ciphertext length {length}"
        );
        assert_eq!(
            fernet.extract_timestamp(&bad_length),
            Err(FernetError::InvalidToken)
        );
    }

    // Valid structure and MAC, but the PKCS#7 padding is invalid (last byte
    // 0x00). Decryption must fail; extract_timestamp succeeds because it only
    // checks structure and MAC.
    let bad_padding = crafted_token(0x80, ts, &iv, &[0u8; 16]);
    assert_eq!(
        fernet.decrypt_at(&bad_padding, None, 0),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(fernet.extract_timestamp(&bad_padding).unwrap(), ts);

    // Padding byte larger than the block size.
    let mut oversized_padding = [0u8; 16];
    oversized_padding[15] = 17;
    let bad_padding = crafted_token(0x80, ts, &iv, &oversized_padding);
    assert_eq!(
        fernet.decrypt_at(&bad_padding, None, 0),
        Err(FernetError::InvalidToken)
    );

    // A correctly signed token whose ciphertext padding is too long for the
    // block is rejected as well.
    let mut two_block_bad_padding = [0u8; 32];
    two_block_bad_padding[31] = 0x00;
    let bad_padding = crafted_token(0x80, ts, &iv, &two_block_bad_padding);
    assert_eq!(
        fernet.decrypt_at(&bad_padding, None, 0),
        Err(FernetError::InvalidToken)
    );
    // extract_timestamp still succeeds: it verifies structure and MAC only.
    assert_eq!(fernet.extract_timestamp(&bad_padding).unwrap(), ts);

    // Zero MAC is rejected even when the rest is a real token prefix.
    let real = decode_token(&fernet.encrypt_at(b"real", ts).unwrap());
    let mut zero_mac = real[..real.len() - 32].to_vec();
    zero_mac.extend_from_slice(&[0u8; 32]);
    assert_eq!(
        fernet.decrypt_at(&URL_SAFE.encode(zero_mac), None, 0),
        Err(FernetError::InvalidToken)
    );
}

#[test]
fn wrong_key_is_rejected() {
    let first = fernet_0_31();
    let second_bytes: Vec<u8> = (0u8..32)
        .map(|value| value.wrapping_mul(7).wrapping_add(3))
        .collect();
    let second = Fernet::new(&URL_SAFE.encode(&second_bytes)).unwrap();
    let token = first
        .encrypt_at(b"only for key one", 1_700_000_000)
        .unwrap();

    assert_eq!(second.decrypt(&token), Err(FernetError::InvalidToken));
    assert_eq!(
        second.decrypt_at(&token, Some(1_000_000), 1_700_000_000),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(
        second.extract_timestamp(&token),
        Err(FernetError::InvalidToken)
    );
    assert_eq!(first.decrypt(&token).unwrap(), b"only for key one");
}

// ---------------------------------------------------------------------------
// TTL and timestamps
// ---------------------------------------------------------------------------

#[test]
fn ttl_boundaries_and_clock_rules() {
    let fernet = fernet_0_31();
    let ts = 1_000_000u64;
    let token = fernet.encrypt_at(b"ttl payload", ts).unwrap();

    // Without TTL any age is fine, including now far in the past or future.
    assert_eq!(fernet.decrypt_at(&token, None, 0).unwrap(), b"ttl payload");
    assert_eq!(
        fernet.decrypt_at(&token, None, u64::MAX).unwrap(),
        b"ttl payload"
    );

    // TTL 0: valid exactly at the timestamp, expired one second later.
    assert_eq!(
        fernet.decrypt_at(&token, Some(0), ts).unwrap(),
        b"ttl payload"
    );
    assert_eq!(
        fernet.decrypt_at(&token, Some(0), ts + 1),
        Err(FernetError::Expired)
    );
    assert_eq!(
        fernet.decrypt_at(&token, Some(0), ts - 1).unwrap(),
        b"ttl payload"
    );

    // TTL 60: age == ttl valid, age == ttl + 1 expired.
    assert_eq!(
        fernet.decrypt_at(&token, Some(60), ts + 60).unwrap(),
        b"ttl payload"
    );
    assert_eq!(
        fernet.decrypt_at(&token, Some(60), ts + 61),
        Err(FernetError::Expired)
    );
    assert_eq!(
        fernet.decrypt_at(&token, Some(60), ts).unwrap(),
        b"ttl payload"
    );

    // Negative TTLs are rejected before any other check.
    for bad_ttl in [-1i64, -300, i64::MIN] {
        assert_eq!(
            fernet.decrypt_at(&token, Some(bad_ttl), ts),
            Err(FernetError::InvalidTtl),
            "ttl {bad_ttl}"
        );
    }
    assert_eq!(
        fernet.decrypt_at(&token, Some(-1), 0),
        Err(FernetError::InvalidTtl)
    );

    // Huge TTL with `now` near u64::MAX must not overflow: age ~ 2^64 - 10^6
    // is greater than i64::MAX.
    assert_eq!(
        fernet.decrypt_at(&token, Some(i64::MAX), u64::MAX),
        Err(FernetError::Expired)
    );

    // Future timestamp relative to now is accepted as clock skew.
    assert_eq!(
        fernet.decrypt_at(&token, Some(10), ts - 500).unwrap(),
        b"ttl payload"
    );
    let far_future = fernet.encrypt_at(b"future", u64::MAX).unwrap();
    assert_eq!(
        fernet.decrypt_at(&far_future, Some(0), 0).unwrap(),
        b"future"
    );
    assert_eq!(fernet.extract_timestamp(&far_future).unwrap(), u64::MAX);
}

#[test]
fn encrypt_and_decrypt_use_current_time() {
    let fernet = fernet_0_31();
    let before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let token = fernet.encrypt(b"current time").unwrap();
    let after = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let timestamp = fernet.extract_timestamp(&token).unwrap();
    assert!(
        timestamp >= before && timestamp <= after,
        "timestamp {timestamp} not in {before}..={after}"
    );
    assert_eq!(fernet.decrypt(&token).unwrap(), b"current time");
    assert_eq!(
        fernet.decrypt_at(&token, Some(60), timestamp + 60).unwrap(),
        b"current time"
    );
    assert_eq!(
        fernet.decrypt_at(&token, Some(60), timestamp + 61),
        Err(FernetError::Expired)
    );
}

#[test]
fn extract_timestamp_checks_authentication() {
    let fernet = fernet_0_31();
    let ts = 1_234_567_890u64;
    let token = fernet.encrypt_at(b"timestamp", ts).unwrap();
    assert_eq!(fernet.extract_timestamp(&token).unwrap(), ts);
    assert_eq!(
        fernet.extract_timestamp(PYTHON_TOKEN).unwrap(),
        DETERMINISTIC_TS
    );

    // Changing only the timestamp bytes invalidates the HMAC.
    let mut raw = decode_token(&token);
    raw[8] ^= 0x01;
    assert_eq!(
        fernet.extract_timestamp(&URL_SAFE.encode(raw)),
        Err(FernetError::InvalidToken)
    );

    // Changing the trailing MAC byte is rejected.
    let mut raw = decode_token(&token);
    let last = raw.len() - 1;
    raw[last] ^= 0x01;
    assert_eq!(
        fernet.extract_timestamp(&URL_SAFE.encode(raw)),
        Err(FernetError::InvalidToken)
    );

    assert_eq!(fernet.extract_timestamp(""), Err(FernetError::InvalidToken));
    assert_eq!(
        fernet.extract_timestamp("@@@not base64@@@"),
        Err(FernetError::InvalidToken)
    );
}

// ---------------------------------------------------------------------------
// Multi-key helper, errors and traits
// ---------------------------------------------------------------------------

#[test]
fn decrypt_any_key_tries_keys_in_order() {
    let key_one = KEY_0_31.to_owned();
    let key_two = URL_SAFE.encode([0xAAu8; 32]);
    let key_three = URL_SAFE.encode([0x55u8; 32]);
    let k1 = Fernet::new(&key_one).unwrap();
    let k2 = Fernet::new(&key_two).unwrap();
    let k3 = Fernet::new(&key_three).unwrap();

    let t1 = k1.encrypt_at(b"one", 10).unwrap();
    let t2 = k2.encrypt_at(b"two", 20).unwrap();
    let t3 = k3.encrypt_at(b"three", 30).unwrap();

    assert_eq!(
        decrypt_any_key(&[k1.clone(), k2.clone(), k3.clone()], &t1).unwrap(),
        b"one"
    );
    assert_eq!(
        decrypt_any_key(&[k1.clone(), k2.clone(), k3.clone()], &t2).unwrap(),
        b"two"
    );
    assert_eq!(
        decrypt_any_key(&[k1.clone(), k2.clone(), k3.clone()], &t3).unwrap(),
        b"three"
    );
    // Matching key need not be first.
    assert_eq!(
        decrypt_any_key(&[k3.clone(), k2.clone(), k1.clone()], &t1).unwrap(),
        b"one"
    );

    // No key matches.
    let unknown = URL_SAFE.encode([0x77u8; 32]);
    let stranger = Fernet::new(&unknown).unwrap();
    let t_unknown = stranger.encrypt_at(b"unknown", 40).unwrap();
    assert_eq!(
        decrypt_any_key(&[k1.clone(), k2.clone()], &t_unknown),
        Err(FernetError::InvalidToken)
    );

    // Empty key list and malformed token.
    assert_eq!(decrypt_any_key(&[], &t1), Err(FernetError::InvalidToken));
    assert_eq!(
        decrypt_any_key(&[k1.clone(), k2], "garbage"),
        Err(FernetError::InvalidToken)
    );

    // Cloning a Fernet keeps the same key.
    let cloned = k1.clone();
    assert_eq!(cloned.decrypt(&t1).unwrap(), b"one");
}

#[test]
fn errors_display_and_compare() {
    let cases: [(FernetError, &str); 6] = [
        (FernetError::InvalidKey("too short".to_owned()), "too short"),
        (FernetError::InvalidToken, "invalid Fernet token"),
        (FernetError::InvalidTtl, "TTL"),
        (FernetError::Expired, "expired"),
        (FernetError::Encryption("boom".to_owned()), "boom"),
        (FernetError::Random("no entropy".to_owned()), "no entropy"),
    ];
    for (error, needle) in cases {
        let message = error.to_string();
        assert!(
            message.contains(needle),
            "message {message:?} should contain {needle:?}"
        );
        // Debug and Clone round-trip through PartialEq.
        assert_eq!(error.clone(), error);
    }

    assert_eq!(FernetError::InvalidToken, FernetError::InvalidToken);
    assert_ne!(FernetError::InvalidToken, FernetError::Expired);
    assert_ne!(FernetError::InvalidTtl, FernetError::Expired);
    assert_ne!(
        FernetError::InvalidKey("a".to_owned()),
        FernetError::InvalidKey("b".to_owned())
    );
}
