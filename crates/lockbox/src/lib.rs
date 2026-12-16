//! Application-level attribute encryption with blind indexes, shaped like the
//! Ruby [`lockbox`](https://github.com/ankane/lockbox) gem.
//!
//! A [`Lockbox`] holds one 32-byte master key. It encrypts strings with
//! AES-256-GCM using a fresh 96-bit nonce per message, authenticates an
//! optional context string as associated data, and derives deterministic
//! lookup hashes ("blind indexes") with HMAC-SHA256.
//!
//! ```
//! use lockbox::Lockbox;
//!
//! # fn main() -> Result<(), lockbox::LockboxError> {
//! let lockbox = Lockbox::generate()?;
//!
//! let ciphertext = lockbox.encrypt("secret note")?;
//! assert!(ciphertext.starts_with("v1:"));
//! assert_eq!(lockbox.decrypt(&ciphertext)?, "secret note");
//!
//! // Bind a ciphertext to a context (for example a column or user id).
//! let bound = lockbox.encrypt_with_context("secret note", "users.email")?;
//! assert_eq!(lockbox.decrypt_with_context(&bound, "users.email")?, "secret note");
//! assert!(lockbox.decrypt_with_context(&bound, "users.phone").is_err());
//!
//! // Blind index for equality lookups without storing the plaintext.
//! let index = lockbox.blind_index_normalized(" User@Example.com ");
//! assert_eq!(index, lockbox.blind_index_normalized("user@example.com"));
//! assert_eq!(index.len(), 64);
//! # Ok(())
//! # }
//! ```
//!
//! # Stored format
//!
//! A non-empty ciphertext is `"v1:"` followed by standard base64 (with
//! padding) of `nonce (12 bytes) || ciphertext || GCM tag (16 bytes)`.
//! The empty string passes through unchanged: `encrypt("") == Ok("")` and
//! `decrypt("") == Ok("")`.
//!
//! # Blind indexes
//!
//! The blind index key is derived from the master key as
//! `HMAC-SHA256(master_key, "lockbox blind index v1")`. Domain separation means
//! the encryption key is never used directly for hashing, and the derivation
//! label gives a place to introduce a new index version or a separate index
//! key during rotation. An index is `HMAC-SHA256(derived_key, value)` as 64
//! lowercase hexadecimal characters. [`Lockbox::blind_index`] hashes the exact
//! value; [`Lockbox::blind_index_normalized`] trims and lowercases it first.
//!
//! # Limits
//!
//! - Strings only (UTF-8). There are no model macros or ORM hooks; call
//!   [`Lockbox::encrypt`] / [`Lockbox::decrypt`] where you read and write the
//!   attribute.
//! - No KMS integration, key file loading, or automatic key rotation helpers.
//! - A ciphertext is not bound to a specific column unless you pass a context.
//! - Randomness comes from the operating system through `getrandom`; a failure
//!   returns [`LockboxError::Random`].

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Length of the AES-GCM nonce in bytes.
const NONCE_LEN: usize = 12;
/// Length of the AES-GCM authentication tag in bytes.
const TAG_LEN: usize = 16;
/// Smallest possible decoded body: nonce plus tag (an empty plaintext).
const MIN_BODY_LEN: usize = NONCE_LEN + TAG_LEN;
/// Version prefix of every non-empty ciphertext.
const VERSION_PREFIX: &str = "v1:";
/// Domain-separation label for the blind index key derivation.
const BLIND_INDEX_DOMAIN: &[u8] = b"lockbox blind index v1";

type HmacSha256 = Hmac<Sha256>;

/// Errors returned by [`Lockbox`] operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LockboxError {
    /// A key was not 32 bytes of standard base64 (or was not 32 raw bytes).
    #[error("invalid key: expected 32 bytes encoded as standard base64")]
    InvalidKey,
    /// A ciphertext was missing the `v1:` prefix, was not valid base64, or
    /// decoded to fewer than the 28 bytes needed for a nonce and a tag.
    #[error("invalid ciphertext format")]
    InvalidFormat,
    /// Authentication failed: wrong key, wrong context, tampered bytes, or a
    /// decrypted payload that is not valid UTF-8.
    #[error("decryption failed: wrong key, context, or tampered data")]
    DecryptionFailed,
    /// The operating system randomness source failed.
    #[error("randomness source failed")]
    Random,
    /// The AEAD refused to encrypt the input (only possible for payloads
    /// larger than the AES-GCM message limit, about 64 GiB).
    #[error("encryption failed: payload exceeds the AEAD message limit")]
    EncryptionFailed,
}

/// An encryption key with helpers for encrypted strings and blind indexes.
///
/// Cloning a `Lockbox` copies the same key. `Debug` never prints key material.
#[derive(Clone)]
pub struct Lockbox {
    key: [u8; 32],
}

impl fmt::Debug for Lockbox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lockbox")
            .field("key", &"<redacted>")
            .finish()
    }
}

impl Lockbox {
    /// Generate a new random 32-byte key from the operating system.
    pub fn generate() -> Result<Lockbox, LockboxError> {
        let mut key = [0u8; 32];
        getrandom::getrandom(&mut key).map_err(|_| LockboxError::Random)?;
        Ok(Lockbox { key })
    }

