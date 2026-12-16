use std::collections::BTreeMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use jwt::{
    decode, decode_at, decode_with_validation, encode, encode_with_header, Algorithm, Header,
    JwtError, Validation,
};
use serde_json::{json, Value};
use sha2::{Sha256, Sha384, Sha512};

const KEY: &[u8] = b"secret-key-0123456789";
const HS256_HEADER: &str = r#"{"alg":"HS256","typ":"JWT"}"#;

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn unb64(segment: &str) -> Vec<u8> {
    URL_SAFE_NO_PAD.decode(segment).unwrap()
}

fn raw_sign(algorithm: Algorithm, key: &[u8], input: &[u8]) -> Vec<u8> {
    macro_rules! mac_with {
        ($digest:ty) => {{
            let mut mac = Hmac::<$digest>::new_from_slice(key).unwrap();
            mac.update(input);
            mac.finalize().into_bytes().to_vec()
        }};
    }
    match algorithm {
        Algorithm::HS256 => mac_with!(Sha256),
        Algorithm::HS384 => mac_with!(Sha384),
        Algorithm::HS512 => mac_with!(Sha512),
    }
}

fn raw_token(header_json: &str, claims_json: &str, key: &[u8], algorithm: Algorithm) -> String {
    let header = b64(header_json.as_bytes());
    let claims = b64(claims_json.as_bytes());
    let signing_input = format!("{header}.{claims}");
    let signature = raw_sign(algorithm, key, signing_input.as_bytes());
    format!("{signing_input}.{}", b64(&signature))
}

fn signed_hs256(claims: Value) -> String {
    encode(&claims, KEY, Algorithm::HS256).unwrap()
}

fn assert_error_trait<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn independent_hmac_vectors_match() {
    // Vectors computed with Python's hmac/hashlib (not with this crate).
    let claims = json!({"sub": "1234567890", "name": "John Doe", "iat": 1516239022});
    let token = encode(&claims, b"your-256-bit-secret", Algorithm::HS256).unwrap();
    assert_eq!(
        token,
        "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpYXQiOjE1MTYyMzkwMjIsIm5hbWUiOiJKb2huIERvZSIsInN1YiI6IjEyMzQ1Njc4OTAifQ.fdOPQ05ZfRhkST2-rIWgUpbqUsVhkkNVNcuG7Ki0s-8"
    );
    let decoded = decode_at(
        &token,
        b"your-256-bit-secret",
        &[Algorithm::HS256],
        &Validation::new(),
        1_600_000_000,
    )
    .unwrap();
    assert_eq!(decoded.claims, claims);
    assert_eq!(decoded.header.typ.as_deref(), Some("JWT"));

    let simple = json!({"sub": "u1"});
    let vectors = [
        (
            Algorithm::HS256,
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJ1MSJ9.6yxAfZ7BDnghfTi9Vt1FygArW9xVldBTzBuj3ozrJQE",
        ),
        (
            Algorithm::HS384,
            "eyJhbGciOiJIUzM4NCIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJ1MSJ9.oMllELWbdQnr76VZMoTnNNSvdTJzUF0is-P4UdkDTs6x7ChGOyGAH6R2VH3zEI2o",
        ),
        (
            Algorithm::HS512,
            "eyJhbGciOiJIUzUxMiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJ1MSJ9.6JZdi2BTi21ApLsDYF7fEjrb-g8vThT76ZRWMJZPkH0xOp9mX0XSXA9cFI6Y310r-C5uxneQuvR-_e1udMDaTA",
        ),
    ];
    for (algorithm, expected) in vectors {
        let token = encode(&simple, KEY, algorithm).unwrap();
        assert_eq!(token, expected, "algorithm={algorithm:?}");
        let decoded = decode(&token, KEY, &[algorithm]).unwrap();
        assert_eq!(decoded.claims, simple);
        assert_eq!(decoded.header.alg, algorithm);
    }
}

#[test]
fn roundtrip_all_algorithms() {
    let claims = json!({"sub": "1234567890", "name": "John Doe", "admin": true});
    for algorithm in [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512] {
        let token = encode(&claims, KEY, algorithm).unwrap();
        let segments: Vec<&str> = token.split('.').collect();
        assert_eq!(segments.len(), 3);
        assert!(!token.contains('='));
        assert!(!token.contains('+'));
        assert!(!token.contains('/'));

        let expected_header = format!("{{\"alg\":\"{}\",\"typ\":\"JWT\"}}", algorithm.name());
        assert_eq!(
            String::from_utf8(unb64(segments[0])).unwrap(),
            expected_header
        );
        assert_eq!(
            unb64(segments[1]),
            serde_json::to_vec(&claims).unwrap(),
            "claims serialization is compact and sorted"
        );

        let decoded = decode(&token, KEY, &[algorithm]).unwrap();
        assert_eq!(decoded.header, Header::new(algorithm));
        assert_eq!(decoded.claims, claims);
    }
}

