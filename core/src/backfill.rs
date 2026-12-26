//! Anytime multi-year vault backfill scanner, read-only copier, and live disk-coverage inspector.
//!
//! Never forces users to import prior years during onboarding: users can drop or select
//! past or current tax files whenever they find them. Originals are copied read-only into
//! `<root>/<YYYY>/02_source_docs/<bucket>/` without moving or mutating source files.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::audit_trail;
use crate::error::{LeviError, Result};
use crate::pdf_intake::{
    DocumentKind, classify_document_text, detect_document_tax_year, extract_pdf_pages,
};
use crate::profile::WorkspaceLayout;
use crate::transcript::parse_irs_transcript_text;
use crate::validation::{DEFAULT_MAX_YEAR, DEFAULT_MIN_YEAR};

const TEXT_PREVIEW_LIMIT: usize = 12_000;

/// Proposed routing entry returned before copying any files during backfill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackfillPlanItem {
    /// Original source path selected by the user (never mutated).
    pub source_path: String,
    /// Base filename.
    pub filename: String,
    /// Lowercase SHA-256 digest of file bytes.
    pub sha256: String,
    /// Detected document category.
    pub kind: DocumentKind,
    /// Destination relative folder inside `02_source_docs/`.
    pub target_subdir: String,
    /// Automatically detected tax year (`None` when ambiguous — UI prompts user).
    pub detected_tax_year: Option<i32>,
    /// `true` when an identical file hash already exists inside the vault or batch.
    pub is_duplicate: bool,
    /// `true` when a PDF has no text layer and requires OCR or manual verification.
    pub needs_manual_entry: bool,
}

/// User-confirmed backfill mapping submitted to [`commit_backfill_import`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmedBackfillItem {
    /// Original source file path on disk.
    pub source_path: String,
    /// Confirmed 4-digit tax year (supports historical returns before 2018).
    pub tax_year: i32,
    /// Confirmed document category.
    pub kind: DocumentKind,
}

/// Result summary after committing confirmed backfill files into the vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackfillCommitSummary {
    /// Number of new files copied read-only into `02_source_docs/`.
    pub files_copied: usize,
    /// Number of duplicate files skipped cleanly.
    pub duplicates_skipped: usize,
    /// Number of IRS transcripts parsed into `03_working/year_snapshot.json`.
    pub transcripts_parsed: usize,
    /// Sorted list of tax years created or updated.
    pub years_touched: Vec<i32>,
}

/// Live disk-backed coverage status matching frontend `CoverageStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultCoverageStatus {
    /// At least one verified artifact exists in this bucket.
    Complete,
    /// Bucket folder exists with partial or work-in-progress content.
    Partial,
    /// No files imported for this bucket yet.
    Missing,
}

/// Real on-disk summary for a single `<root>/<YYYY>/` tax year folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveYearVaultRecord {
    /// Tax year folder integer.
    pub year: i32,
    /// Total files discovered across `02_source_docs/` and `03_working/`.
    pub file_count: usize,
    /// Human-readable summary of files present (e.g., `"4 statements · 2 forms"`).
    pub statement_pattern: String,
    /// Coverage status for bank statements (`02_source_docs/bank_statements/`).
    pub statements_status: VaultCoverageStatus,
    /// Coverage status for bookkeeping spreadsheets (`02_source_docs/books/` or `03_working/`).
    pub books_status: VaultCoverageStatus,
    /// Coverage status for income forms (`02_source_docs/income_forms/`).
    pub forms_status: VaultCoverageStatus,
    /// Coverage status for filed returns (`02_source_docs/prior_year/`).
    pub return_status: VaultCoverageStatus,
    /// Coverage status for parsed IRS transcripts (`03_working/year_snapshot.json`).
    pub transcript_status: VaultCoverageStatus,
    /// Short summary of parsed snapshot/authority state.
    pub authority_docs: String,
    /// Actionable hygiene notes (e.g., unclassified files waiting for review).
    pub hygiene_flags: Vec<String>,
}

fn collect_files_recursive(path: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_file() {
        out.push(path.to_path_buf());
        return Ok(());
    }
    if !path.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(path).map_err(|source| LeviError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    for entry_result in entries {
        let entry = entry_result.map_err(|source| LeviError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let entry_path = entry.path();
        if entry_path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with('.'))
        {
            continue;
        }
        collect_files_recursive(&entry_path, out)?;
    }
    Ok(())
}

fn collect_existing_vault_hashes(layout: &WorkspaceLayout) -> BTreeSet<String> {
    let mut hashes = BTreeSet::new();
    let Ok(entries) = fs::read_dir(&layout.root) else {
        return hashes;
    };
    for entry in entries.flatten() {
        let year_path = entry.path();
        let is_year_dir = year_path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.parse::<i32>().ok())
            .is_some_and(|year| (DEFAULT_MIN_YEAR..=DEFAULT_MAX_YEAR).contains(&year));
        if !is_year_dir || !year_path.is_dir() {
            continue;
        }
        let source_docs = year_path.join("02_source_docs");
        let mut files = Vec::new();
        if collect_files_recursive(&source_docs, &mut files).is_ok() {
            for file in files {
                if let Ok(bytes) = fs::read(&file) {
                    hashes.insert(audit_trail::sha256_hex(&bytes));
                }
            }
        }
    }
    hashes
}

