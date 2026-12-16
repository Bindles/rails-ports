use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use jwt_auth::{Algorithm, Header, JwtConfig, JwtError, RevocationList};
use serde_json::{json, Value};

fn b64(input: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(input.as_ref())
}

fn token_with_parts(header: &Value, claims: &Value, signature: &[u8]) -> String {
    format!(
        "{}.{}.{}",
        b64(serde_json::to_vec(header).unwrap()),
        b64(serde_json::to_vec(claims).unwrap()),
        b64(signature)
    )
}

#[test]
fn algorithm_names_and_serde() {
    assert_eq!(Algorithm::HS256.name(), "HS256");
    assert_eq!(Algorithm::HS384.name(), "HS384");
    assert_eq!(Algorithm::HS512.name(), "HS512");
    assert_eq!(Algorithm::from_name("HS256"), Some(Algorithm::HS256));
    assert_eq!(Algorithm::from_name("HS384"), Some(Algorithm::HS384));
    assert_eq!(Algorithm::from_name("HS512"), Some(Algorithm::HS512));
    assert_eq!(Algorithm::from_name("none"), None);
    assert_eq!(Algorithm::from_name("RS256"), None);
    assert_eq!(Algorithm::from_name("hs256"), None);
    assert_eq!(
        serde_json::to_string(&Algorithm::HS256).unwrap(),
        "\"HS256\""
    );
    let parsed: Algorithm = serde_json::from_str("\"HS512\"").unwrap();
    assert_eq!(parsed, Algorithm::HS512);
}

#[test]
fn header_new_and_serde() {
    let header = Header::new(Algorithm::HS256);
    assert_eq!(header.alg, Algorithm::HS256);
    assert_eq!(header.typ.as_deref(), Some("JWT"));
    assert_eq!(header.kid, None);
    assert_eq!(
        serde_json::to_string(&header).unwrap(),
        "{\"alg\":\"HS256\",\"typ\":\"JWT\"}"
    );

    let with_kid = Header {
        alg: Algorithm::HS384,
        typ: Some("at+jwt".to_owned()),
        kid: Some("key-7".to_owned()),
    };
    assert_eq!(
        serde_json::to_string(&with_kid).unwrap(),
        "{\"alg\":\"HS384\",\"typ\":\"at+jwt\",\"kid\":\"key-7\"}"
    );
    let parsed: Header =
        serde_json::from_str("{\"alg\":\"HS512\",\"typ\":\"JWT\",\"kid\":\"k\",\"ignored\":true}")
            .unwrap();
    assert_eq!(parsed.alg, Algorithm::HS512);
    assert_eq!(parsed.kid.as_deref(), Some("k"));

    let bare = Header {
        alg: Algorithm::HS256,
        typ: None,
        kid: None,
    };
    assert_eq!(serde_json::to_string(&bare).unwrap(), "{\"alg\":\"HS256\"}");
}

#[test]
fn roundtrip_all_algorithms() {
    for algorithm in [Algorithm::HS256, Algorithm::HS384, Algorithm::HS512] {
        let config = JwtConfig::new(b"super-secret-key").with_algorithm(algorithm);
        let claims = json!({"sub": "user-1", "role": "admin", "count": 3});
        let token = config.encode(&claims).unwrap();
        assert_eq!(token.split('.').count(), 3);
        assert!(!token.contains('='));

        let decoded = config.decode_at(&token, 1_800_000_000).unwrap();
        assert_eq!(decoded.header().alg, algorithm);
        assert_eq!(decoded.header().typ.as_deref(), Some("JWT"));
        assert_eq!(decoded.header().kid, None);
        assert_eq!(decoded.claims(), &claims);
        assert_eq!(decoded.claim("role"), Some(&json!("admin")));
        assert_eq!(decoded.into_claims(), claims);
        assert_eq!(config.secret(), b"super-secret-key");
        assert_eq!(config.algorithm(), algorithm);
    }
}

