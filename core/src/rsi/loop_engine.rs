//! Verifier-gated Recursive Self-Improvement (RSI) loop, failure-pattern mining,
//! zero-regression shadow backtesting, atomic vault write-back, and rollback.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{LeviError, Result};
use crate::knowledge_graph::{
    KnowledgeLink, KnowledgeNode, KnowledgeNodeKind, load_knowledge_graph, record_correction,
    slugify,
};
use crate::privacy;
use crate::rsi::super_learner::fit_super_learner;
use crate::rsi::{
    EvalCase, OverrideObservation, ProposalKind, ProposalStatus, RsiCycleReport, RsiCycleRequest,
    RsiPersistedState, RsiProposal, SuperLearnerReport,
};
use crate::validation;

const RSI_SCHEMA_VERSION: u32 = 1;
const DEFAULT_CV_FOLDS: usize = 5;
const MIN_SUPER_LEARNER_SAMPLES: usize = 2;
const MAX_MERCHANT_ROOT_TOKENS: usize = 3;
const MIN_MERCHANT_TOKEN_LEN: usize = 2;
const CYCLE_DIGEST_PREFIX_LEN: usize = 12;

const BLOCKED_MIXED_AND_P2P_TOKENS: &[&str] = &[
    "amazon",
    "amzn",
    "walmart",
    "target",
    "costco",
    "sams club",
    "best buy",
    "home depot",
    "lowes",
    "cvs",
    "walgreens",
    "venmo",
    "zelle",
    "cash app",
    "cashapp",
    "paypal",
    "atm",
    "withdrawal",
];

const LEGAL_SUFFIXES: &[&str] = &[
    "inc", "llc", "ltd", "corp", "co", "com", "pro", "pay", "usa",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RsiHistoryEntry {
    cycle_id: String,
    kind: String,
    tax_year: i32,
    promoted_count: usize,
    rejected_count: usize,
    promoted_node_paths: Vec<String>,
    cycle_digest_sha256: String,
}

struct EvalBacktestCounts {
    improvements: usize,
    regressions: usize,
    safety_violations: usize,
}

struct PromotedArtifacts {
    node: KnowledgeNode,
    eval_case: EvalCase,
}

struct PatternEvaluation {
    proposal: RsiProposal,
    artifacts: Option<PromotedArtifacts>,
}

/// Normalizes a raw merchant string into a PII-scrubbed canonical vendor root.
#[must_use]
pub fn normalize_merchant_root(raw: &str) -> String {
    let scrubbed = privacy::scrub_merchant_string(raw).to_ascii_lowercase();
    let cleaned: String = scrubbed
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character.is_ascii_whitespace() {
                character
            } else {
                ' '
            }
        })
        .collect();
    let tokens: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|token| {
            token.len() >= MIN_MERCHANT_TOKEN_LEN
                && !token.chars().all(|character| character.is_ascii_digit())
                && !LEGAL_SUFFIXES.contains(token)
        })
        .take(MAX_MERCHANT_ROOT_TOKENS)
        .collect();
    if tokens.is_empty() {
        slugify(&scrubbed)
    } else {
        tokens.join(" ")
    }
}

/// Returns `true` when `normalized_root` matches a standing mixed-retailer or
/// P2P/cash channel that must never be auto-promoted to Tier-0 auto-tag.
#[must_use]
pub fn is_blocked_mixed_or_p2p(normalized_root: &str) -> bool {
    let lower = normalized_root.to_ascii_lowercase();
    BLOCKED_MIXED_AND_P2P_TOKENS
        .iter()
        .any(|blocked| lower == *blocked || lower.starts_with(&format!("{blocked} ")))
}

struct MinedPattern {
    merchant_root: String,
    category_counts: BTreeMap<String, usize>,
    citations: BTreeSet<String>,
    total_count: usize,
}

fn mine_override_patterns(observations: &[OverrideObservation]) -> BTreeMap<String, MinedPattern> {
    let mut grouped: BTreeMap<String, MinedPattern> = BTreeMap::new();
    for observation in observations {
        let root = normalize_merchant_root(&observation.merchant_raw);
        if root.is_empty() {
            continue;
        }
        let category = observation.confirmed_category.trim().to_owned();
        if category.is_empty() {
            continue;
        }
        let entry = grouped.entry(root.clone()).or_insert_with(|| MinedPattern {
            merchant_root: root,
            category_counts: BTreeMap::new(),
            citations: BTreeSet::new(),
            total_count: 0,
        });
        *entry.category_counts.entry(category).or_insert(0) += 1;
        if !observation.citation.trim().is_empty() {
            entry
                .citations
                .insert(observation.citation.trim().to_owned());
        }
        entry.total_count += 1;
    }
    grouped
}

