import { DEMO_KNOWLEDGE_EDGES, DEMO_KNOWLEDGE_NODES } from "../data/knowledge";
import {
  loadClassifierPolicies,
  loadKnowledgeGraph,
  saveKnowledgeNode,
} from "../lib/ipc";
import {
  computeKnowledgeStats,
  computeKnowledgeWarnings,
  type KnowledgeSnapshotData,
  mapKnowledgeSnapshot,
} from "../lib/knowledge";
import { getLocalSnapshot } from "../lib/localSnapshot";
import type { KnowledgeNode } from "../types/levi";
import { useTauriQuery } from "./useTauriQuery";

const LOCAL_SNAPSHOT = getLocalSnapshot();

export interface KnowledgeVaultResult {
  readonly snapshot: KnowledgeSnapshotData;
  readonly classifierPolicies: readonly string[];
  readonly isLive: boolean;
  readonly defaultNodeId: string;
  readonly saveMarkdown?:
    | ((node: KnowledgeNode, updatedMarkdown: string) => Promise<boolean>)
    | undefined;
}

function buildFallbackKnowledge(
  taxYear: number,
  sampleMode: boolean,
): KnowledgeSnapshotData {
  const baseNodes = sampleMode
    ? (LOCAL_SNAPSHOT?.knowledgeNodes ?? DEMO_KNOWLEDGE_NODES)
    : [];
  const baseEdges = sampleMode
    ? (LOCAL_SNAPSHOT?.knowledgeEdges ?? DEMO_KNOWLEDGE_EDGES)
    : [];
  const warnings = computeKnowledgeWarnings(baseNodes, baseEdges, taxYear);
  return {
    nodes: baseNodes,
    edges: baseEdges,
    warnings,
    stats: computeKnowledgeStats(baseNodes, baseEdges, warnings),
  };
}

async function persistKnowledgeMarkdown(
  root: string,
  snapshot: KnowledgeSnapshotData,
  node: KnowledgeNode,
  updatedMarkdown: string,
): Promise<boolean> {
  try {
    const links = snapshot.edges
      .filter((edge) => edge.fromId === node.id)
      .map((edge) => ({ target_id: edge.toId, relation: edge.relation }));
    await saveKnowledgeNode(root, {
      id: node.id,
      kind: node.kind,
      title: node.title,
      tax_year: node.taxYear,
      timeless: node.timeless,
      category: node.category,
      source_ref: node.sourceRef,
      body: updatedMarkdown,
      relative_path: node.relativePath,
      links,
    });
    return true;
  } catch {
    return false;
  }
}

/** Loads the local Markdown knowledge graph and classifier policies with live refresh support. */
export function useKnowledgeVault(
  taxYear: number,
  workspaceRoot: string | null,
  sampleMode: boolean,
  refreshTick = 0,
  onMutated?: () => void,
): KnowledgeVaultResult {
  const fallbackSnapshot = buildFallbackKnowledge(taxYear, sampleMode);
  const normalizedRoot = workspaceRoot?.trim() ?? "";
  const { data: snapshot, isLive } = useTauriQuery({
    enabled: normalizedRoot.length > 0,
    fallback: fallbackSnapshot,
    dependencies: [normalizedRoot, taxYear, refreshTick],
    query: async () =>
      mapKnowledgeSnapshot(await loadKnowledgeGraph(normalizedRoot, taxYear)),
  });
  const { data: classifierPolicies } = useTauriQuery({
    enabled: normalizedRoot.length > 0,
    fallback: [] as readonly string[],
    dependencies: [normalizedRoot, refreshTick],
    query: () => loadClassifierPolicies(normalizedRoot),
  });

  const saveMarkdown =
    normalizedRoot.length > 0 && isLive
      ? async (
          node: KnowledgeNode,
          updatedMarkdown: string,
        ): Promise<boolean> => {
          const ok = await persistKnowledgeMarkdown(
            normalizedRoot,
            snapshot,
            node,
            updatedMarkdown,
          );
          if (ok) {
            onMutated?.();
          }
          return ok;
        }
      : undefined;

  return {
    snapshot,
    classifierPolicies,
    isLive,
    defaultNodeId: snapshot.nodes[0]?.id ?? "",
    saveMarkdown,
  };
}