#[test]
fn deterministic_encoding_and_header_roundtrip() {
    let config = JwtConfig::new(b"key").with_algorithm(Algorithm::HS384);
    let claims = json!({"z": 1, "a": 2, "sub": "u"});
    let first = config.encode(&claims).unwrap();
    let second = config.encode(&claims).unwrap();
    assert_eq!(first, second);

    let header = Header {
        alg: Algorithm::HS384,
        typ: Some("JWT".to_owned()),
        kid: Some("primary".to_owned()),
    };
    let token = config.encode_with_header(&claims, &header).unwrap();
    let decoded = config.decode_at(&token, 100).unwrap();
    assert_eq!(decoded.header(), &header);
    assert_eq!(decoded.claims(), &claims);

    let empty_fields = Header {
        alg: Algorithm::HS384,
        typ: Some(String::new()),
        kid: Some(String::new()),
    };
    let token = config
        .encode_with_header(&json!({"sub": "x"}), &empty_fields)
        .unwrap();
    let decoded = config.decode_at(&token, 100).unwrap();
    assert_eq!(decoded.header(), &empty_fields);

    let wrong_header = Header::new(Algorithm::HS256);
    assert_eq!(
        config.encode_with_header(&claims, &wrong_header),
        Err(JwtError::InvalidAlgorithm)
    );
}

#[test]
fn empty_key_and_bad_claims_on_encode() {
    let empty = JwtConfig::new(b"");
    assert_eq!(
        empty.encode(&json!({"sub": "x"})),
        Err(JwtError::InvalidKey)
    );
    assert_eq!(
        empty.encode_with_header(&json!({"sub": "x"}), &Header::new(Algorithm::HS256)),
        Err(JwtError::InvalidKey)
    );
    let config = JwtConfig::new(b"key");
    assert!(matches!(
        config.encode(&json!([1, 2, 3])),
        Err(JwtError::InvalidClaims(_))
    ));
    assert!(matches!(
        config.encode(&json!("string")),
        Err(JwtError::InvalidClaims(_))
    ));
    let token = config.encode(&json!({"sub": "x"})).unwrap();
    assert_eq!(empty.decode_at(&token, 100), Err(JwtError::InvalidKey));
}

#[test]
fn malformed_tokens() {
    let config = JwtConfig::new(b"key");
    let valid = config.encode(&json!({"sub": "x"})).unwrap();
    let parts: Vec<&str> = valid.split('.').collect();
    assert_eq!(parts.len(), 3);

    let cases = [
        "".to_owned(),
        "abc".to_owned(),
        "a.b".to_owned(),
        "a.b.c.d".to_owned(),
        format!("{}.{}", parts[0], parts[1]),
        format!(".{}.{}", parts[1], parts[2]),
        format!("{}..{}", parts[0], parts[2]),
        format!("{}.{}.", parts[0], parts[1]),
        format!("{}=.{}.{}", parts[0], parts[1], parts[2]),
        format!("{}.{}.{}=", parts[0], parts[1], parts[2]),
        format!("{}.{}.{}", parts[0], "!!!", parts[2]),
    ];
    for token in cases {
        assert_eq!(
            config.decode_at(&token, 100),
            Err(JwtError::InvalidToken),
            "token: {token}"
        );
    }

    let non_object_header = format!("{}.{}.{}", b64("[]"), parts[1], parts[2]);
    assert_eq!(
        config.decode_at(&non_object_header, 100),
        Err(JwtError::InvalidToken)
    );
    let invalid_json_header = format!("{}.{}.{}", b64("not json"), parts[1], parts[2]);
    assert_eq!(
        config.decode_at(&invalid_json_header, 100),
        Err(JwtError::InvalidToken)
    );
    let non_string_typ = token_with_parts(
        &json!({"alg": "HS256", "typ": 5}),
        &json!({"sub": "x"}),
        &[0u8; 32],
    );
    assert_eq!(
        config.decode_at(&non_string_typ, 100),
        Err(JwtError::InvalidToken)
    );
    let non_string_kid = token_with_parts(
        &json!({"alg": "HS256", "kid": null}),
        &json!({"sub": "x"}),
        &[0u8; 32],
    );
    assert_eq!(
        config.decode_at(&non_string_kid, 100),
        Err(JwtError::InvalidToken)
    );
    let missing_alg = token_with_parts(&json!({"typ": "JWT"}), &json!({"sub": "x"}), &[0u8; 32]);
    assert_eq!(
        config.decode_at(&missing_alg, 100),
        Err(JwtError::InvalidAlgorithm)
    );
    let unknown_alg = token_with_parts(
        &json!({"alg": "none", "typ": "JWT"}),
        &json!({"sub": "x"}),
        &[0u8; 32],
    );
    assert_eq!(
        config.decode_at(&unknown_alg, 100),
        Err(JwtError::InvalidAlgorithm)
    );
    let wrong_alg = token_with_parts(
        &json!({"alg": "HS384", "typ": "JWT"}),
        &json!({"sub": "x"}),
        &[0u8; 32],
    );
    assert_eq!(
        config.decode_at(&wrong_alg, 100),
        Err(JwtError::InvalidAlgorithm)
    );
    let numeric_alg = token_with_parts(&json!({"alg": 256}), &json!({"sub": "x"}), &[0u8; 32]);
    assert_eq!(
        config.decode_at(&numeric_alg, 100),
        Err(JwtError::InvalidAlgorithm)
    );
}

