use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use lockbox::{Lockbox, LockboxError};

fn fixed(byte: u8) -> Lockbox {
    Lockbox::from_key([byte; 32])
}

#[test]
fn generate_creates_distinct_keys() {
    let a = Lockbox::generate().expect("random key");
    let b = Lockbox::generate().expect("random key");
    assert_ne!(a.key_bytes(), b.key_bytes());
    assert_ne!(a.key_base64(), b.key_base64());

    // A ciphertext from one generated key does not decrypt with the other.
    let ciphertext = a.encrypt("hello").expect("encrypt");
    assert_eq!(b.decrypt(&ciphertext), Err(LockboxError::DecryptionFailed));
}

#[test]
fn from_key_and_key_bytes_roundtrip() {
    let lockbox = fixed(7);
    assert_eq!(lockbox.key_bytes(), &[7u8; 32]);
    assert_eq!(lockbox.key_base64(), STANDARD.encode([7u8; 32]));
    assert_eq!(lockbox.key_base64().len(), 44);
    assert!(lockbox.key_base64().ends_with('='));
}

#[test]
fn base64_key_roundtrip_and_cross_instance_decrypt() {
    let original = fixed(42);
    let encoded = original.key_base64();
    let restored = Lockbox::from_base64(&encoded).expect("valid key");

    assert_eq!(restored.key_bytes(), original.key_bytes());
    assert_eq!(restored.key_base64(), encoded);

    let ciphertext = original.encrypt("shared secret").expect("encrypt");
    assert_eq!(restored.decrypt(&ciphertext).unwrap(), "shared secret");
}

#[test]
fn from_base64_ignores_surrounding_whitespace() {
    let encoded = fixed(3).key_base64();
    let padded = format!("  {encoded}\n");
    let lockbox = Lockbox::from_base64(&padded).expect("trimmed key");
    assert_eq!(lockbox.key_bytes(), &[3u8; 32]);
}

#[test]
fn from_base64_rejects_bad_keys() {
    assert_eq!(
        Lockbox::from_base64("").unwrap_err(),
        LockboxError::InvalidKey
    );
    assert_eq!(
        Lockbox::from_base64("not base64!!").unwrap_err(),
        LockboxError::InvalidKey
    );
    // 31 bytes and 33 bytes are both the wrong length.
    assert_eq!(
        Lockbox::from_base64(&STANDARD.encode([0u8; 31])).unwrap_err(),
        LockboxError::InvalidKey
    );
    assert_eq!(
        Lockbox::from_base64(&STANDARD.encode([0u8; 33])).unwrap_err(),
        LockboxError::InvalidKey
    );
    // URL-safe alphabet is not standard base64.
    let url_safe = STANDARD
        .encode([0xfb; 32])
        .replace('+', "-")
        .replace('/', "_");
    assert_eq!(
        Lockbox::from_base64(&url_safe).unwrap_err(),
        LockboxError::InvalidKey
    );
}

#[test]
fn encrypt_decrypt_ascii_roundtrip() {
    let lockbox = fixed(1);
    let plaintext = "the quick brown fox jumps over the lazy dog";
    let ciphertext = lockbox.encrypt(plaintext).expect("encrypt");
    assert_ne!(ciphertext, plaintext);
    assert_eq!(lockbox.decrypt(&ciphertext).unwrap(), plaintext);
}

#[test]
fn unicode_roundtrip() {
    let lockbox = fixed(2);
    for plaintext in [
        "Café Münster",
        "日本語のテキスト",
        "emoji 🔐🦀 and symbols !@#$%^&*()",
        "line one\nline two\ttab",
        "nul\0inside",
    ] {
        let ciphertext = lockbox.encrypt(plaintext).expect("encrypt");
        assert_eq!(lockbox.decrypt(&ciphertext).unwrap(), plaintext);
    }
}

