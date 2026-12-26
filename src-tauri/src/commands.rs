//! Typed Tauri v2 IPC commands delegating directly to `levi_core`.

// Tauri v2 IPC handlers require owned arguments for serde deserialization.
#![allow(clippy::needless_pass_by_value)]

use std::path::PathBuf;

use levi_core::classifier_memory;
use levi_core::ingest::{self, IngestReport};
use levi_core::ledger::{self, JournalEntryInput, LedgerAccountDef, LedgerReport};
use levi_core::profile::{self, UserProfile, WorkspaceLayout};
use serde::{Deserialize, Serialize};

/// Statement file contents submitted across Tauri IPC from the local UI.
#[derive(Debug, Clone, Deserialize)]
pub struct StatementInput {
    /// Filename (used for format detection and transaction provenance).
    pub source_file: String,
    /// Raw UTF-8 CSV, OFX, or QFX statement contents.
    pub content: String,
}

/// Summary returned after initializing a user-selected Levi storage root.
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceInitResponse {
    /// Path to `_levi/profile.json`.
    pub profile_path: String,
    /// Path to `_levi/classifier_data.md`.
    pub classifier_memory_path: String,
    /// Path to `_levi/knowledge/`.
    pub knowledge_dir: String,
    /// IRS forms activated by the onboarding answers.
    pub active_forms: Vec<&'static str>,
    /// Non-fatal scope notices for complex items (e.g., S-Corp or crypto).
    pub scope_warnings: Vec<&'static str>,
}

/// Initializes `_levi/` and `<tax_year>/` folders and persists `profile.json`.
///
/// # Errors
///
/// Returns a readable error string if directory creation, validation, or atomic
/// file writes fail.
#[tauri::command]
pub fn init_workspace(
    root: String,
    tax_year: i32,
    user_profile: UserProfile,
) -> Result<WorkspaceInitResponse, String> {
    let layout = WorkspaceLayout::new(expand_tilde(&root));
    layout
        .ensure_dirs(tax_year)
        .map_err(|error| error.to_string())?;
    let profile_path =
        profile::save_profile(&layout, &user_profile).map_err(|error| error.to_string())?;
    let memory_path = layout.classifier_memory_path();
    classifier_memory::ensure_classifier_memory(&memory_path, &user_profile)
        .map_err(|error| error.to_string())?;
    let knowledge_dir = layout.knowledge_dir();
    levi_core::knowledge_graph::ensure_knowledge_vault(&knowledge_dir, &user_profile)
        .map_err(|error| error.to_string())?;

    Ok(WorkspaceInitResponse {
        profile_path: profile_path.display().to_string(),
        classifier_memory_path: memory_path.display().to_string(),
        knowledge_dir: knowledge_dir.display().to_string(),
        active_forms: user_profile.active_forms(),
        scope_warnings: user_profile.scope_warnings(),
    })
}

/// Loads `_levi/profile.json` from a user-selected workspace root.
///
/// # Errors
///
/// Returns a readable error string if the profile is missing or invalid.
#[tauri::command]
pub fn load_workspace_profile(root: String) -> Result<UserProfile, String> {
    let layout = WorkspaceLayout::new(expand_tilde(&root));
    profile::load_profile(&layout).map_err(|error| error.to_string())
}

/// Parses, deduplicates, and `$0.00`-reconciles CSV, OFX, QFX, QIF, MT940, or CAMT.053 statements locally.
///
/// Balances are transmitted as exact decimal strings rather than JS floats.
///
/// # Errors
///
/// Returns a readable error string if balances or any statement fail parsing.
#[tauri::command]
pub fn ingest_statements(
    beginning_balance: String,
    statement_ending_balance: String,
    files: Vec<StatementInput>,
) -> Result<IngestReport, String> {
    if files.is_empty() {
        return Err("provide at least one CSV, OFX, QFX, QIF, MT940, or CAMT.053 statement".into());
    }
    let beginning = ingest::parse_decimal_amount(&beginning_balance, "beginning_balance")
        .map_err(|error| error.to_string())?;
    let ending =
        ingest::parse_decimal_amount(&statement_ending_balance, "statement_ending_balance")
            .map_err(|error| error.to_string())?;

    let mut all_transactions = Vec::new();
    for file in files {
        let transactions = levi_core::statement_formats::parse_any_statement_bytes(
            &file.source_file,
            file.content.as_bytes(),
        )
        .map_err(|error| error.to_string())?;
        all_transactions.extend(transactions);
    }

    Ok(ingest::ingest_and_reconcile(
        beginning,
        ending,
        all_transactions,
    ))
}

