//! Lightweight CLI front-end for manual end-to-end testing of `levi_core`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use levi_core::classifier_memory;
use levi_core::decision::{
    ChainOfEvidence, ThresholdConfig, VerificationStatus, evaluate_evidence_packet,
};
use levi_core::error::{LeviError, Result};
use levi_core::ingest;
use levi_core::knowledge_graph;
use levi_core::profile::{FilingStatus, LifestyleItem, UserProfile, WorkspaceLayout};
use levi_core::rules::{self, RuleChange, SourceCheckEntry, SourceCheckStatus};
use levi_core::validation;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct WorkspaceInitOutput {
    root: String,
    tax_year: i32,
    profile_path: String,
    classifier_memory_path: String,
    knowledge_dir: String,
    active_forms: Vec<&'static str>,
    scope_warnings: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct RuleCheckOutput {
    tax_year: i32,
    extends: Option<String>,
    status: String,
    mode: &'static str,
    filing_gate_passed: bool,
    resolved_sha256: String,
    pack_integrity_status: &'static str,
    mileage_rate_periods: usize,
    sources_lock_present: bool,
    sources_check: Vec<SourceCheckEntry>,
    common_sources_check: Vec<SourceCheckEntry>,
}

#[derive(Debug, Serialize)]
struct RuleDiffOutput {
    prior_year: i32,
    current_year: i32,
    prior_sha256: String,
    current_sha256: String,
    identical: bool,
    change_count: usize,
    changes: Vec<RuleChange>,
}

#[derive(Debug, Serialize)]
struct KnowledgeStatsOutput {
    knowledge_dir: String,
    active_tax_year: Option<i32>,
    stats: knowledge_graph::KnowledgeStats,
    warnings: Vec<knowledge_graph::GraphWarning>,
}

fn default_profile() -> UserProfile {
    let mut lifestyle_items = std::collections::BTreeSet::new();
    lifestyle_items.insert(LifestyleItem::W2);
    lifestyle_items.insert(LifestyleItem::ScheduleC);
    UserProfile {
        schema_version: 1,
        filing_status: FilingStatus::Single,
        has_dependents: false,
        lifestyle_items,
        mailing_address: None,
        vehicle_standard_mileage: true,
        ..UserProfile::default()
    }
}

fn require_arg(args: &[String], index: usize, flag: &str) -> Result<String> {
    args.get(index)
        .cloned()
        .ok_or_else(|| LeviError::Ingest(format!("missing value for {flag}")))
}

fn parse_year_arg(raw: &str, wrap: impl FnOnce(String) -> LeviError) -> Result<i32> {
    raw.parse::<i32>()
        .map_err(|error| wrap(format!("invalid --year '{raw}': {error}")))
}

fn print_json(value: &impl Serialize, wrap: impl FnOnce(String) -> LeviError) -> Result<()> {
    let encoded = serde_json::to_string_pretty(value).map_err(|error| wrap(error.to_string()))?;
    println!("{encoded}");
    Ok(())
}

fn run_init_workspace(args: &[String]) -> Result<ExitCode> {
    let mut root: Option<PathBuf> = None;
    let mut year: i32 = 2024;
    let mut profile_json: Option<PathBuf> = None;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--root" => {
                root = Some(PathBuf::from(require_arg(args, arg_index + 1, "--root")?));
                arg_index += 2;
            }
            "--year" => {
                let raw = require_arg(args, arg_index + 1, "--year")?;
                year = parse_year_arg(&raw, LeviError::Profile)?;
                arg_index += 2;
            }
            "--profile-json" => {
                profile_json = Some(PathBuf::from(require_arg(
                    args,
                    arg_index + 1,
                    "--profile-json",
                )?));
                arg_index += 2;
            }
            other => {
                return Err(LeviError::Profile(format!(
                    "unknown init-workspace argument '{other}'"
                )));
            }
        }
    }

    let root_dir = root.ok_or_else(|| LeviError::Profile("--root is required".into()))?;
    let layout = WorkspaceLayout::new(&root_dir);
    layout.ensure_dirs(year)?;

    let user_profile = match profile_json {
        Some(path) => {
            let raw = validation::read_text(&path)?;
            serde_json::from_str::<UserProfile>(&raw)
                .map_err(|source| LeviError::JsonParse { path, source })?
        }
        None => default_profile(),
    };

    let profile_path = levi_core::profile::save_profile(&layout, &user_profile)?;
    let memory_path = layout.classifier_memory_path();
    classifier_memory::ensure_classifier_memory(&memory_path, &user_profile)?;
    let knowledge_dir = layout.knowledge_dir();
    knowledge_graph::ensure_knowledge_vault(&knowledge_dir, &user_profile)?;

    print_json(
        &WorkspaceInitOutput {
            root: root_dir.display().to_string(),
            tax_year: year,
            profile_path: profile_path.display().to_string(),
            classifier_memory_path: memory_path.display().to_string(),
            knowledge_dir: knowledge_dir.display().to_string(),
            active_forms: user_profile.active_forms(),
            scope_warnings: user_profile.scope_warnings(),
        },
        LeviError::Profile,
    )?;
    Ok(ExitCode::SUCCESS)
}

