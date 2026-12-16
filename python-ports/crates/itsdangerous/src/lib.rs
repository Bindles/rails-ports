#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Signed values, timestamps and timed URL-safe serializers shaped like
//! [itsdangerous](https://palletsprojects.com/p/itsdangerous/).
//!
//! A [`Signer`] derives a key from a secret key and a salt
//! (`digest(salt || "signer" || secret_key)`) and appends an HMAC signature
//! to a value. A [`TimestampSigner`] adds an 8-byte big-endian timestamp.
//! [`URLSafeSerializer`] signs compact JSON and
//! [`URLSafeTimedSerializer`] signs base64url-encoded compact JSON together
//! with a timestamp, for expiring tokens.
//!
//! # Quick start
//!
//! ```
//! use itsdangerous::{ItsdangerousError, Signer, TimestampSigner, URLSafeTimedSerializer};
//! use serde_json::json;
//!
//! let signer = Signer::new(b"secret-key", b"salt");
//! let signed = signer.sign(b"hello").unwrap();
//! assert_eq!(signer.unsign(&signed).unwrap(), b"hello");
//!
//! let ts = TimestampSigner::new(b"secret-key", b"salt");
//! let signed = ts.sign_at(b"hello", 1_700_000_000).unwrap();
//! assert_eq!(ts.unsign_at(&signed, 1_700_000_010, Some(60)).unwrap(), b"hello");
//! assert_eq!(
//!     ts.unsign_at(&signed, 1_700_000_061, Some(60)).unwrap_err(),
//!     ItsdangerousError::Expired { age: 61, max_age: 60 }
//! );
//!
//! let ser = URLSafeTimedSerializer::new(b"secret-key", b"salt");
//! let token = ser.dumps_at(&json!({ "user": 42 }), 1_700_000_000).unwrap();
//! assert_eq!(ser.loads(&token, 1_700_000_005, Some(60)).unwrap(), json!({ "user": 42 }));
//! ```
//!
//! # Behaviour
//!
//! - Key derivation (itsdangerous `django-concat`): the derived key is
//!   `digest(salt || b"signer" || secret_key)` with SHA-1, SHA-256 or SHA-512.
//! - A signature is HMAC(digest, derived key, value) encoded with URL-safe
//!   base64 and no `=` padding. Signatures are compared in constant time.
//!   Base64url decoding is strict: padding and non-canonical encodings with
//!   non-zero trailing bits are rejected.
//! - Timestamps are non-negative Unix seconds stored as 8 big-endian bytes
//!   and encoded with URL-safe base64 without padding; non-canonical trailing
//!   bits are rejected here too.
//! - The separator is `.`. [`Signer`] and [`TimestampSigner`] reject values
//!   that contain a dot or are not valid UTF-8.
//! - [`URLSafeSerializer`] signs compact JSON directly. Because `.` is the
//!   separator, JSON text that contains a dot (for example `1.5`) is rejected
//!   with [`ItsdangerousError::InvalidValue`].
//! - [`URLSafeTimedSerializer`] first encodes compact JSON with unpadded
//!   base64url, so any JSON value works, then signs the text with
//!   [`TimestampSigner`].
//!
//! # Limits
//!
//! - No payload compression, no key rotation (`Key` / fallback signers), and
//!   no `load_payload` keyword arguments.
//! - Timestamps must fit in a non-negative `i64`; values above `i64::MAX`
//!   fail verification with [`ItsdangerousError::BadSignature`].
//! - Padded base64 signatures are rejected; only the unpadded form is
//!   accepted.
//! - A future timestamp (clock skew) is accepted and never expires early;
//!   `max_age` only bounds `now - timestamp`.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use thiserror::Error;

/// Separator between a value, its optional timestamp and its signature.
const SEPARATOR: char = '.';

/// Domain separator mixed into the derived key (itsdangerous `django-concat`).
const SIGNER_SUFFIX: &[u8] = b"signer";

/// Length of an encoded timestamp in bytes.
const TIMESTAMP_LEN: usize = 8;

/// Digest algorithm used for key derivation and HMAC signatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Algorithm {
    /// SHA-1 (the itsdangerous default).
    #[default]
    Sha1,
    /// SHA-256.
    Sha256,
    /// SHA-512.
    Sha512,
}