fn extract_text_preview(path: &Path, bytes: &[u8]) -> String {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map_or_default(str::to_ascii_lowercase);
    if extension == "pdf" {
        return extract_pdf_pages(path).map_or_default(|pages| {
            pages
                .into_iter()
                .map(|page| page.text)
                .collect::<Vec<String>>()
                .join("\n")
                .chars()
                .take(TEXT_PREVIEW_LIMIT)
                .collect()
        });
    }
    if extension == "xlsx" || extension == "xls" {
        return String::from("bookkeeping workbook");
    }
    String::from_utf8_lossy(bytes)
        .chars()
        .take(TEXT_PREVIEW_LIMIT)
        .collect()
}

/// Scans user-selected files or directories and builds a non-destructive backfill plan.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if a selected file or directory cannot be read.
pub fn plan_backfill_import(
    layout: &WorkspaceLayout,
    source_paths: &[PathBuf],
) -> Result<Vec<BackfillPlanItem>> {
    let mut candidate_files = Vec::new();
    for source_path in source_paths {
        collect_files_recursive(source_path, &mut candidate_files)?;
    }
    candidate_files.sort();

    let mut seen_hashes = collect_existing_vault_hashes(layout);
    let mut plans = Vec::with_capacity(candidate_files.len());

    for file_path in candidate_files {
        let filename = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document")
            .to_owned();
        let bytes = fs::read(&file_path).map_err(|source| LeviError::Io {
            path: file_path.clone(),
            source,
        })?;
        let sha256 = audit_trail::sha256_hex(&bytes);
        let is_duplicate = !seen_hashes.insert(sha256.clone());
        let text_preview = extract_text_preview(&file_path, &bytes);
        let (kind, _confidence) = classify_document_text(&filename, &text_preview);
        let path_hint = file_path.to_string_lossy();
        let detected_tax_year = detect_document_tax_year(&path_hint, &text_preview);
        let is_pdf = file_path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"));
        let needs_manual_entry = is_pdf && text_preview.trim().is_empty();

        plans.push(BackfillPlanItem {
            source_path: file_path.display().to_string(),
            filename,
            sha256,
            kind,
            target_subdir: kind.target_subdir().to_owned(),
            detected_tax_year,
            is_duplicate,
            needs_manual_entry,
        });
    }

    Ok(plans)
}

/// Copies confirmed backfill files read-only into `<YYYY>/02_source_docs/<bucket>/`
/// and parses any IRS transcripts into `<YYYY>/03_working/year_snapshot.json`.
///
/// # Errors
///
/// Returns [`LeviError::Profile`] if a confirmed year is out of range, or [`LeviError::Io`] on I/O failure.
pub fn commit_backfill_import(
    layout: &WorkspaceLayout,
    confirmed_items: &[ConfirmedBackfillItem],
) -> Result<BackfillCommitSummary> {
    let mut existing_hashes = collect_existing_vault_hashes(layout);
    let mut files_copied = 0_usize;
    let mut duplicates_skipped = 0_usize;
    let mut transcripts_parsed = 0_usize;
    let mut years_touched = BTreeSet::new();

    for item in confirmed_items {
        layout.ensure_dirs(item.tax_year)?;
        let source_path = Path::new(&item.source_path);
        let bytes = fs::read(source_path).map_err(|source| LeviError::Io {
            path: source_path.to_path_buf(),
            source,
        })?;
        let digest = audit_trail::sha256_hex(&bytes);
        if !existing_hashes.insert(digest) {
            duplicates_skipped += 1;
            continue;
        }

        let year_dir = layout.year_dir(item.tax_year)?;
        let target_dir = year_dir
            .join("02_source_docs")
            .join(item.kind.target_subdir());
        fs::create_dir_all(&target_dir).map_err(|source| LeviError::Io {
            path: target_dir.clone(),
            source,
        })?;

        let filename = source_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document");
        let mut destination = target_dir.join(filename);
        if destination.exists() {
            let stem = source_path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("document");
            let ext = source_path
                .extension()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            let suffix = &audit_trail::sha256_hex(&bytes)[..6];
            let unique_name = if ext.is_empty() {
                format!("{stem}_{suffix}")
            } else {
                format!("{stem}_{suffix}.{ext}")
            };
            destination = target_dir.join(unique_name);
        }

        fs::copy(source_path, &destination).map_err(|source| LeviError::Io {
            path: destination.clone(),
            source,
        })?;
        files_copied += 1;
        years_touched.insert(item.tax_year);

        if matches!(item.kind, DocumentKind::PriorYearOrTranscript) {
            let text_preview = extract_text_preview(source_path, &bytes);
            if let Ok(summary) = parse_irs_transcript_text(&text_preview) {
                let snapshot = summary.to_year_snapshot();
                let snapshot_path = year_dir.join("03_working").join("year_snapshot.json");
                let json = serde_json::to_string_pretty(&snapshot).map_err(|error| {
                    LeviError::Profile(format!("failed to serialize year snapshot: {error}"))
                })?;
                fs::write(&snapshot_path, json.as_bytes()).map_err(|source| LeviError::Io {
                    path: snapshot_path,
                    source,
                })?;
                transcripts_parsed += 1;
            }
        }
    }

    Ok(BackfillCommitSummary {
        files_copied,
        duplicates_skipped,
        transcripts_parsed,
        years_touched: years_touched.into_iter().collect(),
    })
}

