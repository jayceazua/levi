//! Additional Tauri v2 IPC commands connecting `rules`, `form_graph`, `audit_trail`,
//! `carryforward`, `classifier_memory`, and `pdf_intake` directly to the UI.

// Tauri v2 IPC handlers require owned arguments for serde deserialization.
#![allow(clippy::needless_pass_by_value)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use levi_core::audit_trail::{self, AuditEvent, ReturnStatus};
use levi_core::carryforward::{self, CarryforwardLedger};
use levi_core::classifier_memory;
use levi_core::form_graph::{self, FormEvalResult, FormPack};
use levi_core::ingest;
use levi_core::pdf_intake::{self, InboxItemPlan};
use levi_core::profile::{FilingStatus, WorkspaceLayout};
use levi_core::rules::{self, IrcProvision, MileageRatePeriod, ProvisionOverride, RuleChange};
use levi_core::validation;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::commands::resolve_rules_dir;

const AUDIT_BINDER_DIRNAME: &str = "04_audit_binder";
const AUDIT_LOG_FILENAME: &str = "audit_log.jsonl";
const CARRYFORWARDS_FILENAME: &str = "carryforwards.json";

/// Serializable summary of a resolved tax-year rule pack plus year-filtered IRC provisions.
#[derive(Debug, Clone, Serialize)]
pub struct RulePackBundleResponse {
    /// Four-digit federal tax year.
    pub tax_year: i32,
    /// Shared baseline identifier when inherited (e.g., `"common/federal_baseline"`).
    pub extends: Option<String>,
    /// Pack verification status (`"draft"` vs. `"final"`).
    pub status: String,
    /// Merged official IRS/SSA source citations.
    pub sources: Vec<String>,
    /// Exact standard deduction strings keyed by filing status.
    pub standard_deduction: BTreeMap<FilingStatus, String>,
    /// Default/Jan 1 business standard mileage rate.
    pub standard_mileage_rate_business: String,
    /// Optional effective-date splits for mid-year mileage rate changes.
    pub mileage_rate_periods: Vec<MileageRatePeriod>,
    /// Social Security wage base cap as an exact decimal string.
    pub social_security_wage_base: String,
    /// Schedule C line mapping inherited from `common/federal_baseline.json`.
    pub schedule_c_lines: BTreeMap<String, String>,
    /// Year-specific statutory notes/exceptions.
    pub provision_overrides: Vec<ProvisionOverride>,
    /// Canonical lowercase hex SHA-256 digest of the merged pack.
    pub resolved_sha256: String,
    /// Core IRC provisions whose `effective_window` overlaps `tax_year`.
    pub irc_provisions: Vec<IrcProvision>,
}

/// Year-over-year diff summary comparing two resolved federal rule packs.
#[derive(Debug, Clone, Serialize)]
pub struct RuleDiffResponse {
    /// Baseline tax year.
    pub prior_year: i32,
    /// Target tax year.
    pub current_year: i32,
    /// Canonical SHA-256 digest of the baseline pack.
    pub prior_sha256: String,
    /// Canonical SHA-256 digest of the target pack.
    pub current_sha256: String,
    /// Changed fields only (unchanged inherited baseline fields are omitted).
    pub changes: Vec<RuleChange>,
}

/// Audit sign-off history plus hash-validated effective binder status.
#[derive(Debug, Clone, Serialize)]
pub struct AuditSignOffState {
    /// Effective status computed against `current_input_sha256`.
    pub effective_status: ReturnStatus,
    /// Append-only sign-off events stored in `audit_log.jsonl`.
    pub events: Vec<AuditEvent>,
}

/// Inbox document input for deterministic PDF/scan routing and deduplication.
#[derive(Debug, Clone, Deserialize)]
pub struct PdfInboxItemInput {
    /// Original filename of the dropped document.
    pub filename: String,
    /// Extracted UTF-8 text (empty for image-only scans).
    pub extracted_text: String,
}

/// Key/value pair written to an ISO 19444-1 XFDF prefill file.
#[derive(Debug, Clone, Deserialize)]
pub struct XfdfFieldInput {
    /// IRS `AcroForm` field name.
    pub name: String,
    /// Exact formatted value string.
    pub value: String,
}

