use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use itsdangerous::{
    Algorithm, ItsdangerousError, Signer, TimestampSigner, URLSafeSerializer,
    URLSafeTimedSerializer,
};
use serde_json::json;

const KEY: &[u8] = b"secret-key";
const SALT: &[u8] = b"salt";
const TS: i64 = 1_700_000_000;

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| {
            [
                DIGITS[(byte >> 4) as usize] as char,
                DIGITS[(byte & 0x0f) as usize] as char,
            ]
        })
        .collect()
}

fn assert_is_error<E: std::error::Error + Send + Sync + 'static>() {}

fn is_urlsafe_unpadded(text: &str) -> bool {
    !text.is_empty()
        && !text.contains('=')
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[test]
fn signer_sha1_fixed_vector() {
    let signer = Signer::new(KEY, SALT);
    assert_eq!(signer.digest(), Algorithm::Sha1);
    assert_eq!(
        hex(&signer.derive_key()),
        "b84afc6339e3fcd0dffc302ae45d7bf19cce901a"
    );
    assert_eq!(signer.signature(b"value"), "geAJKrsRVhs176yze8gV1Uj0DLI");
    assert_eq!(
        signer.sign(b"value").unwrap(),
        "value.geAJKrsRVhs176yze8gV1Uj0DLI"
    );
    assert_eq!(
        signer.unsign("value.geAJKrsRVhs176yze8gV1Uj0DLI").unwrap(),
        b"value"
    );
}

#[test]
fn signer_sha256_fixed_vector() {
    let signer = Signer::with_digest(KEY, SALT, Algorithm::Sha256);
    assert_eq!(signer.digest(), Algorithm::Sha256);
    assert_eq!(
        hex(&signer.derive_key()),
        "00de73775ef3a60ce07b0bd9d846c7ffee9c2fa661f15b8eb97a52e18bb9d401"
    );
    assert_eq!(
        signer.signature(b"value"),
        "omv9SQn5XLBIRNsG_i4QNAYQA1pnotMB2Bt456OJonM"
    );
    let signed = signer.sign(b"value").unwrap();
    assert_eq!(signed, "value.omv9SQn5XLBIRNsG_i4QNAYQA1pnotMB2Bt456OJonM");
    assert_eq!(signer.unsign(&signed).unwrap(), b"value");
}

#[test]
fn signer_sha512_fixed_vector() {
    let signer = Signer::with_digest(KEY, SALT, Algorithm::Sha512);
    assert_eq!(signer.digest(), Algorithm::Sha512);
    assert_eq!(
        hex(&signer.derive_key()),
        "8e211bfbc1a88fa2b945bcbc0ed24a16224306e83e3768c995ca0be14ea3fe2d\
         878b29fd063a3970485e2ac763fcc68f4bb844301347edf199bd00cd3fec0da9"
    );
    assert_eq!(
        signer.signature(b"value"),
        "--Z9NIjq3EIfUdRRLFkWQz4L_QmLBIkrYZi-YTTEYxvNysEPtmCXHQBxNOyFuY1AUi27lO2JIbi5xNeyNrm_pA"
    );
    let signed = signer.sign(b"value").unwrap();
    assert_eq!(signer.unsign(&signed).unwrap(), b"value");
}

#[test]
fn default_digest_is_sha1() {
    assert_eq!(Algorithm::default(), Algorithm::Sha1);
    let default = Signer::new(KEY, SALT);
    let explicit = Signer::with_digest(KEY, SALT, Algorithm::Sha1);
    assert_eq!(default.digest(), explicit.digest());
    assert_eq!(default.derive_key(), explicit.derive_key());
    assert_eq!(default.signature(b"value"), explicit.signature(b"value"));
    assert_eq!(Algorithm::Sha1.as_str(), "sha1");
    assert_eq!(Algorithm::Sha256.as_str(), "sha256");
    assert_eq!(Algorithm::Sha512.as_str(), "sha512");
}

#[test]
fn signatures_are_unpadded_urlsafe_base64() {
    for (algorithm, expected_len) in [
        (Algorithm::Sha1, 27),
        (Algorithm::Sha256, 43),
        (Algorithm::Sha512, 86),
    ] {
        let signer = Signer::with_digest(KEY, SALT, algorithm);
        let signature = signer.signature(b"value");
        assert_eq!(signature.len(), expected_len);
        assert!(
            is_urlsafe_unpadded(&signature),
            "signature {signature} must be unpadded base64url"
        );
        let signed = signer.sign(b"value").unwrap();
        assert_eq!(signed.matches('.').count(), 1);
        assert!(!signed.contains('='));
        assert_eq!(signer.unsign(&signed).unwrap(), b"value");
    }
}

#[test]
fn sign_and_unsign_round_trips() {
    let signer = Signer::new(KEY, SALT);
    for value in [
        "",
        "hello",
        "héllo wörld 🎉",
        "a b c",
        "line1\nline2",
        "{\"a\":1}",
        "under_score-dash",
    ] {
        let signed = signer.sign(value.as_bytes()).unwrap();
        assert!(signed.starts_with(value));
        assert_eq!(signer.unsign(&signed).unwrap(), value.as_bytes());
    }
    assert_eq!(signer.sign(b"").unwrap(), ".mxeprRPFA--QPABd3ko0yT1R5EI");
    assert_eq!(signer.unsign(".mxeprRPFA--QPABd3ko0yT1R5EI").unwrap(), b"");
}

#[test]
fn sign_rejects_separator_and_non_utf8() {
    let signer = Signer::new(KEY, SALT);
    assert!(matches!(
        signer.sign(b"a.b"),
        Err(ItsdangerousError::InvalidValue(message)) if message.contains("separator")
    ));
    assert!(matches!(
        signer.sign(b"."),
        Err(ItsdangerousError::InvalidValue(_))
    ));
    assert!(matches!(
        signer.sign(&[0xff, 0xfe]),
        Err(ItsdangerousError::InvalidValue(message)) if message.contains("UTF-8")
    ));
    assert!(matches!(
        signer.sign(b"ok."),
        Err(ItsdangerousError::InvalidValue(_))
    ));
}

#[test]
fn unsign_rejects_missing_separator_and_tampering() {
    let signer = Signer::new(KEY, SALT);
    let signed = signer.sign(b"value").unwrap();
    let bad_signature = || ItsdangerousError::BadSignature;

    assert_eq!(signer.unsign("value").unwrap_err(), bad_signature());
    assert_eq!(signer.unsign("value.").unwrap_err(), bad_signature());
    assert_eq!(signer.unsign("").unwrap_err(), bad_signature());
    assert_eq!(
        signer
            .unsign("valuf.geAJKrsRVhs176yze8gV1Uj0DLI")
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer
            .unsign("value.geAJKrsRVhs176yze8gV1Uj0DLJ")
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer
            .unsign("value.geAJKrsRVhs176yze8gV1Uj0DLI=")
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer
            .unsign("value.geAJKrsRVhs176yze8gV1Uj0DLIx")
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer
            .unsign("value.geAJKrsRVhs176yze8gV1Uj0DL")
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer.unsign(&format!("{signed}.extra")).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer.unsign(&format!(" {signed}")).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer.unsign(&format!("{signed} ")).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer.unsign("value.not base64!").unwrap_err(),
        bad_signature()
    );
}

#[test]
fn unsign_splits_at_last_separator() {
    let signer = Signer::new(KEY, SALT);
    let signature = signer.signature(b"a.b");
    let signed = format!("a.b.{signature}");
    assert_eq!(signer.unsign(&signed).unwrap(), b"a.b");
    assert_eq!(
        signer.unsign(&format!("a.b.{signature}=")).unwrap_err(),
        ItsdangerousError::BadSignature
    );
}

#[test]
fn wrong_key_salt_or_digest_is_rejected() {
    let signer = Signer::new(KEY, SALT);
    let signed = signer.sign(b"value").unwrap();

    assert_eq!(
        Signer::new(b"other-key", SALT).unsign(&signed).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        Signer::new(KEY, b"other-salt").unsign(&signed).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        Signer::new(KEY, b"").unsign(&signed).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        Signer::with_digest(KEY, SALT, Algorithm::Sha256)
            .unsign(&signed)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        Signer::with_digest(KEY, SALT, Algorithm::Sha512)
            .unsign(&signed)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );

    let empty_material = Signer::new(b"", b"");
    let empty_signed = empty_material.sign(b"value").unwrap();
    assert_eq!(empty_material.unsign(&empty_signed).unwrap(), b"value");
    assert_eq!(empty_material.derive_key().len(), 20);
    assert_ne!(empty_material.derive_key(), signer.derive_key());
}

#[test]
fn timestamp_signer_fixed_vector() {
    let signer = TimestampSigner::new(KEY, SALT);
    assert_eq!(signer.digest(), Algorithm::Sha1);
    let signed = signer.sign_at(b"value", TS).unwrap();
    assert_eq!(signed, "value.AAAAAGVT8QA.DGIIcii6wKJFDvh94ky0031v-Ro");
    assert_eq!(signer.timestamp_of(&signed).unwrap(), TS);
    assert_eq!(signer.unsign_at(&signed, TS, None).unwrap(), b"value");
    assert_eq!(
        signer.unsign_at(&signed, TS + 50, Some(60)).unwrap(),
        b"value"
    );
    assert_eq!(
        signer.signer().signature(b"value.AAAAAGVT8QA"),
        "DGIIcii6wKJFDvh94ky0031v-Ro"
    );

    let empty = signer.sign_at(b"", TS).unwrap();
    assert_eq!(empty, ".AAAAAGVT8QA.pyMptNwdR6sqC6u6ZZ4dq5WfRF8");
    assert_eq!(signer.unsign_at(&empty, TS, Some(0)).unwrap(), b"");
}

#[test]
fn timestamp_signer_with_other_digests() {
    let sha256 = TimestampSigner::with_digest(KEY, SALT, Algorithm::Sha256);
    assert_eq!(sha256.digest(), Algorithm::Sha256);
    let signed = sha256.sign_at(b"value", TS).unwrap();
    let parts: Vec<&str> = signed.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0], "value");
    assert_eq!(parts[1], "AAAAAGVT8QA");
    assert_eq!(parts[2].len(), 43);
    assert!(is_urlsafe_unpadded(parts[2]));
    assert_eq!(sha256.timestamp_of(&signed).unwrap(), TS);
    assert_eq!(
        sha256.unsign_at(&signed, TS + 5, Some(10)).unwrap(),
        b"value"
    );
    assert_eq!(
        TimestampSigner::new(KEY, SALT)
            .unsign_at(&signed, TS, None)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );

    let sha512 = TimestampSigner::with_digest(KEY, SALT, Algorithm::Sha512);
    let signed = sha512.sign_at(b"value", TS).unwrap();
    let parts: Vec<&str> = signed.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[2].len(), 86);
    assert_eq!(
        sha512.unsign_at(&signed, TS + 5, Some(10)).unwrap(),
        b"value"
    );
    assert_eq!(
        sha256.unsign_at(&signed, TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
}

#[test]
fn timestamp_sign_rejects_bad_values_and_negative_times() {
    let signer = TimestampSigner::new(KEY, SALT);
    assert!(matches!(
        signer.sign_at(b"a.b", TS),
        Err(ItsdangerousError::InvalidValue(message)) if message.contains("separator")
    ));
    assert!(matches!(
        signer.sign_at(&[0xff], TS),
        Err(ItsdangerousError::InvalidValue(message)) if message.contains("UTF-8")
    ));
    assert!(matches!(
        signer.sign_at(b"value", -1),
        Err(ItsdangerousError::InvalidValue(message)) if message.contains("non-negative")
    ));
    assert!(matches!(
        signer.sign_at(b"value", i64::MIN),
        Err(ItsdangerousError::InvalidValue(_))
    ));

    let epoch = signer.sign_at(b"value", 0).unwrap();
    let parts: Vec<&str> = epoch.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[1], "AAAAAAAAAAA");
    assert_eq!(signer.timestamp_of(&epoch).unwrap(), 0);
    assert_eq!(signer.unsign_at(&epoch, 0, Some(0)).unwrap(), b"value");
}