fn load_statement(path: &Path) -> Result<Vec<levi_core::models::Transaction>> {
    let content = validation::read_text(path)?;
    let label = path.to_string_lossy();
    let (transactions, _ledger) = ingest::parse_statement_str(&content, &label)?;
    Ok(transactions)
}

fn run_ingest(args: &[String]) -> Result<ExitCode> {
    let mut begin_raw: Option<String> = None;
    let mut end_raw: Option<String> = None;
    let mut files: Vec<PathBuf> = Vec::new();

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--begin" => {
                begin_raw = Some(require_arg(args, arg_index + 1, "--begin")?);
                arg_index += 2;
            }
            "--end" => {
                end_raw = Some(require_arg(args, arg_index + 1, "--end")?);
                arg_index += 2;
            }
            other if other.starts_with("--") => {
                return Err(LeviError::Ingest(format!(
                    "unknown ingest argument '{other}'"
                )));
            }
            file => {
                files.push(PathBuf::from(file));
                arg_index += 1;
            }
        }
    }

    if files.is_empty() {
        return Err(LeviError::Ingest(
            "provide at least one .csv, .ofx, or .qfx file".into(),
        ));
    }
    let beginning = ingest::parse_decimal_amount(
        begin_raw
            .as_deref()
            .ok_or_else(|| LeviError::Ingest("--begin is required".into()))?,
        "--begin",
    )?;
    let ending = ingest::parse_decimal_amount(
        end_raw
            .as_deref()
            .ok_or_else(|| LeviError::Ingest("--end is required".into()))?,
        "--end",
    )?;

    let mut seen_paths = std::collections::BTreeSet::new();
    let mut all_txns = Vec::new();
    for file in &files {
        let canonical_key = std::fs::canonicalize(file).unwrap_or_else(|_| file.clone());
        if !seen_paths.insert(canonical_key) {
            eprintln!(
                "warning: skipping duplicate input file '{}'",
                file.display()
            );
            continue;
        }
        all_txns.extend(load_statement(file)?);
    }

    let report = ingest::ingest_and_reconcile(beginning, ending, all_txns);
    print_json(&report, LeviError::Ingest)?;
    Ok(if report.reconciliation.is_reconciled() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

struct LockBundleStatus {
    lock_present: bool,
    yearly_checks: Vec<SourceCheckEntry>,
    integrity_status: &'static str,
    common_checks: Vec<SourceCheckEntry>,
}

fn verify_lock_bundle(
    rules_directory: &Path,
    sources_base: &Path,
    tax_year: i32,
    resolved_sha256: &str,
) -> Result<LockBundleStatus> {
    let lock_path = rules_directory.join(format!("{tax_year}.sources.lock.json"));
    if !lock_path.is_file() {
        return Ok(LockBundleStatus {
            lock_present: false,
            yearly_checks: Vec::new(),
            integrity_status: "unpinned",
            common_checks: Vec::new(),
        });
    }
    let lock = rules::load_sources_lock(rules_directory, tax_year)?;
    let yearly_checks = rules::verify_sources_lock(&lock, sources_base)?;
    let integrity_status = match lock.resolved_pack_sha256.as_deref() {
        None => "unpinned",
        Some(expected_digest) if expected_digest.eq_ignore_ascii_case(resolved_sha256) => {
            "verified"
        }
        Some(_) => "hash_mismatch",
    };
    let common_checks = match lock.extends_lock.as_deref() {
        Some(relative_lock_path) => {
            let common_lock = rules::load_sources_lock_at(rules_directory, relative_lock_path)?;
            rules::verify_sources_lock(&common_lock, sources_base)?
        }
        None => Vec::new(),
    };
    Ok(LockBundleStatus {
        lock_present: true,
        yearly_checks,
        integrity_status,
        common_checks,
    })
}

fn run_check_rules(args: &[String]) -> Result<ExitCode> {
    let mut rules_dir: Option<PathBuf> = None;
    let mut sources_dir: Option<PathBuf> = None;
    let mut year: Option<i32> = None;
    let mut for_filing = false;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--rules-dir" => {
                rules_dir = Some(PathBuf::from(require_arg(
                    args,
                    arg_index + 1,
                    "--rules-dir",
                )?));
                arg_index += 2;
            }
            "--sources-dir" => {
                sources_dir = Some(PathBuf::from(require_arg(
                    args,
                    arg_index + 1,
                    "--sources-dir",
                )?));
                arg_index += 2;
            }
            "--year" => {
                let raw = require_arg(args, arg_index + 1, "--year")?;
                year = Some(parse_year_arg(&raw, LeviError::RulePack)?);
                arg_index += 2;
            }
            "--for-filing" => {
                for_filing = true;
                arg_index += 1;
            }
            other => {
                return Err(LeviError::RulePack(format!(
                    "unknown check-rules argument '{other}'"
                )));
            }
        }
    }

    let rules_directory =
        rules_dir.ok_or_else(|| LeviError::RulePack("--rules-dir is required".into()))?;
    let tax_year = year.ok_or_else(|| LeviError::RulePack("--year is required".into()))?;
    let pack = rules::load_rule_pack(&rules_directory, tax_year)?;
    let sources_base = sources_dir.as_deref().unwrap_or(rules_directory.as_path());
    let lock_status = verify_lock_bundle(
        &rules_directory,
        sources_base,
        tax_year,
        &pack.resolved_sha256,
    )?;

    let has_hash_issue = lock_status
        .yearly_checks
        .iter()
        .chain(lock_status.common_checks.iter())
        .any(|entry| !matches!(entry.status, SourceCheckStatus::Verified));
    let has_integrity_mismatch = lock_status.integrity_status == "hash_mismatch";
    let filing_gate_passed = pack.is_final()
        && !has_integrity_mismatch
        && (!for_filing || (lock_status.lock_present && !has_hash_issue));

    print_json(
        &RuleCheckOutput {
            tax_year: pack.tax_year,
            extends: pack.extends,
            status: pack.status,
            mode: if for_filing {
                "filing_gate"
            } else {
                "advisory"
            },
            filing_gate_passed,
            resolved_sha256: pack.resolved_sha256,
            pack_integrity_status: lock_status.integrity_status,
            mileage_rate_periods: pack.mileage_rate_periods.len(),
            sources_lock_present: lock_status.lock_present,
            sources_check: lock_status.yearly_checks,
            common_sources_check: lock_status.common_checks,
        },
        LeviError::RulePack,
    )?;

    Ok(if for_filing && !filing_gate_passed {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    })
}