fn error_string(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Loads a resolved federal rule pack plus year-filtered IRC provisions from `rules/`.
///
/// # Errors
///
/// Returns a readable error string if `rules/` cannot be located or the pack fails validation.
#[tauri::command]
pub fn load_rule_pack_bundle(
    tax_year: i32,
    rules_dir: Option<String>,
) -> Result<RulePackBundleResponse, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let rule_pack = rules::load_rule_pack(&rules_directory, tax_year).map_err(error_string)?;
    let irc_provisions =
        rules::load_irc_provisions(&rules_directory, tax_year).map_err(error_string)?;
    let standard_deduction = rule_pack
        .standard_deduction
        .into_iter()
        .map(|(filing_status, amount)| (filing_status, amount.to_string()))
        .collect();

    Ok(RulePackBundleResponse {
        tax_year: rule_pack.tax_year,
        extends: rule_pack.extends,
        status: rule_pack.status,
        sources: rule_pack.sources,
        standard_deduction,
        standard_mileage_rate_business: rule_pack.standard_mileage_rate_business.to_string(),
        mileage_rate_periods: rule_pack.mileage_rate_periods,
        social_security_wage_base: rule_pack
            .self_employment
            .social_security_wage_base
            .to_string(),
        schedule_c_lines: rule_pack.schedule_c_lines,
        provision_overrides: rule_pack.provision_overrides,
        resolved_sha256: rule_pack.resolved_sha256,
        irc_provisions,
    })
}

/// Computes deterministic differences between two resolved tax-year rule packs.
///
/// # Errors
///
/// Returns a readable error string if either pack cannot be loaded.
#[tauri::command]
pub fn diff_rule_packs(
    prior_year: i32,
    current_year: i32,
    rules_dir: Option<String>,
) -> Result<RuleDiffResponse, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let prior_pack = rules::load_rule_pack(&rules_directory, prior_year).map_err(error_string)?;
    let current_pack =
        rules::load_rule_pack(&rules_directory, current_year).map_err(error_string)?;
    let changes = rules::diff_rule_packs(&prior_pack, &current_pack);

    Ok(RuleDiffResponse {
        prior_year,
        current_year,
        prior_sha256: prior_pack.resolved_sha256,
        current_sha256: current_pack.resolved_sha256,
        changes,
    })
}

/// Evaluates a declarative IRS form pack under `rules/forms/` with exact decimal inputs.
///
/// # Errors
///
/// Returns a readable error string if the form pack path escapes `rules/`, fails to parse,
/// or any formula input is invalid.
#[tauri::command]
pub fn evaluate_form_pack(
    form_pack_file: String,
    inputs: BTreeMap<String, String>,
    rules_dir: Option<String>,
) -> Result<FormEvalResult, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let forms_directory = rules_directory.join("forms");
    let form_pack_path = validation::resolve_contained_path(
        &forms_directory,
        &form_pack_file,
        levi_core::error::LeviError::FormGraph,
    )
    .map_err(error_string)?;
    let raw_pack = validation::read_text(&form_pack_path).map_err(error_string)?;
    let form_pack: FormPack = serde_json::from_str(&raw_pack).map_err(error_string)?;
    let mut decimal_inputs: BTreeMap<String, Decimal> = BTreeMap::new();
    for (node_key, raw_amount) in inputs {
        let parsed_amount =
            ingest::parse_decimal_amount(&raw_amount, &node_key).map_err(error_string)?;
        decimal_inputs.insert(node_key, parsed_amount);
    }

    form_graph::evaluate_form_pack(&form_pack, &decimal_inputs).map_err(error_string)
}

/// Reads `<root>/<tax_year>/04_audit_binder/audit_log.jsonl` and returns effective sign-off status.
///
/// # Errors
///
/// Returns a readable error string if the log file exists but is malformed.
#[tauri::command]
pub fn load_audit_sign_offs(
    root: String,
    tax_year: i32,
    current_input_sha256: String,
) -> Result<AuditSignOffState, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let log_path = layout
        .year_dir(tax_year)
        .map_err(error_string)?
        .join(AUDIT_BINDER_DIRNAME)
        .join(AUDIT_LOG_FILENAME);
    let events = audit_trail::load_audit_log(&log_path).map_err(error_string)?;
    let effective_status = audit_trail::effective_status(&events, &current_input_sha256);

    Ok(AuditSignOffState {
        effective_status,
        events,
    })
}

