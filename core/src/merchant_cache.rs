//! Local SQLite cache for deduplicated verified merchant lookups (`_levi/merchant_cache.sqlite`).
//!
//! Ensures repeat merchants resolve locally for `$0` and zero tokens across tax years.

use std::fs;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

/// Cached merchant classification record stored locally in SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedMerchantEntry {
    /// Normalized uppercase merchant string (privacy-scrubbed before persistence).
    pub normalized_merchant: String,
    /// Optional 4-digit Merchant Category Code.
    pub mcc: Option<String>,
    /// Resolved Schedule C / personal category label.
    pub category: String,
    /// Audit tier label (e.g. `"conservative_tier_a"`, `"personal"`, `"needs_receipt"`).
    pub audit_tier: String,
    /// Resolution source layer (e.g. `"user_override"`, `"mcc_rule"`, `"ai_verified"`).
    pub source_layer: String,
    /// ISO-8601 timestamp when the record was last updated.
    pub updated_at: String,
}

fn map_sqlite_error(path: &Path, message: &str) -> LeviError {
    LeviError::Profile(format!("merchant_cache ({}): {message}", path.display()))
}

/// Normalizes a merchant descriptor into a stable cache lookup key.
#[must_use]
pub fn normalize_merchant_key(raw_merchant: &str) -> String {
    raw_merchant
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .to_ascii_uppercase()
}

/// Opens (and initializes schema for) `_levi/merchant_cache.sqlite`.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if parent directories cannot be created or
/// [`LeviError::Profile`] if SQLite initialization fails.
pub fn open_merchant_cache(path: &Path) -> Result<Connection> {
    if let Some(parent_directory) = path.parent() {
        fs::create_dir_all(parent_directory).map_err(|source| LeviError::Io {
            path: parent_directory.to_path_buf(),
            source,
        })?;
    }
    let connection =
        Connection::open(path).map_err(|error| map_sqlite_error(path, &error.to_string()))?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS merchants (
                normalized_merchant TEXT PRIMARY KEY,
                mcc TEXT,
                category TEXT NOT NULL,
                audit_tier TEXT NOT NULL,
                source_layer TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );",
        )
        .map_err(|error| map_sqlite_error(path, &error.to_string()))?;
    Ok(connection)
}

/// Inserts or replaces a verified merchant entry in `_levi/merchant_cache.sqlite`.
///
/// # Errors
///
/// Returns [`LeviError::Profile`] if the SQLite upsert fails.
pub fn upsert_merchant_entry(path: &Path, entry: &CachedMerchantEntry) -> Result<()> {
    let connection = open_merchant_cache(path)?;
    let key = normalize_merchant_key(&entry.normalized_merchant);
    connection
        .execute(
            "INSERT INTO merchants (
                normalized_merchant, mcc, category, audit_tier, source_layer, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(normalized_merchant) DO UPDATE SET
                mcc = excluded.mcc,
                category = excluded.category,
                audit_tier = excluded.audit_tier,
                source_layer = excluded.source_layer,
                updated_at = excluded.updated_at",
            params![
                key,
                entry.mcc,
                entry.category,
                entry.audit_tier,
                entry.source_layer,
                entry.updated_at,
            ],
        )
        .map_err(|error| map_sqlite_error(path, &error.to_string()))?;
    Ok(())
}

/// Looks up a previously verified merchant classification by name.
///
/// # Errors
///
/// Returns [`LeviError::Profile`] if SQLite fails to open or query.
pub fn lookup_merchant_entry(
    path: &Path,
    raw_merchant: &str,
) -> Result<Option<CachedMerchantEntry>> {
    if !path.is_file() {
        return Ok(None);
    }
    let connection = open_merchant_cache(path)?;
    let key = normalize_merchant_key(raw_merchant);
    let record = connection
        .query_row(
            "SELECT normalized_merchant, mcc, category, audit_tier, source_layer, updated_at
             FROM merchants
             WHERE normalized_merchant = ?1",
            params![key],
            |row| {
                Ok(CachedMerchantEntry {
                    normalized_merchant: row.get(0)?,
                    mcc: row.get(1)?,
                    category: row.get(2)?,
                    audit_tier: row.get(3)?,
                    source_layer: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|error| map_sqlite_error(path, &error.to_string()))?;
    Ok(record)
}

/// Lists up to `limit` cached merchant records ordered alphabetically.
///
/// # Errors
///
/// Returns [`LeviError::Profile`] if SQLite fails to open or query.
pub fn list_merchant_entries(path: &Path, limit: usize) -> Result<Vec<CachedMerchantEntry>> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let connection = open_merchant_cache(path)?;
    let mut statement = connection
        .prepare(
            "SELECT normalized_merchant, mcc, category, audit_tier, source_layer, updated_at
             FROM merchants
             ORDER BY normalized_merchant ASC
             LIMIT ?1",
        )
        .map_err(|error| map_sqlite_error(path, &error.to_string()))?;
    let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = statement
        .query_map(params![limit_i64], |row| {
            Ok(CachedMerchantEntry {
                normalized_merchant: row.get(0)?,
                mcc: row.get(1)?,
                category: row.get(2)?,
                audit_tier: row.get(3)?,
                source_layer: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })
        .map_err(|error| map_sqlite_error(path, &error.to_string()))?;

    let mut entries = Vec::new();
    for item in rows {
        entries.push(item.map_err(|error| map_sqlite_error(path, &error.to_string()))?);
    }
    Ok(entries)
}