#[test]
fn header_json_for_encode_is_exact() {
    for (algorithm, expected) in [
        (Algorithm::HS256, r#"{"alg":"HS256","typ":"JWT"}"#),
        (Algorithm::HS384, r#"{"alg":"HS384","typ":"JWT"}"#),
        (Algorithm::HS512, r#"{"alg":"HS512","typ":"JWT"}"#),
    ] {
        let token = encode(&json!({"sub": "u1"}), KEY, algorithm).unwrap();
        let header_segment = token.split('.').next().unwrap();
        assert_eq!(String::from_utf8(unb64(header_segment)).unwrap(), expected);
    }
}

#[test]
fn signature_lengths_match_algorithm() {
    for (algorithm, expected_bytes, expected_chars) in [
        (Algorithm::HS256, 32usize, 43usize),
        (Algorithm::HS384, 48usize, 64usize),
        (Algorithm::HS512, 64usize, 86usize),
    ] {
        let token = encode(&json!({"sub": "u1"}), KEY, algorithm).unwrap();
        let signature = token.split('.').nth(2).unwrap();
        let (signing_input, _) = token.rsplit_once('.').unwrap();
        assert_eq!(signature.len(), expected_chars);
        assert_eq!(unb64(signature).len(), expected_bytes);
        assert_eq!(
            unb64(signature),
            raw_sign(algorithm, KEY, signing_input.as_bytes())
        );
    }
}

#[test]
fn encode_with_header_emits_typ_kid_then_sorted_extra() {
    let mut extra = BTreeMap::new();
    extra.insert("z".to_owned(), json!(true));
    extra.insert("aud".to_owned(), json!("api"));
    // Reserved names in `extra` are ignored: the typed fields win.
    extra.insert("alg".to_owned(), json!("HS512"));
    extra.insert("kid".to_owned(), json!("ignored"));
    let header = Header {
        alg: Algorithm::HS512,
        typ: Some("at+jwt".to_owned()),
        kid: Some("key-1".to_owned()),
        extra,
    };

    let token = encode_with_header(&json!({"sub": "u1"}), KEY, &header).unwrap();
    let header_segment = token.split('.').next().unwrap();
    assert_eq!(
        String::from_utf8(unb64(header_segment)).unwrap(),
        r#"{"alg":"HS512","typ":"at+jwt","kid":"key-1","aud":"api","z":true}"#
    );

    let decoded = decode(&token, KEY, &[Algorithm::HS512]).unwrap();
    assert_eq!(decoded.header.alg, Algorithm::HS512);
    assert_eq!(decoded.header.typ.as_deref(), Some("at+jwt"));
    assert_eq!(decoded.header.kid.as_deref(), Some("key-1"));
    let mut expected_extra = BTreeMap::new();
    expected_extra.insert("aud".to_owned(), json!("api"));
    expected_extra.insert("z".to_owned(), json!(true));
    assert_eq!(decoded.header.extra, expected_extra);
    assert_eq!(decoded.claims, json!({"sub": "u1"}));
}

#[test]
fn encode_with_header_omits_absent_fields() {
    let header = Header {
        alg: Algorithm::HS256,
        typ: None,
        kid: None,
        extra: BTreeMap::new(),
    };
    let token = encode_with_header(&json!({"sub": "u1"}), KEY, &header).unwrap();
    let header_segment = token.split('.').next().unwrap();
    assert_eq!(
        String::from_utf8(unb64(header_segment)).unwrap(),
        r#"{"alg":"HS256"}"#
    );
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    assert_eq!(decoded.header, header);
}

#[test]
fn encode_requires_object_claims() {
    for claims in [
        json!(null),
        json!(true),
        json!(1),
        json!("text"),
        json!([1, 2, 3]),
    ] {
        match encode(&claims, KEY, Algorithm::HS256) {
            Err(JwtError::Json(message)) => {
                assert!(message.contains("JSON object"), "message={message}")
            }
            other => panic!("expected Json error for {claims}, got {other:?}"),
        }
    }
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some("k".to_owned());
    assert!(matches!(
        encode_with_header(&json!([]), KEY, &header),
        Err(JwtError::Json(_))
    ));
}

#[test]
fn empty_key_is_rejected_everywhere() {
    let valid = signed_hs256(json!({"sub": "u1"}));
    assert_eq!(
        encode(&json!({"sub": "u1"}), b"", Algorithm::HS256),
        Err(JwtError::InvalidKey)
    );
    // The key check runs before the claims shape check.
    assert_eq!(
        encode(&json!([1, 2]), b"", Algorithm::HS256),
        Err(JwtError::InvalidKey)
    );
    assert_eq!(
        encode_with_header(&json!({"sub": "u1"}), b"", &Header::new(Algorithm::HS512)),
        Err(JwtError::InvalidKey)
    );
    assert_eq!(
        decode(&valid, b"", &[Algorithm::HS256]),
        Err(JwtError::InvalidKey)
    );
    // The key check also runs before the token shape check.
    assert_eq!(
        decode("not-a-token", b"", &[Algorithm::HS256]),
        Err(JwtError::InvalidKey)
    );
    assert_eq!(
        decode_at(&valid, b"", &[Algorithm::HS256], &Validation::new(), 0),
        Err(JwtError::InvalidKey)
    );
    assert_eq!(
        decode_with_validation(&valid, b"", &[Algorithm::HS256], &Validation::new()),
        Err(JwtError::InvalidKey)
    );
}

#[test]
fn decode_rejects_malformed_token_shape() {
    let valid = signed_hs256(json!({"sub": "u1"}));
    let parts: Vec<String> = valid.split('.').map(str::to_owned).collect();
    let malformed = [
        String::new(),
        "abc".to_owned(),
        "a.b".to_owned(),
        "a.b.c.d".to_owned(),
        format!("{valid}."),
        ".b.c".to_owned(),
        format!(".{}.{}", parts[1], parts[2]),
        format!("{}.{}.{}", parts[0], "", parts[2]),
        format!("{}.{}", parts[0], parts[2]),
        format!("{}...{}", parts[0], parts[2]),
        format!(" {} ", valid),
        format!("{valid}\n"),
    ];
    for token in malformed {
        assert_eq!(
            decode(&token, KEY, &[Algorithm::HS256]),
            Err(JwtError::InvalidToken),
            "token={token:?}"
        );
    }
}

#[test]
fn decode_rejects_bad_or_padded_base64url() {
    let valid = signed_hs256(json!({"sub": "u1"}));
    let parts: Vec<String> = valid.split('.').map(str::to_owned).collect();

    // Padding is rejected in every segment.
    for index in 0..3 {
        let mut padded = parts.clone();
        padded[index].push('=');
        let token = padded.join(".");
        assert_eq!(
            decode(&token, KEY, &[Algorithm::HS256]),
            Err(JwtError::InvalidToken),
            "index={index}"
        );
    }

    // Standard base64 characters are rejected.
    let bad_char = format!("{}.{}.+{}", parts[0], parts[1], &parts[2][1..]);
    assert_eq!(
        decode(&bad_char, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidToken)
    );
    let bad_char = format!("{}.{}.{}", parts[0], parts[1], "!!!!");
    assert_eq!(
        decode(&bad_char, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidToken)
    );

    // Non-canonical trailing bits: "e31" decodes to the same bytes as "e30"
    // ("{}") but must not be accepted as canonical base64url.
    let claims = b64(b"{}");
    let signing_input = format!("e30.{claims}");
    let signature = b64(&raw_sign(Algorithm::HS256, KEY, signing_input.as_bytes()));
    let non_canonical = format!("e31.{claims}.{signature}");
    assert_eq!(
        decode(&non_canonical, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidToken)
    );

    // Header and claims with invalid base64 fail as InvalidToken.
    let bad_claims = format!("{}.{}.{}", parts[0], "!!!", parts[2]);
    assert_eq!(
        decode(&bad_claims, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidToken)
    );
}

#[test]
fn empty_signature_with_allowed_algorithm_is_invalid_signature() {
    let header = b64(HS256_HEADER.as_bytes());
    let claims = b64(br#"{"sub":"u1"}"#);
    let token = format!("{header}.{claims}.");
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );
}

#[test]
fn header_algorithm_errors() {
    let claims = r#"{"sub":"u1"}"#;
    let invalid_algorithms = [
        r#"{"alg":"none","typ":"JWT"}"#,
        r#"{"alg":"None"}"#,
        r#"{"alg":"NONE"}"#,
        r#"{"alg":"RS256","typ":"JWT"}"#,
        r#"{"alg":"ES256"}"#,
        r#"{"alg":"hs256"}"#,
        r#"{"alg":"HS255"}"#,
        r#"{"alg":123}"#,
        r#"{"alg":null}"#,
        r#"{"alg":["HS256"]}"#,
        r#"{"typ":"JWT"}"#,
        r#"{}"#,
    ];
    for header in invalid_algorithms {
        let token = raw_token(header, claims, KEY, Algorithm::HS256);
        assert_eq!(
            decode(
                &token,
                KEY,
                &[Algorithm::HS256, Algorithm::HS384, Algorithm::HS512]
            ),
            Err(JwtError::InvalidAlgorithm),
            "header={header}"
        );
    }
}

#[test]
fn alg_none_tokens_report_invalid_algorithm() {
    let header = b64(br#"{"alg":"none","typ":"JWT"}"#);
    let claims = b64(br#"{"sub":"u1"}"#);
    // Classic unsigned token with an empty signature.
    let unsigned = format!("{header}.{claims}.");
    assert_eq!(
        decode(&unsigned, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidAlgorithm)
    );
    assert_eq!(
        decode(
            &unsigned,
            KEY,
            &[Algorithm::HS256, Algorithm::HS384, Algorithm::HS512]
        ),
        Err(JwtError::InvalidAlgorithm)
    );
    // Non-empty garbage signature still reports the algorithm first.
    let garbage = format!("{header}.{claims}.AAAA");
    assert_eq!(
        decode(&garbage, KEY, &[Algorithm::HS512]),
        Err(JwtError::InvalidAlgorithm)
    );
    // Even when the claims and signature segments are not valid base64.
    let messy = format!("{header}.!!!.???");
    assert_eq!(
        decode(&messy, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidAlgorithm)
    );
    // A two-part none token is structurally invalid.
    assert_eq!(
        decode(&format!("{header}.{claims}"), KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidToken)
    );
}

#[test]
fn unknown_algorithm_wins_over_bad_segments_after_valid_header() {
    let header = b64(br#"{"alg":"RS512"}"#);
    let token = format!("{header}.!!!.???");
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidAlgorithm)
    );
}

#[test]
fn allow_list_is_enforced() {
    let allowed = [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512];
    for algorithm in allowed {
        let token = encode(&json!({"sub": "u1"}), KEY, algorithm).unwrap();
        for candidate in allowed {
            let result = decode(&token, KEY, &[candidate]);
            if candidate == algorithm {
                assert!(result.is_ok(), "algorithm={algorithm:?}");
            } else {
                assert_eq!(
                    result,
                    Err(JwtError::InvalidAlgorithm),
                    "token {algorithm:?} decoded as {candidate:?}"
                );
            }
        }
        assert_eq!(decode(&token, KEY, &[]), Err(JwtError::InvalidAlgorithm));
        assert!(decode(&token, KEY, &allowed).is_ok());
    }
}

#[test]
fn algorithm_mismatch_between_header_and_signature_is_rejected() {
    // Header says HS512, signature is an HS256 MAC over the same input.
    let token = raw_token(
        r#"{"alg":"HS512","typ":"JWT"}"#,
        r#"{"sub":"u1"}"#,
        KEY,
        Algorithm::HS256,
    );
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS512]),
        Err(JwtError::InvalidSignature)
    );
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidAlgorithm)
    );

    // Header says HS256, signature is an HS512 MAC.
    let token = raw_token(HS256_HEADER, r#"{"sub":"u1"}"#, KEY, Algorithm::HS512);
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );
}