#[test]
fn long_plaintext_roundtrip() {
    let lockbox = fixed(4);
    let plaintext = "0123456789abcdef".repeat(10_000); // 160 KB
    let ciphertext = lockbox.encrypt(&plaintext).expect("encrypt");
    assert_eq!(lockbox.decrypt(&ciphertext).unwrap(), plaintext);
}

#[test]
fn empty_string_passes_through() {
    let lockbox = fixed(5);
    assert_eq!(lockbox.encrypt("").unwrap(), "");
    assert_eq!(lockbox.decrypt("").unwrap(), "");
    assert_eq!(lockbox.encrypt_with_context("", "ctx").unwrap(), "");
    assert_eq!(lockbox.decrypt_with_context("", "ctx").unwrap(), "");
}

#[test]
fn encryption_is_randomized_with_fresh_nonce() {
    let lockbox = fixed(6);
    let a = lockbox.encrypt("same input").expect("encrypt");
    let b = lockbox.encrypt("same input").expect("encrypt");
    assert_ne!(a, b);
    assert_eq!(lockbox.decrypt(&a).unwrap(), "same input");
    assert_eq!(lockbox.decrypt(&b).unwrap(), "same input");
}

#[test]
fn ciphertext_format_is_v1_base64_nonce_ciphertext_tag() {
    let lockbox = fixed(8);
    let plaintext = "hello";
    let ciphertext = lockbox.encrypt(plaintext).expect("encrypt");

    let encoded = ciphertext.strip_prefix("v1:").expect("v1 prefix");
    let body = STANDARD.decode(encoded).expect("standard base64");
    // 12-byte nonce + 5-byte ciphertext + 16-byte GCM tag.
    assert_eq!(body.len(), 12 + plaintext.len() + 16);
    // The ciphertext is not the plaintext.
    assert_ne!(&body[12..12 + plaintext.len()], plaintext.as_bytes());
}

#[test]
fn wrong_key_fails_to_decrypt() {
    let ciphertext = fixed(9).encrypt("private").expect("encrypt");
    assert_eq!(
        fixed(10).decrypt(&ciphertext),
        Err(LockboxError::DecryptionFailed)
    );
}

#[test]
fn tampering_with_ciphertext_or_nonce_fails() {
    let lockbox = fixed(11);
    let ciphertext = lockbox.encrypt("do not modify").expect("encrypt");
    let encoded = ciphertext.strip_prefix("v1:").unwrap();
    let mut body = STANDARD.decode(encoded).unwrap();

    // Flip a bit in the authentication tag.
    let last = body.len() - 1;
    body[last] ^= 0x01;
    let tampered_tag = format!("v1:{}", STANDARD.encode(&body));
    assert_eq!(
        lockbox.decrypt(&tampered_tag),
        Err(LockboxError::DecryptionFailed)
    );

    // Flip a bit in the nonce.
    let mut body = STANDARD.decode(encoded).unwrap();
    body[0] ^= 0x80;
    let tampered_nonce = format!("v1:{}", STANDARD.encode(&body));
    assert_eq!(
        lockbox.decrypt(&tampered_nonce),
        Err(LockboxError::DecryptionFailed)
    );

    // Flip a bit in the ciphertext.
    let mut body = STANDARD.decode(encoded).unwrap();
    body[12] ^= 0x01;
    let tampered_ct = format!("v1:{}", STANDARD.encode(&body));
    assert_eq!(
        lockbox.decrypt(&tampered_ct),
        Err(LockboxError::DecryptionFailed)
    );
}

#[test]
fn truncated_bodies_are_invalid_format() {
    let lockbox = fixed(12);

    // Empty body after the prefix.
    assert_eq!(lockbox.decrypt("v1:"), Err(LockboxError::InvalidFormat));

    // One byte too short to hold a nonce and a tag (27 bytes).
    let short = format!("v1:{}", STANDARD.encode([0u8; 27]));
    assert_eq!(lockbox.decrypt(&short), Err(LockboxError::InvalidFormat));

    // 28 bytes decodes, so it fails authentication rather than the length check.
    let min_len = format!("v1:{}", STANDARD.encode([0u8; 28]));
    assert_eq!(
        lockbox.decrypt(&min_len),
        Err(LockboxError::DecryptionFailed)
    );
}