/// Appends a hash-locked sign-off event to `<root>/<tax_year>/04_audit_binder/audit_log.jsonl`.
///
/// # Errors
///
/// Returns a readable error string if transition guards (`Reviewed` before `Approved`)
/// or digest checks fail.
#[tauri::command]
pub fn record_audit_sign_off(root: String, event: AuditEvent) -> Result<AuditSignOffState, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let log_path = layout
        .year_dir(event.tax_year)
        .map_err(error_string)?
        .join(AUDIT_BINDER_DIRNAME)
        .join(AUDIT_LOG_FILENAME);
    let events = audit_trail::record_sign_off(&log_path, &event).map_err(error_string)?;
    let effective_status = audit_trail::effective_status(&events, &event.input_sha256);

    Ok(AuditSignOffState {
        effective_status,
        events,
    })
}

/// Loads `_levi/carryforwards.json` from a user workspace (returns empty ledger when absent).
///
/// # Errors
///
/// Returns a readable error string if the carryforward file exists but fails parsing.
#[tauri::command]
pub fn load_carryforward_ledger(root: String) -> Result<CarryforwardLedger, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let ledger_path = layout.meta_dir().join(CARRYFORWARDS_FILENAME);
    if !ledger_path.is_file() {
        return Ok(CarryforwardLedger {
            schema_version: 1,
            through_tax_year: 0,
            balances: BTreeMap::new(),
            shareholder_basis: Vec::new(),
            fixed_assets: Vec::new(),
        });
    }
    carryforward::load_carryforwards(&ledger_path).map_err(error_string)
}

/// Atomically persists `_levi/carryforwards.json` inside the user's workspace root.
///
/// # Errors
///
/// Returns a readable error string if serialization or atomic file write fails.
#[tauri::command]
pub fn save_carryforward_ledger(
    root: String,
    ledger: CarryforwardLedger,
) -> Result<String, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let ledger_path = layout.meta_dir().join(CARRYFORWARDS_FILENAME);
    carryforward::save_carryforwards(&ledger_path, &ledger).map_err(error_string)?;
    Ok(ledger_path.display().to_string())
}

/// Loads standing classification policies from `_levi/classifier_data.md`.
///
/// # Errors
///
/// Returns a readable error string if the file exists and cannot be read.
#[tauri::command]
pub fn load_classifier_policies(root: String) -> Result<Vec<String>, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let memory_path = layout.classifier_memory_path();
    if !memory_path.is_file() {
        return Ok(Vec::new());
    }
    classifier_memory::load_standing_policies(&memory_path).map_err(error_string)
}

/// Routes and deduplicates PDF/doc inbox items locally using `pdf_intake`.
#[tauri::command]
#[must_use]
pub fn plan_pdf_inbox(
    items: Vec<PdfInboxItemInput>,
    already_seen_hashes: Vec<String>,
) -> Vec<InboxItemPlan> {
    let seen_set: BTreeSet<String> = already_seen_hashes.into_iter().collect();
    let borrowed_items: Vec<(&str, &[u8], &str)> = items
        .iter()
        .map(|item| {
            (
                item.filename.as_str(),
                item.extracted_text.as_bytes(),
                item.extracted_text.as_str(),
            )
        })
        .collect();
    pdf_intake::plan_inbox_routing(&borrowed_items, &seen_set)
}

/// Writes an escaped ISO 19444-1 XFDF prefill file inside `<root>/<tax_year>/04_audit_binder/`.
///
/// # Errors
///
/// Returns a readable error string if `output_filename` escapes the audit binder directory
/// or writing fails.
#[tauri::command]
pub fn export_xfdf_binder_prefill(
    root: String,
    tax_year: i32,
    output_filename: String,
    pdf_href: String,
    fields: Vec<XfdfFieldInput>,
) -> Result<String, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let binder_directory = layout
        .year_dir(tax_year)
        .map_err(error_string)?
        .join(AUDIT_BINDER_DIRNAME);
    let output_path = validation::resolve_contained_path(
        &binder_directory,
        &output_filename,
        levi_core::error::LeviError::Pdf,
    )
    .map_err(error_string)?;
    let field_pairs: Vec<(String, String)> = fields
        .into_iter()
        .map(|field| (field.name, field.value))
        .collect();
    pdf_intake::write_xfdf_prefill(&output_path, &pdf_href, &field_pairs).map_err(error_string)?;
    Ok(output_path.display().to_string())
}

