//! Tauri v2 IPC commands exposing Wave 3 local storage, PDF/transcript intake,
//! encrypted vault, merchant cache, outbound network log, and XLSX workbook export.

// Tauri v2 IPC handlers require owned arguments for serde deserialization.
#![allow(clippy::needless_pass_by_value)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::str::FromStr;

use levi_core::backfill::{
    self, BackfillCommitSummary, BackfillPlanItem, ConfirmedBackfillItem, LiveYearVaultRecord,
};
use levi_core::first_pass::{self, FirstPassConfig, FirstPassSummary};
use levi_core::ingest::IngestReport;
use levi_core::merchant_cache::{self, CachedMerchantEntry};
use levi_core::models::Transaction;
use levi_core::network_log::{self, NetworkAuditSummary};
use levi_core::passthrough::{
    self, Form1065Input, Form1065Result, Form1120SInput, Form1120SResult,
};
use levi_core::pdf_intake::{self, InboxItemPlan};
use levi_core::pii_vault::{self, PiiVaultData};
use levi_core::profile::WorkspaceLayout;
use levi_core::transcript::{self, IrsTranscriptSummary};
use levi_core::workbook_export;
use levi_core::xlsx_ingest;
use rust_decimal::Decimal;

fn error_string(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Summarizes `_levi/network_log.jsonl` (returns `0 B sent` when missing).
///
/// # Errors
///
/// Returns an error string if an existing log file is unreadable or malformed.
#[tauri::command]
pub fn get_network_audit_summary(root: String) -> Result<NetworkAuditSummary, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    network_log::summarize_network_log(&layout.network_log_path()).map_err(error_string)
}

/// Looks up a previously verified merchant in `_levi/merchant_cache.sqlite`.
///
/// # Errors
///
/// Returns an error string if SQLite fails to open or query.
#[tauri::command]
pub fn lookup_merchant_cache(
    root: String,
    raw_merchant: String,
) -> Result<Option<CachedMerchantEntry>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    merchant_cache::lookup_merchant_entry(&layout.merchant_cache_path(), &raw_merchant)
        .map_err(error_string)
}

/// Inserts or updates a verified merchant entry in `_levi/merchant_cache.sqlite`.
///
/// # Errors
///
/// Returns an error string if SQLite upsert fails.
#[tauri::command]
pub fn upsert_merchant_cache(root: String, entry: CachedMerchantEntry) -> Result<(), String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    merchant_cache::upsert_merchant_entry(&layout.merchant_cache_path(), &entry)
        .map_err(error_string)
}

/// Encrypts and writes taxpayer personal data into `_levi/pii_vault.enc`.
///
/// # Errors
///
/// Returns an error string if passphrase validation, encryption, or disk write fails.
#[tauri::command]
pub fn save_pii_vault(
    root: String,
    vault_data: PiiVaultData,
    passphrase: String,
) -> Result<String, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let vault_path = layout.pii_vault_path();
    pii_vault::save_encrypted_vault(&vault_path, &vault_data, &passphrase).map_err(error_string)?;
    Ok(vault_path.display().to_string())
}

/// Unlocks and decrypts `_levi/pii_vault.enc` strictly in memory.
///
/// # Errors
///
/// Returns an error string if the file is missing, corrupted, or the passphrase is wrong.
#[tauri::command]
pub fn load_pii_vault(root: String, passphrase: String) -> Result<PiiVaultData, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    pii_vault::load_encrypted_vault(&layout.pii_vault_path(), &passphrase).map_err(error_string)
}

/// Scans `<YYYY>/01_inbox/`, extracts text from `.pdf` files, deduplicates via SHA-256,
/// and copies non-duplicate originals into `<YYYY>/02_source_docs/<bucket>/`.
///
/// # Errors
///
/// Returns an error string if inbox scanning or file routing fails.
#[tauri::command]
pub fn scan_and_route_workspace_inbox(
    root: String,
    tax_year: i32,
) -> Result<Vec<InboxItemPlan>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    pdf_intake::scan_and_route_inbox(&layout, tax_year).map_err(error_string)
}

/// Parses raw text extracted from an IRS Return or Account Transcript.
///
/// # Errors
///
/// Returns an error string if the tax year or dollar fields cannot be parsed.
#[tauri::command]
pub fn parse_irs_transcript(raw_text: String) -> Result<IrsTranscriptSummary, String> {
    transcript::parse_irs_transcript_text(&raw_text).map_err(error_string)
}