fn load_persisted_evals(levi_directory: &Path) -> Result<Vec<EvalCase>> {
    let evals_path = levi_directory.join("rsi_evals.jsonl");
    if !evals_path.exists() {
        return Ok(Vec::new());
    }
    let content = validation::read_text(&evals_path)?;
    let mut cases = Vec::new();
    for line in content.lines().filter(|raw| !raw.trim().is_empty()) {
        let case: EvalCase = serde_json::from_str(line).map_err(|source| LeviError::JsonParse {
            path: evals_path.clone(),
            source,
        })?;
        cases.push(case);
    }
    Ok(cases)
}

fn evaluate_candidate_on_evals(
    merchant_root: &str,
    target_category: &str,
    evals: &[EvalCase],
) -> EvalBacktestCounts {
    let mut improvements = 0usize;
    let mut regressions = 0usize;
    let mut safety_violations = 0usize;

    for case in evals {
        if normalize_merchant_root(&case.merchant_root) != merchant_root {
            continue;
        }
        if case.requires_itemized_receipt {
            safety_violations += 1;
            continue;
        }
        let baseline_ok =
            case.baseline_predicted_category.as_deref() == Some(case.expected_category.as_str());
        let candidate_ok = target_category == case.expected_category;
        if !baseline_ok && candidate_ok {
            improvements += 1;
        } else if !candidate_ok {
            regressions += 1;
        }
    }
    EvalBacktestCounts {
        improvements,
        regressions,
        safety_violations,
    }
}

fn build_vendor_node(
    merchant_root: &str,
    category: &str,
    citation: &str,
    support_count: usize,
) -> KnowledgeNode {
    let vendor_slug = slugify(merchant_root);
    let category_slug = slugify(category);
    let title = merchant_root
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let category_id = format!("cat:{category_slug}");
    let body = format!(
        "Promoted by Levi Tax RSI Intel after {support_count} consistent verified corrections with 0 held-out regressions.\n\n\
         - Categorized as [[{category_id}|categorized_as]]\n\
         - Enforces [[policy:conservative-tier-a|follows]]\n\
         - Authority: {citation}"
    );
    KnowledgeNode {
        id: format!("merchant:{vendor_slug}"),
        kind: KnowledgeNodeKind::Merchant,
        title,
        tax_year: None,
        timeless: true,
        category: Some(category.to_owned()),
        source_ref: Some(citation.to_owned()),
        body,
        relative_path: format!("merchants/{vendor_slug}.md"),
        links: vec![
            KnowledgeLink {
                target_id: category_id,
                relation: "categorized_as".into(),
            },
            KnowledgeLink {
                target_id: "policy:conservative-tier-a".into(),
                relation: "follows".into(),
            },
        ],
    }
}

fn append_jsonl<T: Serialize>(path: &Path, items: &[T]) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    let mut existing = if path.exists() {
        validation::read_text(path)?
    } else {
        String::new()
    };
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    for item in items {
        let line = serde_json::to_string(item)
            .map_err(|error| LeviError::Verification(format!("JSONL serialize error: {error}")))?;
        existing.push_str(&line);
        existing.push('\n');
    }
    validation::atomic_write_text(path, &existing)
}

fn compute_digest(payload: &impl Serialize) -> Result<String> {
    use std::fmt::Write as _;

    let bytes = serde_json::to_vec(payload)
        .map_err(|error| LeviError::Verification(format!("digest serialize error: {error}")))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let mut hex_digest = String::with_capacity(64);
    for byte in hasher.finalize() {
        let _ = write!(hex_digest, "{byte:02x}");
    }
    Ok(hex_digest)
}

