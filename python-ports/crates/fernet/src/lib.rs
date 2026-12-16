#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Authenticated symmetric tokens shaped like Python's
//! `cryptography.fernet.Fernet` (the Fernet specification).
//!
//! A Fernet key is 32 random bytes encoded as URL-safe base64. The first 16
//! bytes sign tokens with HMAC-SHA256; the last 16 bytes encrypt with
//! AES-128-CBC and PKCS#7 padding. A token is the URL-safe base64 encoding of
//! `0x80 || timestamp (u64 big-endian) || IV (16 bytes) || ciphertext ||
//! HMAC-SHA256 (32 bytes)`. The HMAC covers every byte before it and is
//! checked in constant time before anything is decrypted.
//!
//! ```
//! use fernet::{Fernet, FernetError};
//!
//! let key = Fernet::generate_key().unwrap();
//! let fernet = Fernet::new(&key).unwrap();
//!
//! let token = fernet.encrypt_at(b"secret message", 1_700_000_000).unwrap();
//! assert_eq!(fernet.extract_timestamp(&token).unwrap(), 1_700_000_000);
//! assert_eq!(
//!     fernet.decrypt_at(&token, Some(300), 1_700_000_100).unwrap(),
//!     b"secret message"
//! );
//! assert_eq!(
//!     fernet.decrypt_at(&token, Some(300), 1_700_000_301),
//!     Err(FernetError::Expired)
//! );
//! assert_eq!(
//!     fernet.decrypt_at(&token, Some(-1), 1_700_000_000),
//!     Err(FernetError::InvalidTtl)
//! );
//! ```
//!
//! # Behaviour
//!
//! - [`Fernet::generate_key`] returns 32 random bytes as URL-safe base64 with
//!   `=` padding (44 characters).
//! - [`Fernet::new`] accepts URL-safe base64 with or without padding that
//!   decodes to exactly 32 bytes. Non-canonical encodings with non-zero
//!   trailing bits are rejected. Any other input is [`FernetError::InvalidKey`].
//! - [`Fernet::encrypt_at`] uses the timestamp you pass and a fresh random
//!   16-byte IV. [`Fernet::encrypt`] uses the current Unix time in seconds.
//! - Tokens are encoded with standard URL-safe base64 padding, like Python's
//!   `Fernet.encrypt`. Decoding accepts both padded and unpadded base64 and
//!   rejects non-canonical encodings with non-zero trailing bits.
//! - [`Fernet::decrypt_at`] checks the decoded length and version byte
//!   (`0x80`), verifies the HMAC, decrypts, removes the PKCS#7 padding, and
//!   only then checks the TTL. A token is expired when
//!   `now - timestamp > ttl` (with saturating subtraction); `age == ttl` is
//!   still valid and timestamps in the future are accepted (clock skew is
//!   allowed). A negative TTL returns [`FernetError::InvalidTtl`].
//! - [`Fernet::extract_timestamp`] verifies the length, version byte and HMAC
//!   before returning the timestamp; it does not decrypt.
//! - [`decrypt_any_key`] tries several keys in order and returns the first
//!   successful decryption (a small replacement for `MultiFernet`).
//!
//! # Limits and divergences
//!
//! - Timestamps are unsigned 64-bit seconds in this port (`encrypt_at` takes
//!   `u64`); pre-epoch timestamps are not representable.
//! - Python's `cryptography` raises `InvalidToken` for expired tokens; this
//!   port has a separate [`FernetError::Expired`] variant.
//! - Keys and plaintext buffers are not zeroized in memory (no `zeroize`
//!   dependency).
//! - There is no `MultiFernet` type and no key-rotation list inside tokens;
//!   use [`decrypt_any_key`] for multiple keys.
//! - Tokens are not size-limited, so a very large input string is decoded
//!   into memory before it is rejected.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use aes::Aes128;
use base64::alphabet;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, URL_SAFE};
use base64::engine::{DecodePaddingMode, Engine as _};
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use cbc::{Decryptor, Encryptor};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use thiserror::Error;