/// Exports `Books_Workbook.xlsx` and `Tax_Summary.csv` into `<YYYY>/04_audit_binder/`.
///
/// # Errors
///
/// Returns an error string if decimal parsing or workbook/CSV serialization fails.
#[tauri::command]
pub fn export_audit_workbook(
    root: String,
    tax_year: i32,
    report: IngestReport,
    category_totals: BTreeMap<String, String>,
    source_basis: String,
) -> Result<String, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let mut parsed_totals = BTreeMap::new();
    for (category_name, raw_amount) in category_totals {
        let amount = Decimal::from_str(raw_amount.trim())
            .map_err(|error| format!("invalid decimal for '{category_name}': {error}"))?;
        parsed_totals.insert(category_name, amount);
    }
    let workbook_path = layout.audit_workbook_path(tax_year).map_err(error_string)?;
    let summary_csv_path = layout
        .tax_summary_csv_path(tax_year)
        .map_err(error_string)?;
    workbook_export::write_audit_workbook(&workbook_path, tax_year, &report, &parsed_totals)
        .map_err(error_string)?;
    workbook_export::write_tax_summary_csv(
        &summary_csv_path,
        tax_year,
        &parsed_totals,
        &source_basis,
    )
    .map_err(error_string)?;
    Ok(workbook_path.display().to_string())
}

/// Scans real `<root>/<YYYY>/` folders on disk (returns only uploaded/created years).
///
/// # Errors
///
/// Returns an error string if the vault root cannot be read.
#[tauri::command]
pub fn scan_vault_years(root: String) -> Result<Vec<LiveYearVaultRecord>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    backfill::scan_vault_years(&layout).map_err(error_string)
}

/// Creates a clean `<root>/<tax_year>/` directory tree when a user adds a prior year.
///
/// # Errors
///
/// Returns an error string if the year is invalid or directory creation fails.
#[tauri::command]
pub fn create_tax_year_folder(root: String, tax_year: i32) -> Result<String, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    layout.ensure_dirs(tax_year).map_err(error_string)?;
    layout
        .year_dir(tax_year)
        .map(|path| path.display().to_string())
        .map_err(error_string)
}

/// Non-destructively scans user-selected files or folders and returns a proposed backfill plan.
///
/// # Errors
///
/// Returns an error string if any selected path cannot be read.
#[tauri::command]
pub fn plan_backfill_import(
    root: String,
    source_paths: Vec<String>,
) -> Result<Vec<BackfillPlanItem>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let paths: Vec<PathBuf> = source_paths
        .iter()
        .map(|raw| crate::commands::expand_tilde(raw))
        .collect();
    backfill::plan_backfill_import(&layout, &paths).map_err(error_string)
}

/// Copies confirmed backfill files read-only into `<YYYY>/02_source_docs/<bucket>/`
/// and parses IRS transcripts into `<YYYY>/03_working/year_snapshot.json`.
///
/// # Errors
///
/// Returns an error string if any copy or snapshot write fails.
#[tauri::command]
pub fn commit_backfill_import(
    root: String,
    items: Vec<ConfirmedBackfillItem>,
) -> Result<BackfillCommitSummary, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    backfill::commit_backfill_import(&layout, &items).map_err(error_string)
}

/// Parses a local `.xlsx` or `.xls` bookkeeping workbook into exact-`Decimal` transactions.
///
/// # Errors
///
/// Returns an error string if the workbook cannot be opened or contains invalid amounts.
#[tauri::command]
pub fn parse_xlsx_bookkeeping_file(file_path: String) -> Result<Vec<Transaction>, String> {
    let resolved = crate::commands::expand_tilde(&file_path);
    xlsx_ingest::parse_xlsx_workbook(&resolved).map_err(error_string)
}

/// Organizes a messy upload batch into vault folders, extracts box amounts locally,
/// and prepares a first-pass Form 1040 with verified source tags and inline judgment calls.
///
/// # Errors
///
/// Returns an error string if the standard deduction is invalid or any file cannot be read/copied.
#[tauri::command]
pub fn prepare_first_pass_return(
    root: String,
    source_paths: Vec<String>,
    tax_year: i32,
    standard_deduction: String,
    has_dependents_in_profile: bool,
) -> Result<FirstPassSummary, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let paths: Vec<PathBuf> = source_paths
        .iter()
        .map(|raw| crate::commands::expand_tilde(raw))
        .collect();
    let deduction = Decimal::from_str(&standard_deduction)
        .map_err(|err| format!("invalid standard_deduction '{standard_deduction}': {err}"))?;
    let config = FirstPassConfig {
        tax_year,
        standard_deduction: deduction,
        has_dependents_in_profile,
    };
    first_pass::prepare_first_pass_from_paths(&layout, &paths, &config).map_err(error_string)
}