fn evaluate_pattern(
    pattern: &MinedPattern,
    min_support: usize,
    all_evals: &[EvalCase],
) -> PatternEvaluation {
    let slug = slugify(&pattern.merchant_root);
    let (top_category, &top_count) = pattern
        .category_counts
        .iter()
        .max_by_key(|(_, count)| *count)
        .map_or(("", &0usize), |(category, count)| {
            (category.as_str(), count)
        });
    let has_conflict = pattern.category_counts.len() > 1;
    let citation = pattern
        .citations
        .iter()
        .next()
        .cloned()
        .unwrap_or_else(|| "IRC §162(a)".into());
    let blocked_mixed = is_blocked_mixed_or_p2p(&pattern.merchant_root);
    let backtest = evaluate_candidate_on_evals(&pattern.merchant_root, top_category, all_evals);
    let safety_violations = backtest.safety_violations + usize::from(blocked_mixed);

    let (status, rationale) = if safety_violations > 0 {
        (
            ProposalStatus::Rejected,
            format!(
                "Blocked by mixed-retailer / P2P safety guard: '{}' requires itemized receipt verification.",
                pattern.merchant_root
            ),
        )
    } else if has_conflict {
        (
            ProposalStatus::Rejected,
            format!(
                "Conflicting confirmed categories ({}) for '{}'; keeping human review active.",
                pattern.category_counts.len(),
                pattern.merchant_root
            ),
        )
    } else if top_count < min_support {
        (
            ProposalStatus::Rejected,
            format!(
                "Insufficient support ({top_count}/{min_support} consistent overrides) for '{}'.",
                pattern.merchant_root
            ),
        )
    } else if backtest.regressions > 0 {
        (
            ProposalStatus::Rejected,
            format!(
                "Blocked by zero-regression gate: candidate caused {} held-out eval regression(s).",
                backtest.regressions
            ),
        )
    } else {
        (
            ProposalStatus::Promoted,
            format!(
                "Promoted to Tier-0 knowledge graph ({top_count} consistent overrides, {} eval improvement(s), 0 regressions, 0 safety violations).",
                backtest.improvements
            ),
        )
    };

    let proposal = RsiProposal {
        proposal_id: format!("prop-node-{slug}"),
        kind: ProposalKind::KnowledgeNode,
        title: format!(
            "Tier-0 vendor rule: {} -> {top_category}",
            pattern.merchant_root
        ),
        merchant_root: Some(pattern.merchant_root.clone()),
        target_category: Some(top_category.to_owned()),
        support_count: top_count,
        eval_improvements: backtest.improvements,
        eval_regressions: backtest.regressions,
        safety_violations,
        status,
        rationale,
    };

    let artifacts = if status == ProposalStatus::Promoted {
        let node = build_vendor_node(&pattern.merchant_root, top_category, &citation, top_count);
        let eval_case = EvalCase {
            case_id: format!("rsi-eval-{slug}"),
            merchant_root: pattern.merchant_root.clone(),
            expected_category: top_category.to_owned(),
            baseline_predicted_category: Some(top_category.to_owned()),
            requires_itemized_receipt: false,
        };
        Some(PromotedArtifacts { node, eval_case })
    } else {
        None
    };
    PatternEvaluation {
        proposal,
        artifacts,
    }
}

fn build_calibration_proposal(
    tax_year: i32,
    super_learner_report: &SuperLearnerReport,
) -> RsiProposal {
    let improved = super_learner_report.brier_gain >= 0.0;
    RsiProposal {
        proposal_id: format!("prop-cal-{tax_year}"),
        kind: ProposalKind::ThresholdRecalibration,
        title: format!(
            "Super Learner calibration (high={:.2}, low={:.2})",
            super_learner_report.calibrated_thresholds.high_threshold,
            super_learner_report.calibrated_thresholds.low_threshold
        ),
        merchant_root: None,
        target_category: None,
        support_count: super_learner_report.sample_count,
        eval_improvements: usize::from(improved),
        eval_regressions: 0,
        safety_violations: 0,
        status: ProposalStatus::Promoted,
        rationale: format!(
            "{}-fold OOF Brier {:.4} vs. best single learner ({}) {:.4} (gain {:+.4}); auto-tag precision {:.1}%.",
            super_learner_report.fold_count,
            super_learner_report.super_learner_brier,
            super_learner_report.best_single_learner.label(),
            super_learner_report.best_single_brier,
            super_learner_report.brier_gain,
            super_learner_report.auto_tag_precision * 100.0
        ),
    }
}