#[test]
fn tampered_payload_fails_signature() {
    let token = encode(&json!({"sub": "u1", "role": "user"}), KEY, Algorithm::HS256).unwrap();
    let parts: Vec<&str> = token.split('.').collect();
    let forged_claims = b64(br#"{"role":"admin","sub":"u1"}"#);
    let forged = format!("{}.{}.{}", parts[0], forged_claims, parts[2]);
    assert_eq!(
        decode(&forged, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]).unwrap().claims,
        json!({"sub": "u1", "role": "user"})
    );
}

#[test]
fn tampered_signature_fails() {
    let token = encode(&json!({"sub": "u1"}), KEY, Algorithm::HS256).unwrap();
    let parts: Vec<&str> = token.split('.').collect();
    let mut signature = unb64(parts[2]);

    signature[0] ^= 0x01;
    let flipped = format!("{}.{}.{}", parts[0], parts[1], b64(&signature));
    assert_eq!(
        decode(&flipped, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );

    // Wrong MAC length is still an InvalidSignature.
    let short = format!("{}.{}.{}", parts[0], parts[1], b64(&signature[..16]));
    assert_eq!(
        decode(&short, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );

    // All-zero MAC of the right length.
    let zeros = format!("{}.{}.{}", parts[0], parts[1], b64(&[0u8; 32]));
    assert_eq!(
        decode(&zeros, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidSignature)
    );
}

#[test]
fn wrong_key_fails_signature() {
    for algorithm in [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512] {
        let token = encode(&json!({"sub": "u1"}), b"key-one", algorithm).unwrap();
        assert_eq!(
            decode(&token, b"key-two", &[algorithm]),
            Err(JwtError::InvalidSignature)
        );
        assert_eq!(
            decode(&token, b"key-one!", &[algorithm]),
            Err(JwtError::InvalidSignature)
        );
        assert!(decode(&token, b"key-one", &[algorithm]).is_ok());
    }
}

#[test]
fn signed_non_object_claims_are_rejected_with_json_error() {
    for claims_json in ["[1,2,3]", "\"text\"", "42", "null", "true"] {
        let token = raw_token(HS256_HEADER, claims_json, KEY, Algorithm::HS256);
        match decode(&token, KEY, &[Algorithm::HS256]) {
            Err(JwtError::Json(message)) => {
                assert!(
                    message.contains("claims must be a JSON object"),
                    "{message}"
                )
            }
            other => panic!("expected Json error for {claims_json}, got {other:?}"),
        }
    }
}

#[test]
fn signed_invalid_json_claims_are_rejected_with_json_error() {
    for claims_json in ["{not json", " ", "{\"sub\":}"] {
        let token = raw_token(HS256_HEADER, claims_json, KEY, Algorithm::HS256);
        match decode(&token, KEY, &[Algorithm::HS256]) {
            Err(JwtError::Json(message)) => {
                assert!(message.contains("invalid claims JSON"), "{message}")
            }
            other => panic!("expected Json error for {claims_json:?}, got {other:?}"),
        }
    }
}

#[test]
fn malformed_header_json_is_invalid_token() {
    let claims = b64(b"{}");
    let signature = b64(&[0u8; 32]);
    for header_json in ["not json", "[]", "\"HS256\"", "null", "42", ""] {
        let header = b64(header_json.as_bytes());
        let token = format!("{header}.{claims}.{signature}");
        assert_eq!(
            decode(&token, KEY, &[Algorithm::HS256]),
            Err(JwtError::InvalidToken),
            "header={header_json:?}"
        );
    }
}

#[test]
fn header_typ_and_kid_must_be_strings_when_present() {
    let claims = r#"{"sub":"u1"}"#;
    for header in [
        r#"{"alg":"HS256","typ":123}"#,
        r#"{"alg":"HS256","typ":null}"#,
        r#"{"alg":"HS256","typ":["JWT"]}"#,
        r#"{"alg":"HS256","kid":7}"#,
        r#"{"alg":"HS256","kid":null}"#,
        r#"{"alg":"HS256","kid":{"id":"k"}}"#,
    ] {
        let token = raw_token(header, claims, KEY, Algorithm::HS256);
        assert_eq!(
            decode(&token, KEY, &[Algorithm::HS256]),
            Err(JwtError::InvalidToken),
            "header={header}"
        );
    }
}

#[test]
fn extra_header_fields_are_preserved() {
    let token = raw_token(
        r#"{"alg":"HS256","typ":"JWT","kid":"k9","x5t":"thumb","nested":{"a":[1,2]}}"#,
        r#"{"sub":"u1"}"#,
        KEY,
        Algorithm::HS256,
    );
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    assert_eq!(decoded.header.alg, Algorithm::HS256);
    assert_eq!(decoded.header.typ.as_deref(), Some("JWT"));
    assert_eq!(decoded.header.kid.as_deref(), Some("k9"));
    assert_eq!(decoded.header.extra.len(), 2);
    assert_eq!(decoded.header.extra.get("x5t"), Some(&json!("thumb")));
    assert_eq!(
        decoded.header.extra.get("nested"),
        Some(&json!({"a": [1, 2]}))
    );
}

#[test]
fn missing_typ_header_decodes_as_none() {
    let token = raw_token(
        r#"{"alg":"HS256"}"#,
        r#"{"sub":"u1"}"#,
        KEY,
        Algorithm::HS256,
    );
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    assert_eq!(
        decoded.header,
        Header {
            alg: Algorithm::HS256,
            typ: None,
            kid: None,
            extra: BTreeMap::new(),
        }
    );
}

#[test]
fn json_whitespace_in_header_and_claims_is_accepted() {
    let token = raw_token(
        "{ \"alg\" : \"HS256\" , \"typ\" : \"JWT\" }",
        "{ \"sub\" : \"u1\" , \"admin\" : true }",
        KEY,
        Algorithm::HS256,
    );
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    assert_eq!(decoded.header, Header::new(Algorithm::HS256));
    assert_eq!(decoded.claims, json!({"sub": "u1", "admin": true}));
}

#[test]
fn exp_boundary_without_leeway() {
    let token = signed_hs256(json!({"sub": "u1", "exp": 1000}));
    let validation = Validation::new();
    let at = |now: u64| decode_at(&token, KEY, &[Algorithm::HS256], &validation, now);
    assert!(at(0).is_ok());
    assert!(at(999).is_ok());
    assert!(at(1000).is_ok(), "exp == now is still valid");
    assert_eq!(at(1001), Err(JwtError::ExpiredSignature));
    assert_eq!(at(86_400), Err(JwtError::ExpiredSignature));
    assert_eq!(at(u64::MAX), Err(JwtError::ExpiredSignature));
}

#[test]
fn exp_with_leeway_boundary() {
    let token = signed_hs256(json!({"sub": "u1", "exp": 1000}));
    let validation = Validation::new().leeway(30);
    let at = |now: u64, v: &Validation| decode_at(&token, KEY, &[Algorithm::HS256], v, now);
    assert!(at(999, &validation).is_ok());
    assert!(at(1030, &validation).is_ok(), "exp + leeway is valid");
    assert_eq!(at(1031, &validation), Err(JwtError::ExpiredSignature));

    // Leeway arithmetic uses wide integers and never wraps.
    let huge = Validation::new().leeway(u64::MAX);
    assert!(at(u64::MAX, &huge).is_ok());
    assert_eq!(at(u64::MAX, &validation), Err(JwtError::ExpiredSignature));
}

#[test]
fn exp_type_errors_and_without_exp() {
    let bad_values = [
        json!("1000"),
        json!(true),
        json!(false),
        json!(null),
        json!([1000]),
        json!({"value": 1000}),
        json!(1000.5),
        json!(1000.0),
    ];
    for bad in bad_values {
        let token = signed_hs256(json!({"sub": "u1", "exp": bad}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 1000),
            Err(JwtError::InvalidClaim("exp".to_owned())),
            "exp={bad}"
        );
        // The type check still runs when expiry verification is disabled.
        let relaxed = Validation::new().without_exp();
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &relaxed, 1000),
            Err(JwtError::InvalidClaim("exp".to_owned())),
            "exp={bad} with without_exp"
        );
    }

    let expired = signed_hs256(json!({"sub": "u1", "exp": 1}));
    let relaxed = Validation::new().without_exp();
    let decoded = decode_at(&expired, KEY, &[Algorithm::HS256], &relaxed, 10_000).unwrap();
    assert_eq!(decoded.claims, json!({"sub": "u1", "exp": 1}));
}

