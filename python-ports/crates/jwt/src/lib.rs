#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! JSON Web Tokens (JWS compact serialization) with HMAC algorithms, shaped
//! like the PyJWT package.
//!
//! Supported algorithms are HS256, HS384 and HS512. A token has three
//! base64url segments (no padding): header, claims and signature. The
//! signature is HMAC over `"<header>.<claims>"` with the caller's key.
//!
//! ```
//! use jwt::{decode, encode, Algorithm};
//! use serde_json::json;
//!
//! let key = b"super-secret-key";
//! let claims = json!({"sub": "user-1", "role": "admin"});
//!
//! let token = encode(&claims, key, Algorithm::HS256).unwrap();
//! let decoded = decode(&token, key, &[Algorithm::HS256]).unwrap();
//!
//! assert_eq!(decoded.claims, claims);
//! assert_eq!(decoded.header.alg, Algorithm::HS256);
//! assert_eq!(decoded.header.typ.as_deref(), Some("JWT"));
//! ```
//!
//! # Header
//!
//! [`encode`] emits exactly `{"alg":"HS256","typ":"JWT"}` (or `HS384` /
//! `HS512`). [`encode_with_header`] emits `alg`, then `typ` when set, then
//! `kid` when set, then the remaining `extra` fields in `BTreeMap` order.
//! Entries in `extra` named `alg`, `typ` or `kid` are ignored because those
//! fields are typed. On decode, unknown header fields are preserved in
//! [`Header::extra`]; a non-string `typ` or `kid` makes the token invalid.
//!
//! # Validation order
//!
//! After the signature is verified, [`decode_at`] (and its wrappers
//! [`decode_with_validation`] and [`decode`]) checks the claims in this order
//! and stops at the first failure:
//!
//! 1. `required_claims`: each name must be present in the claims object.
//! 2. `exp`: must be a JSON integer; expired when `now > exp + leeway`.
//! 3. `nbf`: must be a JSON integer; immature when `now + leeway < nbf`.
//! 4. `iat`: must be a JSON integer; not compared with the clock.
//! 5. `aud`: when an audience is required, the claim must be a string equal to
//!    it or an array of strings containing it; otherwise `aud` may be a string
//!    or an array of strings when present.
//! 6. `iss`: when an issuer is required, the claim must be a string equal to
//!    it; otherwise it only has to be a string when present.
//! 7. `sub` and `jti`: must be strings when present.
//!
//! The integer checks run even when expiry or not-before verification is
//! disabled. Leeway is in seconds and applies to both `exp` and `nbf`; a token
//! exactly at `exp + leeway` or `now + leeway == nbf` is accepted.
//!
//! # Errors and limits
//!
//! - Malformed tokens (wrong segment count, an empty header or claims segment,
//!   invalid or padded base64url, non-canonical base64url, invalid header JSON)
//!   give [`JwtError::InvalidToken`].
//! - A header `typ` or `kid` value that is not a string gives
//!   [`JwtError::InvalidToken`]; this check runs before algorithm selection.
//! - A header without a string `alg`, with an unknown algorithm or `"none"`,
//!   or with an algorithm not in the caller's allow-list gives
//!   [`JwtError::InvalidAlgorithm`]. The header and the algorithm allow-list
//!   are checked before the claims and signature segments are decoded, so an
//!   unlisted algorithm wins over a bad signature. An empty signature segment
//!   with an allowed HMAC algorithm gives [`JwtError::InvalidSignature`].
//! - Base64url is strict: padding (`=`), the standard alphabet (`+`, `/`) and
//!   non-canonical trailing bits are rejected.
//! - Claim JSON that fails to parse, or that is not a JSON object, gives
//!   [`JwtError::Json`]. A signed token can have any bytes in its claims
//!   segment; parse failures are reported only after the signature matches.
//! - `encode` and `encode_with_header` require an object payload.
//! - An empty key is [`JwtError::InvalidKey`] in every encode and decode
//!   function. Keys may be any non-empty byte string.
//! - Signatures are compared in constant time over the full MAC length.
//! - Only HMAC-SHA algorithms are supported: no RSA, ECDSA, EdDSA, JWK/JWKS,
//!   no `none`, no encryption (JWE) and no automatic key lookup by `kid`.
//! - There is no `typ` enforcement beyond keeping it on the header.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use serde_json::{Map, Value};
use sha2::{Sha256, Sha384, Sha512};
use thiserror::Error;