#[test]
fn timestamp_far_future_and_max_values() {
    let signer = TimestampSigner::new(KEY, SALT);
    let max_signed = signer.sign_at(b"value", i64::MAX).unwrap();
    assert_eq!(signer.timestamp_of(&max_signed).unwrap(), i64::MAX);
    assert_eq!(
        signer.unsign_at(&max_signed, i64::MAX, Some(0)).unwrap(),
        b"value"
    );
    assert_eq!(
        signer.unsign_at(&max_signed, 0, Some(60)).unwrap(),
        b"value"
    );

    let epoch = signer.sign_at(b"value", 0).unwrap();
    assert_eq!(
        signer.unsign_at(&epoch, i64::MAX, Some(60)).unwrap_err(),
        ItsdangerousError::Expired {
            age: i64::MAX,
            max_age: 60
        }
    );
}

#[test]
fn unsign_at_ttl_boundaries() {
    let signer = TimestampSigner::new(KEY, SALT);
    let signed = signer.sign_at(b"value", TS).unwrap();

    assert_eq!(signer.unsign_at(&signed, TS - 10, None).unwrap(), b"value");
    assert_eq!(signer.unsign_at(&signed, TS, Some(60)).unwrap(), b"value");
    assert_eq!(
        signer.unsign_at(&signed, TS + 60, Some(60)).unwrap(),
        b"value"
    );
    assert_eq!(
        signer.unsign_at(&signed, TS + 61, Some(60)).unwrap_err(),
        ItsdangerousError::Expired {
            age: 61,
            max_age: 60
        }
    );
    assert_eq!(signer.unsign_at(&signed, TS, Some(0)).unwrap(), b"value");
    assert_eq!(
        signer.unsign_at(&signed, TS + 1, Some(0)).unwrap_err(),
        ItsdangerousError::Expired { age: 1, max_age: 0 }
    );
    assert_eq!(
        signer.unsign_at(&signed, TS + 10_000_000, None).unwrap(),
        b"value"
    );

    // Future timestamps (clock skew) are accepted and do not expire early.
    assert_eq!(
        signer.unsign_at(&signed, TS - 1, Some(0)).unwrap(),
        b"value"
    );
    assert_eq!(
        signer.unsign_at(&signed, TS - 100_000, Some(60)).unwrap(),
        b"value"
    );
}