#[test]
fn negative_and_large_exp_values() {
    let negative = signed_hs256(json!({"exp": -5}));
    assert_eq!(
        decode_at(&negative, KEY, &[Algorithm::HS256], &Validation::new(), 0),
        Err(JwtError::ExpiredSignature)
    );
    assert!(decode_at(
        &negative,
        KEY,
        &[Algorithm::HS256],
        &Validation::new().leeway(5),
        0
    )
    .is_ok());
    assert_eq!(
        decode_at(
            &negative,
            KEY,
            &[Algorithm::HS256],
            &Validation::new().leeway(4),
            0
        ),
        Err(JwtError::ExpiredSignature)
    );

    let huge = signed_hs256(json!({"exp": u64::MAX}));
    assert!(decode_at(&huge, KEY, &[Algorithm::HS256], &Validation::new(), 0).is_ok());
    assert!(decode_at(
        &huge,
        KEY,
        &[Algorithm::HS256],
        &Validation::new(),
        u64::MAX
    )
    .is_ok());
}

#[test]
fn nbf_boundary_without_and_with_leeway() {
    let token = signed_hs256(json!({"sub": "u1", "nbf": 1000}));
    let at = |now: u64, v: &Validation| decode_at(&token, KEY, &[Algorithm::HS256], v, now);
    let strict = Validation::new();
    assert_eq!(at(999, &strict), Err(JwtError::ImmatureSignature));
    assert!(at(1000, &strict).is_ok(), "nbf == now is valid");
    assert!(at(1001, &strict).is_ok());

    let leeway = Validation::new().leeway(30);
    assert_eq!(at(969, &leeway), Err(JwtError::ImmatureSignature));
    assert!(at(970, &leeway).is_ok(), "now + leeway == nbf is valid");
    assert!(at(1000, &leeway).is_ok());

    let relaxed = Validation::new().without_nbf();
    assert!(at(0, &relaxed).is_ok());
    // Struct-literal construction works because the fields are public.
    let literal = Validation {
        verify_nbf: false,
        ..Validation::new()
    };
    assert!(at(0, &literal).is_ok());
}