fn run_diff_rules(args: &[String]) -> Result<ExitCode> {
    let mut rules_directory_arg: Option<PathBuf> = None;
    let mut prior_year_arg: Option<i32> = None;
    let mut current_year_arg: Option<i32> = None;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--rules-dir" => {
                rules_directory_arg = Some(PathBuf::from(require_arg(
                    args,
                    arg_index + 1,
                    "--rules-dir",
                )?));
                arg_index += 2;
            }
            "--from" => {
                let raw = require_arg(args, arg_index + 1, "--from")?;
                prior_year_arg = Some(parse_year_arg(&raw, LeviError::RulePack)?);
                arg_index += 2;
            }
            "--to" => {
                let raw = require_arg(args, arg_index + 1, "--to")?;
                current_year_arg = Some(parse_year_arg(&raw, LeviError::RulePack)?);
                arg_index += 2;
            }
            other => {
                return Err(LeviError::RulePack(format!(
                    "unknown diff-rules argument '{other}'"
                )));
            }
        }
    }

    let rules_directory =
        rules_directory_arg.ok_or_else(|| LeviError::RulePack("--rules-dir is required".into()))?;
    let prior_year =
        prior_year_arg.ok_or_else(|| LeviError::RulePack("--from is required".into()))?;
    let current_year =
        current_year_arg.ok_or_else(|| LeviError::RulePack("--to is required".into()))?;

    let prior_pack = rules::load_rule_pack(&rules_directory, prior_year)?;
    let current_pack = rules::load_rule_pack(&rules_directory, current_year)?;
    let changes = rules::diff_rule_packs(&prior_pack, &current_pack);

    print_json(
        &RuleDiffOutput {
            prior_year,
            current_year,
            prior_sha256: prior_pack.resolved_sha256,
            current_sha256: current_pack.resolved_sha256,
            identical: changes.is_empty(),
            change_count: changes.len(),
            changes,
        },
        LeviError::RulePack,
    )?;
    Ok(ExitCode::SUCCESS)
}