/// Validates double-entry journal entries and returns trial balance, `Schedule L`, and P&L.
///
/// # Errors
///
/// Returns a readable error string if accounts, dates, or balancing checks fail.
#[tauri::command]
pub fn compute_ledger_report(
    start_date: String,
    as_of_date: String,
    accounts: Vec<LedgerAccountDef>,
    entries: Vec<JournalEntryInput>,
) -> Result<LedgerReport, String> {
    ledger::compute_ledger_report(&start_date, &as_of_date, &accounts, &entries)
        .map_err(|error| error.to_string())
}

/// Validates a `ChainOfEvidence` packet through Layer 1 routing, Layer 2 schema
/// checks, and optional Layer 3 adversarial peer-review objections.
///
/// # Errors
///
/// Returns a readable error string if probability thresholds or inputs are invalid.
#[tauri::command]
pub fn evaluate_evidence_packet(
    packet: levi_core::decision::ChainOfEvidence,
    for_filing: bool,
    thresholds: Option<levi_core::decision::ThresholdConfig>,
    critique: Option<levi_core::decision::PeerReviewCritique>,
) -> Result<levi_core::decision::VerificationReport, String> {
    let threshold_config = thresholds.unwrap_or_default();
    levi_core::decision::evaluate_evidence_packet(
        &packet,
        for_filing,
        &threshold_config,
        critique.as_ref(),
    )
    .map_err(|error| error.to_string())
}

/// Snapshot returned when loading `_levi/knowledge/` over Tauri IPC.
#[derive(Debug, Clone, Serialize)]
pub struct KnowledgeGraphSnapshot {
    /// Indexed Markdown nodes.
    pub nodes: Vec<levi_core::knowledge_graph::KnowledgeNode>,
    /// Summary counts and estimated local token savings.
    pub stats: levi_core::knowledge_graph::KnowledgeStats,
    /// Dangling-link and year-mismatch warnings.
    pub warnings: Vec<levi_core::knowledge_graph::GraphWarning>,
}

/// Compares two tax-year snapshots using exact decimal arithmetic (`FR-8`).
///
/// # Errors
///
/// Returns a readable error string if years or thresholds are invalid.
#[tauri::command]
pub fn diff_tax_years(
    prior: levi_core::prior_year_diff::YearSnapshot,
    current: levi_core::prior_year_diff::YearSnapshot,
    thresholds: Option<levi_core::prior_year_diff::DiffThresholds>,
) -> Result<levi_core::prior_year_diff::YearDiffReport, String> {
    levi_core::prior_year_diff::compare_years(&prior, &current, thresholds.unwrap_or_default())
        .map_err(|error| error.to_string())
}

/// Loads `_levi/knowledge/` Markdown nodes, stats, and year-freshness warnings.
///
/// # Errors
///
/// Returns a readable error string if parsing or reading fails.
#[tauri::command]
pub fn load_knowledge_graph(
    root: String,
    active_tax_year: Option<i32>,
) -> Result<KnowledgeGraphSnapshot, String> {
    let layout = WorkspaceLayout::new(expand_tilde(&root));
    let graph =
        levi_core::knowledge_graph::load_knowledge_graph(&layout.knowledge_dir(), active_tax_year)
            .map_err(|error| error.to_string())?;
    Ok(KnowledgeGraphSnapshot {
        nodes: graph.nodes().values().cloned().collect(),
        stats: graph.stats(),
        warnings: graph.warnings().to_vec(),
    })
}

/// Persists a user-edited or confirmed merchant/policy node atomically.
///
/// # Errors
///
/// Returns a readable error string if validation or atomic file write fails.
#[tauri::command]
pub fn save_knowledge_node(
    root: String,
    node: levi_core::knowledge_graph::KnowledgeNode,
) -> Result<String, String> {
    let layout = WorkspaceLayout::new(expand_tilde(&root));
    let written = levi_core::knowledge_graph::record_correction(&layout.knowledge_dir(), &node)
        .map_err(|error| error.to_string())?;
    Ok(written.display().to_string())
}