    /// Build a lockbox from raw key bytes.
    pub fn from_key(key: [u8; 32]) -> Lockbox {
        Lockbox { key }
    }

    /// Decode a standard-base64 key (surrounding whitespace is ignored).
    ///
    /// The decoded value must be exactly 32 bytes; anything else is
    /// [`LockboxError::InvalidKey`].
    pub fn from_base64(encoded: &str) -> Result<Lockbox, LockboxError> {
        let decoded = STANDARD
            .decode(encoded.trim())
            .map_err(|_| LockboxError::InvalidKey)?;
        let key: [u8; 32] = decoded.try_into().map_err(|_| LockboxError::InvalidKey)?;
        Ok(Lockbox { key })
    }

    /// The master key as standard base64 with padding (44 characters).
    pub fn key_base64(&self) -> String {
        STANDARD.encode(self.key)
    }

    /// The raw 32-byte master key.
    pub fn key_bytes(&self) -> &[u8; 32] {
        &self.key
    }

    /// Encrypt a string with no context. The empty string returns `Ok("")`.
    pub fn encrypt(&self, plaintext: &str) -> Result<String, LockboxError> {
        self.encrypt_with_context(plaintext, "")
    }

    /// Decrypt a string produced by [`Lockbox::encrypt`]. The empty string
    /// returns `Ok("")`.
    pub fn decrypt(&self, ciphertext: &str) -> Result<String, LockboxError> {
        self.decrypt_with_context(ciphertext, "")
    }

    /// Encrypt a string, authenticating `context` as associated data.
    ///
    /// The context is not stored in the ciphertext; decryption must supply the
    /// same context or fail with [`LockboxError::DecryptionFailed`]. The empty
    /// plaintext returns `Ok("")` (and carries no context binding).
    pub fn encrypt_with_context(
        &self,
        plaintext: &str,
        context: &str,
    ) -> Result<String, LockboxError> {
        if plaintext.is_empty() {
            return Ok(String::new());
        }

        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|_| LockboxError::InvalidKey)?;

        let mut nonce_bytes = [0u8; NONCE_LEN];
        getrandom::getrandom(&mut nonce_bytes).map_err(|_| LockboxError::Random)?;

        let ciphertext = cipher
            .encrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: context.as_bytes(),
                },
            )
            .map_err(|_| LockboxError::EncryptionFailed)?;

        let mut body = Vec::with_capacity(NONCE_LEN + ciphertext.len());
        body.extend_from_slice(&nonce_bytes);
        body.extend_from_slice(&ciphertext);

        Ok(format!("{VERSION_PREFIX}{}", STANDARD.encode(body)))
    }

    /// Decrypt a string produced by [`Lockbox::encrypt_with_context`] with the
    /// same `context`. The empty string returns `Ok("")`.
    pub fn decrypt_with_context(
        &self,
        ciphertext: &str,
        context: &str,
    ) -> Result<String, LockboxError> {
        if ciphertext.is_empty() {
            return Ok(String::new());
        }

        let encoded = ciphertext
            .strip_prefix(VERSION_PREFIX)
            .ok_or(LockboxError::InvalidFormat)?;
        let body = STANDARD
            .decode(encoded)
            .map_err(|_| LockboxError::InvalidFormat)?;

        if body.len() < MIN_BODY_LEN {
            return Err(LockboxError::InvalidFormat);
        }

        let (nonce_bytes, sealed) = body.split_at(NONCE_LEN);
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|_| LockboxError::InvalidKey)?;
        let plaintext = cipher
            .decrypt(
                Nonce::from_slice(nonce_bytes),
                Payload {
                    msg: sealed,
                    aad: context.as_bytes(),
                },
            )
            .map_err(|_| LockboxError::DecryptionFailed)?;

        String::from_utf8(plaintext).map_err(|_| LockboxError::DecryptionFailed)
    }

    /// Deterministic blind index of the exact value: 64 lowercase hex chars.
    pub fn blind_index(&self, value: &str) -> String {
        let key = self.blind_index_key();
        hex_lower(&hmac_sha256(&key, value.as_bytes()))
    }

    /// Blind index of `value.trim().to_lowercase()`, for case-insensitive
    /// lookups such as email addresses.
    pub fn blind_index_normalized(&self, value: &str) -> String {
        let key = self.blind_index_key();
        let normalized = value.trim().to_lowercase();
        hex_lower(&hmac_sha256(&key, normalized.as_bytes()))
    }

    /// Derive the blind index key from the master key, separated by domain.
    fn blind_index_key(&self) -> [u8; 32] {
        hmac_sha256(&self.key, BLIND_INDEX_DOMAIN)
    }
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    // `<HmacSha256 as Mac>::new_from_slice` accepts keys of any length, so
    // this cannot fail. Fully qualified because `KeyInit` is also in scope.
    let mut mac =
        <HmacSha256 as Mac>::new_from_slice(key).expect("HMAC accepts keys of any length");
    mac.update(data);
    let tag = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&tag);
    out
}

fn hex_lower(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