#[test]
fn timestamp_tampering_is_rejected() {
    let signer = TimestampSigner::new(KEY, SALT);
    let signed = signer.sign_at(b"value", TS).unwrap();
    let (value, rest) = signed.split_once('.').unwrap();
    let (timestamp_b64, signature) = rest.split_once('.').unwrap();
    let bad_signature = || ItsdangerousError::BadSignature;

    let changed_value = format!("valu3.{timestamp_b64}.{signature}");
    let changed_timestamp = format!("{value}.AAAAAGVT8Tw.{signature}");
    let truncated_signature = format!(
        "{value}.{timestamp_b64}.{}",
        &signature[..signature.len() - 1]
    );
    let padded_signature = format!("{value}.{timestamp_b64}.{signature}=");
    let extra_segment = format!("{signed}.extra");

    for tampered in [
        changed_value,
        changed_timestamp,
        truncated_signature,
        padded_signature,
        extra_segment,
    ] {
        assert_eq!(
            signer.unsign_at(&tampered, TS, None).unwrap_err(),
            bad_signature()
        );
        assert_eq!(signer.timestamp_of(&tampered).unwrap_err(), bad_signature());
    }

    assert_eq!(signer.unsign_at("", TS, None).unwrap_err(), bad_signature());
    assert_eq!(
        signer.unsign_at("value", TS, None).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        signer.unsign_at("value.AAAAAGVT8QA", TS, None).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        TimestampSigner::new(b"other-key", SALT)
            .unsign_at(&signed, TS, None)
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        TimestampSigner::new(KEY, b"other-salt")
            .unsign_at(&signed, TS, None)
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        TimestampSigner::with_digest(KEY, SALT, Algorithm::Sha256)
            .timestamp_of(&signed)
            .unwrap_err(),
        bad_signature()
    );
}