/// Evaluates rolling economic nexus status and separates marketplace vs. direct sales.
///
/// # Errors
///
/// Returns a readable error string if any order contains invalid amounts or state codes.
#[tauri::command]
pub fn evaluate_sales_tax_nexus(
    orders: Vec<levi_core::sales_tax::SalesOrder>,
    rules: Vec<levi_core::sales_tax::StateNexusRule>,
) -> Result<Vec<levi_core::sales_tax::StateNexusSummary>, String> {
    levi_core::sales_tax::evaluate_nexus(&orders, &rules).map_err(|error| error.to_string())
}

static RESOURCE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Stores Tauri's runtime resource directory during app setup so bundled rule packs
/// resolve reliably on macOS (`.app/Contents/Resources/_up_/rules`), Windows, and Linux.
pub(crate) fn register_resource_dir(directory: PathBuf) {
    let _ = RESOURCE_DIR.set(directory);
}

/// Expands a leading `~` or `~/` to the current user's home directory without regex.
#[must_use]
pub fn expand_tilde(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    if let Some(home_dir) = home {
        if trimmed == "~" {
            return PathBuf::from(home_dir);
        }
        if let Some(rest) = trimmed
            .strip_prefix("~/")
            .or_else(|| trimmed.strip_prefix("~\\"))
        {
            return PathBuf::from(home_dir).join(rest);
        }
    }
    PathBuf::from(trimmed)
}

pub(crate) fn resolve_rules_dir(explicit: Option<String>) -> Result<PathBuf, String> {
    if let Some(raw_path) = explicit {
        let candidate = expand_tilde(&raw_path);
        if candidate.is_dir() {
            return Ok(candidate);
        }
        return Err(format!(
            "rules directory not found: {}",
            candidate.display()
        ));
    }

    let mut candidates = Vec::new();
    if let Some(res_dir) = RESOURCE_DIR.get() {
        candidates.push(res_dir.join("_up_").join("rules"));
        candidates.push(res_dir.join("rules"));
    }
    if let Ok(executable_path) = std::env::current_exe()
        && let Some(executable_directory) = executable_path.parent()
    {
        candidates.push(executable_directory.join("_up_").join("rules"));
        candidates.push(executable_directory.join("rules"));
        candidates.push(executable_directory.join("../Resources/_up_/rules"));
        candidates.push(executable_directory.join("../Resources/rules"));
        candidates.push(executable_directory.join("../resources/_up_/rules"));
        candidates.push(executable_directory.join("../resources/rules"));
    }
    candidates.push(PathBuf::from("rules"));
    candidates.push(PathBuf::from("../rules"));

    candidates
        .into_iter()
        .find(|directory| directory.is_dir())
        .ok_or_else(|| "could not locate rules/ directory".into())
}

/// Estimates federal income tax and refund/owed using verified `2018–2026` brackets.
///
/// Amounts are transmitted as exact decimal strings rather than JS floats.
///
/// # Errors
///
/// Returns a readable error string if the rule pack, filing status, or any decimal input is invalid.
#[tauri::command]
pub fn estimate_income_tax(
    tax_year: i32,
    filing: levi_core::profile::FilingStatus,
    gross_income: String,
    pre_tax_deductions: String,
    withholding: String,
    rules_dir: Option<String>,
) -> Result<levi_core::calculators::IncomeTaxEstimate, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let rule_pack = levi_core::rules::load_rule_pack(&rules_directory, tax_year)
        .map_err(|error| error.to_string())?;
    let gross_income_amount = ingest::parse_decimal_amount(&gross_income, "gross_income")
        .map_err(|error| error.to_string())?;
    let pre_tax_amount = ingest::parse_decimal_amount(&pre_tax_deductions, "pre_tax_deductions")
        .map_err(|error| error.to_string())?;
    let withheld_amount = ingest::parse_decimal_amount(&withholding, "withholding")
        .map_err(|error| error.to_string())?;

    levi_core::calculators::estimate_income_tax(
        &rule_pack,
        filing,
        gross_income_amount,
        pre_tax_amount,
        withheld_amount,
    )
    .map_err(|error| error.to_string())
}