impl Algorithm {
    /// The name used in documentation and error messages.
    pub fn as_str(self) -> &'static str {
        match self {
            Algorithm::Sha1 => "sha1",
            Algorithm::Sha256 => "sha256",
            Algorithm::Sha512 => "sha512",
        }
    }
}

/// Errors returned by signing, verification and serializers.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ItsdangerousError {
    /// The input cannot be signed (separator inside the value, timestamp is
    /// negative, value is not UTF-8, or a serializer cannot produce text).
    #[error("invalid value: {0}")]
    InvalidValue(String),
    /// The signature is missing, malformed or does not match.
    #[error("bad signature")]
    BadSignature,
    /// The signature is valid but older than `max_age`.
    #[error("expired signature: age {age} seconds exceeds max_age {max_age} seconds")]
    Expired {
        /// Age of the signature in seconds (`now - timestamp`).
        age: i64,
        /// Maximum allowed age in seconds.
        max_age: i64,
    },
    /// The payload was signed correctly but cannot be decoded as JSON.
    #[error("bad payload: {0}")]
    BadPayload(String),
}

/// Signs and verifies values with HMAC and a derived key.
///
/// ```
/// use itsdangerous::Signer;
///
/// let signer = Signer::new(b"secret-key", b"salt");
/// let signed = signer.sign(b"value").unwrap();
/// assert!(signed.starts_with("value."));
/// assert_eq!(signer.unsign(&signed).unwrap(), b"value");
/// ```
#[derive(Debug, Clone)]
pub struct Signer {
    derived_key: Vec<u8>,
    digest: Algorithm,
}

impl Signer {
    /// Creates a signer with the default SHA-1 digest.
    pub fn new(secret_key: &[u8], salt: &[u8]) -> Signer {
        Signer::with_digest(secret_key, salt, Algorithm::Sha1)
    }

    /// Creates a signer with an explicit digest algorithm.
    pub fn with_digest(secret_key: &[u8], salt: &[u8], digest: Algorithm) -> Signer {
        let mut material = Vec::with_capacity(salt.len() + SIGNER_SUFFIX.len() + secret_key.len());
        material.extend_from_slice(salt);
        material.extend_from_slice(SIGNER_SUFFIX);
        material.extend_from_slice(secret_key);
        let derived_key = digest_bytes(digest, &material);
        Signer {
            derived_key,
            digest,
        }
    }

    /// The digest algorithm used by this signer.
    pub fn digest(&self) -> Algorithm {
        self.digest
    }

    /// The derived signing key: `digest(salt || "signer" || secret_key)`.
    pub fn derive_key(&self) -> Vec<u8> {
        self.derived_key.clone()
    }

    /// The unpadded URL-safe base64 signature for `value`.
    pub fn signature(&self, value: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(hmac_bytes(self.digest, &self.derived_key, value))
    }

    /// Signs a UTF-8 value that does not contain `.`.
    ///
    /// Returns `<value>.<signature>`. Values containing the separator or
    /// invalid UTF-8 fail with [`ItsdangerousError::InvalidValue`].
    pub fn sign(&self, value: &[u8]) -> Result<String, ItsdangerousError> {
        let text = value_text(value)?;
        if text.contains(SEPARATOR) {
            return Err(ItsdangerousError::InvalidValue(format!(
                "value may not contain the separator '{SEPARATOR}'"
            )));
        }
        let signature = self.signature(value);
        Ok(format!("{text}{SEPARATOR}{signature}"))
    }

    /// Verifies `<value>.<signature>` and returns the value bytes.
    ///
    /// Splits at the last dot. A missing dot, a malformed signature or a
    /// mismatch returns [`ItsdangerousError::BadSignature`].
    pub fn unsign(&self, signed: &str) -> Result<Vec<u8>, ItsdangerousError> {
        let Some((value, signature)) = signed.rsplit_once(SEPARATOR) else {
            return Err(ItsdangerousError::BadSignature);
        };
        self.verify(value.as_bytes(), signature)?;
        Ok(value.as_bytes().to_vec())
    }

    /// Verifies a detached signature against `value` in constant time.
    fn verify(&self, value: &[u8], signature: &str) -> Result<(), ItsdangerousError> {
        let provided = URL_SAFE_NO_PAD
            .decode(signature)
            .map_err(|_| ItsdangerousError::BadSignature)?;
        let expected = hmac_bytes(self.digest, &self.derived_key, value);
        if constant_time_eq(&provided, &expected) {
            Ok(())
        } else {
            Err(ItsdangerousError::BadSignature)
        }
    }
}