#[test]
fn nbf_type_errors_and_huge_values() {
    for bad in [
        json!("1000"),
        json!(true),
        json!(null),
        json!([1000]),
        json!(1000.5),
        json!(1000.0),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "nbf": bad}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 2000),
            Err(JwtError::InvalidClaim("nbf".to_owned())),
            "nbf={bad}"
        );
        let relaxed = Validation::new().without_nbf();
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &relaxed, 2000),
            Err(JwtError::InvalidClaim("nbf".to_owned())),
            "nbf={bad} with without_nbf"
        );
    }

    let huge = signed_hs256(json!({"nbf": u64::MAX}));
    assert_eq!(
        decode_at(&huge, KEY, &[Algorithm::HS256], &Validation::new(), 0),
        Err(JwtError::ImmatureSignature)
    );
    assert!(decode_at(
        &huge,
        KEY,
        &[Algorithm::HS256],
        &Validation::new(),
        u64::MAX
    )
    .is_ok());
    assert!(decode_at(
        &huge,
        KEY,
        &[Algorithm::HS256],
        &Validation::new().leeway(u64::MAX),
        0
    )
    .is_ok());
}

#[test]
fn iat_is_type_checked_but_not_compared_with_clock() {
    for iat in [json!(0), json!(1000), json!(u64::MAX), json!(i64::MIN)] {
        let token = signed_hs256(json!({"sub": "u1", "iat": iat}));
        let decoded = decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 500).unwrap();
        assert_eq!(decoded.claims["iat"], iat);
    }
    for bad in [
        json!("1000"),
        json!(true),
        json!(null),
        json!([1]),
        json!(1.5),
        json!(1.0),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "iat": bad}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 500),
            Err(JwtError::InvalidClaim("iat".to_owned())),
            "iat={bad}"
        );
    }
}