fn run_check_evidence(args: &[String]) -> Result<ExitCode> {
    let mut file_path: Option<PathBuf> = None;
    let mut for_filing = false;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--file" => {
                file_path = Some(PathBuf::from(require_arg(args, arg_index + 1, "--file")?));
                arg_index += 2;
            }
            "--for-filing" => {
                for_filing = true;
                arg_index += 1;
            }
            other => {
                return Err(LeviError::Verification(format!(
                    "unknown check-evidence argument '{other}'"
                )));
            }
        }
    }

    let path = file_path.ok_or_else(|| LeviError::Verification("--file is required".into()))?;
    let raw = validation::read_text(&path)?;
    let packet: ChainOfEvidence =
        serde_json::from_str(&raw).map_err(|source| LeviError::JsonParse { path, source })?;
    let report = evaluate_evidence_packet(&packet, for_filing, &ThresholdConfig::default(), None)?;
    print_json(&report, LeviError::Verification)?;

    Ok(
        if for_filing && report.status != VerificationStatus::EvidenceChecked {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        },
    )
}

fn run_knowledge_stats(args: &[String]) -> Result<ExitCode> {
    let mut root: Option<PathBuf> = None;
    let mut year: Option<i32> = None;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--root" => {
                root = Some(PathBuf::from(require_arg(args, arg_index + 1, "--root")?));
                arg_index += 2;
            }
            "--year" => {
                let raw = require_arg(args, arg_index + 1, "--year")?;
                year = Some(parse_year_arg(&raw, LeviError::KnowledgeGraph)?);
                arg_index += 2;
            }
            other => {
                return Err(LeviError::KnowledgeGraph(format!(
                    "unknown knowledge-stats argument '{other}'"
                )));
            }
        }
    }

    let root_dir = root.ok_or_else(|| LeviError::KnowledgeGraph("--root is required".into()))?;
    let knowledge_dir = WorkspaceLayout::new(&root_dir).knowledge_dir();
    let graph = knowledge_graph::load_knowledge_graph(&knowledge_dir, year)?;
    print_json(
        &KnowledgeStatsOutput {
            knowledge_dir: knowledge_dir.display().to_string(),
            active_tax_year: year,
            stats: graph.stats(),
            warnings: graph.warnings().to_vec(),
        },
        LeviError::KnowledgeGraph,
    )?;
    Ok(ExitCode::SUCCESS)
}