#[test]
fn claims_json_and_signature_order() {
    let config = JwtConfig::new(b"key");
    let header_b64 = b64(serde_json::to_vec(&json!({"alg": "HS256", "typ": "JWT"})).unwrap());
    let sig_b64 = b64([0u8; 32]);

    let invalid_claims = format!("{header_b64}.{}.{sig_b64}", b64("not json"));
    assert!(matches!(
        config.decode_at(&invalid_claims, 100),
        Err(JwtError::Json(_))
    ));
    let array_claims = format!("{header_b64}.{}.{sig_b64}", b64("[]"));
    assert!(matches!(
        config.decode_at(&array_claims, 100),
        Err(JwtError::Json(_))
    ));

    let valid = config.encode(&json!({"sub": "x"})).unwrap();
    let parts: Vec<&str> = valid.split('.').collect();
    let bad_signature = format!("{}.{}.{}", parts[0], parts[1], b64([1u8; 32]));
    assert_eq!(
        config.decode_at(&bad_signature, 100),
        Err(JwtError::InvalidSignature)
    );
    let short_signature = format!("{}.{}.{}", parts[0], parts[1], b64([1u8; 4]));
    assert_eq!(
        config.decode_at(&short_signature, 100),
        Err(JwtError::InvalidSignature)
    );
    let tampered_claims = format!(
        "{}.{}.{}",
        parts[0],
        b64(serde_json::to_vec(&json!({"sub": "attacker"})).unwrap()),
        parts[2]
    );
    assert_eq!(
        config.decode_at(&tampered_claims, 100),
        Err(JwtError::InvalidSignature)
    );
    let tampered_header = format!(
        "{}.{}.{}",
        b64(serde_json::to_vec(&json!({"alg": "HS256", "typ": "JWT", "kid": "other"})).unwrap()),
        parts[1],
        parts[2]
    );
    assert_eq!(
        config.decode_at(&tampered_header, 100),
        Err(JwtError::InvalidSignature)
    );
    let other_config = JwtConfig::new(b"other-key");
    assert_eq!(
        other_config.decode_at(&valid, 100),
        Err(JwtError::InvalidSignature)
    );
}

