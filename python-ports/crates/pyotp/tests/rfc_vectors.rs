use pyotp::{Algorithm, Hotp, Totp};

/// RFC 4226 / RFC 6238 SHA-1 secret: ASCII "12345678901234567890".
const SECRET_SHA1: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
/// RFC 6238 SHA-256 secret: ASCII "12345678901234567890123456789012".
const SECRET_SHA256: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZA====";
/// RFC 6238 SHA-512 secret: ASCII "1234567890123456789012345678901234567890123456789012345678901234".
const SECRET_SHA512: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNA=";
/// Base32 of "Hello!".
const SECRET_HELLO: &str = "JBSWY3DPEE";

#[test]
fn rfc_4226_hotp_vectors() {
    let hotp = Hotp::new(SECRET_SHA1).unwrap();
    let expected = [
        "755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583", "399871",
        "520489",
    ];
    for (counter, code) in expected.iter().enumerate() {
        let counter = counter as u64;
        assert_eq!(hotp.at(counter), *code, "counter {counter}");
        assert!(hotp.verify(code, counter), "verify counter {counter}");
    }
    assert_eq!(hotp.digits(), 6);
    assert_eq!(hotp.algorithm(), Algorithm::Sha1);
    assert_eq!(hotp.secret(), SECRET_SHA1);
}

#[test]
fn rfc_4226_eight_digit_vectors() {
    let hotp = Hotp::builder(SECRET_SHA1).digits(8).build().unwrap();
    let expected = ["84755224", "94287082", "37359152", "26969429"];
    for (counter, code) in expected.iter().enumerate() {
        assert_eq!(hotp.at(counter as u64), *code, "counter {counter}");
        assert!(hotp.verify(code, counter as u64));
    }
    assert!(!hotp.verify("94287082", 0));
    assert!(!hotp.verify("287082", 1));
}

#[test]
fn rfc_6238_totp_vectors() {
    let times = [
        59u64,
        1_111_111_109,
        1_111_111_111,
        1_234_567_890,
        2_000_000_000,
        20_000_000_000,
    ];
    let sha1 = Totp::builder(SECRET_SHA1)
        .digits(8)
        .algorithm(Algorithm::Sha1)
        .build()
        .unwrap();
    let sha256 = Totp::builder(SECRET_SHA256)
        .digits(8)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    let sha512 = Totp::builder(SECRET_SHA512)
        .digits(8)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();

    let expected_sha1 = [
        "94287082", "07081804", "14050471", "89005924", "69279037", "65353130",
    ];
    let expected_sha256 = [
        "46119246", "68084774", "67062674", "91819424", "90698825", "77737706",
    ];
    let expected_sha512 = [
        "90693936", "25091201", "99943326", "93441116", "38618901", "47863826",
    ];

    for (index, time) in times.iter().enumerate() {
        let time = *time;
        assert_eq!(sha1.at(time), expected_sha1[index], "sha1 at {time}");
        assert_eq!(sha256.at(time), expected_sha256[index], "sha256 at {time}");
        assert_eq!(sha512.at(time), expected_sha512[index], "sha512 at {time}");
        assert!(sha1.verify(expected_sha1[index], time));
        assert!(sha256.verify(expected_sha256[index], time));
        assert!(sha512.verify(expected_sha512[index], time));
    }

    // Secrets are normalized: uppercase base32 with padding removed.
    assert_eq!(sha1.secret(), SECRET_SHA1);
    assert_eq!(sha256.secret(), SECRET_SHA256.trim_end_matches('='));
    assert_eq!(sha512.secret(), SECRET_SHA512.trim_end_matches('='));
    assert_eq!(sha1.algorithm(), Algorithm::Sha1);
    assert_eq!(sha256.algorithm(), Algorithm::Sha256);
    assert_eq!(sha512.algorithm(), Algorithm::Sha512);
}

#[test]
fn rfc_6238_vectors_at_default_six_digits() {
    let sha1 = Totp::new(SECRET_SHA1).unwrap();
    let sha256 = Totp::builder(SECRET_SHA256)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    let sha512 = Totp::builder(SECRET_SHA512)
        .digits(10)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();

    // Truncating the RFC 6238 values to six digits keeps leading zeroes.
    assert_eq!(sha1.at(59), "287082");
    assert_eq!(sha1.at(1_111_111_109), "081804");
    assert_eq!(sha1.at(1_111_111_111), "050471");
    assert_eq!(sha1.at(1_234_567_890), "005924");
    assert_eq!(sha1.at(2_000_000_000), "279037");
    assert_eq!(sha1.at(20_000_000_000), "353130");

    assert_eq!(sha256.at(59), "119246");
    assert_eq!(sha256.at(1_111_111_109), "084774");
    assert_eq!(sha256.at(1_234_567_890), "819424");

    assert_eq!(sha512.at(59), "0490693936");
    assert_eq!(sha512.at(1_111_111_109), "0225091201");
    assert_eq!(sha512.at(1_111_111_111), "1899943326");
    assert_eq!(sha512.at(1_234_567_890), "1493441116");
    assert_eq!(sha512.at(2_000_000_000), "1938618901");
    assert_eq!(sha512.at(20_000_000_000), "1047863826");
}