/// Loads a previously persisted `03_working/first_pass_return.json` for `tax_year` if present.
///
/// # Errors
///
/// Returns an error string if the persisted first-pass JSON cannot be read or parsed.
#[tauri::command]
pub fn load_first_pass_return(
    root: String,
    tax_year: i32,
) -> Result<Option<FirstPassSummary>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    first_pass::load_saved_first_pass(&layout, tax_year).map_err(error_string)
}

fn load_or_synthesize_year_snapshot(
    layout: &WorkspaceLayout,
    tax_year: i32,
    is_current: bool,
) -> Result<levi_core::prior_year_diff::YearSnapshot, String> {
    let year_dir = layout.year_dir(tax_year).map_err(error_string)?;
    let snap_path = year_dir.join("03_working").join("year_snapshot.json");
    if snap_path.is_file() {
        let raw = std::fs::read_to_string(&snap_path).map_err(error_string)?;
        return serde_json::from_str(&raw).map_err(error_string);
    }
    let profile = levi_core::profile::load_profile(layout).ok();
    let mut income_forms = std::collections::BTreeSet::new();
    let income_dir = year_dir.join("02_source_docs").join("income_forms");
    if let Ok(entries) = std::fs::read_dir(&income_dir) {
        for entry in entries.flatten() {
            if entry.path().is_file()
                && let Some(name) = entry.file_name().to_str()
            {
                let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
                income_forms.insert(stem.to_ascii_lowercase());
            }
        }
    }
    let (domicile, residence, address) = match profile {
        Some(p) => {
            let res = if is_current {
                p.domicile_state.clone()
            } else {
                p.prior_year_residence_state
                    .clone()
                    .or_else(|| p.domicile_state.clone())
            };
            (p.domicile_state, res, p.mailing_address)
        }
        None => (None, None, None),
    };
    Ok(levi_core::prior_year_diff::YearSnapshot {
        tax_year,
        mailing_address: address,
        domicile_state: domicile,
        residence_state: residence,
        routing_last4: None,
        account_last4: None,
        income_forms,
        category_totals: std::collections::BTreeMap::new(),
        merchant_totals: std::collections::BTreeMap::new(),
        schedule_l_ending: None,
        schedule_l_beginning: None,
        carryforwards_in: std::collections::BTreeMap::new(),
        carryforwards_out: std::collections::BTreeMap::new(),
    })
}

/// Compares two real vault years on disk (`year_snapshot.json` or live `02_source_docs/` files).
///
/// # Errors
///
/// Returns an error string if the tax years are inverted or snapshot files are unreadable.
#[tauri::command]
pub fn compare_vault_years(
    root: String,
    prior_year: i32,
    current_year: i32,
) -> Result<levi_core::prior_year_diff::YearDiffReport, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let prior = load_or_synthesize_year_snapshot(&layout, prior_year, false)?;
    let current = load_or_synthesize_year_snapshot(&layout, current_year, true)?;
    levi_core::prior_year_diff::compare_years(
        &prior,
        &current,
        levi_core::prior_year_diff::DiffThresholds::default(),
    )
    .map_err(error_string)
}

/// Computes a deterministic **Form 1120-S** (S-Corp) return with per-shareholder
/// `Schedule K-1`, `Form 7203` stock basis, `Schedule M-2 (AAA)`, and `Schedule C` comparison.
///
/// # Errors
///
/// Returns an error string if shareholder ownership percentages do not sum to `100%`.
#[tauri::command]
pub fn evaluate_form_1120s(input: Form1120SInput) -> Result<Form1120SResult, String> {
    passthrough::compute_form_1120s(&input).map_err(error_string)
}

/// Computes a deterministic **Form 1065** (Partnership / Multi-Member LLC) return with
/// per-partner `Schedule K-1`, guaranteed payments, and `§704(b)` capital rollforwards.
///
/// # Errors
///
/// Returns an error string if partner profit percentages do not sum to `100%`.
#[tauri::command]
pub fn evaluate_form_1065(input: Form1065Input) -> Result<Form1065Result, String> {
    passthrough::compute_form_1065(&input).map_err(error_string)
}
