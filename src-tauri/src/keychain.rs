//! OS Keychain wrapper for BYO API keys and optional device-cached vault keys.
//!
//! Secrets are stored solely in the operating system's credential store
//! (macOS Keychain, Windows Credential Manager, or Linux Secret Service).
//! Raw secret values are never returned back to the React webview.

// Tauri v2 IPC handlers require owned arguments for serde deserialization.
#![allow(clippy::needless_pass_by_value)]

const SERVICE_NAME: &str = "io.github.jayceazua.levi";

fn entry_for_provider(provider_id: &str) -> Result<keyring::Entry, String> {
    let trimmed = provider_id.trim();
    if trimmed.is_empty() {
        return Err("provider_id must not be empty".into());
    }
    keyring::Entry::new(SERVICE_NAME, trimmed).map_err(|error| error.to_string())
}

/// Stores a user-supplied BYO API key in the OS Keychain.
///
/// # Errors
///
/// Returns a descriptive error string if the OS Keychain rejects storage.
#[tauri::command]
pub fn set_provider_api_key(provider_id: String, secret_value: String) -> Result<(), String> {
    if secret_value.trim().is_empty() {
        return Err("secret_value must not be empty".into());
    }
    entry_for_provider(&provider_id)?
        .set_password(secret_value.trim())
        .map_err(|error| error.to_string())
}

/// Returns `true` if a key exists for `provider_id` without exposing the secret.
///
/// # Errors
///
/// Returns a descriptive error string if the OS Keychain fails unexpectedly.
#[tauri::command]
pub fn has_provider_api_key(provider_id: String) -> Result<bool, String> {
    let entry = entry_for_provider(&provider_id)?;
    match entry.get_password() {
        Ok(_) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

/// Deletes any stored key for `provider_id` from the OS Keychain.
///
/// # Errors
///
/// Returns a descriptive error string if deletion fails.
#[tauri::command]
pub fn delete_provider_api_key(provider_id: String) -> Result<(), String> {
    let entry = entry_for_provider(&provider_id)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