fn persist_rsi_cycle_state(
    workspace_root: &Path,
    levi_directory: &Path,
    report: &RsiCycleReport,
) -> Result<()> {
    let prior_cycles = load_rsi_state(workspace_root)?.map_or(0, |state| state.total_cycles);
    let persisted = RsiPersistedState {
        schema_version: RSI_SCHEMA_VERSION,
        total_cycles: prior_cycles + 1,
        total_eval_cases: report.total_eval_cases,
        latest_super_learner: report.super_learner.clone(),
        latest_cycle: Some(report.clone()),
    };
    let state_json = serde_json::to_string_pretty(&persisted)
        .map_err(|error| LeviError::Verification(format!("state serialize error: {error}")))?;
    validation::atomic_write_text(&levi_directory.join("rsi_state.json"), &state_json)?;
    append_jsonl(
        &levi_directory.join("rsi_history.jsonl"),
        &[RsiHistoryEntry {
            cycle_id: report.cycle_id.clone(),
            kind: "promote".into(),
            tax_year: report.tax_year,
            promoted_count: report.promoted_count,
            rejected_count: report.rejected_count,
            promoted_node_paths: report.promoted_node_paths.clone(),
            cycle_digest_sha256: report.cycle_digest_sha256.clone(),
        }],
    )
}

/// Runs a complete Super Learner + verifier-gated Recursive Self-Improvement
/// (RSI) cycle against `<workspace_root>/_levi/`.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] for invalid probabilities/thresholds or
/// [`LeviError::Io`] if writing promoted artifacts fails.
pub fn run_rsi_cycle(workspace_root: &Path, request: &RsiCycleRequest) -> Result<RsiCycleReport> {
    let levi_directory = workspace_root.join("_levi");
    let knowledge_directory = levi_directory.join("knowledge");
    let min_support = request.min_support.max(1);

    let super_learner = if request.labeled_samples.len() >= MIN_SUPER_LEARNER_SAMPLES {
        Some(fit_super_learner(
            &request.labeled_samples,
            DEFAULT_CV_FOLDS,
            request.min_precision,
        )?)
    } else {
        None
    };

    let mut all_evals = load_persisted_evals(&levi_directory)?;
    let mut existing_eval_ids: BTreeSet<String> =
        all_evals.iter().map(|case| case.case_id.clone()).collect();
    for case in &request.held_out_evals {
        if existing_eval_ids.insert(case.case_id.clone()) {
            all_evals.push(case.clone());
        }
    }

    let patterns = mine_override_patterns(&request.observations);
    let mut proposals = Vec::new();
    let mut nodes_to_write = Vec::new();
    let mut new_eval_cases = Vec::new();

    if let Some(ref super_learner_report) = super_learner {
        proposals.push(build_calibration_proposal(
            request.tax_year,
            super_learner_report,
        ));
    }

    for pattern in patterns.values() {
        let evaluation = evaluate_pattern(pattern, min_support, &all_evals);
        proposals.push(evaluation.proposal);
        if let Some(artifacts) = evaluation.artifacts {
            if existing_eval_ids.insert(artifacts.eval_case.case_id.clone()) {
                proposals.push(RsiProposal {
                    proposal_id: format!("prop-eval-{}", slugify(&pattern.merchant_root)),
                    kind: ProposalKind::RegressionEvalCase,
                    title: format!("Regression eval: {}", pattern.merchant_root),
                    merchant_root: Some(pattern.merchant_root.clone()),
                    target_category: Some(artifacts.eval_case.expected_category.clone()),
                    support_count: pattern.total_count,
                    eval_improvements: 1,
                    eval_regressions: 0,
                    safety_violations: 0,
                    status: ProposalStatus::Promoted,
                    rationale: "Synthesized permanent regression eval to prevent future drift."
                        .into(),
                });
                new_eval_cases.push(artifacts.eval_case);
            }
            nodes_to_write.push(artifacts.node);
        }
    }

    let promoted_count = proposals
        .iter()
        .filter(|proposal| proposal.status == ProposalStatus::Promoted)
        .count();
    let rejected_count = proposals.len() - promoted_count;
    let mut promoted_node_paths = Vec::new();

    if request.apply_promotions {
        for node in &nodes_to_write {
            record_correction(&knowledge_directory, node)?;
            promoted_node_paths.push(node.relative_path.clone());
        }
        append_jsonl(&levi_directory.join("rsi_evals.jsonl"), &new_eval_cases)?;
    }

    let total_eval_cases = all_evals.len() + new_eval_cases.len();
    let cycle_digest_sha256 =
        compute_digest(&(&request.tax_year, &proposals, &promoted_node_paths))?;
    let cycle_id = format!(
        "rsi-{}-{}",
        request.tax_year,
        &cycle_digest_sha256[..CYCLE_DIGEST_PREFIX_LEN]
    );
    let report = RsiCycleReport {
        cycle_id,
        tax_year: request.tax_year,
        super_learner,
        proposals,
        promoted_count,
        rejected_count,
        promoted_node_paths,
        total_eval_cases,
        cycle_digest_sha256,
    };

    if request.apply_promotions {
        persist_rsi_cycle_state(workspace_root, &levi_directory, &report)?;
    }
    Ok(report)
}