/// Fills a user-supplied local blank IRS `AcroForm` PDF template into `04_audit_binder/`.
///
/// # Errors
///
/// Returns a readable error string if `template_path` cannot be read, `output_filename`
/// escapes the audit binder directory, or saving fails.
#[tauri::command]
pub fn fill_irs_pdf_form(
    root: String,
    tax_year: i32,
    template_path: String,
    output_filename: String,
    fields: Vec<XfdfFieldInput>,
) -> Result<levi_core::pdf_fill::PdfFillSummary, String> {
    let layout = WorkspaceLayout::new(crate::commands::expand_tilde(&root));
    let binder_directory = layout
        .year_dir(tax_year)
        .map_err(error_string)?
        .join(AUDIT_BINDER_DIRNAME);
    let output_path = validation::resolve_contained_path(
        &binder_directory,
        &output_filename,
        levi_core::error::LeviError::Pdf,
    )
    .map_err(error_string)?;
    let field_map: std::collections::BTreeMap<String, String> = fields
        .into_iter()
        .map(|field| (field.name, field.value))
        .collect();
    let resolved_template = crate::commands::expand_tilde(&template_path);
    levi_core::pdf_fill::fill_acroform_pdf(&resolved_template, &output_path, &field_map)
        .map_err(error_string)
}

/// Computes lowercase hex SHA-256 of UTF-8 text using `levi_core::validation::sha256_hex`.
#[tauri::command]
#[must_use]
pub fn compute_sha256_hex(text: String) -> String {
    validation::sha256_hex(text.as_bytes())
}

/// Runs a local K-fold Super Learner + verifier-gated RSI cycle against `<root>/_levi/`.
///
/// # Errors
///
/// Returns a readable error string if probabilities/thresholds are invalid or persistence fails.
#[tauri::command]
pub fn run_rsi_cycle(
    root: String,
    request: levi_core::rsi::RsiCycleRequest,
) -> Result<levi_core::rsi::RsiCycleReport, String> {
    let resolved = crate::commands::expand_tilde(&root);
    levi_core::rsi::run_rsi_cycle(&resolved, &request).map_err(error_string)
}

/// Loads persisted Super Learner weights and latest RSI cycle summary from `<root>/_levi/rsi_state.json`.
///
/// # Errors
///
/// Returns a readable error string if the persisted state file is malformed.
#[tauri::command]
pub fn load_rsi_state(root: String) -> Result<Option<levi_core::rsi::RsiPersistedState>, String> {
    let resolved = crate::commands::expand_tilde(&root);
    levi_core::rsi::load_rsi_state(&resolved).map_err(error_string)
}

/// Rolls back all vendor knowledge nodes promoted during `cycle_id` and rebuilds `index.md`.
///
/// # Errors
///
/// Returns a readable error string if `cycle_id` is unknown or rollback IO fails.
#[tauri::command]
pub fn rollback_rsi_cycle(root: String, cycle_id: String) -> Result<usize, String> {
    let resolved = crate::commands::expand_tilde(&root);
    levi_core::rsi::rollback_rsi_cycle(&resolved, &cycle_id).map_err(error_string)
}

/// Runs a year-scoped, IRC-cited tax research query with fail-closed PII scrubbing
/// and primary-authority citation verification (`0` outbound bytes in local mode).
///
/// # Errors
///
/// Returns a readable error string if `rules/` cannot be resolved, the prompt is
/// empty, or citation verification fails.
#[tauri::command]
pub fn run_tax_research(
    workspace_root: Option<String>,
    rules_dir: Option<String>,
    request: levi_core::research::TaxResearchRequest,
) -> Result<levi_core::research::TaxResearchAnswer, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let root_path = workspace_root
        .as_deref()
        .filter(|path| !path.trim().is_empty())
        .map(Path::new);
    levi_core::research::run_tax_research(&rules_directory, root_path, &request)
        .map_err(error_string)
}