#[test]
fn timestamp_malformed_payload_with_valid_signature_is_rejected() {
    let signer = TimestampSigner::new(KEY, SALT);
    let base = Signer::new(KEY, SALT);
    let bad_signature = || ItsdangerousError::BadSignature;

    for payload in [
        "value.AAAA",
        "value.notbase64!",
        "value.",
        "value.AAAAAGVT8QA=",
        "value.AAAAAAAAAAAAAAAA",
        "onlyonepart",
    ] {
        let forged = format!("{payload}.{}", base.signature(payload.as_bytes()));
        assert_eq!(
            signer.unsign_at(&forged, TS, None).unwrap_err(),
            bad_signature(),
            "payload {payload}"
        );
        assert_eq!(
            signer.timestamp_of(&forged).unwrap_err(),
            bad_signature(),
            "payload {payload}"
        );
    }

    // Eight bytes that do not fit in a non-negative i64 timestamp.
    let huge_b64 = URL_SAFE_NO_PAD.encode(u64::MAX.to_be_bytes());
    let payload = format!("value.{huge_b64}");
    let forged = format!("{payload}.{}", base.signature(payload.as_bytes()));
    assert_eq!(signer.timestamp_of(&forged).unwrap_err(), bad_signature());
    assert_eq!(
        signer.unsign_at(&forged, TS, None).unwrap_err(),
        bad_signature()
    );

    // A plain Signer token has only one dot and no timestamp part.
    let plain = base.sign(b"value").unwrap();
    assert_eq!(signer.timestamp_of(&plain).unwrap_err(), bad_signature());
    assert_eq!(
        signer.unsign_at(&plain, TS, None).unwrap_err(),
        bad_signature()
    );
}