#[test]
fn required_claims_are_checked_first() {
    let validation = Validation::new().require("sub").require("jti");
    let missing_jti = signed_hs256(json!({"sub": "u1"}));
    assert_eq!(
        decode_at(&missing_jti, KEY, &[Algorithm::HS256], &validation, 0),
        Err(JwtError::MissingRequiredClaim("jti".to_owned()))
    );
    let complete = signed_hs256(json!({"sub": "u1", "jti": "abc"}));
    assert!(decode_at(&complete, KEY, &[Algorithm::HS256], &validation, 0).is_ok());

    // Required order follows the builder call order.
    let ordered = Validation::new().require("exp").require("sub");
    assert_eq!(
        decode_at(&missing_jti, KEY, &[Algorithm::HS256], &ordered, 0),
        Err(JwtError::MissingRequiredClaim("exp".to_owned()))
    );

    // Presence is enough for required claims that are not otherwise typed;
    // required claims are checked before expiry.
    let present_null = Validation::new().require("foo");
    let null_claim = signed_hs256(json!({"foo": null}));
    assert!(decode_at(&null_claim, KEY, &[Algorithm::HS256], &present_null, 0).is_ok());

    let expired_missing = signed_hs256(json!({"exp": 1}));
    let need_jti = Validation::new().require("jti");
    assert_eq!(
        decode_at(&expired_missing, KEY, &[Algorithm::HS256], &need_jti, 100),
        Err(JwtError::MissingRequiredClaim("jti".to_owned()))
    );
}

#[test]
fn audience_matches_string_and_array() {
    let validation = Validation::new().audience("api://default");
    for aud in [
        json!("api://default"),
        json!(["other", "api://default"]),
        json!(["api://default"]),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "aud": aud}));
        assert!(
            decode_at(&token, KEY, &[Algorithm::HS256], &validation, 0).is_ok(),
            "aud={aud}"
        );
    }
}

#[test]
fn audience_mismatch_and_missing_are_invalid_audience() {
    let validation = Validation::new().audience("api://default");
    for claims in [
        json!({"sub": "u1"}),
        json!({"sub": "u1", "aud": "other"}),
        json!({"sub": "u1", "aud": ["other", "another"]}),
        json!({"sub": "u1", "aud": []}),
        json!({"sub": "u1", "aud": "API://DEFAULT"}),
    ] {
        let token = signed_hs256(claims.clone());
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &validation, 0),
            Err(JwtError::InvalidAudience),
            "claims={claims}"
        );
    }
}

#[test]
fn audience_wrong_types_are_invalid_claim() {
    let validation = Validation::new().audience("api");
    for aud in [
        json!(123),
        json!(true),
        json!(null),
        json!({"aud": "api"}),
        json!(["api", 5]),
        json!([5, "api"]),
        json!([["api"]]),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "aud": aud}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &validation, 0),
            Err(JwtError::InvalidClaim("aud".to_owned())),
            "aud={aud}"
        );
    }
}

#[test]
fn audience_without_expected_value_only_checks_shape() {
    let validation = Validation::new();
    for aud in [json!("anything"), json!(["a", "b"]), json!([])] {
        let token = signed_hs256(json!({"sub": "u1", "aud": aud}));
        assert!(
            decode_at(&token, KEY, &[Algorithm::HS256], &validation, 0).is_ok(),
            "aud={aud}"
        );
    }
    for aud in [
        json!(5),
        json!(null),
        json!(false),
        json!({"a": 1}),
        json!(["a", 5]),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "aud": aud}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &validation, 0),
            Err(JwtError::InvalidClaim("aud".to_owned())),
            "aud={aud}"
        );
    }
}

