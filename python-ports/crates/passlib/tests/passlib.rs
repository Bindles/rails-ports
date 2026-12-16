use passlib::pbkdf2_sha256;
use passlib::pbkdf2_sha512;
use passlib::{identify, needs_update, PasslibError, DEFAULT_ROUNDS};

// Independent vectors computed with Python 3 hashlib.pbkdf2_hmac and passlib
// ab64 (base64 standard alphabet, '+' -> '.', no '=' padding).
const SHA256_VECTOR: &str =
    "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM";
const SHA512_VECTOR: &str = "$pbkdf2-sha512$1000$c2FsdA$r.bFUweFtsxrHGRTOEcxvV7kMu5Un9QvtmlXea2KHFv1neacSPd078QAfVKY.QM8AkHVq2kwXntk7O642DTP7A";
const SHA256_LONG_SALT_VECTOR: &str =
    "$pbkdf2-sha256$1000$MTIzNDU2Nzg5MDEyMzQ1Ng$.HMlXqMsbZtmJfEbGnf1QlFI0LnUWT/.R8ThWKjyGWc";
const SHA512_LONG_SALT_VECTOR: &str = "$pbkdf2-sha512$1000$MTIzNDU2Nzg5MDEyMzQ1Ng$kWAbnVQ2nItu4c3yWQZ3Nf3cHna/a0pCquwga1MLQ/B6Qvlps8CjomQQmLjpmt8lHUqs261qEwZeDN2t18k7aw";
const SHA256_EMPTY_PASSWORD_VECTOR: &str =
    "$pbkdf2-sha256$1000$c2FsdA$lPtWrz6iLl0.0bBUCFsTbKMBt12LQGyALEiUefJzh8Y";
const SHA512_UNICODE_VECTOR: &str = "$pbkdf2-sha512$1000$c2FsdA$LcRlM2blCNr9mGRa5ct054aSzktcwMDHqbMilFBYCPDhaouYU/YLm6B6sMaAmYMxN2ACrOsXhJpaq2vlZx73vw";
const SHA256_ROUNDS_2000_VECTOR: &str =
    "$pbkdf2-sha256$2000$MDEyMzQ1Njc4OWFiY2RlZg$DEMAB2/GfmZ4p2.q5cc6wU3hnVfEVFdo.NHsnK.Z3IQ";

fn with_rounds(hash: &str, rounds: &str) -> String {
    let parts: Vec<&str> = hash.split('$').collect();
    assert_eq!(parts.len(), 5, "expected 5 split parts in {hash}");
    format!("${}${}${}${}", parts[1], rounds, parts[3], parts[4])
}

/// Returns `hash` with the first character of `$`-separated part `index`
/// replaced by a different character, keeping the base64 validity intact.
fn tamper_part(hash: &str, index: usize) -> String {
    let parts: Vec<&str> = hash.split('$').collect();
    let mut chars: Vec<char> = parts[index].chars().collect();
    chars[0] = if chars[0] == 'A' { 'B' } else { 'A' };
    let replaced: String = chars.into_iter().collect();
    let mut rebuilt: Vec<String> = parts.iter().map(|part| (*part).to_owned()).collect();
    rebuilt[index] = replaced;
    rebuilt.join("$")
}

fn part(hash: &str, index: usize) -> &str {
    hash.split('$').nth(index).unwrap_or("")
}

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn sha256_fixed_salt_vector() {
    let hash = pbkdf2_sha256::hash_password_with_salt("password", 1000, b"salt").unwrap();
    assert_eq!(hash, SHA256_VECTOR);
    assert_eq!(hash.matches('$').count(), 4);
    assert!(!hash.contains('='));
    assert!(pbkdf2_sha256::verify_password("password", &hash).unwrap());
    assert!(!pbkdf2_sha256::verify_password("wrong", &hash).unwrap());
    // Deterministic for equal inputs.
    assert_eq!(
        pbkdf2_sha256::hash_password_with_salt("password", 1000, b"salt").unwrap(),
        hash
    );
}