/// A supported HMAC signing algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    /// HMAC-SHA256 (JWS `HS256`).
    HS256,
    /// HMAC-SHA384 (JWS `HS384`).
    HS384,
    /// HMAC-SHA512 (JWS `HS512`).
    HS512,
}

impl Algorithm {
    /// The JWS name of the algorithm: `"HS256"`, `"HS384"` or `"HS512"`.
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::HS256 => "HS256",
            Algorithm::HS384 => "HS384",
            Algorithm::HS512 => "HS512",
        }
    }

    /// Parses a JWS algorithm name. Returns `None` for anything other than
    /// the three supported HMAC names (including `"none"`).
    pub fn from_name(name: &str) -> Option<Algorithm> {
        match name {
            "HS256" => Some(Algorithm::HS256),
            "HS384" => Some(Algorithm::HS384),
            "HS512" => Some(Algorithm::HS512),
            _ => None,
        }
    }
}

/// Errors returned by token encoding and decoding.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum JwtError {
    /// The token structure, base64url encoding or header JSON is malformed.
    #[error("invalid token")]
    InvalidToken,
    /// The signature does not match the token and key.
    #[error("signature verification failed")]
    InvalidSignature,
    /// The `exp` claim is in the past (beyond any leeway).
    #[error("signature has expired")]
    ExpiredSignature,
    /// The `nbf` claim is in the future (beyond any leeway).
    #[error("the token is not yet valid (nbf)")]
    ImmatureSignature,
    /// The header algorithm is missing, unknown, `"none"`, or not allowed.
    #[error("invalid algorithm")]
    InvalidAlgorithm,
    /// The key is empty or could not be used for HMAC.
    #[error("invalid key: key must not be empty")]
    InvalidKey,
    /// A registered claim has the wrong JSON type or value.
    #[error("invalid claim: {0}")]
    InvalidClaim(String),
    /// The `aud` claim is missing or does not contain the expected audience.
    #[error("invalid audience")]
    InvalidAudience,
    /// The `iss` claim is missing or is not the expected issuer.
    #[error("invalid issuer")]
    InvalidIssuer,
    /// A claim named in `required_claims` is absent.
    #[error("missing required claim: {0}")]
    MissingRequiredClaim(String),
    /// Claims JSON could not be serialized, parsed or was not an object.
    #[error("invalid JSON: {0}")]
    Json(String),
}

/// The decoded JOSE header of a token.
///
/// Unknown header fields are kept in [`Header::extra`].
#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    /// The signing algorithm.
    pub alg: Algorithm,
    /// The `typ` header parameter, typically `"JWT"`.
    pub typ: Option<String>,
    /// The `kid` (key id) header parameter.
    pub kid: Option<String>,
    /// Any other header parameters, sorted by key.
    pub extra: BTreeMap<String, Value>,
}

impl Header {
    /// Creates a header for `alg` with `typ` set to `"JWT"`, no `kid` and no
    /// extra fields. This is the header [`encode`] uses.
    pub fn new(alg: Algorithm) -> Header {
        Header {
            alg,
            typ: Some("JWT".to_owned()),
            kid: None,
            extra: BTreeMap::new(),
        }
    }
}

/// A decoded and verified token.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedToken {
    /// The decoded header.
    pub header: Header,
    /// The claims object as JSON (always a JSON object).
    pub claims: Value,
}

/// Claim validation options for [`decode_with_validation`] and
/// [`decode_at`].
///
/// [`Validation::new`] enables `exp` and `nbf` checks with zero leeway and no
/// audience, issuer or required claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    /// Seconds of clock skew allowed for `exp` and `nbf`.
    pub leeway: u64,
    /// Whether an `exp` claim is compared with the clock.
    pub verify_exp: bool,
    /// Whether an `nbf` claim is compared with the clock.
    pub verify_nbf: bool,
    /// Expected `aud` value, if any.
    pub audience: Option<String>,
    /// Expected `iss` value, if any.
    pub issuer: Option<String>,
    /// Claim names that must be present, checked in order.
    pub required_claims: Vec<String>,
}

impl Default for Validation {
    fn default() -> Self {
        Validation::new()
    }
}

impl Validation {
    /// Creates validation options with `verify_exp = true`,
    /// `verify_nbf = true`, `leeway = 0`, no audience, no issuer and no
    /// required claims.
    pub fn new() -> Validation {
        Validation {
            leeway: 0,
            verify_exp: true,
            verify_nbf: true,
            audience: None,
            issuer: None,
            required_claims: Vec::new(),
        }
    }