#[test]
fn issuer_checks() {
    let with_expected = Validation::new().issuer("auth.example");
    let good = signed_hs256(json!({"sub": "u1", "iss": "auth.example"}));
    assert!(decode_at(&good, KEY, &[Algorithm::HS256], &with_expected, 0).is_ok());

    for iss in [
        json!("other"),
        json!("AUTH.EXAMPLE"),
        json!(5),
        json!(null),
        json!(["auth.example"]),
    ] {
        let token = signed_hs256(json!({"sub": "u1", "iss": iss}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &with_expected, 0),
            Err(JwtError::InvalidIssuer),
            "iss={iss}"
        );
    }
    let missing = signed_hs256(json!({"sub": "u1"}));
    assert_eq!(
        decode_at(&missing, KEY, &[Algorithm::HS256], &with_expected, 0),
        Err(JwtError::InvalidIssuer)
    );

    let without_expected = Validation::new();
    let any_string = signed_hs256(json!({"sub": "u1", "iss": "anyone"}));
    assert!(decode_at(&any_string, KEY, &[Algorithm::HS256], &without_expected, 0).is_ok());
    for iss in [json!(5), json!(null), json!(["x"])] {
        let token = signed_hs256(json!({"sub": "u1", "iss": iss}));
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &without_expected, 0),
            Err(JwtError::InvalidClaim("iss".to_owned())),
            "iss={iss}"
        );
    }
}

#[test]
fn sub_and_jti_must_be_strings_when_present() {
    let ok = signed_hs256(json!({"sub": "u1", "jti": "id-1"}));
    let decoded = decode_at(&ok, KEY, &[Algorithm::HS256], &Validation::new(), 0).unwrap();
    assert_eq!(decoded.claims["sub"], "u1");
    assert_eq!(decoded.claims["jti"], "id-1");

    for (name, claims) in [
        ("sub", json!({"sub": 5})),
        ("sub", json!({"sub": null})),
        ("sub", json!({"sub": ["u1"]})),
        ("jti", json!({"sub": "u1", "jti": 5})),
        ("jti", json!({"sub": "u1", "jti": null})),
        ("jti", json!({"sub": "u1", "jti": true})),
    ] {
        let token = signed_hs256(claims.clone());
        assert_eq!(
            decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 0),
            Err(JwtError::InvalidClaim(name.to_owned())),
            "claims={claims}"
        );
    }
}

#[test]
fn claim_checks_run_in_pinned_order() {
    let validation = Validation::new().audience("api").issuer("issuer");
    let check = |claims: Value| {
        let token = signed_hs256(claims);
        decode_at(&token, KEY, &[Algorithm::HS256], &validation, 100)
    };

    // exp before nbf, aud, iss, sub.
    assert_eq!(
        check(json!({"exp": 10, "nbf": 20, "aud": "wrong", "iss": "wrong", "sub": 5})),
        Err(JwtError::ExpiredSignature)
    );
    // nbf before aud, iss, sub.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 150, "aud": "wrong", "iss": "wrong", "sub": 5})),
        Err(JwtError::ImmatureSignature)
    );
    // iat type before aud.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": "x", "aud": "wrong"})),
        Err(JwtError::InvalidClaim("iat".to_owned()))
    );
    // aud before iss and sub.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": 10, "aud": "wrong", "iss": "wrong", "sub": 5})),
        Err(JwtError::InvalidAudience)
    );
    // iss before sub.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": 10, "aud": "api", "iss": "wrong", "sub": 5})),
        Err(JwtError::InvalidIssuer)
    );
    // sub last.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": 10, "aud": "api", "iss": "issuer", "sub": 5})),
        Err(JwtError::InvalidClaim("sub".to_owned()))
    );
    // aud before iat? No: iat is checked before aud; verify with both bad.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": "x", "aud": 5, "jti": 5})),
        Err(JwtError::InvalidClaim("iat".to_owned()))
    );
    // aud before jti.
    assert_eq!(
        check(json!({"exp": 200, "nbf": 50, "iat": 10, "aud": "wrong", "jti": 5})),
        Err(JwtError::InvalidAudience)
    );
    // Everything valid passes.
    assert!(check(json!({"exp": 200, "nbf": 50, "iat": 10, "aud": "api", "iss": "issuer", "sub": "u1", "jti": "j1"})).is_ok());
}

#[test]
fn validation_defaults_and_builders() {
    let new = Validation::new();
    assert_eq!(new.leeway, 0);
    assert!(new.verify_exp);
    assert!(new.verify_nbf);
    assert_eq!(new.audience, None);
    assert_eq!(new.issuer, None);
    assert!(new.required_claims.is_empty());
    assert_eq!(Validation::default(), new);

    let built = Validation::new()
        .leeway(15)
        .audience("api")
        .issuer("issuer")
        .require("sub")
        .require("jti")
        .without_exp()
        .without_nbf();
    assert_eq!(built.leeway, 15);
    assert_eq!(built.audience.as_deref(), Some("api"));
    assert_eq!(built.issuer.as_deref(), Some("issuer"));
    assert_eq!(
        built.required_claims,
        vec!["sub".to_owned(), "jti".to_owned()]
    );
    assert!(!built.verify_exp);
    assert!(!built.verify_nbf);

    let without_exp = Validation::new().without_exp();
    assert!(!without_exp.verify_exp);
    assert!(without_exp.verify_nbf);
    assert_eq!(without_exp.leeway, 0);
}

#[test]
fn decode_and_decode_with_validation_use_real_clock() {
    let expired = signed_hs256(json!({"sub": "u1", "exp": 1}));
    assert_eq!(
        decode(&expired, KEY, &[Algorithm::HS256]),
        Err(JwtError::ExpiredSignature)
    );
    assert_eq!(
        decode_with_validation(&expired, KEY, &[Algorithm::HS256], &Validation::new()),
        Err(JwtError::ExpiredSignature)
    );
    let relaxed = decode_with_validation(
        &expired,
        KEY,
        &[Algorithm::HS256],
        &Validation::new().without_exp(),
    )
    .unwrap();
    assert_eq!(relaxed.claims["sub"], "u1");

    let immature = signed_hs256(json!({"sub": "u1", "nbf": i64::MAX}));
    assert_eq!(
        decode(&immature, KEY, &[Algorithm::HS256]),
        Err(JwtError::ImmatureSignature)
    );

    let ok = signed_hs256(json!({"sub": "u1"}));
    assert_eq!(
        decode(&ok, KEY, &[Algorithm::HS256]).unwrap().claims,
        json!({"sub": "u1"})
    );
}