#[test]
fn garbage_and_missing_prefix_are_invalid_format() {
    let lockbox = fixed(13);
    for input in [
        "plain text",
        "v2:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        "v1:not base64!!",
        "v1:AAAA",
        "v1:AAAA====",
        " v1:AAAA",
        "V1:AAAA",
    ] {
        assert_eq!(
            lockbox.decrypt(input),
            Err(LockboxError::InvalidFormat),
            "input: {input:?}"
        );
    }
}

#[test]
fn context_roundtrip_and_mismatch() {
    let lockbox = fixed(14);
    let ciphertext = lockbox
        .encrypt_with_context("bound value", "users.email")
        .expect("encrypt");

    assert_eq!(
        lockbox
            .decrypt_with_context(&ciphertext, "users.email")
            .unwrap(),
        "bound value"
    );
    assert_eq!(
        lockbox.decrypt_with_context(&ciphertext, "users.phone"),
        Err(LockboxError::DecryptionFailed)
    );
    assert_eq!(
        lockbox.decrypt_with_context(&ciphertext, ""),
        Err(LockboxError::DecryptionFailed)
    );
    assert_eq!(
        lockbox.decrypt(&ciphertext),
        Err(LockboxError::DecryptionFailed)
    );

    // Empty context is the same as no context.
    let plain = lockbox.encrypt("plain").expect("encrypt");
    assert_eq!(lockbox.decrypt_with_context(&plain, "").unwrap(), "plain");
    let with_empty = lockbox.encrypt_with_context("plain", "").expect("encrypt");
    assert_eq!(lockbox.decrypt(&with_empty).unwrap(), "plain");
}