    /// Sets the leeway in seconds applied to `exp` and `nbf`.
    pub fn leeway(mut self, secs: u64) -> Self {
        self.leeway = secs;
        self
    }

    /// Requires the `aud` claim to contain this audience.
    pub fn audience(mut self, aud: &str) -> Self {
        self.audience = Some(aud.to_owned());
        self
    }

    /// Requires the `iss` claim to equal this issuer.
    pub fn issuer(mut self, iss: &str) -> Self {
        self.issuer = Some(iss.to_owned());
        self
    }

    /// Adds a claim name that must be present in the payload.
    pub fn require(mut self, claim: &str) -> Self {
        self.required_claims.push(claim.to_owned());
        self
    }

    /// Disables the `exp` clock check. The claim's type is still checked when
    /// it is present.
    pub fn without_exp(mut self) -> Self {
        self.verify_exp = false;
        self
    }

    /// Disables the `nbf` clock check. The claim's type is still checked when
    /// it is present.
    pub fn without_nbf(mut self) -> Self {
        self.verify_nbf = false;
        self
    }
}

/// Encodes an object payload as a signed token using an HMAC algorithm.
///
/// The header is `{"alg":"<name>","typ":"JWT"}`. Claims are serialized
/// compactly with keys in sorted order.
///
/// # Errors
///
/// - [`JwtError::InvalidKey`] when `key` is empty.
/// - [`JwtError::Json`] when `claims` is not a JSON object or cannot be
///   serialized.
///
/// ```
/// use jwt::{encode, Algorithm};
/// use serde_json::json;
///
/// let token = encode(&json!({"sub": "42"}), b"key", Algorithm::HS256).unwrap();
/// assert_eq!(token.split('.').count(), 3);
/// ```
pub fn encode(claims: &Value, key: &[u8], algorithm: Algorithm) -> Result<String, JwtError> {
    encode_with_header(claims, key, &Header::new(algorithm))
}

/// Encodes an object payload using a caller-supplied header.
///
/// The header JSON is written in the order `alg`, `typ` (when set), `kid`
/// (when set), then the `extra` entries in `BTreeMap` order. Entries in
/// `extra` named `alg`, `typ` or `kid` are ignored. The signature uses
/// `header.alg`.
///
/// # Errors
///
/// - [`JwtError::InvalidKey`] when `key` is empty.
/// - [`JwtError::Json`] when `claims` is not a JSON object or cannot be
///   serialized.
pub fn encode_with_header(claims: &Value, key: &[u8], header: &Header) -> Result<String, JwtError> {
    if key.is_empty() {
        return Err(JwtError::InvalidKey);
    }
    if !claims.is_object() {
        return Err(JwtError::Json("claims must be a JSON object".to_owned()));
    }

    let header_json = serialize_header(header)?;
    let claims_json = serde_json::to_string(claims)
        .map_err(|error| JwtError::Json(format!("cannot serialize claims: {error}")))?;

    let header_b64 = URL_SAFE_NO_PAD.encode(header_json.as_bytes());
    let claims_b64 = URL_SAFE_NO_PAD.encode(claims_json.as_bytes());
    let signing_input = format!("{header_b64}.{claims_b64}");
    let signature = sign(header.alg, key, signing_input.as_bytes())?;
    let signature_b64 = URL_SAFE_NO_PAD.encode(signature);

    Ok(format!("{signing_input}.{signature_b64}"))
}

/// Decodes and verifies a token with default validation ([`Validation::new`]).
///
/// # Errors
///
/// See [`decode_at`]. The clock is read from [`SystemTime::now`].
pub fn decode(token: &str, key: &[u8], algorithms: &[Algorithm]) -> Result<DecodedToken, JwtError> {
    decode_with_validation(token, key, algorithms, &Validation::new())
}

/// Decodes and verifies a token with explicit validation options.
///
/// This is [`decode_at`] using the current Unix time.
///
/// # Errors
///
/// See [`decode_at`].
pub fn decode_with_validation(
    token: &str,
    key: &[u8],
    algorithms: &[Algorithm],
    validation: &Validation,
) -> Result<DecodedToken, JwtError> {
    decode_at(token, key, algorithms, validation, current_unix_time())
}