#[test]
fn time_step_boundaries() {
    let totp = Totp::new(SECRET_SHA1).unwrap();
    // counter 0 covers seconds 0..=29, counter 1 covers 30..=59.
    assert_eq!(totp.at(0), "755224");
    assert_eq!(totp.at(29), "755224");
    assert_eq!(totp.at(30), "287082");
    assert_eq!(totp.at(59), "287082");
    assert_eq!(totp.at(60), "359152");
    assert_eq!(totp.at(89), "359152");
    assert_eq!(totp.at(90), "969429");

    let totp8 = Totp::builder(SECRET_SHA1).digits(8).build().unwrap();
    assert_eq!(totp8.at(0), "84755224");
    assert_eq!(totp8.at(29), "84755224");
    assert_eq!(totp8.at(30), "94287082");
    assert_eq!(totp8.at(59), "94287082");
}

#[test]
fn custom_period_and_digits() {
    let seven = Hotp::builder(SECRET_SHA1).digits(7).build().unwrap();
    assert_eq!(seven.at(0), "4755224");
    assert_eq!(seven.at(5), "8254676");
    let nine = Hotp::builder(SECRET_SHA1).digits(9).build().unwrap();
    assert_eq!(nine.at(0), "284755224");
    let ten = Hotp::builder(SECRET_SHA1).digits(10).build().unwrap();
    assert_eq!(ten.at(0), "1284755224");
    assert_eq!(ten.at(1), "1094287082");
    assert!(ten.verify("1094287082", 1));
    assert!(!ten.verify("094287082", 1));

    // A 60 second time step doubles the counter for the same timestamp.
    let totp60 = Totp::builder(SECRET_SHA1).interval(60).build().unwrap();
    assert_eq!(totp60.at(59), "755224");
    assert_eq!(totp60.at(60), "287082");
    assert_eq!(totp60.at(119), "287082");
    assert_eq!(totp60.at(120), "359152");

    // SHA-256 with six digits.
    let sha256 = Totp::builder(SECRET_SHA256)
        .digits(6)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(sha256.at(59), "119246");
    assert_eq!(sha256.at(1_234_567_890), "819424");
}

#[test]
fn custom_key_hello_vectors() {
    let hotp = Hotp::new(SECRET_HELLO).unwrap();
    assert_eq!(hotp.at(0), "914136");
    assert_eq!(hotp.at(1), "945916");

    let sha1_8 = Hotp::builder(SECRET_HELLO).digits(8).build().unwrap();
    assert_eq!(sha1_8.at(1), "91945916");

    let sha256_8 = Hotp::builder(SECRET_HELLO)
        .digits(8)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(sha256_8.at(42), "35798479");
    assert!(sha256_8.verify(" 35798479 ", 42));
    assert!(!sha256_8.verify("35798479", 43));

    let sha512_10 = Hotp::builder(SECRET_HELLO)
        .digits(10)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(sha512_10.at(42), "1062105340");

    let sha512_6 = Hotp::builder(SECRET_HELLO)
        .algorithm(Algorithm::Sha512)
        .build()
        .unwrap();
    assert_eq!(sha512_6.at(1), "164616");

    let totp_sha1_8 = Totp::builder(SECRET_HELLO).digits(8).build().unwrap();
    assert_eq!(totp_sha1_8.at(59), "91945916");

    let totp_sha256_8 = Totp::builder(SECRET_HELLO)
        .digits(8)
        .algorithm(Algorithm::Sha256)
        .build()
        .unwrap();
    assert_eq!(totp_sha256_8.at(59), "39816591");
    assert!(totp_sha256_8.verify("39816591", 30));
    assert!(totp_sha256_8.verify("39816591", 59));
    assert!(!totp_sha256_8.verify("39816591", 60));
    assert!(!totp_sha256_8.verify("39816591", 89));

    // Base32 of "Hello".
    let hello = Totp::new("JBSWY3DP").unwrap();
    assert_eq!(hello.at(0), "050147");
}
