//! Shared validation, SHA-256, path-containment, and atomic filesystem helpers.

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::error::{LeviError, Result};

/// Inclusive lower bound for general workspace tax years (supports historical filings).
pub const DEFAULT_MIN_YEAR: i32 = 1950;
/// Inclusive upper bound for general workspace tax years.
pub const DEFAULT_MAX_YEAR: i32 = 2100;

/// Validates that `year` lies within `[min_year, max_year]`.
///
/// # Errors
///
/// Returns the error constructed by `wrap` when `year` is outside the range.
pub fn validate_tax_year(
    year: i32,
    min_year: i32,
    max_year: i32,
    wrap: impl FnOnce(String) -> LeviError,
) -> Result<i32> {
    if !(min_year..=max_year).contains(&year) {
        return Err(wrap(format!("invalid tax year: {year}")));
    }
    Ok(year)
}

/// Computes a lowercase hex SHA-256 digest for arbitrary bytes.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Returns `true` when `value` is a 64-character lowercase hexadecimal SHA-256 digest.
#[must_use]
pub fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Resolves `relative_path` strictly inside `base_dir`, blocking path traversal.
///
/// Rejects empty strings, absolute paths, drive prefixes, and `..` segments.
///
/// # Errors
///
/// Returns the error constructed by `wrap` if `relative_path` escapes `base_dir`
/// or contains disallowed path components.
pub fn resolve_contained_path(
    base_dir: &Path,
    relative_path: &str,
    wrap: impl FnOnce(String) -> LeviError,
) -> Result<PathBuf> {
    let trimmed = relative_path.trim();
    if trimmed.is_empty() {
        return Err(wrap("relative path must not be empty".into()));
    }
    let relative = Path::new(trimmed);
    if relative.is_absolute() {
        return Err(wrap(format!(
            "absolute path is not permitted: '{relative_path}'"
        )));
    }
    for component in relative.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(wrap(format!(
                    "path traversal component is not permitted: '{relative_path}'"
                )));
            }
        }
    }
    Ok(base_dir.join(relative))
}

/// Atomically writes UTF-8 text via a same-directory temporary file.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if creating directories, writing, syncing, or
/// persisting the temporary file fails.
pub fn atomic_write_text(path: &Path, content: &str) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|source| LeviError::Io {
        path: parent.to_path_buf(),
        source,
    })?;

    let mut temp_file = NamedTempFile::new_in(parent).map_err(|source| LeviError::Io {
        path: parent.to_path_buf(),
        source,
    })?;
    temp_file
        .write_all(content.as_bytes())
        .map_err(|source| LeviError::Io {
            path: temp_file.path().to_path_buf(),
            source,
        })?;
    temp_file
        .as_file()
        .sync_all()
        .map_err(|source| LeviError::Io {
            path: temp_file.path().to_path_buf(),
            source,
        })?;
    temp_file
        .persist(path)
        .map_err(|persist_error| LeviError::Io {
            path: path.to_path_buf(),
            source: persist_error.error,
        })?;
    Ok(())
}

/// Reads a UTF-8 file from disk, preserving path context on failure.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the file cannot be read as UTF-8.
pub fn read_text(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|source| LeviError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads and parses a JSON file, ensuring the top-level value is an object.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the file cannot be read,
/// [`LeviError::JsonParse`] if JSON decoding fails, or the error produced by
/// `wrap_shape` if the root JSON value is not an object.
pub fn read_json_object(
    path: &Path,
    wrap_shape: impl FnOnce(String) -> LeviError,
) -> Result<serde_json::Map<String, Value>> {
    let raw = read_text(path)?;
    let value: Value = serde_json::from_str(&raw).map_err(|source| LeviError::JsonParse {
        path: path.to_path_buf(),
        source,
    })?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(wrap_shape(format!(
            "file '{}' must contain a JSON object",
            path.display()
        ))),
    }
}
