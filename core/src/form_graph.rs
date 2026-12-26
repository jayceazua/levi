//! Declarative cross-form tax DAG built on `petgraph` and `zen-expression`.
//!
//! Instead of hand-rolling graph scheduling or a custom formula interpreter,
//! Levi reuses:
//! - [`petgraph::graph::DiGraph`] and [`petgraph::algo::toposort`] for DAG
//!   ordering and cycle detection.
//! - [`zen_expression::Isolate`] for exact [`Decimal`] evaluation of
//!   Turing-incomplete formula expressions.

use std::collections::{BTreeMap, HashMap};

use petgraph::algo::toposort;
use petgraph::graph::DiGraph;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use zen_expression::Isolate;
use zen_expression::variable::{Variable, VariableMap};

use crate::error::{LeviError, Result};

/// Citation tying a form node back to official IRS publications or statutes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormCitation {
    /// Source document identifier (e.g., `"IRS Form 1040 Instructions (2024)"`).
    pub source: String,
    /// Specific form line, box, or worksheet step (e.g., `"Schedule E, Line 32"`).
    pub line_ref: String,
    /// Statutory or regulatory authority, when applicable (e.g., `"IRC §702(a)"`).
    pub authority: Option<String>,
}

/// Single input fact or derived formula line inside a declarative [`FormPack`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormNode {
    /// Dotted canonical identifier (e.g., `"f1065.k1.box1"` or `"f1040.line8"`).
    pub id: String,
    /// Human-readable label shown in audit traces and workpapers.
    pub description: String,
    /// Node IDs that must be resolved before evaluating this node.
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// `None` for caller-supplied input facts; `Some(expr)` for derived nodes.
    pub formula: Option<String>,
    /// Optional decimal-place rounding (`Some(0)` for IRS whole dollars).
    pub round_scale: Option<u32>,
    /// Structured IRS source citation supporting this line.
    pub citation: Option<FormCitation>,
}

/// Versioned collection of interrelated form nodes (e.g., K-1 to 1040 links).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormPack {
    /// Schema revision for forward-compatible rule-pack migrations.
    pub schema_version: u32,
    /// Tax year this rule pack governs.
    pub tax_year: i32,
    /// Pack identifier (e.g., `"us_federal_passthrough_poc"`).
    pub id: String,
    /// Input facts and derived formula nodes evaluated together as one DAG.
    pub nodes: Vec<FormNode>,
}

/// Deterministic evaluation result preserving exact values and provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormEvalResult {
    /// Resolved exact [`Decimal`] values keyed by node ID.
    pub values: BTreeMap<String, Decimal>,
    /// Topological execution order produced by [`petgraph::algo::toposort`].
    pub evaluation_order: Vec<String>,
    /// Citations carried forward for every node that declares one.
    pub citations: BTreeMap<String, FormCitation>,
}

fn build_variable_env(resolved: &BTreeMap<String, Decimal>) -> Result<Variable> {
    let mut root: BTreeMap<String, NestedValue> = BTreeMap::new();
    for (id, value) in resolved {
        insert_nested(&mut root, id, *value)?;
    }
    Ok(nested_to_variable(root))
}

enum NestedValue {
    Branch(BTreeMap<String, NestedValue>),
    Leaf(Decimal),
}

fn insert_nested(root: &mut BTreeMap<String, NestedValue>, id: &str, value: Decimal) -> Result<()> {
    let parts: Vec<&str> = id.split('.').collect();
    if parts.is_empty() || parts.iter().any(|segment| segment.is_empty()) {
        return Err(LeviError::FormGraph(format!(
            "invalid node id '{id}': empty path segment"
        )));
    }
    let mut cursor = root;
    for segment in &parts[..parts.len() - 1] {
        let entry = cursor
            .entry((*segment).to_owned())
            .or_insert_with(|| NestedValue::Branch(BTreeMap::new()));
        let NestedValue::Branch(next) = entry else {
            return Err(LeviError::FormGraph(format!(
                "node id '{id}' conflicts with scalar ancestor '{segment}'"
            )));
        };
        cursor = next;
    }
    let leaf = parts[parts.len() - 1];
    if cursor.contains_key(leaf) {
        return Err(LeviError::FormGraph(format!(
            "node id '{id}' conflicts with branch node"
        )));
    }
    cursor.insert(leaf.to_owned(), NestedValue::Leaf(value));
    Ok(())
}