/// Signs values together with a timestamp and checks their age.
///
/// ```
/// use itsdangerous::TimestampSigner;
///
/// let signer = TimestampSigner::new(b"secret-key", b"salt");
/// let signed = signer.sign_at(b"value", 1_700_000_000).unwrap();
/// assert_eq!(signed, "value.AAAAAGVT8QA.DGIIcii6wKJFDvh94ky0031v-Ro");
/// assert_eq!(signer.timestamp_of(&signed).unwrap(), 1_700_000_000);
/// assert_eq!(signer.unsign_at(&signed, 1_700_000_030, Some(60)).unwrap(), b"value");
/// ```
#[derive(Debug, Clone)]
pub struct TimestampSigner {
    signer: Signer,
}

impl TimestampSigner {
    /// Creates a timestamp signer with the default SHA-1 digest.
    pub fn new(secret_key: &[u8], salt: &[u8]) -> TimestampSigner {
        TimestampSigner {
            signer: Signer::new(secret_key, salt),
        }
    }

    /// Creates a timestamp signer with an explicit digest algorithm.
    pub fn with_digest(secret_key: &[u8], salt: &[u8], digest: Algorithm) -> TimestampSigner {
        TimestampSigner {
            signer: Signer::with_digest(secret_key, salt, digest),
        }
    }

    /// The digest algorithm used by this signer.
    pub fn digest(&self) -> Algorithm {
        self.signer.digest()
    }

    /// The inner value signer.
    pub fn signer(&self) -> &Signer {
        &self.signer
    }

    /// Signs `value` at Unix time `timestamp`.
    ///
    /// Returns `<value>.<timestamp_b64>.<signature>`. The value must be
    /// UTF-8 without `.`, and the timestamp must not be negative.
    pub fn sign_at(&self, value: &[u8], timestamp: i64) -> Result<String, ItsdangerousError> {
        let text = value_text(value)?;
        if text.contains(SEPARATOR) {
            return Err(ItsdangerousError::InvalidValue(format!(
                "value may not contain the separator '{SEPARATOR}'"
            )));
        }
        let timestamp_u64 = u64::try_from(timestamp).map_err(|_| {
            ItsdangerousError::InvalidValue("timestamp must be non-negative".to_string())
        })?;
        let timestamp_b64 = URL_SAFE_NO_PAD.encode(timestamp_u64.to_be_bytes());
        let payload = format!("{text}{SEPARATOR}{timestamp_b64}");
        let signature = self.signer.signature(payload.as_bytes());
        Ok(format!("{payload}{SEPARATOR}{signature}"))
    }

    /// Verifies a timestamped value, checks `max_age` against `now` and
    /// returns the value bytes.
    ///
    /// `age = now - timestamp`. With `max_age = Some(max)`, the value expires
    /// when `age > max`, so `age == max` is still valid. A negative age
    /// (future timestamp) is not expired. An expired value returns
    /// [`ItsdangerousError::Expired`].
    pub fn unsign_at(
        &self,
        signed: &str,
        now: i64,
        max_age: Option<i64>,
    ) -> Result<Vec<u8>, ItsdangerousError> {
        let (value, timestamp) = self.verify_and_parse(signed)?;
        if let Some(max_age) = max_age {
            let age = now.saturating_sub(timestamp);
            if age > max_age {
                return Err(ItsdangerousError::Expired { age, max_age });
            }
        }
        Ok(value.as_bytes().to_vec())
    }

    /// Verifies the signature and returns the embedded timestamp.
    pub fn timestamp_of(&self, signed: &str) -> Result<i64, ItsdangerousError> {
        let (_, timestamp) = self.verify_and_parse(signed)?;
        Ok(timestamp)
    }

    /// Verifies the signature over `<value>.<timestamp_b64>` and decodes the
    /// timestamp.
    fn verify_and_parse<'a>(&self, signed: &'a str) -> Result<(&'a str, i64), ItsdangerousError> {
        let Some((payload, signature)) = signed.rsplit_once(SEPARATOR) else {
            return Err(ItsdangerousError::BadSignature);
        };
        self.signer.verify(payload.as_bytes(), signature)?;
        let Some((value, timestamp_b64)) = payload.rsplit_once(SEPARATOR) else {
            return Err(ItsdangerousError::BadSignature);
        };
        let timestamp = decode_timestamp(timestamp_b64)?;
        Ok((value, timestamp))
    }
}