#[test]
fn required_claims_and_order() {
    let config = JwtConfig::new(b"key").require("sub").require("role");
    let token = config.encode(&json!({"iss": "x"})).unwrap();
    assert_eq!(
        config.decode_at(&token, 100),
        Err(JwtError::MissingRequiredClaim("sub".to_owned()))
    );
    let token = config.encode(&json!({"sub": "u"})).unwrap();
    assert_eq!(
        config.decode_at(&token, 100),
        Err(JwtError::MissingRequiredClaim("role".to_owned()))
    );
    let token = config
        .encode(&json!({"sub": null, "role": "admin"}))
        .unwrap();
    assert!(config.decode_at(&token, 100).is_ok());

    let required_and_expired = JwtConfig::new(b"key")
        .require("sub")
        .with_issuer("auth")
        .encode(&json!({"exp": 1, "iss": "wrong"}))
        .unwrap();
    let strict = JwtConfig::new(b"key").require("sub").with_issuer("auth");
    assert_eq!(
        strict.decode_at(&required_and_expired, 100),
        Err(JwtError::MissingRequiredClaim("sub".to_owned()))
    );
}

#[test]
fn exp_boundaries_and_leeway() {
    let config = JwtConfig::new(b"key");
    let token = config.encode(&json!({"sub": "u", "exp": 100})).unwrap();
    assert!(config.decode_at(&token, 100).is_ok());
    assert_eq!(config.decode_at(&token, 101), Err(JwtError::Expired));

    let leeway = JwtConfig::new(b"key").with_leeway(10);
    let token = leeway.encode(&json!({"sub": "u", "exp": 100})).unwrap();
    assert!(leeway.decode_at(&token, 110).is_ok());
    assert_eq!(leeway.decode_at(&token, 111), Err(JwtError::Expired));

    let clamped = JwtConfig::new(b"key").with_leeway(-5);
    let token = clamped.encode(&json!({"sub": "u", "exp": 100})).unwrap();
    assert!(clamped.decode_at(&token, 100).is_ok());
    assert_eq!(clamped.decode_at(&token, 101), Err(JwtError::Expired));

    for bad in [json!("100"), json!(100.5), json!(true), json!(null)] {
        let token = config.encode(&json!({"exp": bad.clone()})).unwrap();
        assert_eq!(
            config.decode_at(&token, 100),
            Err(JwtError::InvalidClaims("exp".to_owned())),
            "bad exp: {bad}"
        );
    }
    let large = config.encode(&json!({"exp": 10_000_000_000_u64})).unwrap();
    assert!(config.decode_at(&large, 9_999_999_999).is_ok());
    assert_eq!(
        config.decode_at(&large, 10_000_000_001),
        Err(JwtError::Expired)
    );
}

#[test]
fn nbf_and_iat_checks() {
    let config = JwtConfig::new(b"key");
    let token = config.encode(&json!({"sub": "u", "nbf": 100})).unwrap();
    assert!(config.decode_at(&token, 100).is_ok());
    assert_eq!(config.decode_at(&token, 99), Err(JwtError::Immature));

    let leeway = JwtConfig::new(b"key").with_leeway(10);
    let token = leeway.encode(&json!({"sub": "u", "nbf": 100})).unwrap();
    assert!(leeway.decode_at(&token, 90).is_ok());
    assert_eq!(leeway.decode_at(&token, 89), Err(JwtError::Immature));

    let bad_nbf = config.encode(&json!({"nbf": "100"})).unwrap();
    assert_eq!(
        config.decode_at(&bad_nbf, 100),
        Err(JwtError::InvalidClaims("nbf".to_owned()))
    );
    let bad_nbf_float = config.encode(&json!({"nbf": 100.0})).unwrap();
    assert_eq!(
        config.decode_at(&bad_nbf_float, 100),
        Err(JwtError::InvalidClaims("nbf".to_owned()))
    );

    let ok_iat = config.encode(&json!({"iat": 9_999})).unwrap();
    assert!(config.decode_at(&ok_iat, 100).is_ok());
    let bad_iat = config.encode(&json!({"iat": "100"})).unwrap();
    assert_eq!(
        config.decode_at(&bad_iat, 100),
        Err(JwtError::InvalidClaims("iat".to_owned()))
    );
    let bad_iat_float = config.encode(&json!({"iat": 100.5})).unwrap();
    assert_eq!(
        config.decode_at(&bad_iat_float, 100),
        Err(JwtError::InvalidClaims("iat".to_owned()))
    );
}