type HmacSha256 = Hmac<Sha256>;
type Aes128CbcEnc = Encryptor<Aes128>;
type Aes128CbcDec = Decryptor<Aes128>;

/// The only Fernet token version: `0x80`.
const VERSION: u8 = 0x80;
/// Version byte + 8-byte timestamp + 16-byte IV.
const HEADER_LEN: usize = 1 + 8 + 16;
/// AES block size in bytes.
const BLOCK_SIZE: usize = 16;
/// HMAC-SHA256 tag length in bytes.
const HMAC_LEN: usize = 32;
/// Key length in bytes: 16 signing bytes + 16 encryption bytes.
const KEY_LEN: usize = 32;

/// Errors returned by [`Fernet`] operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FernetError {
    /// The key is not URL-safe base64 or does not decode to 32 bytes.
    #[error("invalid Fernet key: {0}")]
    InvalidKey(String),
    /// The token is malformed, has the wrong version, fails authentication,
    /// or has invalid padding.
    #[error("invalid Fernet token")]
    InvalidToken,
    /// A negative TTL was passed to [`Fernet::decrypt_at`].
    #[error("invalid TTL: a TTL must not be negative")]
    InvalidTtl,
    /// The token is authentic but older than the allowed TTL.
    #[error("Fernet token has expired")]
    Expired,
    /// Encryption failed, for example because the system clock is before the
    /// Unix epoch.
    #[error("encryption failed: {0}")]
    Encryption(String),
    /// The operating system random number generator failed.
    #[error("random number generator failed: {0}")]
    Random(String),
}

/// A Fernet cipher bound to one 32-byte key.
///
/// Cloning a `Fernet` copies its key. The `Debug` output is redacted.
#[derive(Clone)]
pub struct Fernet {
    signing_key: [u8; 16],
    encryption_key: [u8; 16],
}

impl fmt::Debug for Fernet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fernet { .. }")
    }
}

/// Decoded and authenticated pieces of a token.
struct TokenParts {
    timestamp: u64,
    iv: [u8; 16],
    ciphertext: Vec<u8>,
}

