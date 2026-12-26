//! Local, model-agnostic Markdown knowledge graph (`_levi/knowledge/`).
//!
//! Stores user-confirmed merchant mappings, standing policies, categories,
//! entities, and year-scoped tax notes as plain human-readable Markdown files
//! linked with `[[target_id]]` or `[[target_id|relation]]` edges.
//!
//! An in-memory [`petgraph::graph::DiGraph`] indexes those links so Levi can:
//! - resolve exact known merchants locally at zero token cost,
//! - inject only the relevant 1-hop neighborhood into whichever LLM the user
//!   chooses (no retraining when switching models), and
//! - flag dangling links or year-mismatched tax-law citations.

mod markdown;
mod retrieval;
mod vault;

use std::collections::{BTreeMap, BTreeSet};

use petgraph::Direction;
use petgraph::graph::{DiGraph, NodeIndex};
use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

pub use markdown::{extract_wikilinks, parse_node_markdown, render_node_markdown, slugify};
pub use retrieval::query_context;
pub use vault::{ensure_knowledge_vault, load_knowledge_graph, record_correction};

/// Default character budget for neighborhood context injected into a prompt.
pub const DEFAULT_MAX_CONTEXT_CHARS: usize = 2000;

/// Approximate tokens saved per timeless node resolved locally without calling an LLM.
const ESTIMATED_TOKENS_PER_LOCAL_NODE: usize = 180;

/// Classification of a node inside `_levi/knowledge/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeNodeKind {
    /// Vendor or merchant identity and user-confirmed classification.
    Merchant,
    /// Standing user policy (e.g., mixed-retailer receipt requirement).
    Policy,
    /// Tax category or form line bucket (e.g., Schedule C Line 27a).
    Category,
    /// Business entity or taxpayer scope (e.g., Primary Sole Prop).
    Entity,
    /// Year-specific tax rule or filing note that must not leak across years.
    YearRule,
}

impl KnowledgeNodeKind {
    /// Directory name under `_levi/knowledge/` where nodes of this kind live.
    #[must_use]
    pub const fn subdir(self) -> &'static str {
        match self {
            Self::Merchant => "merchants",
            Self::Policy => "policies",
            Self::Category => "categories",
            Self::Entity => "entities",
            Self::YearRule => "years",
        }
    }

    /// Canonical lowercase string serialized into Markdown frontmatter.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Merchant => "merchant",
            Self::Policy => "policy",
            Self::Category => "category",
            Self::Entity => "entity",
            Self::YearRule => "year_rule",
        }
    }

    pub(crate) fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "merchant" => Ok(Self::Merchant),
            "policy" => Ok(Self::Policy),
            "category" => Ok(Self::Category),
            "entity" => Ok(Self::Entity),
            "year_rule" => Ok(Self::YearRule),
            other => Err(LeviError::KnowledgeGraph(format!(
                "unknown node kind '{other}'"
            ))),
        }
    }
}

/// Directed wikilink edge parsed from a Markdown node body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeLink {
    /// Target node ID referenced inside `[[...]]`.
    pub target_id: String,
    /// Edge label (defaults to `"references"` if omitted).
    pub relation: String,
}

/// Single parsed Markdown knowledge node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeNode {
    /// Stable slug identifier (e.g., `merchant:acme-cloud-hosting`).
    pub id: String,
    /// Semantic kind determining vault subdirectory and freshness rules.
    pub kind: KnowledgeNodeKind,
    /// Human-readable display title.
    pub title: String,
    /// Optional tax year for year-scoped rules or notes.
    pub tax_year: Option<i32>,
    /// Whether the fact holds across years (e.g., vendor identity).
    pub timeless: bool,
    /// Optional short tax category label.
    pub category: Option<String>,
    /// Optional source document or IRS citation reference.
    pub source_ref: Option<String>,
    /// Markdown body excluding YAML-style frontmatter.
    pub body: String,
    /// Relative path from `_levi/knowledge/` (e.g., `merchants/acme-cloud.md`).
    pub relative_path: String,
    /// Outgoing `[[target|relation]]` links extracted from `body`.
    pub links: Vec<KnowledgeLink>,
}