fn run_diff_years(args: &[String]) -> Result<ExitCode> {
    let mut prior_path: Option<PathBuf> = None;
    let mut current_path: Option<PathBuf> = None;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--prior" => {
                prior_path = Some(PathBuf::from(require_arg(args, arg_index + 1, "--prior")?));
                arg_index += 2;
            }
            "--current" => {
                current_path = Some(PathBuf::from(require_arg(
                    args,
                    arg_index + 1,
                    "--current",
                )?));
                arg_index += 2;
            }
            other => {
                return Err(LeviError::PriorYearDiff(format!(
                    "unknown diff-years argument '{other}'"
                )));
            }
        }
    }

    let resolved_prior_path =
        prior_path.ok_or_else(|| LeviError::PriorYearDiff("--prior is required".into()))?;
    let resolved_current_path =
        current_path.ok_or_else(|| LeviError::PriorYearDiff("--current is required".into()))?;
    let prior_json = validation::read_text(&resolved_prior_path)?;
    let current_json = validation::read_text(&resolved_current_path)?;
    let prior: levi_core::prior_year_diff::YearSnapshot = serde_json::from_str(&prior_json)
        .map_err(|source| LeviError::JsonParse {
            path: resolved_prior_path,
            source,
        })?;
    let current: levi_core::prior_year_diff::YearSnapshot = serde_json::from_str(&current_json)
        .map_err(|source| LeviError::JsonParse {
            path: resolved_current_path,
            source,
        })?;
    let report = levi_core::prior_year_diff::compare_years(
        &prior,
        &current,
        levi_core::prior_year_diff::DiffThresholds::default(),
    )?;
    print_json(&report, LeviError::PriorYearDiff)?;
    Ok(ExitCode::SUCCESS)
}

#[derive(Debug, Serialize)]
struct PrivacyCheckOutput {
    contains_pii: bool,
    scrubbed: String,
    merchant_lookup_scrubbed: String,
}

fn run_check_privacy(args: &[String]) -> Result<ExitCode> {
    let mut text: Option<String> = None;

    let mut arg_index = 0;
    while arg_index < args.len() {
        match args[arg_index].as_str() {
            "--text" => {
                text = Some(require_arg(args, arg_index + 1, "--text")?);
                arg_index += 2;
            }
            other => {
                return Err(LeviError::PrivacyViolation(format!(
                    "unknown check-privacy argument '{other}'"
                )));
            }
        }
    }

    let raw = text.ok_or_else(|| LeviError::PrivacyViolation("--text is required".into()))?;
    print_json(
        &PrivacyCheckOutput {
            contains_pii: levi_core::privacy::contains_pii(&raw),
            scrubbed: levi_core::privacy::scrub_text(&raw, None),
            merchant_lookup_scrubbed: levi_core::privacy::scrub_merchant_string(&raw),
        },
        LeviError::PrivacyViolation,
    )?;
    Ok(ExitCode::SUCCESS)
}

fn run() -> Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!(
            "usage:\n  levi_cli init-workspace --root <DIR> --year <YYYY> [--profile-json <FILE>]\n  levi_cli ingest --begin <BAL> --end <BAL> <FILE>...\n  levi_cli check-rules --rules-dir <DIR> --year <YYYY> [--sources-dir <DIR>] [--for-filing]\n  levi_cli diff-rules --rules-dir <DIR> --from <YYYY> --to <YYYY>\n  levi_cli check-evidence --file <JSON> [--for-filing]\n  levi_cli knowledge-stats --root <DIR> [--year <YYYY>]\n  levi_cli diff-years --prior <JSON> --current <JSON>\n  levi_cli check-privacy --text <STR>"
        );
        return Ok(ExitCode::from(1));
    };

    match cmd.as_str() {
        "init-workspace" => run_init_workspace(&args[1..]),
        "ingest" => run_ingest(&args[1..]),
        "check-rules" => run_check_rules(&args[1..]),
        "diff-rules" => run_diff_rules(&args[1..]),
        "check-evidence" => run_check_evidence(&args[1..]),
        "knowledge-stats" => run_knowledge_stats(&args[1..]),
        "diff-years" => run_diff_years(&args[1..]),
        "check-privacy" => run_check_privacy(&args[1..]),
        other => Err(LeviError::Ingest(format!("unknown subcommand '{other}'"))),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