/// Decodes and verifies a token with explicit validation options and clock.
///
/// `now` is the current Unix time in seconds, used for `exp` and `nbf`.
/// [`decode`] and [`decode_with_validation`] read the clock instead; this
/// function makes expiry tests deterministic.
///
/// # Errors
///
/// - [`JwtError::InvalidKey`] when `key` is empty (checked first).
/// - [`JwtError::InvalidToken`] when the token is not exactly three base64url
///   segments, when the header or claims segment is empty, when base64url is
///   not canonical and unpadded, or when the header is not a JSON object.
/// - [`JwtError::InvalidAlgorithm`] when the header `alg` is missing, not a
///   string, not HS256/HS384/HS512, or not in `algorithms`. This is checked
///   before the claims and signature segments are decoded.
/// - [`JwtError::InvalidSignature`] when the signature does not match
///   (including an empty signature segment for an HMAC algorithm).
/// - [`JwtError::Json`] when the verified claims are not valid JSON or not a
///   JSON object.
/// - [`JwtError::MissingRequiredClaim`], [`JwtError::ExpiredSignature`],
///   [`JwtError::ImmatureSignature`], [`JwtError::InvalidClaim`],
///   [`JwtError::InvalidAudience`] or [`JwtError::InvalidIssuer`] when a
///   claim check fails, in the order documented at the crate root.
pub fn decode_at(
    token: &str,
    key: &[u8],
    algorithms: &[Algorithm],
    validation: &Validation,
    now: u64,
) -> Result<DecodedToken, JwtError> {
    if key.is_empty() {
        return Err(JwtError::InvalidKey);
    }

    let mut parts = token.split('.');
    let (Some(header_part), Some(claims_part), Some(signature_part), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(JwtError::InvalidToken);
    };
    if header_part.is_empty() || claims_part.is_empty() {
        return Err(JwtError::InvalidToken);
    }

    let header_bytes = decode_segment(header_part)?;
    let header_value: Value =
        serde_json::from_slice(&header_bytes).map_err(|_| JwtError::InvalidToken)?;
    let header_object = header_value.as_object().ok_or(JwtError::InvalidToken)?;

    // Header type checks run before algorithm selection, as documented in the
    // decode order: a malformed `typ` or `kid` is always `InvalidToken`.
    let typ = optional_header_string(header_object, "typ")?;
    let kid = optional_header_string(header_object, "kid")?;

    let algorithm = header_object
        .get("alg")
        .and_then(Value::as_str)
        .and_then(Algorithm::from_name)
        .ok_or(JwtError::InvalidAlgorithm)?;
    if !algorithms.contains(&algorithm) {
        return Err(JwtError::InvalidAlgorithm);
    }

    let mut extra = BTreeMap::new();
    for (name, value) in header_object {
        if name == "alg" || name == "typ" || name == "kid" {
            continue;
        }
        extra.insert(name.clone(), value.clone());
    }
    let header = Header {
        alg: algorithm,
        typ,
        kid,
        extra,
    };

    let claims_bytes = decode_segment(claims_part)?;
    let signature_bytes = decode_segment(signature_part)?;

    let signing_input = format!("{header_part}.{claims_part}");
    let expected_signature = sign(algorithm, key, signing_input.as_bytes())?;
    if !constant_time_eq(&expected_signature, &signature_bytes) {
        return Err(JwtError::InvalidSignature);
    }

    let claims_value: Value = serde_json::from_slice(&claims_bytes)
        .map_err(|error| JwtError::Json(format!("invalid claims JSON: {error}")))?;
    let claims = claims_value
        .as_object()
        .ok_or_else(|| JwtError::Json("claims must be a JSON object".to_owned()))?;

    validate_claims(claims, validation, now)?;

    Ok(DecodedToken {
        header,
        claims: claims_value,
    })
}

fn optional_header_string(
    header: &Map<String, Value>,
    name: &str,
) -> Result<Option<String>, JwtError> {
    match header.get(name) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(JwtError::InvalidToken),
    }
}

fn serialize_header(header: &Header) -> Result<String, JwtError> {
    let mut fields: Vec<(String, Value)> = Vec::new();
    fields.push((
        "alg".to_owned(),
        Value::String(header.alg.name().to_owned()),
    ));
    if let Some(typ) = &header.typ {
        fields.push(("typ".to_owned(), Value::String(typ.clone())));
    }
    if let Some(kid) = &header.kid {
        fields.push(("kid".to_owned(), Value::String(kid.clone())));
    }
    for (name, value) in &header.extra {
        if name == "alg" || name == "typ" || name == "kid" {
            continue;
        }
        fields.push((name.clone(), value.clone()));
    }

    let mut out = String::from("{");
    for (index, (name, value)) in fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(name).map_err(json_error)?);
        out.push(':');
        out.push_str(&serde_json::to_string(value).map_err(json_error)?);
    }
    out.push('}');
    Ok(out)
}

