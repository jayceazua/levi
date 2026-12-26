import type {
  KnowledgeEdge,
  KnowledgeNode,
  KnowledgeNodeKind,
  KnowledgeStats,
  KnowledgeWarning,
} from "../types/levi";
import type { KnowledgeGraphSnapshotResponse } from "./ipc";

const ESTIMATED_TOKENS_PER_LOCAL_NODE = 180;

export function filterKnowledgeNodes(
  nodes: readonly KnowledgeNode[],
  kindFilter: KnowledgeNodeKind | "all",
  query: string,
): readonly KnowledgeNode[] {
  const normalized = query.trim().toLowerCase();
  return nodes.filter((node) => {
    if (kindFilter !== "all" && node.kind !== kindFilter) {
      return false;
    }
    if (!normalized) {
      return true;
    }
    const haystack = [
      node.id,
      node.title,
      node.category ?? "",
      node.relativePath,
      node.summary,
    ]
      .join(" ")
      .toLowerCase();
    return haystack.includes(normalized);
  });
}

export function computeKnowledgeWarnings(
  nodes: readonly KnowledgeNode[],
  edges: readonly KnowledgeEdge[],
  activeTaxYear: number,
): readonly KnowledgeWarning[] {
  const nodesById = new Map<string, KnowledgeNode>(
    nodes.map((node) => [node.id, node]),
  );
  const warnings: KnowledgeWarning[] = [];

  for (const edge of edges) {
    const targetNode = nodesById.get(edge.toId);
    if (!targetNode) {
      warnings.push({
        kind: "dangling_link",
        fromId: edge.fromId,
        targetId: edge.toId,
        message: `'${edge.fromId}' references missing node '${edge.toId}'.`,
      });
      continue;
    }
    if (
      targetNode.kind === "year_rule" &&
      targetNode.taxYear !== null &&
      targetNode.taxYear !== activeTaxYear
    ) {
      warnings.push({
        kind: "year_mismatch",
        fromId: edge.fromId,
        targetId: targetNode.id,
        message: `'${edge.fromId}' links to TY ${String(targetNode.taxYear)} rule '${targetNode.title}' while active year is TY ${String(activeTaxYear)}.`,
      });
    }
  }

  return warnings;
}

export function computeKnowledgeStats(
  nodes: readonly KnowledgeNode[],
  edges: readonly KnowledgeEdge[],
  warnings: readonly KnowledgeWarning[],
): KnowledgeStats {
  const timelessCount = nodes.filter((node) => node.timeless).length;
  return {
    nodeCount: nodes.length,
    edgeCount: edges.length,
    timelessCount,
    warningCount: warnings.length,
    estimatedTokensSaved: timelessCount * ESTIMATED_TOKENS_PER_LOCAL_NODE,
  };
}

export function renderNodeMarkdownPreview(
  node: KnowledgeNode,
  outgoingEdges: readonly KnowledgeEdge[],
): string {
  const lines: string[] = [
    `# ${node.title}`,
    "",
    `Type: ${nodeKindLabel(node.kind)}`,
    `Scope: ${node.taxYear !== null ? `Tax Year ${String(node.taxYear)}` : "Applies every year"}`,
  ];
  if (node.category !== null) {
    lines.push(`Category: ${node.category}`);
  }
  if (node.sourceRef !== null) {
    lines.push(`Source: ${node.sourceRef}`);
  }
  lines.push("", node.summary);
  if (outgoingEdges.length > 0) {
    lines.push("", "## Connected Notes");
    for (const edge of outgoingEdges) {
      const relationLabel = edge.relation.replaceAll("_", " ");
      lines.push(`- ${relationLabel}: ${edge.toId}`);
    }
  }
  return lines.join("\n");
}

export function buildNeighborIds(
  nodeId: string,
  edges: readonly KnowledgeEdge[],
): readonly string[] {
  const related = new Set<string>();
  for (const edge of edges) {
    if (edge.fromId === nodeId) {
      related.add(edge.toId);
    } else if (edge.toId === nodeId) {
      related.add(edge.fromId);
    }
  }
  return Array.from(related);
}

export function nodeKindLabel(kind: KnowledgeNodeKind): string {
  switch (kind) {
    case "merchant":
      return "Merchant";
    case "policy":
      return "Policy";
    case "category":
      return "Category";
    case "entity":
      return "Entity";
    case "year_rule":
      return "Year Rule";
  }
}

export interface KnowledgeSnapshotData {
  readonly nodes: readonly KnowledgeNode[];
  readonly edges: readonly KnowledgeEdge[];
  readonly warnings: readonly KnowledgeWarning[];
  readonly stats: KnowledgeStats;
}

export function mapKnowledgeSnapshot(
  snapshot: KnowledgeGraphSnapshotResponse,
): KnowledgeSnapshotData {
  const nodes: KnowledgeNode[] = snapshot.nodes.map((node) => ({
    id: node.id,
    kind: node.kind,
    title: node.title,
    taxYear: node.tax_year,
    timeless: node.timeless,
    category: node.category,
    sourceRef: node.source_ref,
    relativePath: node.relative_path,
    summary: node.body,
  }));
  const edges: KnowledgeEdge[] = snapshot.nodes.flatMap((node) =>
    node.links.map((link) => ({
      fromId: node.id,
      toId: link.target_id,
      relation: link.relation,
    })),
  );
  const warnings: KnowledgeWarning[] = snapshot.warnings.map((warning) => ({
    kind: warning.kind,
    fromId: warning.from_id,
    targetId: warning.target_id,
    message: warning.message,
  }));
  return {
    nodes,
    edges,
    warnings,
    stats: {
      nodeCount: snapshot.stats.node_count,
      edgeCount: snapshot.stats.edge_count,
      timelessCount: snapshot.stats.timeless_count,
      warningCount: warnings.length,
      estimatedTokensSaved: snapshot.stats.estimated_tokens_saved,
    },
  };
}
