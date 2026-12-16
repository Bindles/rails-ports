//! JSON Web Token authentication shaped like the Ruby [`jwt`] and [`knock`]
//! gems: HMAC-signed compact JWS tokens, claim validation, a revocation list
//! and an optional axum bearer extractor.
//!
//! [`jwt`]: https://github.com/jwt/ruby-jwt
//! [`knock`]: https://github.com/nsarno/knock
//!
//! ```
//! use jwt_auth::{Algorithm, JwtConfig};
//! use serde_json::json;
//!
//! # fn main() -> Result<(), jwt_auth::JwtError> {
//! let config = JwtConfig::new(b"super-secret-key")
//!     .with_algorithm(Algorithm::HS256)
//!     .with_issuer("auth.example")
//!     .with_audience("api")
//!     .require("sub");
//!
//! let token = config.encode(&json!({
//!     "sub": "user-1",
//!     "iss": "auth.example",
//!     "aud": ["api", "mobile"],
//!     "exp": 1_900_000_000_i64,
//! }))?;
//!
//! let decoded = config.decode_at(&token, 1_800_000_000)?;
//! assert_eq!(decoded.claim("sub"), Some(&json!("user-1")));
//! assert_eq!(decoded.header().alg, Algorithm::HS256);
//! # Ok(())
//! # }
//! ```
//!
//! # Token format
//!
//! Tokens use JWS compact serialization:
//! `base64url(header).base64url(claims).base64url(signature)`. Base64url is
//! unpadded, strict and canonical; padding, the standard alphabet and
//! non-canonical trailing bits are rejected. The signature is
//! HMAC-SHA256/384/512 over the two encoded segments.
//!
//! # Validation order
//!
//! After the header algorithm is checked against the configured algorithm,
//! claims JSON is parsed and the signature is verified, claims are checked in
//! this order: required claims (registration order), `exp`, `nbf`, `iat`,
//! `iss`, `aud`, then `jti` when a revocation list is supplied. `exp` and
//! `nbf` allow the configured leeway in seconds; a token exactly at
//! `exp + leeway` or `now + leeway == nbf` is accepted.
//!
//! # Limits
//!
//! - HS256, HS384 and HS512 only: no RSA, ECDSA, EdDSA, JWK/JWKS lookup,
//!   `none`, or JWE encryption.
//! - There is no `typ` enforcement beyond parsing it as an optional string.
//! - Revocation is caller-managed: callers add `jti` values to a
//!   [`RevocationList`] and prune expired entries; tokens without `jti` cannot
//!   be revoked.
//! - `JwtConfig` does not rotate keys or read keys from the environment.
//! - The optional `axum` feature provides a bearer-token extractor only; it
//!   does not implement login, refresh tokens or scope checks.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Sha256, Sha384, Sha512};
use thiserror::Error;

/// A supported HMAC signing algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Algorithm {
    /// HMAC-SHA256 (JWS `HS256`).
    #[serde(rename = "HS256")]
    HS256,
    /// HMAC-SHA384 (JWS `HS384`).
    #[serde(rename = "HS384")]
    HS384,
    /// HMAC-SHA512 (JWS `HS512`).
    #[serde(rename = "HS512")]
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

    /// Parses a JWS algorithm name. Only the three HMAC names are accepted.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "HS256" => Some(Algorithm::HS256),
            "HS384" => Some(Algorithm::HS384),
            "HS512" => Some(Algorithm::HS512),
            _ => None,
        }
    }
}

/// The decoded JOSE header of a token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    /// The signing algorithm.
    pub alg: Algorithm,
    /// The optional `typ` header parameter, usually `"JWT"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typ: Option<String>,
    /// The optional `kid` (key id) header parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kid: Option<String>,
}

impl Header {
    /// Creates a header for `alg` with `typ` set to `"JWT"` and no `kid`.
    pub fn new(alg: Algorithm) -> Self {
        Header {
            alg,
            typ: Some("JWT".to_owned()),
            kid: None,
        }
    }
}

/// A decoded and verified token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedToken {
    header: Header,
    claims: Value,
}

impl DecodedToken {
    /// The decoded JOSE header.
    pub fn header(&self) -> &Header {
        &self.header
    }

    /// The claims object. It is always a JSON object.
    pub fn claims(&self) -> &Value {
        &self.claims
    }