impl Fernet {
    /// Generates a random key: 32 bytes encoded as URL-safe base64 with `=`
    /// padding (44 characters).
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::Random`] if the operating system RNG fails.
    pub fn generate_key() -> Result<String, FernetError> {
        let mut bytes = [0u8; KEY_LEN];
        getrandom::getrandom(&mut bytes).map_err(|error| FernetError::Random(error.to_string()))?;
        Ok(URL_SAFE.encode(bytes))
    }

    /// Creates a cipher from a URL-safe base64 key that decodes to 32 bytes.
    ///
    /// Padded and unpadded base64 are both accepted. The first 16 bytes sign
    /// tokens and the last 16 bytes encrypt them.
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::InvalidKey`] when the key is not valid URL-safe
    /// base64 or does not decode to exactly 32 bytes.
    pub fn new(key: &str) -> Result<Fernet, FernetError> {
        let decoded = decode_url_safe(key).ok_or_else(|| {
            FernetError::InvalidKey("key is not valid URL-safe base64".to_owned())
        })?;
        if decoded.len() != KEY_LEN {
            return Err(FernetError::InvalidKey(format!(
                "key must decode to {KEY_LEN} bytes, got {}",
                decoded.len()
            )));
        }
        let mut signing_key = [0u8; 16];
        let mut encryption_key = [0u8; 16];
        signing_key.copy_from_slice(&decoded[..16]);
        encryption_key.copy_from_slice(&decoded[16..]);
        Ok(Fernet {
            signing_key,
            encryption_key,
        })
    }

    /// Encrypts `plaintext` with the current Unix time as the token timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::Random`] if the RNG fails and
    /// [`FernetError::Encryption`] if the system clock is before the Unix
    /// epoch.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<String, FernetError> {
        let timestamp = current_unix_time()?;
        self.encrypt_at(plaintext, timestamp)
    }

    /// Encrypts `plaintext` with an explicit timestamp (seconds since the Unix
    /// epoch) and a fresh random 16-byte IV.
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::Random`] if the RNG fails or
    /// [`FernetError::Encryption`] if the cipher cannot be initialized.
    pub fn encrypt_at(&self, plaintext: &[u8], timestamp: u64) -> Result<String, FernetError> {
        let mut iv = [0u8; 16];
        getrandom::getrandom(&mut iv).map_err(|error| FernetError::Random(error.to_string()))?;

        let encryptor = Aes128CbcEnc::new_from_slices(&self.encryption_key, &iv)
            .map_err(|_| FernetError::Encryption("invalid AES key or IV length".to_owned()))?;
        let ciphertext = encryptor.encrypt_padded_vec_mut::<Pkcs7>(plaintext);

        let mut raw = Vec::with_capacity(HEADER_LEN + ciphertext.len() + HMAC_LEN);
        raw.push(VERSION);
        raw.extend_from_slice(&timestamp.to_be_bytes());
        raw.extend_from_slice(&iv);
        raw.extend_from_slice(&ciphertext);
        let tag = self.tag_for(&raw)?;
        raw.extend_from_slice(&tag);

        Ok(URL_SAFE.encode(raw))
    }

    /// Decrypts a token without a TTL check.
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::InvalidToken`] for any malformed, unauthentic
    /// or badly padded token, and [`FernetError::Encryption`] if the system
    /// clock is before the Unix epoch.
    pub fn decrypt(&self, token: &str) -> Result<Vec<u8>, FernetError> {
        let now = current_unix_time()?;
        self.decrypt_at(token, None, now)
    }

    /// Decrypts a token and optionally enforces a maximum age.
    ///
    /// `now` is the current Unix time in seconds, used only when `ttl` is
    /// `Some`. A token is expired when `now.saturating_sub(timestamp) > ttl`;
    /// an age equal to the TTL is valid and future timestamps are accepted.
    ///
    /// # Errors
    ///
    /// - [`FernetError::InvalidTtl`] when `ttl` is negative.
    /// - [`FernetError::InvalidToken`] when the token fails base64 decoding,
    ///   length, version, HMAC or padding checks.
    /// - [`FernetError::Expired`] when the token is authentic but too old.
    pub fn decrypt_at(
        &self,
        token: &str,
        ttl: Option<i64>,
        now: u64,
    ) -> Result<Vec<u8>, FernetError> {
        if matches!(ttl, Some(value) if value < 0) {
            return Err(FernetError::InvalidTtl);
        }

        let parts = self.parse_and_verify(token)?;
        let decryptor = Aes128CbcDec::new_from_slices(&self.encryption_key, &parts.iv)
            .map_err(|_| FernetError::InvalidToken)?;
        let plaintext = decryptor
            .decrypt_padded_vec_mut::<Pkcs7>(&parts.ciphertext)
            .map_err(|_| FernetError::InvalidToken)?;

        if let Some(max_age) = ttl {
            let age = now.saturating_sub(parts.timestamp);
            if age > max_age as u64 {
                return Err(FernetError::Expired);
            }
        }

        Ok(plaintext)
    }

    /// Returns the timestamp embedded in a token after checking its length,
    /// version byte and HMAC. The ciphertext is not decrypted or unpadded.
    ///
    /// # Errors
    ///
    /// Returns [`FernetError::InvalidToken`] when the token is malformed,
    /// has an unsupported version, or fails authentication.
    pub fn extract_timestamp(&self, token: &str) -> Result<u64, FernetError> {
        let parts = self.parse_and_verify(token)?;
        Ok(parts.timestamp)
    }

    /// Computes the HMAC-SHA256 tag over `data` with the signing key.
    fn tag_for(&self, data: &[u8]) -> Result<[u8; 32], FernetError> {
        let mut mac = HmacSha256::new_from_slice(&self.signing_key)
            .map_err(|_| FernetError::Encryption("invalid HMAC key length".to_owned()))?;
        mac.update(data);
        let bytes = mac.finalize().into_bytes();
        let mut tag = [0u8; 32];
        tag.copy_from_slice(&bytes);
        Ok(tag)
    }

    /// Decodes a token, checks its structure and version, and verifies the
    /// HMAC in constant time before returning the parsed pieces.
    fn parse_and_verify(&self, token: &str) -> Result<TokenParts, FernetError> {
        let raw = decode_url_safe(token).ok_or(FernetError::InvalidToken)?;

        // Version + timestamp + IV + at least one ciphertext block + HMAC.
        if raw.len() < HEADER_LEN + BLOCK_SIZE + HMAC_LEN {
            return Err(FernetError::InvalidToken);
        }
        if raw[0] != VERSION {
            return Err(FernetError::InvalidToken);
        }
        let signed_len = raw.len() - HMAC_LEN;
        let ciphertext_len = signed_len - HEADER_LEN;
        if ciphertext_len == 0 || !ciphertext_len.is_multiple_of(BLOCK_SIZE) {
            return Err(FernetError::InvalidToken);
        }

        let (signed, tag) = raw.split_at(signed_len);
        let mut mac =
            HmacSha256::new_from_slice(&self.signing_key).map_err(|_| FernetError::InvalidToken)?;
        mac.update(signed);
        mac.verify_slice(tag)
            .map_err(|_| FernetError::InvalidToken)?;

        let mut timestamp_bytes = [0u8; 8];
        timestamp_bytes.copy_from_slice(&raw[1..9]);
        let mut iv = [0u8; 16];
        iv.copy_from_slice(&raw[9..HEADER_LEN]);

        Ok(TokenParts {
            timestamp: u64::from_be_bytes(timestamp_bytes),
            iv,
            ciphertext: raw[HEADER_LEN..signed_len].to_vec(),
        })
    }
}