#[test]
fn sha512_fixed_salt_vector() {
    let hash = pbkdf2_sha512::hash_password_with_salt("password", 1000, b"salt").unwrap();
    assert_eq!(hash, SHA512_VECTOR);
    assert_eq!(hash.matches('$').count(), 4);
    assert!(!hash.contains('='));
    assert!(pbkdf2_sha512::verify_password("password", &hash).unwrap());
    assert!(!pbkdf2_sha512::verify_password("password ", &hash).unwrap());
    assert!(!pbkdf2_sha512::verify_password("Password", &hash).unwrap());
}

#[test]
fn adapted_base64_dot_and_slash_vectors_sha256() {
    let hash =
        pbkdf2_sha256::hash_password_with_salt("password", 1000, b"1234567890123456").unwrap();
    assert_eq!(hash, SHA256_LONG_SALT_VECTOR);
    // ab64 uses '.' and '/', never '+' and never '='.
    let checksum = part(&hash, 4);
    assert!(checksum.contains('.'));
    assert!(checksum.contains('/'));
    assert!(!checksum.contains('+'));
    assert!(!hash.contains('='));
    assert!(pbkdf2_sha256::verify_password("password", &hash).unwrap());
    assert!(!pbkdf2_sha256::verify_password("passwore", &hash).unwrap());

    // Accepting '+' in place of '.' is allowed by the decoder.
    let plus_form = hash.replace('.', "+");
    assert!(plus_form.contains('+'));
    assert!(pbkdf2_sha256::verify_password("password", &plus_form).unwrap());

    // URL-safe substitutions are not ab64 characters.
    assert!(matches!(
        pbkdf2_sha256::verify_password("password", &hash.replace('.', "-")),
        Err(PasslibError::MalformedHash(_))
    ));
    assert!(matches!(
        pbkdf2_sha256::verify_password("password", &hash.replace('/', "_")),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn adapted_base64_dot_and_slash_vectors_sha512() {
    let hash =
        pbkdf2_sha512::hash_password_with_salt("password", 1000, b"1234567890123456").unwrap();
    assert_eq!(hash, SHA512_LONG_SALT_VECTOR);
    let checksum = part(&hash, 4);
    assert!(checksum.contains('/'));
    assert!(!checksum.contains('.'));
    assert!(!checksum.contains('+'));
    assert!(!hash.contains('='));
    assert!(pbkdf2_sha512::verify_password("password", &hash).unwrap());
    assert!(!pbkdf2_sha512::verify_password("passwore", &hash).unwrap());
    assert!(matches!(
        pbkdf2_sha512::verify_password("password", &hash.replace('/', "_")),
        Err(PasslibError::MalformedHash(_))
    ));

    // SHA512_VECTOR has '.' in its checksum: '+' is accepted in its place and
    // '-' (URL-safe) is rejected.
    assert!(part(SHA512_VECTOR, 4).contains('.'));
    let plus_form = SHA512_VECTOR.replace('.', "+");
    assert!(pbkdf2_sha512::verify_password("password", &plus_form).unwrap());
    assert!(matches!(
        pbkdf2_sha512::verify_password("password", &SHA512_VECTOR.replace('.', "-")),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn empty_password_vector() {
    let hash = pbkdf2_sha256::hash_password_with_salt("", 1000, b"salt").unwrap();
    assert_eq!(hash, SHA256_EMPTY_PASSWORD_VECTOR);
    assert!(pbkdf2_sha256::verify_password("", &hash).unwrap());
    assert!(!pbkdf2_sha256::verify_password(" ", &hash).unwrap());
    assert!(!pbkdf2_sha256::verify_password("password", &hash).unwrap());
}

#[test]
fn unicode_password_vector_and_no_normalization() {
    assert_eq!(
        pbkdf2_sha512::hash_password_with_salt("pässwörd", 1000, b"salt").unwrap(),
        SHA512_UNICODE_VECTOR
    );
    assert!(pbkdf2_sha512::verify_password("pässwörd", SHA512_UNICODE_VECTOR).unwrap());
    assert!(!pbkdf2_sha512::verify_password("passwörd", SHA512_UNICODE_VECTOR).unwrap());
    // Unicode normalization is not applied: NFD form differs from NFC form.
    let nfd = "pa\u{0308}sswo\u{0308}rd";
    assert_ne!(nfd, "pässwörd");
    assert!(!pbkdf2_sha512::verify_password(nfd, SHA512_UNICODE_VECTOR).unwrap());
    let nfd_hash = pbkdf2_sha512::hash_password_with_salt(nfd, 1000, b"salt").unwrap();
    assert_ne!(nfd_hash, SHA512_UNICODE_VECTOR);
    assert!(pbkdf2_sha512::verify_password(nfd, &nfd_hash).unwrap());
}

#[test]
fn sha256_rounds_2000_vector() {
    let hash =
        pbkdf2_sha256::hash_password_with_salt("password", 2000, b"0123456789abcdef").unwrap();
    assert_eq!(hash, SHA256_ROUNDS_2000_VECTOR);
    assert!(hash.starts_with("$pbkdf2-sha256$2000$"));
    assert!(pbkdf2_sha256::verify_password("password", &hash).unwrap());
    // The same salt and password with other rounds gives a different hash.
    let other =
        pbkdf2_sha256::hash_password_with_salt("password", 1000, b"0123456789abcdef").unwrap();
    assert_ne!(other, hash);
    // Changing only the stored round count invalidates the checksum.
    assert!(!pbkdf2_sha256::verify_password("password", &with_rounds(&hash, "1000")).unwrap());
    assert!(pbkdf2_sha256::verify_password("password", &other).unwrap());
}

#[test]
fn default_hashing_sha256_format_and_random_salt() {
    let first = pbkdf2_sha256::hash_password("hunter2").unwrap();
    let second = pbkdf2_sha256::hash_password("hunter2").unwrap();

    assert!(first.starts_with("$pbkdf2-sha256$29000$"));
    assert_eq!(first.matches('$').count(), 4);
    assert!(!first.contains('='));
    let parts: Vec<&str> = first.split('$').collect();
    assert_eq!(parts.len(), 5);
    assert_eq!(parts[1], "pbkdf2-sha256");
    assert_eq!(parts[2], "29000");
    // 16-byte salt -> 22 ab64 characters; 32-byte checksum -> 43 characters.
    assert_eq!(parts[3].chars().count(), 22);
    assert_eq!(parts[4].chars().count(), 43);

    // Fresh salt each time: hashes differ, both verify.
    assert_ne!(first, second);
    assert_ne!(parts[3], part(&second, 3));
    assert!(pbkdf2_sha256::verify_password("hunter2", &first).unwrap());
    assert!(pbkdf2_sha256::verify_password("hunter2", &second).unwrap());
    assert!(!pbkdf2_sha256::verify_password("hunter3", &first).unwrap());
}

#[test]
fn default_hashing_sha512_format_and_random_salt() {
    let first = pbkdf2_sha512::hash_password("correct horse").unwrap();
    let second = pbkdf2_sha512::hash_password("correct horse").unwrap();

    assert!(first.starts_with("$pbkdf2-sha512$29000$"));
    assert_eq!(first.matches('$').count(), 4);
    assert!(!first.contains('='));
    let parts: Vec<&str> = first.split('$').collect();
    assert_eq!(parts[1], "pbkdf2-sha512");
    assert_eq!(parts[2], "29000");
    // 16-byte salt -> 22 characters; 64-byte checksum -> 86 characters.
    assert_eq!(parts[3].chars().count(), 22);
    assert_eq!(parts[4].chars().count(), 86);

    assert_ne!(first, second);
    assert!(pbkdf2_sha512::verify_password("correct horse", &first).unwrap());
    assert!(pbkdf2_sha512::verify_password("correct horse", &second).unwrap());
    assert!(!pbkdf2_sha512::verify_password("correct hors", &first).unwrap());
}

#[test]
fn hash_password_with_rounds_uses_requested_rounds() {
    let sha256 = pbkdf2_sha256::hash_password_with_rounds("secret", 1000).unwrap();
    assert!(sha256.starts_with("$pbkdf2-sha256$1000$"));
    assert_eq!(part(&sha256, 3).chars().count(), 22);
    assert_eq!(part(&sha256, 4).chars().count(), 43);
    assert!(pbkdf2_sha256::verify_password("secret", &sha256).unwrap());
    assert_ne!(
        sha256,
        pbkdf2_sha256::hash_password_with_rounds("secret", 1000).unwrap()
    );

    let sha512 = pbkdf2_sha512::hash_password_with_rounds("secret", 1500).unwrap();
    assert!(sha512.starts_with("$pbkdf2-sha512$1500$"));
    assert_eq!(part(&sha512, 3).chars().count(), 22);
    assert_eq!(part(&sha512, 4).chars().count(), 86);
    assert!(pbkdf2_sha512::verify_password("secret", &sha512).unwrap());
    assert!(!pbkdf2_sha512::verify_password("secret2", &sha512).unwrap());

    let older = pbkdf2_sha512::hash_password_with_rounds("secret", 1000).unwrap();
    assert_ne!(older, sha512);
    assert!(!pbkdf2_sha512::verify_password("secret", &with_rounds(&sha512, "1000")).unwrap());
}

#[test]
fn rounds_bounds_are_validated() {
    for bad in [0u32, 1, 999, 100_000_000, u32::MAX] {
        assert_eq!(
            pbkdf2_sha256::hash_password_with_salt("pw", bad, b"salt"),
            Err(PasslibError::InvalidRounds(bad))
        );
        assert_eq!(
            pbkdf2_sha512::hash_password_with_salt("pw", bad, b"salt"),
            Err(PasslibError::InvalidRounds(bad))
        );
        assert_eq!(
            pbkdf2_sha256::hash_password_with_rounds("pw", bad),
            Err(PasslibError::InvalidRounds(bad))
        );
        assert_eq!(
            pbkdf2_sha512::hash_password_with_rounds("pw", bad),
            Err(PasslibError::InvalidRounds(bad))
        );
    }

    // 1000 (lower bound) and 2000 work in practice; the upper bound
    // 99,999,999 is accepted by parsing without running the KDF.
    let at_max = with_rounds(SHA256_VECTOR, "99999999");
    assert_eq!(needs_update(&at_max), Ok(false));
    let at_max_512 = with_rounds(SHA512_VECTOR, "99999999");
    assert_eq!(needs_update(&at_max_512), Ok(false));

    assert_eq!(
        pbkdf2_sha256::verify_password("password", &with_rounds(SHA256_VECTOR, "999")),
        Err(PasslibError::InvalidRounds(999))
    );
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &with_rounds(SHA256_VECTOR, "0")),
        Err(PasslibError::InvalidRounds(0))
    );
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &with_rounds(SHA256_VECTOR, "100000000")),
        Err(PasslibError::InvalidRounds(100_000_000))
    );
    // Decimal values above u32::MAX saturate in the error value.
    assert_eq!(
        pbkdf2_sha256::verify_password(
            "password",
            &with_rounds(SHA256_VECTOR, "99999999999999999999")
        ),
        Err(PasslibError::InvalidRounds(u32::MAX))
    );
    assert_eq!(
        pbkdf2_sha512::verify_password("password", &with_rounds(SHA512_VECTOR, "999")),
        Err(PasslibError::InvalidRounds(999))
    );
}

#[test]
fn salt_length_bounds() {
    for bad in [b"".as_slice(), b"abc", &[0u8; 65]] {
        assert_eq!(
            pbkdf2_sha256::hash_password_with_salt("pw", 1000, bad),
            Err(PasslibError::InvalidSalt)
        );
        assert_eq!(
            pbkdf2_sha512::hash_password_with_salt("pw", 1000, bad),
            Err(PasslibError::InvalidSalt)
        );
    }

    // Minimum length: 4 bytes.
    let short = pbkdf2_sha256::hash_password_with_salt("pw", 1000, b"salt").unwrap();
    assert_eq!(part(&short, 3), "c2FsdA");
    assert!(pbkdf2_sha256::verify_password("pw", &short).unwrap());

    // Maximum length: 64 bytes (86 ab64 characters).
    let salt = [0x5au8; 64];
    let long = pbkdf2_sha512::hash_password_with_salt("pw", 1000, &salt).unwrap();
    assert_eq!(part(&long, 3).chars().count(), 86);
    assert!(!long.contains('='));
    assert!(pbkdf2_sha512::verify_password("pw", &long).unwrap());
    assert!(!pbkdf2_sha512::verify_password("px", &long).unwrap());
}

#[test]
fn verify_rejects_hashes_of_the_other_algorithm() {
    let err = pbkdf2_sha256::verify_password("password", SHA512_VECTOR).unwrap_err();
    assert!(
        matches!(err, PasslibError::MalformedHash(message) if message.contains("pbkdf2-sha256"))
    );
    let err = pbkdf2_sha512::verify_password("password", SHA256_VECTOR).unwrap_err();
    assert!(
        matches!(err, PasslibError::MalformedHash(message) if message.contains("pbkdf2-sha512"))
    );
    assert!(matches!(
        pbkdf2_sha256::verify_password(
            "password",
            "$pbkdf2-sha256$1000$c2FsdA$" /* empty checksum */
        ),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn malformed_hashes_are_rejected() {
    let long_salt = format!(
        "$pbkdf2-sha256$1000${}${}",
        "A".repeat(87),
        part(SHA256_VECTOR, 4)
    );
    let bad_sha256 = [
        "".to_owned(),
        "not-a-hash".to_owned(),
        "password".to_owned(),
        "$pbkdf2-sha256$".to_owned(),
        "$pbkdf2-sha256$1000".to_owned(),
        "$pbkdf2-sha256$1000$c2FsdA".to_owned(),
        format!("{SHA256_VECTOR}$extra"),
        format!(
            "pbkdf2-sha256$1000${}${}",
            part(SHA256_VECTOR, 3),
            part(SHA256_VECTOR, 4)
        ),
        with_rounds(SHA256_VECTOR, "abc"),
        with_rounds(SHA256_VECTOR, ""),
        with_rounds(SHA256_VECTOR, "-1000"),
        with_rounds(SHA256_VECTOR, "10.5"),
        with_rounds(SHA256_VECTOR, "+1000"),
        format!("$pbkdf2-sha256$1000$*2FsdA${}", part(SHA256_VECTOR, 4)),
        format!(
            "$pbkdf2-sha256$1000${}$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33L*",
            part(SHA256_VECTOR, 3)
        ),
        format!("{SHA256_VECTOR}="),
        "$pbkdf2-sha256$1000$c2FsdA$".to_owned(),
        // Truncated checksum: 31 bytes instead of 32.
        "$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33L".to_owned(),
        // 64-byte (sha512) checksum on a sha256 hash.
        format!("$pbkdf2-sha256$1000$c2FsdA${}", part(SHA512_VECTOR, 4)),
        // Salt shorter than 4 bytes ("a" is one byte).
        format!("$pbkdf2-sha256$1000$YQ${}", part(SHA256_VECTOR, 4)),
        // Salt of 65 bytes.
        long_salt,
        // Padding inside the salt.
        format!("$pbkdf2-sha256$1000$c2FsdA==${}", part(SHA256_VECTOR, 4)),
    ];
    for hash in &bad_sha256 {
        let result = pbkdf2_sha256::verify_password("password", hash);
        assert!(
            matches!(result, Err(PasslibError::MalformedHash(_))),
            "expected MalformedHash for {hash:?}, got {result:?}"
        );
    }

    // A 32-byte checksum on a sha512 hash is malformed.
    let short_sha512 = format!("$pbkdf2-sha512$1000$c2FsdA${}", part(SHA256_VECTOR, 4));
    assert!(matches!(
        pbkdf2_sha512::verify_password("password", &short_sha512),
        Err(PasslibError::MalformedHash(_))
    ));
    assert!(matches!(
        pbkdf2_sha512::verify_password("password", "$pbkdf2-sha512$1000$c2FsdA$abc!"),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn tampered_hashes_fail_verification() {
    // Checksum tamper and salt tamper keep valid base64 and lengths, so
    // verification returns Ok(false), not an error.
    let checksum_tampered = tamper_part(SHA256_VECTOR, 4);
    assert_ne!(checksum_tampered, SHA256_VECTOR);
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &checksum_tampered),
        Ok(false)
    );
    let salt_tampered = tamper_part(SHA256_VECTOR, 3);
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &salt_tampered),
        Ok(false)
    );
    let sha512_checksum_tampered = tamper_part(SHA512_VECTOR, 4);
    assert_eq!(
        pbkdf2_sha512::verify_password("password", &sha512_checksum_tampered),
        Ok(false)
    );
    let sha512_salt_tampered = tamper_part(SHA512_LONG_SALT_VECTOR, 3);
    assert_eq!(
        pbkdf2_sha512::verify_password("password", &sha512_salt_tampered),
        Ok(false)
    );

    // Round tamper within range recomputes and fails; outside range errors.
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &with_rounds(SHA256_VECTOR, "1001")),
        Ok(false)
    );
    assert_eq!(
        pbkdf2_sha256::verify_password("password", &with_rounds(SHA256_VECTOR, "999")),
        Err(PasslibError::InvalidRounds(999))
    );
    // Algorithm prefix tamper is malformed for the module.
    assert!(matches!(
        pbkdf2_sha256::verify_password("password", &SHA256_VECTOR.replacen("sha256", "sha512", 1)),
        Err(PasslibError::MalformedHash(_))
    ));
    // A trailing dot in the checksum is not valid base64 unless canonical.
    let bad_char = format!("{SHA256_VECTOR}!");
    assert!(matches!(
        pbkdf2_sha256::verify_password("password", &bad_char),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn identify_looks_at_the_algorithm_prefix() {
    assert_eq!(identify(SHA256_VECTOR), Some("pbkdf2_sha256"));
    assert_eq!(identify(SHA512_VECTOR), Some("pbkdf2_sha512"));
    assert_eq!(identify("$pbkdf2-sha256$"), Some("pbkdf2_sha256"));
    assert_eq!(identify("$pbkdf2-sha512$garbage"), Some("pbkdf2_sha512"));
    assert_eq!(identify(""), None);
    assert_eq!(identify("password"), None);
    assert_eq!(identify("$2b$12$abcdefghijklmnopqrstuv"), None);
    assert_eq!(identify("$pbkdf2-md5$1000$c2FsdA$AAAA"), None);
    assert_eq!(identify("$PBKDF2-SHA256$1000$c2FsdA$AAAA"), None);
    assert_eq!(identify(" $pbkdf2-sha256$1000$c2FsdA$AAAA"), None);
    assert_eq!(identify(&format!("x{SHA256_VECTOR}")), None);
}

#[test]
fn needs_update_compares_rounds_with_default() {
    assert_eq!(DEFAULT_ROUNDS, 29_000);
    assert_eq!(
        needs_update("$pbkdf2-sha256$1000$c2FsdA$YywoEuRtRgQQK6dhjp1tfS.BKPYma0oDJk0qBGC33LM"),
        Ok(true)
    );
    assert_eq!(needs_update(SHA256_VECTOR), Ok(true));
    assert_eq!(needs_update(SHA512_VECTOR), Ok(true));
    assert_eq!(needs_update(&with_rounds(SHA256_VECTOR, "28999")), Ok(true));
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "29000")),
        Ok(false)
    );
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "30000")),
        Ok(false)
    );
    assert_eq!(needs_update(&with_rounds(SHA512_VECTOR, "28999")), Ok(true));
    assert_eq!(
        needs_update(&with_rounds(SHA512_VECTOR, "29000")),
        Ok(false)
    );
    assert_eq!(
        needs_update(&with_rounds(SHA512_VECTOR, "100000")),
        Ok(false)
    );

    // Parsing errors:
    assert!(matches!(
        needs_update("password"),
        Err(PasslibError::MalformedHash(_))
    ));
    assert!(matches!(
        needs_update("$pbkdf2-md5$1000$c2FsdA$AAAA"),
        Err(PasslibError::MalformedHash(_))
    ));
    assert!(matches!(
        needs_update("$pbkdf2-sha256$1000$c2FsdA$short"),
        Err(PasslibError::MalformedHash(_))
    ));
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "999")),
        Err(PasslibError::InvalidRounds(999))
    );
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "100000000")),
        Err(PasslibError::InvalidRounds(100_000_000))
    );
    assert!(matches!(
        needs_update(&with_rounds(SHA256_VECTOR, "abc")),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn verify_and_update_rehashes_old_sha256_hashes() {
    let (valid, new_hash) = pbkdf2_sha256::verify_and_update("password", SHA256_VECTOR).unwrap();
    assert!(valid);
    let new_hash = new_hash.expect("rounds below default must produce a new hash");
    assert!(new_hash.starts_with("$pbkdf2-sha256$29000$"));
    assert_ne!(new_hash, SHA256_VECTOR);
    assert_ne!(part(&new_hash, 3), part(SHA256_VECTOR, 3), "fresh salt");
    assert_eq!(part(&new_hash, 3).chars().count(), 22);
    assert_eq!(part(&new_hash, 4).chars().count(), 43);
    assert!(!new_hash.contains('='));
    assert!(pbkdf2_sha256::verify_password("password", &new_hash).unwrap());
    assert!(!pbkdf2_sha256::verify_password("wrong", &new_hash).unwrap());
    assert_eq!(needs_update(&new_hash), Ok(false));

    // 28,999 rounds is also below the default.
    let just_below = pbkdf2_sha256::hash_password_with_salt("password", 28_999, b"salt").unwrap();
    let (valid, updated) = pbkdf2_sha256::verify_and_update("password", &just_below).unwrap();
    assert!(valid);
    let updated = updated.expect("28,999 rounds must be updated");
    assert!(updated.starts_with("$pbkdf2-sha256$29000$"));
    assert!(pbkdf2_sha256::verify_password("password", &updated).unwrap());
}

#[test]
fn verify_and_update_rehashes_old_sha512_hashes() {
    let (valid, new_hash) = pbkdf2_sha512::verify_and_update("password", SHA512_VECTOR).unwrap();
    assert!(valid);
    let new_hash = new_hash.expect("rounds below default must produce a new hash");
    assert!(new_hash.starts_with("$pbkdf2-sha512$29000$"));
    assert_ne!(new_hash, SHA512_VECTOR);
    assert_ne!(part(&new_hash, 3), part(SHA512_VECTOR, 3), "fresh salt");
    assert_eq!(part(&new_hash, 4).chars().count(), 86);
    assert!(!new_hash.contains('='));
    assert!(pbkdf2_sha512::verify_password("password", &new_hash).unwrap());
    assert!(!pbkdf2_sha512::verify_password("nope", &new_hash).unwrap());

    let old_512 =
        pbkdf2_sha512::hash_password_with_salt("s3cret", 1000, b"1234567890123456").unwrap();
    let (valid, updated) = pbkdf2_sha512::verify_and_update("s3cret", &old_512).unwrap();
    assert!(valid);
    let updated = updated.expect("must update");
    assert!(updated.starts_with("$pbkdf2-sha512$29000$"));
    assert!(pbkdf2_sha512::verify_password("s3cret", &updated).unwrap());
}

#[test]
fn verify_and_update_does_not_rehash_when_current_or_wrong() {
    // Wrong password: valid = false, no rehash, even with old rounds.
    assert_eq!(
        pbkdf2_sha256::verify_and_update("wrong", SHA256_VECTOR),
        Ok((false, None))
    );
    assert_eq!(
        pbkdf2_sha512::verify_and_update("wrong", SHA512_VECTOR),
        Ok((false, None))
    );

    // Rounds equal to the default: valid = true, nothing to update.
    let current = pbkdf2_sha256::hash_password_with_salt("pw", DEFAULT_ROUNDS, b"salt").unwrap();
    assert_eq!(
        pbkdf2_sha256::verify_and_update("pw", &current),
        Ok((true, None))
    );
    // Rounds above the default: valid = true, nothing to update.
    let newer = pbkdf2_sha512::hash_password_with_salt("pw", 30_000, b"salt").unwrap();
    assert_eq!(
        pbkdf2_sha512::verify_and_update("pw", &newer),
        Ok((true, None))
    );
    assert_eq!(
        pbkdf2_sha512::verify_and_update("bad", &newer),
        Ok((false, None))
    );

    // Default-hashed password is already current.
    let fresh = pbkdf2_sha256::hash_password("fresh").unwrap();
    assert_eq!(
        pbkdf2_sha256::verify_and_update("fresh", &fresh),
        Ok((true, None))
    );
}

#[test]
fn verify_and_update_propagates_hash_errors() {
    assert!(matches!(
        pbkdf2_sha256::verify_and_update("password", "garbage"),
        Err(PasslibError::MalformedHash(_))
    ));
    assert_eq!(
        pbkdf2_sha256::verify_and_update("password", &with_rounds(SHA256_VECTOR, "999")),
        Err(PasslibError::InvalidRounds(999))
    );
    assert!(matches!(
        pbkdf2_sha512::verify_and_update("password", SHA256_VECTOR),
        Err(PasslibError::MalformedHash(_))
    ));
}

#[test]
fn errors_display_and_traits() {
    assert_error_trait::<PasslibError>();

    let malformed = PasslibError::MalformedHash("missing fields".to_owned());
    assert_eq!(malformed.to_string(), "malformed hash: missing fields");
    let rounds = PasslibError::InvalidRounds(999);
    assert!(rounds.to_string().contains("999"));
    assert!(rounds.to_string().contains("1000"));
    let salt = PasslibError::InvalidSalt;
    assert!(salt.to_string().contains("salt"));
    let random = PasslibError::Random("os failure".to_owned());
    assert!(random.to_string().contains("os failure"));

    assert_ne!(salt, PasslibError::InvalidRounds(1000));
    assert_ne!(rounds, PasslibError::InvalidRounds(1000));
    assert_eq!(
        PasslibError::MalformedHash("x".to_owned()).clone(),
        PasslibError::MalformedHash("x".to_owned())
    );
}

#[test]
fn upper_round_bound_is_validated_without_hashing() {
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "100000000")),
        Err(PasslibError::InvalidRounds(100_000_000))
    );
    assert_eq!(
        needs_update(&with_rounds(SHA512_VECTOR, "99999999999999999999")),
        Err(PasslibError::InvalidRounds(u32::MAX))
    );
    assert_eq!(
        needs_update(&with_rounds(SHA256_VECTOR, "99999999")),
        Ok(false)
    );
    assert_eq!(needs_update(&with_rounds(SHA512_VECTOR, "1000")), Ok(true));
}