    /// Looks up one claim by name.
    pub fn claim(&self, name: &str) -> Option<&Value> {
        self.claims.get(name)
    }

    /// Consumes the token and returns its claims object.
    pub fn into_claims(self) -> Value {
        self.claims
    }
}

/// Errors returned by token encoding, decoding and validation.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum JwtError {
    /// The signing key is empty.
    #[error("invalid key")]
    InvalidKey,
    /// The token structure, base64url encoding or header is malformed.
    #[error("invalid token")]
    InvalidToken,
    /// The header algorithm is unknown or does not match the configured one.
    #[error("invalid algorithm")]
    InvalidAlgorithm,
    /// The signature does not match the token and key.
    #[error("invalid signature")]
    InvalidSignature,
    /// A registered claim has the wrong JSON type or value.
    #[error("invalid claims: {0}")]
    InvalidClaims(String),
    /// Claims are not valid JSON or are not a JSON object.
    #[error("invalid JSON: {0}")]
    Json(String),
    /// A claim named in the required list is absent.
    #[error("missing required claim `{0}`")]
    MissingRequiredClaim(String),
    /// The `exp` claim is in the past beyond the allowed leeway.
    #[error("token has expired")]
    Expired,
    /// The `nbf` claim is in the future beyond the allowed leeway.
    #[error("token is not valid yet")]
    Immature,
    /// The `iss` claim is missing or does not match the expected issuer.
    #[error("invalid issuer")]
    InvalidIssuer,
    /// The `aud` claim is missing or does not match the expected audience.
    #[error("invalid audience")]
    InvalidAudience,
    /// The token's `jti` is present in the revocation list.
    #[error("token has been revoked")]
    Revoked,
}

/// Configuration for signing and validating tokens.
#[derive(Clone)]
pub struct JwtConfig {
    secret: Vec<u8>,
    algorithm: Algorithm,
    leeway: i64,
    issuer: Option<String>,
    audience: Option<String>,
    required: Vec<String>,
}

impl fmt::Debug for JwtConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("JwtConfig")
            .field("secret", &"<redacted>")
            .field("algorithm", &self.algorithm)
            .field("leeway", &self.leeway)
            .field("issuer", &self.issuer)
            .field("audience", &self.audience)
            .field("required", &self.required)
            .finish()
    }
}

impl JwtConfig {
    /// Creates a configuration using HS256, zero leeway and no expected
    /// issuer/audience or required claims.
    pub fn new(secret: impl Into<Vec<u8>>) -> Self {
        JwtConfig {
            secret: secret.into(),
            algorithm: Algorithm::HS256,
            leeway: 0,
            issuer: None,
            audience: None,
            required: Vec::new(),
        }
    }

    /// Sets the signing and verification algorithm.
    pub fn with_algorithm(mut self, algorithm: Algorithm) -> Self {
        self.algorithm = algorithm;
        self
    }

    /// Sets the clock-skew leeway in seconds. Negative values are clamped to 0.
    pub fn with_leeway(mut self, seconds: i64) -> Self {
        self.leeway = seconds.max(0);
        self
    }

    /// Requires the `iss` claim to equal `issuer`.
    pub fn with_issuer(mut self, issuer: impl Into<String>) -> Self {
        self.issuer = Some(issuer.into());
        self
    }

    /// Requires the `aud` claim to contain `audience`.
    pub fn with_audience(mut self, audience: impl Into<String>) -> Self {
        self.audience = Some(audience.into());
        self
    }

    /// Adds a claim name that must be present, preserving registration order.
    pub fn require(mut self, claim: impl Into<String>) -> Self {
        self.required.push(claim.into());
        self
    }

    /// The signing key bytes.
    pub fn secret(&self) -> &[u8] {
        &self.secret
    }

    /// The configured signing algorithm.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Encodes claims as a signed token using the default header for the
    /// configured algorithm (`typ = "JWT"`).
    pub fn encode(&self, claims: &Value) -> Result<String, JwtError> {
        self.encode_with_header(claims, &Header::new(self.algorithm))
    }