/// Loads persisted Tax RSI Intel state from `<workspace_root>/_levi/rsi_state.json`.
///
/// Returns `Ok(None)` for clean-slate workspaces that have not run a cycle yet.
///
/// # Errors
///
/// Returns [`LeviError::JsonParse`] or [`LeviError::Io`] if the file is unreadable.
pub fn load_rsi_state(workspace_root: &Path) -> Result<Option<RsiPersistedState>> {
    let state_path = workspace_root.join("_levi").join("rsi_state.json");
    if !state_path.exists() {
        return Ok(None);
    }
    let content = validation::read_text(&state_path)?;
    let parsed = serde_json::from_str(&content).map_err(|source| LeviError::JsonParse {
        path: state_path,
        source,
    })?;
    Ok(Some(parsed))
}

fn resolve_safe_merchant_node(knowledge_directory: &Path, relative_path: &str) -> Result<PathBuf> {
    if !relative_path.starts_with("merchants/")
        || relative_path.contains("..")
        || relative_path.contains('\\')
    {
        return Err(LeviError::KnowledgeGraph(format!(
            "refusing unsafe RSI rollback path '{relative_path}'"
        )));
    }
    Ok(knowledge_directory.join(relative_path))
}

/// Rolls back all vendor knowledge nodes promoted during `cycle_id`, rebuilds
/// `_levi/knowledge/index.md`, and appends a rollback record to `_levi/rsi_history.jsonl`.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if `cycle_id` is not found in history, or
/// [`LeviError::Io`] on filesystem failure.
pub fn rollback_rsi_cycle(workspace_root: &Path, cycle_id: &str) -> Result<usize> {
    let levi_directory = workspace_root.join("_levi");
    let history_path = levi_directory.join("rsi_history.jsonl");
    if !history_path.exists() {
        return Err(LeviError::Verification(format!(
            "no RSI history found to roll back '{cycle_id}'"
        )));
    }
    let content = validation::read_text(&history_path)?;
    let target = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str::<RsiHistoryEntry>(line).ok())
        .find(|entry| entry.cycle_id == cycle_id && entry.kind == "promote")
        .ok_or_else(|| {
            LeviError::Verification(format!("RSI cycle '{cycle_id}' not found in history"))
        })?;

    let knowledge_directory = levi_directory.join("knowledge");
    let mut removed_count = 0usize;
    for relative_path in &target.promoted_node_paths {
        let absolute_path = resolve_safe_merchant_node(&knowledge_directory, relative_path)?;
        if absolute_path.exists() {
            fs::remove_file(&absolute_path).map_err(|source| LeviError::Io {
                path: absolute_path,
                source,
            })?;
            removed_count += 1;
        }
    }

    if knowledge_directory.exists() {
        let graph = load_knowledge_graph(&knowledge_directory, Some(target.tax_year))?;
        let mut index_lines = vec![
            "# Levi Knowledge Index".to_owned(),
            String::new(),
            format!(
                "Nodes: {} | Edges: {}",
                graph.stats().node_count,
                graph.stats().edge_count
            ),
            String::new(),
        ];
        for node in graph.nodes().values() {
            index_lines.push(format!(
                "- `{}` — {} (`{}`)",
                node.id, node.title, node.relative_path
            ));
        }
        validation::atomic_write_text(
            &knowledge_directory.join("index.md"),
            &index_lines.join("\n"),
        )?;
    }

    append_jsonl(
        &history_path,
        &[RsiHistoryEntry {
            cycle_id: cycle_id.to_owned(),
            kind: "rollback".into(),
            tax_year: target.tax_year,
            promoted_count: 0,
            rejected_count: removed_count,
            promoted_node_paths: target.promoted_node_paths,
            cycle_digest_sha256: target.cycle_digest_sha256,
        }],
    )?;
    Ok(removed_count)
}
