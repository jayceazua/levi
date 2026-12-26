//! Privacy-enforced, token-budgeted 1-hop neighborhood retrieval over [`KnowledgeGraph`].

use std::collections::{BTreeSet, VecDeque};

use crate::error::{LeviError, Result};
use crate::privacy::{self, PrivacyMode};

use super::{KnowledgeGraph, KnowledgeNode, KnowledgeNodeKind};

fn node_matches_terms(node: &KnowledgeNode, lowered_terms: &[String]) -> bool {
    if lowered_terms.is_empty() {
        return false;
    }
    let haystack = format!(
        "{} {} {} {}",
        node.id,
        node.title,
        node.category.as_deref().unwrap_or(""),
        node.body
    )
    .to_ascii_lowercase();
    lowered_terms.iter().any(|term| haystack.contains(term))
}

fn format_context_entry(node: &KnowledgeNode, mode: PrivacyMode) -> Option<String> {
    let scope = node.tax_year.map_or_else(
        || "timeless".to_owned(),
        |tax_year| format!("TY {tax_year}"),
    );
    let summary = node
        .body
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let raw = match &node.category {
        Some(cat) if !summary.is_empty() => {
            format!(
                "[{} | {scope}] {} ({cat}): {summary}",
                node.kind.as_str(),
                node.title
            )
        }
        Some(cat) => format!("[{} | {scope}] {} ({cat})", node.kind.as_str(), node.title),
        None if !summary.is_empty() => {
            format!(
                "[{} | {scope}] {}: {summary}",
                node.kind.as_str(),
                node.title
            )
        }
        None => format!("[{} | {scope}] {}", node.kind.as_str(), node.title),
    };
    let clean = match mode {
        PrivacyMode::AirGappedLocal => raw,
        PrivacyMode::RedactedMerchantLookup => privacy::scrub_text(&raw, None),
        PrivacyMode::AggregatesOnlyStrategy => return None,
    };
    (!clean.is_empty()).then(|| format!("- {clean}"))
}

/// Retrieves a privacy-enforced, token-bounded 1-hop neighborhood context block.
///
/// Only nodes matching `query_terms` and their immediate graph neighbors are
/// included. Year-scoped `year_rule` nodes from a different tax year than
/// `active_tax_year` are excluded automatically to prevent stale-law leakage.
///
/// # Errors
///
/// Returns [`LeviError::KnowledgeGraph`] if `max_chars` is zero.
pub fn query_context(
    graph: &KnowledgeGraph,
    query_terms: &[&str],
    active_tax_year: Option<i32>,
    mode: PrivacyMode,
    max_chars: usize,
) -> Result<String> {
    if max_chars == 0 {
        return Err(LeviError::KnowledgeGraph(
            "max_chars must be positive".into(),
        ));
    }
    if mode == PrivacyMode::AggregatesOnlyStrategy {
        return Ok(String::new());
    }

    let target_year = active_tax_year.or_else(|| graph.active_tax_year());
    let lowered: Vec<String> = query_terms
        .iter()
        .map(|term| term.trim().to_ascii_lowercase())
        .filter(|term| !term.is_empty())
        .collect();

    let mut queue = VecDeque::new();
    let mut visited = BTreeSet::new();
    let mut ordered_ids = Vec::new();

    for node in graph.nodes().values() {
        if node_matches_terms(node, &lowered) && visited.insert(node.id.clone()) {
            queue.push_back((node.id.clone(), 0u8));
            ordered_ids.push(node.id.clone());
        }
    }

    while let Some((current, depth)) = queue.pop_front() {
        if depth >= 1 {
            continue;
        }
        for neighbor in graph.neighbor_ids(&current) {
            if visited.insert(neighbor.clone()) {
                ordered_ids.push(neighbor.clone());
                queue.push_back((neighbor, depth + 1));
            }
        }
    }

    let mut packed = Vec::new();
    let mut used = 0usize;
    for id in ordered_ids {
        let Some(node) = graph.get(&id) else {
            continue;
        };
        if node.kind == KnowledgeNodeKind::YearRule
            && let (Some(want), Some(have)) = (target_year, node.tax_year)
            && want != have
        {
            continue;
        }
        let Some(entry) = format_context_entry(node, mode) else {
            continue;
        };
        let added = entry.len() + usize::from(!packed.is_empty());
        if used + added > max_chars {
            break;
        }
        used += added;
        packed.push(entry);
    }

    Ok(packed.join("\n"))
}