fn decode_segment(segment: &str) -> Result<Vec<u8>, JwtError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(segment)
        .map_err(|_| JwtError::InvalidToken)?;
    if URL_SAFE_NO_PAD.encode(&bytes) != segment {
        return Err(JwtError::InvalidToken);
    }
    Ok(bytes)
}

fn sign(algorithm: Algorithm, key: &[u8], message: &[u8]) -> Result<Vec<u8>, JwtError> {
    macro_rules! compute {
        ($digest:ty) => {{
            let mut mac =
                <Hmac<$digest> as Mac>::new_from_slice(key).map_err(|_| JwtError::InvalidKey)?;
            mac.update(message);
            mac.finalize().into_bytes().to_vec()
        }};
    }

    Ok(match algorithm {
        Algorithm::HS256 => compute!(Sha256),
        Algorithm::HS384 => compute!(Sha384),
        Algorithm::HS512 => compute!(Sha512),
    })
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        difference |= a ^ b;
    }
    difference == 0
}

fn validate_claims(
    claims: &Map<String, Value>,
    validation: &Validation,
    now: u64,
) -> Result<(), JwtError> {
    for required in &validation.required_claims {
        if !claims.contains_key(required) {
            return Err(JwtError::MissingRequiredClaim(required.clone()));
        }
    }

    let now = i128::from(now);
    let leeway = i128::from(validation.leeway);

    if let Some(value) = claims.get("exp") {
        let exp = numeric_date(value).ok_or_else(|| invalid_claim("exp"))?;
        if validation.verify_exp && now > exp + leeway {
            return Err(JwtError::ExpiredSignature);
        }
    }

    if let Some(value) = claims.get("nbf") {
        let nbf = numeric_date(value).ok_or_else(|| invalid_claim("nbf"))?;
        if validation.verify_nbf && now + leeway < nbf {
            return Err(JwtError::ImmatureSignature);
        }
    }

    if let Some(value) = claims.get("iat") {
        numeric_date(value).ok_or_else(|| invalid_claim("iat"))?;
    }

    validate_audience(claims, validation)?;
    validate_issuer(claims, validation)?;

    for name in ["sub", "jti"] {
        if let Some(value) = claims.get(name) {
            if !value.is_string() {
                return Err(invalid_claim(name));
            }
        }
    }

    Ok(())
}

fn validate_audience(claims: &Map<String, Value>, validation: &Validation) -> Result<(), JwtError> {
    let audience_claim = claims.get("aud");
    match &validation.audience {
        Some(expected) => match audience_claim {
            Some(Value::String(audience)) => {
                if audience == expected {
                    Ok(())
                } else {
                    Err(JwtError::InvalidAudience)
                }
            }
            Some(Value::Array(values)) => {
                let mut found = false;
                for value in values {
                    match value {
                        Value::String(audience) => {
                            if audience == expected {
                                found = true;
                            }
                        }
                        _ => return Err(invalid_claim("aud")),
                    }
                }
                if found {
                    Ok(())
                } else {
                    Err(JwtError::InvalidAudience)
                }
            }
            Some(_) => Err(invalid_claim("aud")),
            None => Err(JwtError::InvalidAudience),
        },
        None => match audience_claim {
            None => Ok(()),
            Some(Value::String(_)) => Ok(()),
            Some(Value::Array(values)) => {
                if values.iter().all(Value::is_string) {
                    Ok(())
                } else {
                    Err(invalid_claim("aud"))
                }
            }
            Some(_) => Err(invalid_claim("aud")),
        },
    }
}

fn validate_issuer(claims: &Map<String, Value>, validation: &Validation) -> Result<(), JwtError> {
    let issuer_claim = claims.get("iss");
    match &validation.issuer {
        Some(expected) => match issuer_claim {
            Some(Value::String(issuer)) if issuer == expected => Ok(()),
            _ => Err(JwtError::InvalidIssuer),
        },
        None => match issuer_claim {
            None | Some(Value::String(_)) => Ok(()),
            Some(_) => Err(invalid_claim("iss")),
        },
    }
}

fn numeric_date(value: &Value) -> Option<i128> {
    if let Some(number) = value.as_i64() {
        return Some(i128::from(number));
    }
    value.as_u64().map(i128::from)
}

fn invalid_claim(name: &str) -> JwtError {
    JwtError::InvalidClaim(name.to_owned())
}

fn json_error(error: serde_json::Error) -> JwtError {
    JwtError::Json(error.to_string())
}

fn current_unix_time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}
