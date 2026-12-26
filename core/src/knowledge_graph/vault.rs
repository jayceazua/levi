//! Filesystem initialization, indexing, and atomic persistence for `_levi/knowledge/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use petgraph::graph::DiGraph;

use crate::error::{LeviError, Result};
use crate::profile::{LifestyleItem, UserProfile};
use crate::validation;

use super::markdown::{parse_node_markdown, render_node_markdown, slugify};
use super::{GraphWarning, KnowledgeGraph, KnowledgeNode, KnowledgeNodeKind, WarningKind};

const SUBDIRS: [&str; 5] = ["merchants", "policies", "categories", "entities", "years"];

fn starter_nodes(profile: &UserProfile) -> Vec<KnowledgeNode> {
    let mut nodes = vec![
        KnowledgeNode {
            id: "policy:conservative-tier-a".into(),
            kind: KnowledgeNodeKind::Policy,
            title: "Conservative Tier A Default".into(),
            tax_year: None,
            timeless: true,
            category: None,
            source_ref: Some("IRC §274(d)".into()),
            body: "Default to conservative (Tier A) classifications when documentation is missing.\nFlag mixed retailers as needs_receipt before adding to [[cat:sch-c-supplies|applies_to]].".into(),
            relative_path: "policies/conservative-tier-a.md".into(),
            links: Vec::new(),
        },
        KnowledgeNode {
            id: "cat:sch-c-supplies".into(),
            kind: KnowledgeNodeKind::Category,
            title: "Schedule C · Supplies".into(),
            tax_year: None,
            timeless: true,
            category: Some("Schedule C Line 22".into()),
            source_ref: Some("IRC §162(a)".into()),
            body: "Ordinary and necessary office supplies tied to itemized receipts and bank proof.".into(),
            relative_path: "categories/sch-c-supplies.md".into(),
            links: Vec::new(),
        },
        KnowledgeNode {
            id: "entity:primary-schedule-c".into(),
            kind: KnowledgeNodeKind::Entity,
            title: "Primary Taxpayer Workspace".into(),
            tax_year: None,
            timeless: true,
            category: Some("Form 1040".into()),
            source_ref: None,
            body: "Local taxpayer scope guided by [[policy:conservative-tier-a|enforces]].".into(),
            relative_path: "entities/primary-schedule-c.md".into(),
            links: Vec::new(),
        },
    ];

    if profile.vehicle_standard_mileage {
        nodes.push(KnowledgeNode {
            id: "policy:standard-mileage".into(),
            kind: KnowledgeNodeKind::Policy,
            title: "Standard Mileage Rate Policy".into(),
            tax_year: None,
            timeless: true,
            category: Some("Schedule C Line 9".into()),
            source_ref: Some("Rev. Proc. 2019-46".into()),
            body: "Exclude fuel, oil, and routine repair charges when using the IRS standard mileage rate for [[entity:primary-schedule-c|scoped_to]].".into(),
            relative_path: "policies/standard-mileage.md".into(),
            links: Vec::new(),
        });
    }

    if profile.lifestyle_items.contains(&LifestyleItem::Crypto) {
        nodes.push(KnowledgeNode {
            id: "policy:crypto-transfers".into(),
            kind: KnowledgeNodeKind::Policy,
            title: "Crypto Own-Wallet Transfers".into(),
            tax_year: None,
            timeless: true,
            category: Some("Form 8949".into()),
            source_ref: Some("Notice 2014-21".into()),
            body: "Treat own-wallet transfers and loan proceeds as non-taxable unless marked as a disposal.".into(),
            relative_path: "policies/crypto-transfers.md".into(),
            links: Vec::new(),
        });
    }

    nodes
}

fn write_index(knowledge_dir: &Path, nodes: &[KnowledgeNode]) -> Result<()> {
    let mut lines = vec![
        "# Levi Local Knowledge Graph (`_levi/knowledge/`)".to_owned(),
        String::new(),
        "> Model-agnostic local memory stored as plain Markdown files.".to_owned(),
        "> Swap between Gemini, Claude, OpenAI, or local Ollama with zero retraining.".to_owned(),
        String::new(),
        "## Nodes".to_owned(),
    ];

    let mut sorted = nodes.to_vec();
    sorted.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.id.cmp(&right.id))
    });
    for node in &sorted {
        let scope = node.tax_year.map_or_else(
            || "timeless".to_owned(),
            |tax_year| format!("TY {tax_year}"),
        );
        lines.push(format!(
            "- `{}` ({}, {scope}) — [{}]({})",
            node.id,
            node.kind.as_str(),
            node.title,
            node.relative_path
        ));
    }
    lines.push(String::new());
    validation::atomic_write_text(&knowledge_dir.join("index.md"), &lines.join("\n"))
}

/// Initializes `_levi/knowledge/` subdirectories, starter nodes, and `index.md`.
///
/// Existing user-edited node files are always preserved.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if directory or file creation fails.
pub fn ensure_knowledge_vault(knowledge_dir: &Path, profile: &UserProfile) -> Result<PathBuf> {
    for sub in SUBDIRS {
        let category_directory = knowledge_dir.join(sub);
        std::fs::create_dir_all(&category_directory).map_err(|source| LeviError::Io {
            path: category_directory,
            source,
        })?;
    }

    let starters = starter_nodes(profile);
    for node in &starters {
        let target = knowledge_dir.join(&node.relative_path);
        if !target.exists() {
            validation::atomic_write_text(&target, &render_node_markdown(node))?;
        }
    }

    let index_path = knowledge_dir.join("index.md");
    if !index_path.exists() {
        write_index(knowledge_dir, &starters)?;
    }

    Ok(knowledge_dir.to_path_buf())
}