#[test]
fn decode_with_validation_agrees_with_decode_at_for_past_expiry() {
    let token = signed_hs256(json!({"sub": "u1", "exp": 1000}));
    assert_eq!(
        decode_at(&token, KEY, &[Algorithm::HS256], &Validation::new(), 1001),
        Err(JwtError::ExpiredSignature)
    );
    // Real clock is far past 1000 seconds since 1970.
    assert_eq!(
        decode_with_validation(&token, KEY, &[Algorithm::HS256], &Validation::new()),
        Err(JwtError::ExpiredSignature)
    );
}

#[test]
fn unicode_nested_and_large_claims_roundtrip() {
    let claims = json!({
        "sub": "u1",
        "name": "Café 你好 🚀",
        "roles": ["admin", "editor"],
        "meta": {"logins": 42, "active": true, "note": null, "scores": [1, 2.5, -3]},
        "big": u64::MAX,
        "negative": i64::MIN,
    });
    for algorithm in [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512] {
        let token = encode(&claims, KEY, algorithm).unwrap();
        let decoded = decode(&token, KEY, &[algorithm]).unwrap();
        assert_eq!(decoded.claims, claims);
    }
}

#[test]
fn header_strings_with_quotes_and_unicode_roundtrip() {
    let mut header = Header::new(Algorithm::HS256);
    header.typ = Some("application/\"quoted\"-jwt".to_owned());
    header.kid = Some("clé-1".to_owned());
    header
        .extra
        .insert("desc".to_owned(), json!("line1\nline2 \"quoted\""));
    let token = encode_with_header(&json!({"sub": "u1"}), KEY, &header).unwrap();
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    assert_eq!(decoded.header, header);
}

#[test]
fn algorithm_names_and_header_helper() {
    assert_eq!(Algorithm::HS256.name(), "HS256");
    assert_eq!(Algorithm::HS384.name(), "HS384");
    assert_eq!(Algorithm::HS512.name(), "HS512");
    for algorithm in [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512] {
        assert_eq!(Algorithm::from_name(algorithm.name()), Some(algorithm));
    }
    for bad in [
        "none", "NONE", "None", "hs256", "HS255", "RS256", "ES256", "EdDSA", "", " HS256", "HS256 ",
    ] {
        assert_eq!(Algorithm::from_name(bad), None, "name={bad:?}");
    }
    let header = Header::new(Algorithm::HS384);
    assert_eq!(header.alg, Algorithm::HS384);
    assert_eq!(header.typ.as_deref(), Some("JWT"));
    assert_eq!(header.kid, None);
    assert!(header.extra.is_empty());
}

#[test]
fn errors_display_and_traits() {
    assert_error_trait::<JwtError>();
    let cases = [
        (JwtError::InvalidToken, "invalid token"),
        (JwtError::InvalidSignature, "signature verification failed"),
        (JwtError::ExpiredSignature, "signature has expired"),
        (
            JwtError::ImmatureSignature,
            "the token is not yet valid (nbf)",
        ),
        (JwtError::InvalidAlgorithm, "invalid algorithm"),
        (JwtError::InvalidKey, "invalid key: key must not be empty"),
        (
            JwtError::InvalidClaim("exp".to_owned()),
            "invalid claim: exp",
        ),
        (JwtError::InvalidAudience, "invalid audience"),
        (JwtError::InvalidIssuer, "invalid issuer"),
        (
            JwtError::MissingRequiredClaim("jti".to_owned()),
            "missing required claim: jti",
        ),
        (JwtError::Json("bad".to_owned()), "invalid JSON: bad"),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
        assert_eq!(error.clone(), error);
    }
    assert_ne!(JwtError::InvalidToken, JwtError::InvalidSignature);
}

#[test]
fn decoded_token_is_cloneable_and_debuggable() {
    let token = signed_hs256(json!({"sub": "u1"}));
    let decoded = decode(&token, KEY, &[Algorithm::HS256]).unwrap();
    let cloned = decoded.clone();
    assert_eq!(decoded, cloned);
    let debug = format!("{decoded:?}");
    assert!(debug.contains("DecodedToken"));
    assert!(debug.contains("HS256"));
}

#[test]
fn malformed_typ_and_kid_win_over_algorithm_allowlist() {
    // The documented decode order checks header strings in step 1, so a bad
    // `typ` or `kid` is InvalidToken even when `alg` is not allow-listed or
    // missing.
    for header in [
        r#"{"alg":"HS512","typ":7}"#,
        r#"{"alg":"HS512","kid":null,"typ":"JWT"}"#,
        r#"{"typ":[],"kid":{}}"#,
        r#"{"alg":"none","typ":"JWT","kid":1}"#,
    ] {
        let token = raw_token(header, r#"{"sub":"u1"}"#, KEY, Algorithm::HS256);
        assert_eq!(
            decode(&token, KEY, &[Algorithm::HS256]),
            Err(JwtError::InvalidToken),
            "header={header}"
        );
    }
    // With header strings valid, the allow-list check still wins over bad
    // claims and signature segments.
    let token = raw_token(
        r#"{"alg":"HS512","typ":"JWT","kid":"k"}"#,
        "not json",
        KEY,
        Algorithm::HS256,
    );
    assert_eq!(
        decode(&token, KEY, &[Algorithm::HS256]),
        Err(JwtError::InvalidAlgorithm)
    );
}