#[test]
fn issuer_validation() {
    let config = JwtConfig::new(b"key").with_issuer("auth.example");
    let token = config.encode(&json!({"iss": "auth.example"})).unwrap();
    assert!(config.decode_at(&token, 100).is_ok());

    let missing = config.encode(&json!({"sub": "u"})).unwrap();
    assert_eq!(
        config.decode_at(&missing, 100),
        Err(JwtError::InvalidIssuer)
    );
    let wrong = config.encode(&json!({"iss": "other"})).unwrap();
    assert_eq!(config.decode_at(&wrong, 100), Err(JwtError::InvalidIssuer));
    let wrong_type = config.encode(&json!({"iss": 5})).unwrap();
    assert_eq!(
        config.decode_at(&wrong_type, 100),
        Err(JwtError::InvalidClaims("iss".to_owned()))
    );

    let open = JwtConfig::new(b"key");
    assert!(open
        .decode_at(&open.encode(&json!({"sub": "u"})).unwrap(), 100)
        .is_ok());
    assert!(open
        .decode_at(&open.encode(&json!({})).unwrap(), 100)
        .is_ok());
    let bad = open.encode(&json!({"iss": false})).unwrap();
    assert_eq!(
        open.decode_at(&bad, 100),
        Err(JwtError::InvalidClaims("iss".to_owned()))
    );
}

#[test]
fn audience_validation() {
    let config = JwtConfig::new(b"key").with_audience("api");
    assert!(config
        .decode_at(&config.encode(&json!({"aud": "api"})).unwrap(), 100)
        .is_ok());
    assert!(config
        .decode_at(
            &config.encode(&json!({"aud": ["web", "api"]})).unwrap(),
            100
        )
        .is_ok());

    for claims in [
        json!({}),
        json!({"aud": "web"}),
        json!({"aud": ["web", "mobile"]}),
        json!({"aud": []}),
    ] {
        let token = config.encode(&claims).unwrap();
        assert_eq!(
            config.decode_at(&token, 100),
            Err(JwtError::InvalidAudience),
            "claims: {claims}"
        );
    }
    for claims in [
        json!({"aud": 1}),
        json!({"aud": ["api", 1]}),
        json!({"aud": {}}),
    ] {
        let token = config.encode(&claims).unwrap();
        assert_eq!(
            config.decode_at(&token, 100),
            Err(JwtError::InvalidClaims("aud".to_owned())),
            "claims: {claims}"
        );
    }

    let open = JwtConfig::new(b"key");
    for claims in [
        json!({"sub": "u"}),
        json!({"aud": "anything"}),
        json!({"aud": ["a", "b"]}),
        json!({"aud": []}),
    ] {
        let token = open.encode(&claims).unwrap();
        assert!(open.decode_at(&token, 100).is_ok());
    }
    for claims in [
        json!({"aud": 7}),
        json!({"aud": ["a", 7]}),
        json!({"aud": null}),
    ] {
        let token = open.encode(&claims).unwrap();
        assert_eq!(
            open.decode_at(&token, 100),
            Err(JwtError::InvalidClaims("aud".to_owned()))
        );
    }
}

#[test]
fn claim_validation_order() {
    let config = JwtConfig::new(b"key")
        .require("sub")
        .with_issuer("auth")
        .with_audience("api");
    let token = config
        .encode(&json!({"exp": 1, "iss": "wrong", "aud": "wrong"}))
        .unwrap();
    assert_eq!(
        config.decode_at(&token, 100),
        Err(JwtError::MissingRequiredClaim("sub".to_owned()))
    );

    let token = config
        .encode(&json!({"sub": "u", "exp": 1, "iss": "wrong", "aud": "wrong"}))
        .unwrap();
    assert_eq!(config.decode_at(&token, 100), Err(JwtError::Expired));

    let token = config
        .encode(&json!({"sub": "u", "iss": "wrong", "aud": "wrong"}))
        .unwrap();
    assert_eq!(config.decode_at(&token, 100), Err(JwtError::InvalidIssuer));

    let token = config
        .encode(&json!({"sub": "u", "iss": "auth", "aud": "wrong"}))
        .unwrap();
    assert_eq!(
        config.decode_at(&token, 100),
        Err(JwtError::InvalidAudience)
    );
}