    /// Encodes claims as a signed token using a caller-supplied header.
    ///
    /// The header algorithm must equal the configured algorithm.
    pub fn encode_with_header(&self, claims: &Value, header: &Header) -> Result<String, JwtError> {
        if self.secret.is_empty() {
            return Err(JwtError::InvalidKey);
        }
        if header.alg != self.algorithm {
            return Err(JwtError::InvalidAlgorithm);
        }
        if !claims.is_object() {
            return Err(JwtError::InvalidClaims(
                "claims must be a JSON object".to_owned(),
            ));
        }

        let header_json = serde_json::to_string(header)
            .map_err(|error| JwtError::Json(format!("cannot serialize header: {error}")))?;
        let claims_json = serde_json::to_string(claims)
            .map_err(|error| JwtError::Json(format!("cannot serialize claims: {error}")))?;

        let header_b64 = URL_SAFE_NO_PAD.encode(header_json.as_bytes());
        let claims_b64 = URL_SAFE_NO_PAD.encode(claims_json.as_bytes());
        let signing_input = format!("{header_b64}.{claims_b64}");
        let signature = sign(header.alg, &self.secret, signing_input.as_bytes())?;
        let signature_b64 = URL_SAFE_NO_PAD.encode(signature);

        Ok(format!("{signing_input}.{signature_b64}"))
    }

    /// Decodes and verifies a token using the current system time.
    pub fn decode(&self, token: &str) -> Result<DecodedToken, JwtError> {
        self.decode_at(token, current_unix_time())
    }

    /// Decodes and verifies a token at the supplied Unix time in seconds.
    pub fn decode_at(&self, token: &str, now: i64) -> Result<DecodedToken, JwtError> {
        self.decode_at_inner(token, None, now)
    }

    /// Decodes and verifies a token at `now`, rejecting a revoked `jti`.
    pub fn decode_at_with_revocations(
        &self,
        token: &str,
        revocations: &RevocationList,
        now: i64,
    ) -> Result<DecodedToken, JwtError> {
        self.decode_at_inner(token, Some(revocations), now)
    }

    fn decode_at_inner(
        &self,
        token: &str,
        revocations: Option<&RevocationList>,
        now: i64,
    ) -> Result<DecodedToken, JwtError> {
        if self.secret.is_empty() {
            return Err(JwtError::InvalidKey);
        }

        let mut segments = token.split('.');
        let (Some(header_part), Some(claims_part), Some(signature_part), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            return Err(JwtError::InvalidToken);
        };
        if header_part.is_empty() || claims_part.is_empty() || signature_part.is_empty() {
            return Err(JwtError::InvalidToken);
        }

        let header_bytes = decode_segment(header_part)?;
        let header_value: Value =
            serde_json::from_slice(&header_bytes).map_err(|_| JwtError::InvalidToken)?;
        let header_object = header_value.as_object().ok_or(JwtError::InvalidToken)?;

        let alg = match header_object.get("alg") {
            Some(Value::String(name)) => {
                Algorithm::from_name(name).ok_or(JwtError::InvalidAlgorithm)?
            }
            _ => return Err(JwtError::InvalidAlgorithm),
        };
        if alg != self.algorithm {
            return Err(JwtError::InvalidAlgorithm);
        }
        let typ = optional_header_string(header_object, "typ")?;
        let kid = optional_header_string(header_object, "kid")?;
        let header = Header { alg, typ, kid };

        let claims_bytes = decode_segment(claims_part)?;
        let claims_value: Value = serde_json::from_slice(&claims_bytes)
            .map_err(|error| JwtError::Json(format!("invalid claims JSON: {error}")))?;
        let claims_object = claims_value
            .as_object()
            .ok_or_else(|| JwtError::Json("claims must be a JSON object".to_owned()))?;

        let signature_bytes = decode_segment(signature_part)?;
        let signing_input = format!("{header_part}.{claims_part}");
        let expected = sign(alg, &self.secret, signing_input.as_bytes())?;
        if !constant_time_eq(&expected, &signature_bytes) {
            return Err(JwtError::InvalidSignature);
        }

        validate_claims(claims_object, self, now)?;

        if let Some(revocations) = revocations {
            if let Some(value) = claims_object.get("jti") {
                let jti = value
                    .as_str()
                    .ok_or_else(|| JwtError::InvalidClaims("jti".to_owned()))?;
                if revocations.is_revoked_at(jti, now) {
                    return Err(JwtError::Revoked);
                }
            }
        }

        Ok(DecodedToken {
            header,
            claims: claims_value,
        })
    }
}

