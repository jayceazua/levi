//! Portable encrypted personal-info vault (`_levi/pii_vault.enc`).
//!
//! Uses `Argon2id` key derivation + `ChaCha20-Poly1305` authenticated encryption
//! so the vault file remains portable across synced cloud folders (Dropbox,
//! Google Drive, iCloud, `OneDrive`) and platforms (desktop, iOS, Android).
//!
//! Also defines the pluggable [`DeviceKeyStore`] trait so devices can optionally
//! cache the derived key inside iOS Secure Enclave / Face ID, Android Keystore /
//! `StrongBox`, or desktop OS Keychain without changing the on-disk format.

use std::path::Path;

use argon2::Argon2;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};
use crate::validation;

const VAULT_SCHEMA_VERSION: u32 = 1;
const SALT_LEN_BYTES: usize = 16;
const NONCE_LEN_BYTES: usize = 12;
/// Length in bytes of the Argon2id-derived ChaCha20-Poly1305 vault key.
pub const VAULT_KEY_LEN_BYTES: usize = 32;
const KEY_LEN_BYTES: usize = VAULT_KEY_LEN_BYTES;

/// Sensitive taxpayer fields stored exclusively inside `_levi/pii_vault.enc`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PiiVaultData {
    /// Taxpayer full legal name.
    pub legal_name: Option<String>,
    /// Social Security Number or ITIN.
    pub ssn_or_itin: Option<String>,
    /// Optional Employer Identification Number (Schedule C / entity).
    pub ein: Option<String>,
    /// Street address kept strictly separate from `apt_unit`.
    pub street_address: Option<String>,
    /// Optional apartment / unit number (never merged into `street_address`).
    pub apt_unit: Option<String>,
    /// City, state, and ZIP code.
    pub city_state_zip: Option<String>,
    /// Bank routing number for direct-deposit refund/payment pre-fill.
    pub routing_number: Option<String>,
    /// Bank account number for direct-deposit refund/payment pre-fill.
    pub account_number: Option<String>,
}

/// Versioned encrypted envelope persisted on disk at `_levi/pii_vault.enc`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedVaultEnvelope {
    /// Envelope schema version (`1`).
    pub schema_version: u32,
    /// KDF identifier (`"argon2id"`).
    pub kdf: String,
    /// AEAD cipher identifier (`"chacha20poly1305"`).
    pub cipher: String,
    /// Base64-encoded random 16-byte Argon2id salt.
    pub salt_b64: String,
    /// Base64-encoded random 12-byte ChaCha20-Poly1305 nonce.
    pub nonce_b64: String,
    /// Base64-encoded authenticated ciphertext.
    pub ciphertext_b64: String,
}

/// Hardware-backed per-device cache hook for biometric unlock (iOS Secure Enclave /
/// Face ID, Android Keystore / `StrongBox`, macOS Keychain, Windows Hello, Secret Service).
pub trait DeviceKeyStore {
    /// Saves the 32-byte derived vault key under `vault_id`.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::PrivacyViolation`] if the platform keystore refuses storage.
    fn store_vault_key(&self, vault_id: &str, derived_key: &[u8; KEY_LEN_BYTES]) -> Result<()>;

    /// Loads a previously cached 32-byte derived vault key, if present.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::PrivacyViolation`] if platform keystore access fails.
    fn load_vault_key(&self, vault_id: &str) -> Result<Option<[u8; KEY_LEN_BYTES]>>;

    /// Deletes any cached key for `vault_id`.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::PrivacyViolation`] if deletion fails.
    fn clear_vault_key(&self, vault_id: &str) -> Result<()>;
}

/// Derives a 32-byte vault key from `passphrase` and `salt` via Argon2id.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if `passphrase` is empty or key derivation fails.
pub fn derive_vault_key(passphrase: &str, salt: &[u8]) -> Result<[u8; KEY_LEN_BYTES]> {
    if passphrase.trim().is_empty() {
        return Err(LeviError::PrivacyViolation(
            "vault passphrase must not be empty".into(),
        ));
    }
    let mut derived_key = [0u8; KEY_LEN_BYTES];
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut derived_key)
        .map_err(|error| {
            LeviError::PrivacyViolation(format!("argon2id derivation failed: {error}"))
        })?;
    Ok(derived_key)
}

fn fill_random_bytes(target: &mut [u8]) -> Result<()> {
    getrandom::fill(target)
        .map_err(|error| LeviError::PrivacyViolation(format!("OS CSPRNG error: {error}")))
}