/// Signs and verifies compact JSON values.
///
/// ```
/// use itsdangerous::URLSafeSerializer;
/// use serde_json::json;
///
/// let ser = URLSafeSerializer::new(b"secret-key", b"salt");
/// let signed = ser.dumps(&json!({ "a": 1 })).unwrap();
/// assert_eq!(signed, r#"{"a":1}.hyqZWmGPRGFrRVYE1JDqXjDsRj8"#);
/// assert_eq!(ser.loads(&signed).unwrap(), json!({ "a": 1 }));
/// ```
#[derive(Debug, Clone)]
pub struct URLSafeSerializer {
    signer: Signer,
}

impl URLSafeSerializer {
    /// Creates a serializer with the default SHA-1 digest.
    pub fn new(secret_key: &[u8], salt: &[u8]) -> URLSafeSerializer {
        URLSafeSerializer {
            signer: Signer::new(secret_key, salt),
        }
    }

    /// Creates a serializer with an explicit digest algorithm.
    pub fn with_digest(secret_key: &[u8], salt: &[u8], digest: Algorithm) -> URLSafeSerializer {
        URLSafeSerializer {
            signer: Signer::with_digest(secret_key, salt, digest),
        }
    }

    /// Serializes `value` as compact JSON and signs the text.
    ///
    /// Fails with [`ItsdangerousError::InvalidValue`] when the compact JSON
    /// contains a dot (for example a float or a string with `.`). Use
    /// [`URLSafeTimedSerializer`] or encode the JSON yourself when values can
    /// contain dots.
    pub fn dumps(&self, value: &serde_json::Value) -> Result<String, ItsdangerousError> {
        let json = serialize_json(value)?;
        self.signer.sign(json.as_bytes())
    }

    /// Verifies the signature and parses the JSON payload.
    ///
    /// A bad signature returns [`ItsdangerousError::BadSignature`]; a valid
    /// signature over data that is not JSON returns
    /// [`ItsdangerousError::BadPayload`].
    pub fn loads(&self, signed: &str) -> Result<serde_json::Value, ItsdangerousError> {
        let payload = self.signer.unsign(signed)?;
        parse_json_payload(&payload)
    }
}

/// Signs base64url-encoded compact JSON with a timestamp and checks expiry.
///
/// ```
/// use itsdangerous::URLSafeTimedSerializer;
/// use serde_json::json;
///
/// let ser = URLSafeTimedSerializer::new(b"secret-key", b"salt");
/// let token = ser.dumps_at(&json!({ "price": 1.5 }), 1_700_000_060).unwrap();
/// assert_eq!(
///     token,
///     "eyJwcmljZSI6MS41fQ.AAAAAGVT8Tw.hkSdZc_9lF3LU_EnMiQcFMhqKhg"
/// );
/// assert_eq!(ser.loads(&token, 1_700_000_090, Some(60)).unwrap(), json!({ "price": 1.5 }));
/// ```
#[derive(Debug, Clone)]
pub struct URLSafeTimedSerializer {
    signer: TimestampSigner,
}

impl URLSafeTimedSerializer {
    /// Creates a timed serializer with the default SHA-1 digest.
    pub fn new(secret_key: &[u8], salt: &[u8]) -> URLSafeTimedSerializer {
        URLSafeTimedSerializer {
            signer: TimestampSigner::new(secret_key, salt),
        }
    }

    /// Creates a timed serializer with an explicit digest algorithm.
    pub fn with_digest(
        secret_key: &[u8],
        salt: &[u8],
        digest: Algorithm,
    ) -> URLSafeTimedSerializer {
        URLSafeTimedSerializer {
            signer: TimestampSigner::with_digest(secret_key, salt, digest),
        }
    }

    /// The inner timestamp signer.
    pub fn signer(&self) -> &TimestampSigner {
        &self.signer
    }

    /// Serializes `value` and signs it with the current Unix time.
    pub fn dumps(&self, value: &serde_json::Value) -> Result<String, ItsdangerousError> {
        self.dumps_at(value, now_unix_timestamp())
    }