/// Tries each key in order and returns the plaintext from the first key that
/// decrypts the token.
///
/// This is a small replacement for Python's `MultiFernet` decryption path.
/// An empty key list returns [`FernetError::InvalidToken`]; if no key works,
/// the error from the last key is returned (normally
/// [`FernetError::InvalidToken`]).
///
/// ```
/// use fernet::{decrypt_any_key, Fernet};
///
/// let old_key = Fernet::generate_key().unwrap();
/// let new_key = Fernet::generate_key().unwrap();
/// let old = Fernet::new(&old_key).unwrap();
/// let new = Fernet::new(&new_key).unwrap();
///
/// let token = new.encrypt_at(b"rotated", 1_700_000_000).unwrap();
/// let plaintext = decrypt_any_key(&[old, new], &token).unwrap();
/// assert_eq!(plaintext, b"rotated");
/// ```
pub fn decrypt_any_key(keys: &[Fernet], token: &str) -> Result<Vec<u8>, FernetError> {
    let mut last_error = FernetError::InvalidToken;
    for key in keys {
        match key.decrypt(token) {
            Ok(plaintext) => return Ok(plaintext),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

/// Returns the current Unix time in whole seconds.
fn current_unix_time() -> Result<u64, FernetError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| FernetError::Encryption("system clock is before the Unix epoch".to_owned()))
}

/// Decodes URL-safe base64, accepting padded and unpadded input.
///
/// Non-canonical padding, characters outside the URL-safe alphabet, and
/// non-zero trailing bits are rejected.
fn decode_url_safe(input: &str) -> Option<Vec<u8>> {
    let engine = GeneralPurpose::new(
        &alphabet::URL_SAFE,
        GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
    );
    engine.decode(input).ok()
}