#[test]
fn revocation_list_behaviour() {
    let mut list = RevocationList::new();
    assert_eq!(list, RevocationList::default());
    assert!(list.is_empty());
    assert_eq!(list.len(), 0);
    assert!(!list.is_revoked("a"));
    assert!(!list.is_revoked_at("a", 0));

    list.revoke("a", None);
    assert!(list.is_revoked("a"));
    assert!(list.is_revoked_at("a", i64::MIN));
    assert!(list.is_revoked_at("a", i64::MAX));
    assert_eq!(list.len(), 1);
    assert_eq!(list.prune(10_000), 0);
    assert!(list.is_revoked("a"));

    list.revoke("b", Some(100));
    assert!(list.is_revoked("b"));
    assert!(list.is_revoked_at("b", 99));
    assert!(!list.is_revoked_at("b", 100));
    assert!(!list.is_revoked_at("b", 101));
    assert_eq!(list.prune(100), 1);
    assert!(!list.is_revoked("b"));
    assert_eq!(list.prune(100), 0);
    assert_eq!(list.len(), 1);

    list.revoke("c", Some(300));
    list.revoke("c", Some(200));
    assert_eq!(list.len(), 2);
    assert_eq!(list.prune(250), 1);
    assert!(!list.is_revoked("c"));

    list.revoke("d", Some(100));
    list.revoke("d", None);
    assert!(list.is_revoked_at("d", 10_000));
    assert_eq!(list.prune(10_000), 0);
    assert_eq!(list.len(), 2);

    list.clear();
    assert!(list.is_empty());
    assert_eq!(list.len(), 0);
}

#[test]
fn revocation_decode_behaviour() {
    let config = JwtConfig::new(b"key");
    let token = config
        .encode(&json!({"sub": "u", "jti": "token-1", "exp": 1000}))
        .unwrap();
    let mut revocations = RevocationList::new();
    assert!(config
        .decode_at_with_revocations(&token, &revocations, 100)
        .is_ok());

    revocations.revoke("token-1", None);
    assert_eq!(
        config.decode_at_with_revocations(&token, &revocations, 100),
        Err(JwtError::Revoked)
    );

    revocations.clear();
    revocations.revoke("token-1", Some(500));
    assert_eq!(
        config.decode_at_with_revocations(&token, &revocations, 499),
        Err(JwtError::Revoked)
    );
    assert!(config
        .decode_at_with_revocations(&token, &revocations, 500)
        .is_ok());

    let expired_revoked = config
        .encode(&json!({"sub": "u", "jti": "token-1", "exp": 10}))
        .unwrap();
    assert_eq!(
        config.decode_at_with_revocations(&expired_revoked, &revocations, 500),
        Err(JwtError::Expired)
    );

    let no_jti = config.encode(&json!({"sub": "u"})).unwrap();
    assert!(config
        .decode_at_with_revocations(&no_jti, &revocations, 500)
        .is_ok());

    let bad_jti = config.encode(&json!({"jti": 7})).unwrap();
    assert_eq!(
        config.decode_at_with_revocations(&bad_jti, &revocations, 500),
        Err(JwtError::InvalidClaims("jti".to_owned()))
    );
    assert!(config.decode_at(&bad_jti, 500).is_ok());

    let other = RevocationList::new();
    let plain = config
        .encode(&json!({"sub": "u", "jti": "token-2"}))
        .unwrap();
    assert!(config
        .decode_at_with_revocations(&plain, &other, 500)
        .is_ok());
}