/// Encrypts `vault_data` with a fresh random salt and nonce using `passphrase`.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if key derivation, RNG, or encryption fails.
pub fn encrypt_vault(
    vault_data: &PiiVaultData,
    passphrase: &str,
) -> Result<EncryptedVaultEnvelope> {
    let mut salt = [0u8; SALT_LEN_BYTES];
    let mut nonce_bytes = [0u8; NONCE_LEN_BYTES];
    fill_random_bytes(&mut salt)?;
    fill_random_bytes(&mut nonce_bytes)?;

    let derived_key = zeroize::Zeroizing::new(derive_vault_key(passphrase, &salt)?);
    let cipher = ChaCha20Poly1305::new((&*derived_key).into());
    let plaintext =
        zeroize::Zeroizing::new(serde_json::to_vec(vault_data).map_err(|error| {
            LeviError::PrivacyViolation(format!("vault serialize error: {error}"))
        })?);
    let ciphertext = cipher
        .encrypt((&nonce_bytes).into(), plaintext.as_slice())
        .map_err(|_| LeviError::PrivacyViolation("vault encryption failed".into()))?;

    Ok(EncryptedVaultEnvelope {
        schema_version: VAULT_SCHEMA_VERSION,
        kdf: "argon2id".into(),
        cipher: "chacha20poly1305".into(),
        salt_b64: BASE64_STANDARD.encode(salt),
        nonce_b64: BASE64_STANDARD.encode(nonce_bytes),
        ciphertext_b64: BASE64_STANDARD.encode(ciphertext),
    })
}

/// Decrypts an [`EncryptedVaultEnvelope`] using `passphrase`.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if the envelope is malformed or the passphrase is wrong.
pub fn decrypt_vault(envelope: &EncryptedVaultEnvelope, passphrase: &str) -> Result<PiiVaultData> {
    let salt = BASE64_STANDARD
        .decode(&envelope.salt_b64)
        .map_err(|error| LeviError::PrivacyViolation(format!("invalid vault salt: {error}")))?;
    let derived_key = zeroize::Zeroizing::new(derive_vault_key(passphrase, &salt)?);
    decrypt_vault_with_key(envelope, &derived_key)
}

/// Decrypts an [`EncryptedVaultEnvelope`] using a pre-derived 32-byte key (e.g. from [`DeviceKeyStore`]).
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if authentication fails or plaintext is invalid JSON.
pub fn decrypt_vault_with_key(
    envelope: &EncryptedVaultEnvelope,
    derived_key: &[u8; KEY_LEN_BYTES],
) -> Result<PiiVaultData> {
    let nonce_bytes = BASE64_STANDARD
        .decode(&envelope.nonce_b64)
        .map_err(|error| LeviError::PrivacyViolation(format!("invalid vault nonce: {error}")))?;
    if nonce_bytes.len() != NONCE_LEN_BYTES {
        return Err(LeviError::PrivacyViolation(
            "invalid vault nonce length".into(),
        ));
    }
    let ciphertext = BASE64_STANDARD
        .decode(&envelope.ciphertext_b64)
        .map_err(|error| {
            LeviError::PrivacyViolation(format!("invalid vault ciphertext: {error}"))
        })?;
    let nonce = Nonce::try_from(nonce_bytes.as_slice())
        .map_err(|_| LeviError::PrivacyViolation("invalid vault nonce length".into()))?;
    let cipher = ChaCha20Poly1305::new(derived_key.into());
    let plaintext =
        zeroize::Zeroizing::new(cipher.decrypt(&nonce, ciphertext.as_slice()).map_err(|_| {
            LeviError::PrivacyViolation("wrong vault passphrase or corrupted ciphertext".into())
        })?);
    serde_json::from_slice(&plaintext).map_err(|error| {
        LeviError::PrivacyViolation(format!("invalid vault payload JSON: {error}"))
    })
}

/// Writes an encrypted vault atomically to `_levi/pii_vault.enc`.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] or [`LeviError::Io`] on encryption/write failure.
pub fn save_encrypted_vault(
    path: &Path,
    vault_data: &PiiVaultData,
    passphrase: &str,
) -> Result<()> {
    let envelope = encrypt_vault(vault_data, passphrase)?;
    let encoded = serde_json::to_string_pretty(&envelope)
        .map_err(|error| LeviError::PrivacyViolation(format!("envelope encode error: {error}")))?;
    validation::atomic_write_text(path, &encoded)
}

/// Reads and decrypts `_levi/pii_vault.enc` using `passphrase`.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or [`LeviError::PrivacyViolation`].
pub fn load_encrypted_vault(path: &Path, passphrase: &str) -> Result<PiiVaultData> {
    let raw_text = validation::read_text(path)?;
    let envelope: EncryptedVaultEnvelope =
        serde_json::from_str(&raw_text).map_err(|source| LeviError::JsonParse {
            path: path.to_path_buf(),
            source,
        })?;
    decrypt_vault(&envelope, passphrase)
}