fn nested_to_variable(map: BTreeMap<String, NestedValue>) -> Variable {
    let mut variable_map = VariableMap::with_capacity(map.len());
    for (key, nested_value) in map {
        let variable = match nested_value {
            NestedValue::Branch(child) => nested_to_variable(child),
            NestedValue::Leaf(decimal) => Variable::Number(decimal),
        };
        variable_map.insert(key.into(), variable);
    }
    Variable::from_object(variable_map)
}

/// Validates dependencies, topologically sorts `pack` via `petgraph`, and
/// evaluates all formulas via `zen-expression` using exact [`Decimal`] math.
///
/// # Errors
///
/// Returns [`LeviError::FormGraph`] if duplicate IDs, missing dependencies,
/// cycles, missing input facts, conflicting dotted paths, or formula errors occur.
pub fn evaluate_form_pack(
    pack: &FormPack,
    inputs: &BTreeMap<String, Decimal>,
) -> Result<FormEvalResult> {
    let mut graph: DiGraph<usize, ()> = DiGraph::with_capacity(pack.nodes.len(), pack.nodes.len());
    let mut node_indices = HashMap::with_capacity(pack.nodes.len());
    let mut index_by_id = HashMap::with_capacity(pack.nodes.len());

    for (node_index, node) in pack.nodes.iter().enumerate() {
        if node.id.trim().is_empty() {
            return Err(LeviError::FormGraph(
                "form node id must not be empty".into(),
            ));
        }
        if index_by_id.contains_key(node.id.as_str()) {
            return Err(LeviError::FormGraph(format!(
                "duplicate form node id '{}'",
                node.id
            )));
        }
        let graph_node_index = graph.add_node(node_index);
        node_indices.insert(node.id.as_str(), graph_node_index);
        index_by_id.insert(node.id.as_str(), node_index);
    }

    for node in &pack.nodes {
        let target = node_indices[node.id.as_str()];
        for dependency in &node.depends_on {
            let Some(&dependency_index) = node_indices.get(dependency.as_str()) else {
                return Err(LeviError::FormGraph(format!(
                    "node '{}' depends on unknown node '{dependency}'",
                    node.id
                )));
            };
            graph.add_edge(dependency_index, target, ());
        }
    }

    let sorted = toposort(&graph, None).map_err(|cycle| {
        let cycle_node = &pack.nodes[graph[cycle.node_id()]];
        LeviError::FormGraph(format!(
            "cycle detected in form pack '{}' involving node '{}'",
            pack.id, cycle_node.id
        ))
    })?;

    let mut values: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut citations: BTreeMap<String, FormCitation> = BTreeMap::new();
    let mut evaluation_order: Vec<String> = Vec::with_capacity(sorted.len());

    for graph_node_index in sorted {
        let node = &pack.nodes[graph[graph_node_index]];
        let raw_value = match &node.formula {
            None => *inputs.get(&node.id).ok_or_else(|| {
                LeviError::FormGraph(format!("missing required input fact '{}'", node.id))
            })?,
            Some(expression) => {
                let variable_environment = build_variable_env(&values)?;
                let mut isolate = Isolate::with_environment(variable_environment);
                let result = isolate.run_standard(expression).map_err(|error| {
                    LeviError::FormGraph(format!(
                        "formula error on '{}' ('{expression}'): {error:?}",
                        node.id
                    ))
                })?;
                let Variable::Number(decimal) = result else {
                    return Err(LeviError::FormGraph(format!(
                        "formula on '{}' must evaluate to a number, got {result:?}",
                        node.id
                    )));
                };
                decimal
            }
        };

        let final_value = match node.round_scale {
            Some(scale) => raw_value.round_dp(scale),
            None => raw_value,
        };

        values.insert(node.id.clone(), final_value);
        if let Some(citation) = &node.citation {
            citations.insert(node.id.clone(), citation.clone());
        }
        evaluation_order.push(node.id.clone());
    }

    Ok(FormEvalResult {
        values,
        evaluation_order,
        citations,
    })
}