/// A set of revoked JWT ids, each with an optional expiry time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevocationList {
    entries: BTreeMap<String, Option<i64>>,
}

impl RevocationList {
    /// Creates an empty revocation list.
    pub fn new() -> Self {
        RevocationList {
            entries: BTreeMap::new(),
        }
    }

    /// Marks `jti` as revoked. Re-revoking replaces the stored expiry.
    pub fn revoke(&mut self, jti: impl Into<String>, expires_at: Option<i64>) {
        self.entries.insert(jti.into(), expires_at);
    }

    /// Returns whether `jti` has an entry, regardless of its expiry.
    pub fn is_revoked(&self, jti: &str) -> bool {
        self.entries.contains_key(jti)
    }

    /// Returns whether `jti` is revoked at `now`.
    ///
    /// An entry without an expiry never expires; an entry with expiry `exp` is
    /// active while `now < exp`.
    pub fn is_revoked_at(&self, jti: &str, now: i64) -> bool {
        match self.entries.get(jti) {
            None => false,
            Some(None) => true,
            Some(Some(expires_at)) => now < *expires_at,
        }
    }

    /// Removes expired entries (`Some(expiry) <= now`) and returns how many
    /// entries were removed. Permanent entries are kept.
    pub fn prune(&mut self, now: i64) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, expires_at| match expires_at {
            None => true,
            Some(expiry) => *expiry > now,
        });
        before - self.entries.len()
    }

    /// Number of stored entries, including expired ones not yet pruned.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the list has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Removes every entry.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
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
    config: &JwtConfig,
    now: i64,
) -> Result<(), JwtError> {
    for required in &config.required {
        if !claims.contains_key(required) {
            return Err(JwtError::MissingRequiredClaim(required.clone()));
        }
    }

    let now = i128::from(now);
    let leeway = i128::from(config.leeway);

    if let Some(value) = claims.get("exp") {
        let exp = numeric_date(value).ok_or_else(|| invalid_claim("exp"))?;
        if now > exp + leeway {
            return Err(JwtError::Expired);
        }
    }

    if let Some(value) = claims.get("nbf") {
        let nbf = numeric_date(value).ok_or_else(|| invalid_claim("nbf"))?;
        if now + leeway < nbf {
            return Err(JwtError::Immature);
        }
    }

    if let Some(value) = claims.get("iat") {
        numeric_date(value).ok_or_else(|| invalid_claim("iat"))?;
    }

    validate_issuer(claims, config)?;
    validate_audience(claims, config)?;

    Ok(())
}

fn validate_issuer(claims: &Map<String, Value>, config: &JwtConfig) -> Result<(), JwtError> {
    let issuer_claim = claims.get("iss");
    let issuer = match issuer_claim {
        None => None,
        Some(Value::String(value)) => Some(value.as_str()),
        Some(_) => return Err(invalid_claim("iss")),
    };

    match &config.issuer {
        Some(expected) => match issuer {
            Some(actual) if actual == expected => Ok(()),
            _ => Err(JwtError::InvalidIssuer),
        },
        None => Ok(()),
    }
}

fn validate_audience(claims: &Map<String, Value>, config: &JwtConfig) -> Result<(), JwtError> {
    let audience_claim = claims.get("aud");
    let audiences: Option<Vec<&str>> = match audience_claim {
        None => None,
        Some(Value::String(value)) => Some(vec![value.as_str()]),
        Some(Value::Array(values)) => {
            let mut result = Vec::with_capacity(values.len());
            for value in values {
                match value {
                    Value::String(audience) => result.push(audience.as_str()),
                    _ => return Err(invalid_claim("aud")),
                }
            }
            Some(result)
        }
        Some(_) => return Err(invalid_claim("aud")),
    };

    match &config.audience {
        Some(expected) => match audiences {
            Some(values) if values.iter().any(|value| value == expected) => Ok(()),
            _ => Err(JwtError::InvalidAudience),
        },
        None => Ok(()),
    }
}

fn numeric_date(value: &Value) -> Option<i128> {
    if let Some(number) = value.as_i64() {
        return Some(i128::from(number));
    }
    value.as_u64().map(i128::from)
}

fn invalid_claim(name: &str) -> JwtError {
    JwtError::InvalidClaims(name.to_owned())
}

fn current_unix_time() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
        Err(_) => 0,
    }
}

#[cfg(feature = "axum")]
mod axum_support {
    use std::sync::{Arc, RwLock};