#[test]
fn blind_index_shape_and_determinism() {
    let lockbox = fixed(15);
    let index = lockbox.blind_index("user@example.com");

    assert_eq!(index.len(), 64);
    assert!(index
        .chars()
        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
    assert_eq!(index, lockbox.blind_index("user@example.com"));
    assert_eq!(index, fixed(15).blind_index("user@example.com"));
    assert_ne!(index, "user@example.com");
    assert!(!index.contains("example"));
}

#[test]
fn blind_index_depends_on_key() {
    let value = "user@example.com";
    let a = fixed(16).blind_index(value);
    let b = fixed(17).blind_index(value);
    assert_ne!(a, b);
    assert_eq!(a.len(), b.len());
}

#[test]
fn blind_index_normalized_trims_and_lowercases() {
    let lockbox = fixed(18);
    let expected = lockbox.blind_index_normalized("user@example.com");

    assert_eq!(
        lockbox.blind_index_normalized("  User@Example.COM \n"),
        expected
    );
    assert_eq!(
        lockbox.blind_index_normalized("\tuser@example.com"),
        expected
    );
    assert_eq!(lockbox.blind_index_normalized("USER@EXAMPLE.COM"), expected);

    assert_eq!(
        lockbox.blind_index_normalized("  ÄÖÜ Straße  "),
        lockbox.blind_index_normalized("äöü straße")
    );
}

#[test]
fn blind_index_raw_is_case_and_whitespace_sensitive() {
    let lockbox = fixed(19);
    let lower = lockbox.blind_index("user@example.com");
    assert_ne!(lower, lockbox.blind_index("User@Example.com"));
    assert_ne!(lower, lockbox.blind_index(" user@example.com "));
    // With no case or whitespace changes both forms hash the same bytes.
    assert_eq!(
        lockbox.blind_index("user@example.com"),
        lockbox.blind_index_normalized("user@example.com")
    );
}

#[test]
fn blind_index_is_not_unkeyed_style_output() {
    // Domain-separated derivation means the output differs from a plain HMAC
    // keyed directly with the master key.
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    type HmacSha256 = Hmac<Sha256>;

    let lockbox = fixed(20);
    let value = "user@example.com";

    let mut plain = <HmacSha256 as Mac>::new_from_slice(lockbox.key_bytes()).unwrap();
    plain.update(value.as_bytes());
    let direct = plain.finalize().into_bytes();
    let direct_hex: String = direct.iter().map(|b| format!("{b:02x}")).collect();

    let index = lockbox.blind_index(value);
    assert_ne!(index, direct_hex);
    assert_ne!(index, value);
}

#[test]
fn debug_redacts_key_material() {
    let lockbox = Lockbox::from_key([0xab; 32]);
    let debug = format!("{lockbox:?}");
    assert!(debug.contains("Lockbox"));
    assert!(debug.contains("redacted"));
    assert!(!debug.contains(&lockbox.key_base64()));
    assert!(!debug.contains("abababab"));
    assert!(!debug.contains("171"));
}

#[test]
fn clone_shares_the_key() {
    let original = fixed(21);
    let clone = original.clone();
    assert_eq!(clone.key_bytes(), original.key_bytes());

    let ciphertext = original.encrypt("shared").expect("encrypt");
    assert_eq!(clone.decrypt(&ciphertext).unwrap(), "shared");
    assert_eq!(clone.blind_index("x"), original.blind_index("x"));
}

#[test]
fn decrypt_rejects_non_utf8_plaintext() {
    // Build a well-formed v1 ciphertext whose plaintext is invalid UTF-8.
    let key = [0x22u8; 32];
    let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
    let nonce = [0x33u8; 12];
    let sealed = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &[0xff, 0xfe, 0xfd],
                aad: b"",
            },
        )
        .unwrap();
    let mut body = nonce.to_vec();
    body.extend_from_slice(&sealed);
    let ciphertext = format!("v1:{}", STANDARD.encode(body));

    let lockbox = Lockbox::from_key(key);
    assert_eq!(
        lockbox.decrypt(&ciphertext),
        Err(LockboxError::DecryptionFailed)
    );
}

#[test]
fn errors_display_and_implement_std_error() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<LockboxError>();

    assert!(LockboxError::InvalidKey.to_string().contains("key"));
    assert!(LockboxError::InvalidFormat.to_string().contains("format"));
    assert!(LockboxError::DecryptionFailed
        .to_string()
        .contains("decryption"));
    assert!(LockboxError::Random.to_string().contains("random"));
}

#[test]
fn multiple_ciphertexts_with_context_are_independent() {
    let lockbox = fixed(23);
    let a = lockbox
        .encrypt_with_context("alpha", "ctx-a")
        .expect("encrypt");
    let b = lockbox
        .encrypt_with_context("beta", "ctx-b")
        .expect("encrypt");

    assert_eq!(lockbox.decrypt_with_context(&a, "ctx-a").unwrap(), "alpha");
    assert_eq!(lockbox.decrypt_with_context(&b, "ctx-b").unwrap(), "beta");
    assert_eq!(
        lockbox.decrypt_with_context(&a, "ctx-b"),
        Err(LockboxError::DecryptionFailed)
    );
    assert_eq!(
        lockbox.decrypt_with_context(&b, "ctx-a"),
        Err(LockboxError::DecryptionFailed)
    );
}

#[test]
fn empty_plaintext_ignores_context_and_unpadded_keys_are_rejected() {
    let lockbox = fixed(24);
    assert_eq!(lockbox.encrypt_with_context("", "ctx-a").unwrap(), "");
    assert_eq!(
        lockbox
            .decrypt_with_context("", "different-context")
            .unwrap(),
        ""
    );

    let unpadded = lockbox.key_base64().trim_end_matches('=').to_string();
    assert_eq!(
        Lockbox::from_base64(&unpadded).unwrap_err(),
        LockboxError::InvalidKey
    );
}