/// Estimates a single paycheck breakdown honoring the annual Social Security cap.
///
/// # Errors
///
/// Returns a readable error string if the rule pack, pay periods, or any decimal input is invalid.
#[tauri::command]
pub fn estimate_paycheck(
    tax_year: i32,
    filing: levi_core::profile::FilingStatus,
    annual_salary: String,
    ytd_gross_before: String,
    pay_periods: u32,
    per_period_pre_tax: String,
    rules_dir: Option<String>,
) -> Result<levi_core::calculators::PaycheckEstimate, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let rule_pack = levi_core::rules::load_rule_pack(&rules_directory, tax_year)
        .map_err(|error| error.to_string())?;
    let annual_salary_amount = ingest::parse_decimal_amount(&annual_salary, "annual_salary")
        .map_err(|error| error.to_string())?;
    let year_to_date_gross = ingest::parse_decimal_amount(&ytd_gross_before, "ytd_gross_before")
        .map_err(|error| error.to_string())?;
    let pre_tax_amount = ingest::parse_decimal_amount(&per_period_pre_tax, "per_period_pre_tax")
        .map_err(|error| error.to_string())?;

    levi_core::calculators::estimate_paycheck(
        &rule_pack,
        filing,
        annual_salary_amount,
        year_to_date_gross,
        pay_periods,
        pre_tax_amount,
    )
    .map_err(|error| error.to_string())
}

/// Estimates `1099` self-employment tax (including Form 8959 `0.9%` Additional Medicare Tax)
/// and quarterly `1040-ES` payments.
///
/// # Errors
///
/// Returns a readable error string if the rule pack or any decimal input is invalid.
#[tauri::command]
pub fn estimate_self_employment(
    tax_year: i32,
    filing: levi_core::profile::FilingStatus,
    net_profit: String,
    prior_w2_ss_wages: String,
    estimated_income_tax: String,
    rules_dir: Option<String>,
) -> Result<levi_core::calculators::SelfEmploymentEstimate, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let rule_pack = levi_core::rules::load_rule_pack(&rules_directory, tax_year)
        .map_err(|error| error.to_string())?;
    let net_profit_amount = ingest::parse_decimal_amount(&net_profit, "net_profit")
        .map_err(|error| error.to_string())?;
    let prior_w2_social_security_wages =
        ingest::parse_decimal_amount(&prior_w2_ss_wages, "prior_w2_ss_wages")
            .map_err(|error| error.to_string())?;
    let estimated_tax_amount =
        ingest::parse_decimal_amount(&estimated_income_tax, "estimated_income_tax")
            .map_err(|error| error.to_string())?;

    levi_core::calculators::estimate_self_employment(
        &rule_pack,
        filing,
        net_profit_amount,
        prior_w2_social_security_wages,
        estimated_tax_amount,
    )
    .map_err(|error| error.to_string())
}

/// Returns federal filing deadlines shifted forward under IRC §7503.
#[tauri::command]
#[must_use]
pub fn federal_deadlines(tax_year: i32) -> Vec<levi_core::calculators::TaxDeadline> {
    levi_core::calculators::federal_deadlines(tax_year)
}

/// Evaluates Non-Pro (self-filer) credits, dependent QC/QR rules, HOH home cost,
/// TY 2026 Schedule 3-A, Form 8862, and IP PIN pre-filing checks.
///
/// # Errors
///
/// Returns a readable error string if the requested tax-year rule pack cannot be loaded.
#[tauri::command]
pub fn evaluate_credits_and_dependents(
    tax_year: i32,
    profile: UserProfile,
    rules_dir: Option<String>,
) -> Result<levi_core::credits::NonProCreditsReport, String> {
    let rules_directory = resolve_rules_dir(rules_dir)?;
    let rule_pack = levi_core::rules::load_rule_pack(&rules_directory, tax_year)
        .map_err(|error| error.to_string())?;
    Ok(levi_core::credits::build_non_pro_credits_report(
        tax_year,
        &profile,
        rule_pack.credits.as_ref(),
        rule_pack.dependent_rules.as_ref(),
    ))
}