fn count_files_in_dir(dir: &Path) -> usize {
    let mut files = Vec::new();
    if collect_files_recursive(dir, &mut files).is_ok() {
        files.len()
    } else {
        0
    }
}

fn summarize_year_dir(year: i32, year_path: &Path) -> LiveYearVaultRecord {
    let docs_root = year_path.join("02_source_docs");
    let working_root = year_path.join("03_working");

    let statements_count = count_files_in_dir(&docs_root.join("bank_statements"));
    let books_count = count_files_in_dir(&docs_root.join("books"))
        + usize::from(working_root.join("ledger_verified.csv").is_file());
    let forms_count = count_files_in_dir(&docs_root.join("income_forms"));
    let prior_return_count = count_files_in_dir(&docs_root.join("prior_year"));
    let receipts_count = count_files_in_dir(&docs_root.join("receipts"));
    let unclassified_count = count_files_in_dir(&docs_root.join("unclassified"));
    let has_transcript_snapshot = working_root.join("year_snapshot.json").is_file();

    let total_files = statements_count
        + books_count
        + forms_count
        + prior_return_count
        + receipts_count
        + unclassified_count;

    let presence = |count: usize| -> VaultCoverageStatus {
        if count > 0 {
            VaultCoverageStatus::Complete
        } else {
            VaultCoverageStatus::Missing
        }
    };
    let transcript_status = if has_transcript_snapshot {
        VaultCoverageStatus::Complete
    } else if prior_return_count > 0 {
        VaultCoverageStatus::Partial
    } else {
        VaultCoverageStatus::Missing
    };

    let mut hygiene_flags = Vec::new();
    if unclassified_count > 0 {
        hygiene_flags.push(format!(
            "{unclassified_count} unclassified file(s) need category confirmation."
        ));
    }

    let statement_pattern = if total_files == 0 {
        "Empty folder — drop statements or prior returns anytime".to_owned()
    } else {
        format!(
            "{statements_count} stmt · {books_count} books · {forms_count} forms · {prior_return_count} returns"
        )
    };
    let authority_docs = if has_transcript_snapshot {
        "IRS transcript snapshot parsed".to_owned()
    } else if prior_return_count > 0 {
        "Prior return archived".to_owned()
    } else {
        "None uploaded yet".to_owned()
    };

    LiveYearVaultRecord {
        year,
        file_count: total_files,
        statement_pattern,
        statements_status: presence(statements_count),
        books_status: presence(books_count),
        forms_status: presence(forms_count),
        return_status: presence(prior_return_count),
        transcript_status,
        authority_docs,
        hygiene_flags,
    }
}

/// Scans `<root>/<YYYY>/` directories on disk and returns live coverage strictly for
/// years that actually exist in the user's vault (never fabricating empty dummy years).
///
/// # Errors
///
/// Returns [`LeviError::Io`] if the vault root directory cannot be read.
pub fn scan_vault_years(layout: &WorkspaceLayout) -> Result<Vec<LiveYearVaultRecord>> {
    if !layout.root.is_dir() {
        return Ok(Vec::new());
    }

    let mut year_dirs: BTreeMap<i32, PathBuf> = BTreeMap::new();
    let entries = fs::read_dir(&layout.root).map_err(|source| LeviError::Io {
        path: layout.root.clone(),
        source,
    })?;
    for entry_result in entries {
        let entry = entry_result.map_err(|source| LeviError::Io {
            path: layout.root.clone(),
            source,
        })?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if let Some(year) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.parse::<i32>().ok())
            && (DEFAULT_MIN_YEAR..=DEFAULT_MAX_YEAR).contains(&year)
        {
            year_dirs.insert(year, path);
        }
    }

    Ok(year_dirs
        .iter()
        .map(|(&year, year_path)| summarize_year_dir(year, year_path))
        .collect())
}