/// Warning kind emitted during graph validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningKind {
    /// A node links to an ID that does not exist in `_levi/knowledge/`.
    DanglingLink,
    /// A link or node cites a year-scoped rule from a different tax year.
    YearMismatch,
}

/// Integrity or freshness warning produced when loading the graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphWarning {
    /// Category of integrity issue.
    pub kind: WarningKind,
    /// Source node ID.
    pub from_id: String,
    /// Target node ID referenced by the edge.
    pub target_id: String,
    /// Actionable human-readable explanation.
    pub message: String,
}

/// Aggregate metrics surfaced in `/knowledge` and CLI summaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeStats {
    /// Total number of Markdown nodes indexed.
    pub node_count: usize,
    /// Total number of resolved directed edges in `petgraph`.
    pub edge_count: usize,
    /// Count of nodes marked `timeless: true`.
    pub timeless_count: usize,
    /// Count of nodes scoped to a specific tax year.
    pub year_scoped_count: usize,
    /// Count of dangling-link and year-mismatch warnings.
    pub warning_count: usize,
    /// Rough estimate of prompt tokens saved by local Tier-0 resolution.
    pub estimated_tokens_saved: usize,
}

/// Indexed local knowledge graph backed by `petgraph::graph::DiGraph`.
#[derive(Debug, Clone)]
pub struct KnowledgeGraph {
    nodes: BTreeMap<String, KnowledgeNode>,
    graph: DiGraph<String, String>,
    indices: BTreeMap<String, NodeIndex>,
    warnings: Vec<GraphWarning>,
    active_tax_year: Option<i32>,
}

impl KnowledgeGraph {
    pub(crate) fn new(
        nodes: BTreeMap<String, KnowledgeNode>,
        graph: DiGraph<String, String>,
        indices: BTreeMap<String, NodeIndex>,
        warnings: Vec<GraphWarning>,
        active_tax_year: Option<i32>,
    ) -> Self {
        Self {
            nodes,
            graph,
            indices,
            warnings,
            active_tax_year,
        }
    }

    pub(crate) fn active_tax_year(&self) -> Option<i32> {
        self.active_tax_year
    }

    /// Returns all parsed nodes keyed by node ID.
    #[must_use]
    pub fn nodes(&self) -> &BTreeMap<String, KnowledgeNode> {
        &self.nodes
    }

    /// Returns a node by ID, if present.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&KnowledgeNode> {
        self.nodes.get(id)
    }

    /// Returns all integrity and year-freshness warnings.
    #[must_use]
    pub fn warnings(&self) -> &[GraphWarning] {
        &self.warnings
    }

    /// Returns summary counts and estimated local token savings.
    #[must_use]
    pub fn stats(&self) -> KnowledgeStats {
        let timeless_count = self.nodes.values().filter(|node| node.timeless).count();
        let year_scoped_count = self
            .nodes
            .values()
            .filter(|node| node.tax_year.is_some())
            .count();
        KnowledgeStats {
            node_count: self.nodes.len(),
            edge_count: self.graph.edge_count(),
            timeless_count,
            year_scoped_count,
            warning_count: self.warnings.len(),
            estimated_tokens_saved: timeless_count * ESTIMATED_TOKENS_PER_LOCAL_NODE,
        }
    }

    /// Returns direct outgoing and incoming neighbor node IDs for `id`.
    #[must_use]
    pub fn neighbor_ids(&self, id: &str) -> Vec<String> {
        let Some(&node_index) = self.indices.get(id) else {
            return Vec::new();
        };
        let mut neighbors = BTreeSet::new();
        for direction in [Direction::Outgoing, Direction::Incoming] {
            for neighbor in self.graph.neighbors_directed(node_index, direction) {
                if let Some(neighbor_id) = self.graph.node_weight(neighbor)
                    && neighbor_id != id
                {
                    neighbors.insert(neighbor_id.clone());
                }
            }
        }
        neighbors.into_iter().collect()
    }
}