fn collect_markdown_files(
    directory: &Path,
    root: &Path,
    collected_files: &mut Vec<(String, PathBuf)>,
) -> Result<()> {
    if !directory.exists() {
        return Ok(());
    }
    let entries = std::fs::read_dir(directory).map_err(|source| LeviError::Io {
        path: directory.to_path_buf(),
        source,
    })?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| LeviError::Io {
            path: directory.to_path_buf(),
            source,
        })?;
        paths.push(entry.path());
    }
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_markdown_files(&path, root, collected_files)?;
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("md")
            && path.file_name().and_then(|file_name| file_name.to_str()) != Some("index.md")
        {
            let relative_path = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            collected_files.push((relative_path, path));
        }
    }
    Ok(())
}

/// Loads all Markdown nodes under `knowledge_dir` into an indexed [`KnowledgeGraph`].
///
/// Passing `active_tax_year` enables year-mismatch warnings when a node links to
/// a `year_rule` node from a different tax year.
///
/// # Errors
///
/// Returns [`LeviError::Io`] on read failure or [`LeviError::KnowledgeGraph`] on
/// malformed frontmatter or duplicate node IDs.
pub fn load_knowledge_graph(
    knowledge_dir: &Path,
    active_tax_year: Option<i32>,
) -> Result<KnowledgeGraph> {
    let mut files = Vec::new();
    collect_markdown_files(knowledge_dir, knowledge_dir, &mut files)?;

    let mut nodes = BTreeMap::new();
    let mut graph = DiGraph::<String, String>::new();
    let mut indices = BTreeMap::new();

    for (relative_path, path) in files {
        let content = validation::read_text(&path)?;
        let node = parse_node_markdown(&content, &relative_path)?;
        if nodes.contains_key(&node.id) {
            return Err(LeviError::KnowledgeGraph(format!(
                "duplicate node id '{}' found in '{relative_path}'",
                node.id
            )));
        }
        let node_index = graph.add_node(node.id.clone());
        indices.insert(node.id.clone(), node_index);
        nodes.insert(node.id.clone(), node);
    }

    let mut warnings = Vec::new();
    for node in nodes.values() {
        let Some(&from_idx) = indices.get(&node.id) else {
            continue;
        };
        for link in &node.links {
            if let Some(&to_idx) = indices.get(&link.target_id) {
                graph.add_edge(from_idx, to_idx, link.relation.clone());
                if let (Some(active), Some(target)) = (active_tax_year, nodes.get(&link.target_id))
                    && target.kind == KnowledgeNodeKind::YearRule
                    && let Some(target_year) = target.tax_year
                    && target_year != active
                {
                    warnings.push(GraphWarning {
                        kind: WarningKind::YearMismatch,
                        from_id: node.id.clone(),
                        target_id: target.id.clone(),
                        message: format!(
                            "'{}' links to TY {target_year} rule '{}' while active year is TY {active}.",
                            node.id, target.id
                        ),
                    });
                }
            } else {
                warnings.push(GraphWarning {
                    kind: WarningKind::DanglingLink,
                    from_id: node.id.clone(),
                    target_id: link.target_id.clone(),
                    message: format!(
                        "'{}' references missing node '{}'.",
                        node.id, link.target_id
                    ),
                });
            }
        }
    }

    Ok(KnowledgeGraph::new(
        nodes,
        graph,
        indices,
        warnings,
        active_tax_year,
    ))
}

/// Persists or updates a node Markdown file atomically and regenerates `index.md`.
///
/// # Errors
///
/// Returns [`LeviError::KnowledgeGraph`] if the node ID or title is blank, or
/// [`LeviError::Io`] if writing fails.
pub fn record_correction(knowledge_dir: &Path, node: &KnowledgeNode) -> Result<PathBuf> {
    if node.id.trim().is_empty() || node.title.trim().is_empty() {
        return Err(LeviError::KnowledgeGraph(
            "node id and title must not be empty".into(),
        ));
    }
    let rel = if node.relative_path.trim().is_empty() {
        let slug_source = node
            .id
            .split_once(':')
            .map_or(node.id.as_str(), |(_, slug)| slug);
        format!("{}/{}.md", node.kind.subdir(), slugify(slug_source))
    } else {
        node.relative_path.clone()
    };
    let full_path =
        validation::resolve_contained_path(knowledge_dir, &rel, LeviError::KnowledgeGraph)?;
    let mut stored = node.clone();
    stored.relative_path.clone_from(&rel);

    validation::atomic_write_text(&full_path, &render_node_markdown(&stored))?;

    let updated = load_knowledge_graph(knowledge_dir, None)?;
    let all_nodes: Vec<KnowledgeNode> = updated.nodes().values().cloned().collect();
    write_index(knowledge_dir, &all_nodes)?;

    Ok(full_path)
}