    /// Serializes `value` and signs it with the given Unix time.
    ///
    /// The compact JSON text is encoded with unpadded base64url, then signed
    /// as `<payload>.<timestamp_b64>.<signature>`.
    pub fn dumps_at(
        &self,
        value: &serde_json::Value,
        timestamp: i64,
    ) -> Result<String, ItsdangerousError> {
        let json = serialize_json(value)?;
        let payload = URL_SAFE_NO_PAD.encode(json.as_bytes());
        self.signer.sign_at(payload.as_bytes(), timestamp)
    }

    /// Verifies the token, checks `max_age` against `now` and parses the
    /// JSON payload.
    ///
    /// A bad signature returns [`ItsdangerousError::BadSignature`], an old
    /// token returns [`ItsdangerousError::Expired`], and a valid signature
    /// over data that is not base64url JSON returns
    /// [`ItsdangerousError::BadPayload`].
    pub fn loads(
        &self,
        signed: &str,
        now: i64,
        max_age: Option<i64>,
    ) -> Result<serde_json::Value, ItsdangerousError> {
        let payload = self.signer.unsign_at(signed, now, max_age)?;
        let decoded = URL_SAFE_NO_PAD.decode(payload).map_err(|error| {
            ItsdangerousError::BadPayload(format!("payload is not valid base64url: {error}"))
        })?;
        parse_json_payload(&decoded)
    }
}

/// Computes `digest(data)` for the selected algorithm.
fn digest_bytes(digest: Algorithm, data: &[u8]) -> Vec<u8> {
    match digest {
        Algorithm::Sha1 => Sha1::digest(data).to_vec(),
        Algorithm::Sha256 => Sha256::digest(data).to_vec(),
        Algorithm::Sha512 => Sha512::digest(data).to_vec(),
    }
}

/// Computes `HMAC(digest, key, data)`.
fn hmac_bytes(digest: Algorithm, key: &[u8], data: &[u8]) -> Vec<u8> {
    match digest {
        Algorithm::Sha1 => {
            let Ok(mut mac) = Hmac::<Sha1>::new_from_slice(key) else {
                return Vec::new();
            };
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        Algorithm::Sha256 => {
            let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(key) else {
                return Vec::new();
            };
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        Algorithm::Sha512 => {
            let Ok(mut mac) = Hmac::<Sha512>::new_from_slice(key) else {
                return Vec::new();
            };
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
    }
}

/// Compares two byte slices without an early exit on the first difference.
///
/// Only the lengths are compared up front; equal-length inputs always scan
/// every byte and accumulate differences.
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

/// Returns `value` as UTF-8 text or an `InvalidValue` error.
fn value_text(value: &[u8]) -> Result<&str, ItsdangerousError> {
    std::str::from_utf8(value)
        .map_err(|_| ItsdangerousError::InvalidValue("value must be valid UTF-8".to_string()))
}

/// Decodes an 8-byte big-endian timestamp from unpadded base64url.
fn decode_timestamp(timestamp_b64: &str) -> Result<i64, ItsdangerousError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(timestamp_b64)
        .map_err(|_| ItsdangerousError::BadSignature)?;
    if bytes.len() != TIMESTAMP_LEN {
        return Err(ItsdangerousError::BadSignature);
    }
    let mut raw = [0u8; TIMESTAMP_LEN];
    raw.copy_from_slice(&bytes);
    let timestamp = u64::from_be_bytes(raw);
    i64::try_from(timestamp).map_err(|_| ItsdangerousError::BadSignature)
}

/// Serializes a JSON value as compact text.
fn serialize_json(value: &serde_json::Value) -> Result<String, ItsdangerousError> {
    serde_json::to_string(value).map_err(|error| {
        ItsdangerousError::InvalidValue(format!("cannot serialize JSON payload: {error}"))
    })
}

/// Parses a UTF-8 JSON payload.
fn parse_json_payload(payload: &[u8]) -> Result<serde_json::Value, ItsdangerousError> {
    let text = std::str::from_utf8(payload).map_err(|error| {
        ItsdangerousError::BadPayload(format!("payload is not valid UTF-8: {error}"))
    })?;
    serde_json::from_str(text).map_err(|error| {
        ItsdangerousError::BadPayload(format!("payload is not valid JSON: {error}"))
    })
}

/// Current Unix time in seconds, clamped to 0 before the epoch.
fn now_unix_timestamp() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_secs()).unwrap_or(i64::MAX),
        Err(_) => 0,
    }
}