#[test]
fn current_time_decode_and_debug() {
    let config = JwtConfig::new(b"secret-value")
        .with_issuer("issuer")
        .with_audience("aud");
    let debug = format!("{config:?}");
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("secret-value"));

    let token = config
        .encode(&json!({"iss": "issuer", "aud": "aud", "exp": 4_000_000_000_u64}))
        .unwrap();
    assert!(config.decode(&token).is_ok());

    let expired = config
        .encode(&json!({"iss": "issuer", "aud": "aud", "exp": 1}))
        .unwrap();
    assert_eq!(config.decode(&expired), Err(JwtError::Expired));
}

#[test]
fn weird_inputs_do_not_panic() {
    let config = JwtConfig::new(b"key");
    for input in [
        "....",
        "eyJhbGciOiJIUzI1NiJ9",
        "a.b.c",
        "é.é.é",
        "eyJhbGciOiJIUzI1NiJ9.e30.AAAA",
        "  .  .  ",
    ] {
        assert!(config.decode_at(input, 0).is_err());
    }
    let token = config.encode(&json!({"sub": "u"})).unwrap();
    assert!(token.is_ascii());
}

#[test]
fn rejects_non_canonical_base64url_trailing_bits() {
    let config = JwtConfig::new(b"key");
    let valid = config.encode(&json!({"sub": "u"})).unwrap();
    let parts: Vec<&str> = valid.split('.').collect();
    // The canonical claims segment `e30` (`{}`) ends in unused zero bits;
    // `e31` decodes to the same bytes with one unused bit set.
    let token = format!("{}.e31.{}", parts[0], parts[2]);
    assert_eq!(config.decode_at(&token, 100), Err(JwtError::InvalidToken));
}

#[test]
fn error_display_messages() {
    assert_eq!(JwtError::InvalidKey.to_string(), "invalid key");
    assert_eq!(JwtError::InvalidToken.to_string(), "invalid token");
    assert_eq!(JwtError::InvalidAlgorithm.to_string(), "invalid algorithm");
    assert_eq!(JwtError::InvalidSignature.to_string(), "invalid signature");
    assert_eq!(
        JwtError::InvalidClaims("exp".to_owned()).to_string(),
        "invalid claims: exp"
    );
    assert_eq!(
        JwtError::Json("bad".to_owned()).to_string(),
        "invalid JSON: bad"
    );
    assert_eq!(
        JwtError::MissingRequiredClaim("sub".to_owned()).to_string(),
        "missing required claim `sub`"
    );
    assert_eq!(JwtError::Expired.to_string(), "token has expired");
    assert_eq!(JwtError::Immature.to_string(), "token is not valid yet");
    assert_eq!(JwtError::InvalidIssuer.to_string(), "invalid issuer");
    assert_eq!(JwtError::InvalidAudience.to_string(), "invalid audience");
    assert_eq!(JwtError::Revoked.to_string(), "token has been revoked");
}

#[test]
fn header_field_types_and_tokens_without_jti() {
    let config = JwtConfig::new(b"key");
    let valid = config.encode(&json!({"sub": "u"})).unwrap();
    let parts: Vec<&str> = valid.split('.').collect();
    for header in [
        json!({"alg": "HS256", "typ": 1}),
        json!({"alg": "HS256", "kid": false}),
    ] {
        let token = format!(
            "{}.{}.{}",
            b64(serde_json::to_vec(&header).unwrap()),
            parts[1],
            parts[2]
        );
        assert_eq!(config.decode_at(&token, 100), Err(JwtError::InvalidToken));
    }
    let missing_alg = format!(
        "{}.{}.{}",
        b64(serde_json::to_vec(&json!({"typ": "JWT"})).unwrap()),
        parts[1],
        parts[2]
    );
    assert_eq!(
        config.decode_at(&missing_alg, 100),
        Err(JwtError::InvalidAlgorithm)
    );

    let mut revocations = RevocationList::new();
    revocations.revoke("some-jti", None);
    assert!(config
        .decode_at_with_revocations(&valid, &revocations, 100)
        .is_ok());
}