    use axum::body::Body;
    use axum::extract::FromRequestParts;
    use axum::http::header::{self, HeaderValue};
    use axum::http::request::Parts;
    use axum::http::StatusCode;
    use axum::response::Response;

    use crate::{current_unix_time, DecodedToken, Header, JwtConfig, JwtError, RevocationList};

    /// Shared JWT configuration and revocation list for axum handlers.
    #[derive(Debug, Clone)]
    pub struct JwtAuth {
        config: JwtConfig,
        revocations: Arc<RwLock<RevocationList>>,
    }

    impl JwtAuth {
        /// Creates auth state with an empty revocation list.
        pub fn new(config: JwtConfig) -> Self {
            JwtAuth {
                config,
                revocations: Arc::new(RwLock::new(RevocationList::new())),
            }
        }

        /// The JWT configuration.
        pub fn config(&self) -> &JwtConfig {
            &self.config
        }

        /// Verifies a token at `now`, including revocation status.
        pub fn verify(&self, token: &str, now: i64) -> Result<DecodedToken, JwtError> {
            let revocations = match self.revocations.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            self.config
                .decode_at_with_revocations(token, &revocations, now)
        }

        /// Verifies a token using the current system time.
        pub fn decode_token(&self, token: &str) -> Result<DecodedToken, JwtError> {
            self.verify(token, current_unix_time())
        }

        /// Revokes a JWT id, optionally until `expires_at`.
        pub fn revoke(&self, jti: impl Into<String>, expires_at: Option<i64>) {
            let mut revocations = match self.revocations.write() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            revocations.revoke(jti, expires_at);
        }

        /// Whether `jti` is revoked at `now`.
        pub fn is_revoked(&self, jti: &str, now: i64) -> bool {
            let revocations = match self.revocations.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            revocations.is_revoked_at(jti, now)
        }

        /// Removes expired revocation entries and returns the count removed.
        pub fn prune_revocations(&self, now: i64) -> usize {
            let mut revocations = match self.revocations.write() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            revocations.prune(now)
        }
    }

    /// An authenticated token extracted from the `Authorization` header.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct AuthenticatedToken {
        token: DecodedToken,
    }

    impl AuthenticatedToken {
        /// The decoded JOSE header.
        pub fn header(&self) -> &Header {
            self.token.header()
        }

        /// The claims object.
        pub fn claims(&self) -> &serde_json::Value {
            self.token.claims()
        }

        /// Looks up one claim by name.
        pub fn claim(&self, name: &str) -> Option<&serde_json::Value> {
            self.token.claim(name)
        }

        /// Consumes the extractor and returns the claims object.
        pub fn into_claims(self) -> serde_json::Value {
            self.token.into_claims()
        }
    }

    fn unauthorized() -> Response {
        let mut response = Response::new(Body::from("unauthorized"));
        *response.status_mut() = StatusCode::UNAUTHORIZED;
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        response
    }

    impl<S> FromRequestParts<S> for AuthenticatedToken
    where
        S: Send + Sync,
    {
        type Rejection = Response;

        async fn from_request_parts(
            parts: &mut Parts,
            _state: &S,
        ) -> Result<Self, Self::Rejection> {
            let auth = match parts.extensions.get::<JwtAuth>() {
                Some(auth) => auth.clone(),
                None => return Err(unauthorized()),
            };

            let header_value = match parts.headers.get(header::AUTHORIZATION) {
                Some(value) => value,
                None => return Err(unauthorized()),
            };
            let raw = match header_value.to_str() {
                Ok(value) => value.trim(),
                Err(_) => return Err(unauthorized()),
            };
            let mut pieces = raw.split_whitespace();
            let scheme = pieces.next();
            let token = pieces.next();
            if pieces.next().is_some() {
                return Err(unauthorized());
            }
            let (Some(scheme), Some(token)) = (scheme, token) else {
                return Err(unauthorized());
            };
            if !scheme.eq_ignore_ascii_case("Bearer") {
                return Err(unauthorized());
            }

            match auth.decode_token(token) {
                Ok(token) => Ok(AuthenticatedToken { token }),
                Err(_) => Err(unauthorized()),
            }
        }
    }
}

#[cfg(feature = "axum")]
pub use axum_support::{AuthenticatedToken, JwtAuth};