#[test]
fn timestamp_of_checks_signature_and_returns_time() {
    let signer = TimestampSigner::new(KEY, SALT);
    let signed = signer.sign_at(b"value", TS).unwrap();
    assert_eq!(signer.timestamp_of(&signed).unwrap(), TS);

    let tampered = signed.replacen("value", "other", 1);
    assert_eq!(
        signer.timestamp_of(&tampered).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        signer.timestamp_of("nonsense").unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        signer.timestamp_of("").unwrap_err(),
        ItsdangerousError::BadSignature
    );

    let later = signer.sign_at(b"value", TS + 123).unwrap();
    assert_eq!(signer.timestamp_of(&later).unwrap(), TS + 123);
    assert_eq!(signer.timestamp_of(&signed).unwrap(), TS);
}

#[test]
fn url_safe_serializer_fixed_vectors() {
    let ser = URLSafeSerializer::new(KEY, SALT);
    let signed = ser.dumps(&json!({ "a": 1 })).unwrap();
    assert_eq!(signed, r#"{"a":1}.hyqZWmGPRGFrRVYE1JDqXjDsRj8"#);
    assert_eq!(ser.loads(&signed).unwrap(), json!({ "a": 1 }));

    let value = json!({ "count": 3, "name": "Buffy", "tags": ["a", "b"] });
    let signed = ser.dumps(&value).unwrap();
    assert_eq!(
        signed,
        r#"{"count":3,"name":"Buffy","tags":["a","b"]}.h1UUgJb9ASwoJjX_dLiC2bHobhU"#
    );
    assert_eq!(ser.loads(&signed).unwrap(), value);
}

#[test]
fn url_safe_serializer_round_trips_json() {
    let ser = URLSafeSerializer::new(KEY, SALT);
    for value in [
        json!(null),
        json!(true),
        json!(42),
        json!("text"),
        json!([1, 2, 3]),
        json!({ "nested": { "list": [{ "k": "v" }] } }),
        json!({ "unicode": "héllo 🎉" }),
        json!({}),
    ] {
        let signed = ser.dumps(&value).unwrap();
        assert_eq!(ser.loads(&signed).unwrap(), value);
        assert!(!signed.contains('='));
    }
}

#[test]
fn url_safe_serializer_rejects_json_with_dots() {
    let ser = URLSafeSerializer::new(KEY, SALT);
    for value in [
        json!(1.5),
        json!({ "v": "1.5" }),
        json!(["a.b"]),
        json!("..."),
    ] {
        assert!(
            matches!(ser.dumps(&value), Err(ItsdangerousError::InvalidValue(_))),
            "value {value} must be rejected because compact JSON contains a dot"
        );
    }
    let ok = json!({ "v": "a-b_c 1" });
    let signed = ser.dumps(&ok).unwrap();
    assert_eq!(ser.loads(&signed).unwrap(), ok);
}

#[test]
fn url_safe_serializer_load_errors() {
    let ser = URLSafeSerializer::new(KEY, SALT);
    let signed = ser.dumps(&json!({ "a": 1 })).unwrap();
    let bad_signature = || ItsdangerousError::BadSignature;

    assert_eq!(
        ser.loads(r#"{"a":2}.hyqZWmGPRGFrRVYE1JDqXjDsRj8"#)
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        ser.loads(&signed.replace("hyq", "hyR")).unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        URLSafeSerializer::new(b"other-key", SALT)
            .loads(&signed)
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(
        URLSafeSerializer::new(KEY, b"other-salt")
            .loads(&signed)
            .unwrap_err(),
        bad_signature()
    );
    assert_eq!(ser.loads("nonsense").unwrap_err(), bad_signature());
    assert_eq!(ser.loads("").unwrap_err(), bad_signature());

    assert!(matches!(
        ser.loads("not json.i-QN7NA7uxo20ofA7s5p73m5kWo"),
        Err(ItsdangerousError::BadPayload(message)) if message.contains("JSON")
    ));
    let empty_signed = Signer::new(KEY, SALT).sign(b"").unwrap();
    assert!(matches!(
        ser.loads(&empty_signed),
        Err(ItsdangerousError::BadPayload(message)) if message.contains("JSON")
    ));
    let plain_signed = Signer::new(KEY, SALT).sign(b"not json").unwrap();
    assert!(matches!(
        ser.loads(&plain_signed),
        Err(ItsdangerousError::BadPayload(_))
    ));
}

#[test]
fn url_safe_serializer_with_digest() {
    let ser = URLSafeSerializer::with_digest(KEY, SALT, Algorithm::Sha256);
    let signed = ser.dumps(&json!({ "a": 1 })).unwrap();
    assert_eq!(
        signed,
        r#"{"a":1}.PPikzhEAF544sgG6ZQBSCexPI1loHwuidp0cYFWnMaw"#
    );
    assert_eq!(ser.loads(&signed).unwrap(), json!({ "a": 1 }));

    let sha1 = URLSafeSerializer::new(KEY, SALT);
    assert_eq!(
        sha1.loads(&signed).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        ser.loads(&sha1.dumps(&json!({ "a": 1 })).unwrap())
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
}

#[test]
fn timed_serializer_fixed_vectors() {
    let ser = URLSafeTimedSerializer::new(KEY, SALT);
    let token = ser.dumps_at(&json!({ "a": 1 }), TS).unwrap();
    assert_eq!(token, "eyJhIjoxfQ.AAAAAGVT8QA.VlLRxb_0brgPBaMbDegeXWoftRo");
    assert_eq!(ser.loads(&token, TS, None).unwrap(), json!({ "a": 1 }));
    assert_eq!(
        ser.loads(&token, TS + 30, Some(30)).unwrap(),
        json!({ "a": 1 })
    );
    assert_eq!(
        ser.loads(&token, TS + 31, Some(30)).unwrap_err(),
        ItsdangerousError::Expired {
            age: 31,
            max_age: 30
        }
    );

    let inner = TimestampSigner::new(KEY, SALT);
    assert_eq!(inner.timestamp_of(&token).unwrap(), TS);
    assert_eq!(inner.unsign_at(&token, TS, None).unwrap(), b"eyJhIjoxfQ");
    assert_eq!(
        ser.dumps_at(&json!(null), TS).unwrap(),
        "bnVsbA.AAAAAGVT8QA.N1CBZxqdzDus2AnlPlQiQJeLJUI"
    );
}

#[test]
fn timed_serializer_handles_dots_via_base64() {
    let ser = URLSafeTimedSerializer::new(KEY, SALT);
    let value = json!({ "price": 1.5 });
    let token = ser.dumps_at(&value, TS + 60).unwrap();
    assert_eq!(
        token,
        "eyJwcmljZSI6MS41fQ.AAAAAGVT8Tw.hkSdZc_9lF3LU_EnMiQcFMhqKhg"
    );
    assert_eq!(ser.loads(&token, TS + 60, Some(60)).unwrap(), value);
    assert_eq!(ser.loads(&token, TS + 90, Some(60)).unwrap(), value);
    assert_eq!(
        ser.loads(&token, TS + 121, Some(60)).unwrap_err(),
        ItsdangerousError::Expired {
            age: 61,
            max_age: 60
        }
    );
    assert_eq!(
        ser.loads(
            "bnVsbA.AAAAAGVT8QA.N1CBZxqdzDus2AnlPlQiQJeLJUI",
            TS,
            Some(0)
        )
        .unwrap(),
        json!(null)
    );
}

#[test]
fn timed_serializer_round_trips_complex_values() {
    let ser = URLSafeTimedSerializer::new(KEY, SALT);
    for value in [
        json!({
            "user": { "id": 7, "name": "Zoë", "roles": ["admin", "editor"] },
            "score": 9.75,
            "active": true
        }),
        json!(null),
        json!([]),
        json!({ "when": "2026-12-15T10:00:00Z", "note": "a.b.c", "price": 0.5 }),
        json!("plain string"),
        json!({}),
    ] {
        let token = ser.dumps_at(&value, TS).unwrap();
        assert_eq!(token.split('.').count(), 3);
        assert!(!token.contains('='));
        assert_eq!(ser.loads(&token, TS + 5, Some(60)).unwrap(), value);
    }
}

#[test]
fn timed_serializer_load_errors() {
    let ser = URLSafeTimedSerializer::new(KEY, SALT);
    let token = ser.dumps_at(&json!({ "a": 1 }), TS).unwrap();
    let inner = TimestampSigner::new(KEY, SALT);

    // Signatures are valid, but the payload is not base64url JSON.
    let not_base64 = inner.sign_at(b"not-base64!", TS).unwrap();
    assert!(matches!(
        ser.loads(&not_base64, TS, None),
        Err(ItsdangerousError::BadPayload(message)) if message.contains("base64url")
    ));
    // "_w" decodes to 0xff, which is not UTF-8.
    let not_utf8 = inner.sign_at(b"_w", TS).unwrap();
    assert!(matches!(
        ser.loads(&not_utf8, TS, None),
        Err(ItsdangerousError::BadPayload(message)) if message.contains("UTF-8")
    ));
    // "bm90LWpzb24" is "not-json".
    let not_json = inner.sign_at(b"bm90LWpzb24", TS).unwrap();
    assert!(matches!(
        ser.loads(&not_json, TS, None),
        Err(ItsdangerousError::BadPayload(message)) if message.contains("JSON")
    ));

    let tampered = token.replacen("eyJhIjoxfQ", "eyJhIjoyfQ", 1);
    assert_eq!(
        ser.loads(&tampered, TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        ser.loads(&token[..token.len() - 1], TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        URLSafeTimedSerializer::new(b"other-key", SALT)
            .loads(&token, TS, None)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        URLSafeTimedSerializer::new(KEY, b"other-salt")
            .loads(&token, TS, None)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        ser.loads(&token, TS + 61, Some(60)).unwrap_err(),
        ItsdangerousError::Expired {
            age: 61,
            max_age: 60
        }
    );
    assert_eq!(
        ser.loads("value.geAJKrsRVhs176yze8gV1Uj0DLI", TS, None)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        ser.loads("", TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
}

#[test]
fn timed_serializer_dumps_uses_current_time() {
    let ser = URLSafeTimedSerializer::new(KEY, SALT);
    let value = json!({ "ok": true, "note": "issued now" });
    let token = ser.dumps(&value).unwrap();
    assert_eq!(token.split('.').count(), 3);

    let inner = TimestampSigner::new(KEY, SALT);
    let timestamp = inner.timestamp_of(&token).unwrap();
    assert!(
        timestamp > 1_600_000_000,
        "timestamp {timestamp} should be a recent Unix time"
    );
    assert_eq!(ser.loads(&token, timestamp + 5, Some(10)).unwrap(), value);
    assert_eq!(
        ser.loads(&token, timestamp + 11, Some(10)).unwrap_err(),
        ItsdangerousError::Expired {
            age: 11,
            max_age: 10
        }
    );
}

#[test]
fn timed_serializer_with_digest() {
    let sha1 = URLSafeTimedSerializer::new(KEY, SALT);
    let sha512 = URLSafeTimedSerializer::with_digest(KEY, SALT, Algorithm::Sha512);
    let value = json!({ "alg": "sha512" });
    let token = sha512.dumps_at(&value, TS).unwrap();
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[2].len(), 86);
    assert!(is_urlsafe_unpadded(parts[2]));
    assert_eq!(sha512.loads(&token, TS + 60, Some(60)).unwrap(), value);
    assert_eq!(
        sha1.loads(&token, TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );

    let sha1_token = sha1.dumps_at(&value, TS).unwrap();
    assert_eq!(
        sha512.loads(&sha1_token, TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(sha512.signer().digest(), Algorithm::Sha512);
}

#[test]
fn error_type_and_display() {
    assert_is_error::<ItsdangerousError>();

    let bad = ItsdangerousError::BadSignature;
    assert_eq!(bad.to_string(), "bad signature");
    assert!(ItsdangerousError::InvalidValue("why".into())
        .to_string()
        .contains("why"));
    assert_eq!(
        ItsdangerousError::Expired {
            age: 61,
            max_age: 60
        }
        .to_string(),
        "expired signature: age 61 seconds exceeds max_age 60 seconds"
    );
    assert!(ItsdangerousError::BadPayload("detail".into())
        .to_string()
        .contains("detail"));
    assert_eq!(bad.clone(), ItsdangerousError::BadSignature);
}

fn non_canonical_last_char(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bytes = text.as_bytes();
    let index = bytes
        .iter()
        .rposition(|&byte| byte != b'=')
        .expect("text has a base64url character");
    let value = ALPHABET
        .iter()
        .position(|&byte| byte == bytes[index])
        .expect("valid base64url alphabet");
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
    let signer = Signer::new(KEY, SALT);
    let signed = signer.sign(b"value").unwrap();
    let bad_signature = non_canonical_last_char(&signed);
    assert_eq!(
        signer.unsign(&bad_signature).unwrap_err(),
        ItsdangerousError::BadSignature
    );

    let timestamp_signer = TimestampSigner::new(KEY, SALT);
    let token = timestamp_signer.sign_at(b"value", TS).unwrap();
    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3);

    // Re-sign a non-canonical timestamp encoding so the HMAC is valid; the
    // timestamp decoder must still reject the trailing padding bits.
    let payload = format!("{}.{}", parts[0], non_canonical_last_char(parts[1]));
    let forged = format!("{payload}.{}", signer.signature(payload.as_bytes()));
    assert_eq!(
        timestamp_signer.unsign_at(&forged, TS, None).unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        timestamp_signer.timestamp_of(&forged).unwrap_err(),
        ItsdangerousError::BadSignature
    );

    // A non-canonical signature encoding is rejected as well.
    let bad_token = format!(
        "{}.{}.{}",
        parts[0],
        parts[1],
        non_canonical_last_char(parts[2])
    );
    assert_eq!(
        timestamp_signer
            .unsign_at(&bad_token, TS, None)
            .unwrap_err(),
        ItsdangerousError::BadSignature
    );
    assert_eq!(
        timestamp_signer.timestamp_of(&bad_token).unwrap_err(),
        ItsdangerousError::BadSignature
    );
}
