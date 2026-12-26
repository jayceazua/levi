import { type ReactElement, useState } from "react";

import { useKnowledgeVault } from "../hooks/useKnowledgeVault";
import { filterKnowledgeNodes } from "../lib/knowledge";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { IngestReport, KnowledgeNodeKind } from "../types/levi";
import { ClassifierPoliciesBox } from "./ClassifierPoliciesBox";
import { KnowledgeGraphView } from "./KnowledgeGraphView";
import { KnowledgeNodeDetail } from "./KnowledgeNodeDetail";
import { RsiEnginePanel } from "./RsiEnginePanel";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";
import { StepNavFooter } from "./StepNavFooter";

export interface KnowledgeCardProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | null;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

const NODE_KIND_FILTERS: readonly {
  readonly id: KnowledgeNodeKind | "all";
  readonly label: string;
}[] = [
  { id: "all", label: "All" },
  { id: "merchant", label: "Merchants" },
  { id: "category", label: "Categories" },
  { id: "policy", label: "Policies" },
  { id: "year_rule", label: "Year Rules" },
];

function resolveKnowledgeBadge(isLive: boolean, sampleMode: boolean): string {
  if (isLive) {
    return "Live · Private";
  }
  return sampleMode ? "Sample Preview" : "Clean Slate";
}

/** Local model-agnostic Markdown knowledge graph viewer (`/knowledge`). */
export function KnowledgeCard({
  taxYear,
  workspaceRoot = null,
  ingestReport = null,
  onBack,
  onNext,
}: KnowledgeCardProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const [graphRefreshTick, setGraphRefreshTick] = useState(0);
  const bumpGraph = (): void => {
    setGraphRefreshTick((tick) => tick + 1);
  };
  const vault = useKnowledgeVault(
    taxYear,
    workspaceRoot,
    sampleMode,
    graphRefreshTick,
    bumpGraph,
  );
  const [kindFilter, setKindFilter] = useState<KnowledgeNodeKind | "all">(
    "all",
  );
  const [searchQuery, setSearchQuery] = useState("");
  const [selectedNodeId, setSelectedNodeId] = useState(vault.defaultNodeId);

  const visibleNodes = filterKnowledgeNodes(
    vault.snapshot.nodes,
    kindFilter,
    searchQuery,
  );
  const visibleNodeIds = new Set(visibleNodes.map((node) => node.id));
  const visibleEdges = vault.snapshot.edges.filter(
    (edge) => visibleNodeIds.has(edge.fromId) && visibleNodeIds.has(edge.toId),
  );
  const activeNode =
    vault.snapshot.nodes.find((node) => node.id === selectedNodeId) ??
    visibleNodes[0] ??
    vault.snapshot.nodes[0];

  const formattedTokensSaved =
    vault.snapshot.stats.estimatedTokensSaved.toLocaleString("en-US");

  return (
    <SectionCard
      id="knowledge-heading"
      title="Tax RSI Intel"
      description="Your local recursive self-improvement (RSI) knowledge graph. Every confirmed vendor, policy, and tax-year rule compounds in plain-text Markdown — switch between Gemini, Claude, OpenAI, or local Ollama anytime with zero retraining."
      badge={
        <span className="badge">
          {resolveKnowledgeBadge(vault.isLive, sampleMode)}
        </span>
      }
    >
      <div className="grid-4">
        <StatBox label="Saved Notes" value={vault.snapshot.stats.nodeCount} />
        <StatBox label="Connections" value={vault.snapshot.stats.edgeCount} />
        <StatBox
          label="Year Warnings"
          value={vault.snapshot.stats.warningCount}
          tone={vault.snapshot.stats.warningCount > 0 ? "warn" : "ok"}
        />
        <StatBox
          label="Est. AI Tokens Saved"
          value={`~${formattedTokensSaved}`}
          tone="ok"
        />
      </div>

      <div className="kg-banner">
        <strong>Recursive Self-Improvement (RSI) Loop:</strong> Every verified
        vendor and rule writes back into your personal knowledge graph so repeat
        transactions match locally from your saved notes ($0 AI cost). When an
        unseen vendor appears, Levi retrieves only direct privacy-scrubbed
        context for whichever model you pick — and blocks expired tax-year rules
        before they leak.
      </div>

      <RsiEnginePanel
        taxYear={taxYear}
        workspaceRoot={workspaceRoot}
        sampleMode={sampleMode}
        ingestReport={ingestReport}
        onGraphChanged={bumpGraph}
      />

      <ClassifierPoliciesBox policies={vault.classifierPolicies} />

      {vault.snapshot.nodes.length === 0 ? (
        <div className="empty-state-box">
          <strong>Your Tax RSI Intel graph is empty</strong>
          <p className="muted">
            Finish Guided Setup to initialize your vault folder — Levi will
            compound your local knowledge graph automatically as you confirm
            vendors, categories, and standing tax policies.
          </p>
        </div>
      ) : (
        <>
          <div className="wf-toolbar">
            <input
              type="search"
              className="wf-search"
              aria-label="Search Tax RSI Intel notes"
              placeholder="Search vendor, rule, category, or note…"
              value={searchQuery}
              onChange={(event) => {
                setSearchQuery(event.target.value);
              }}
            />
            <div
              className="pills pills-nowrap"
              role="group"
              aria-label="Note type filter"
            >
              {NODE_KIND_FILTERS.map((filterOption) => (
                <button
                  key={filterOption.id}
                  type="button"
                  className={`pill-btn${kindFilter === filterOption.id ? " active" : ""}`}
                  onClick={() => {
                    setKindFilter(filterOption.id);
                  }}
                >
                  {filterOption.label}
                </button>
              ))}
            </div>
          </div>

          <KnowledgeGraphView
            nodes={visibleNodes}
            edges={visibleEdges}
            warnings={vault.snapshot.warnings}
            selectedId={activeNode?.id ?? ""}
            onSelectNode={setSelectedNodeId}
          />
        </>
      )}

      {activeNode && (
        <KnowledgeNodeDetail
          key={activeNode.id}
          node={activeNode}
          allNodes={vault.snapshot.nodes}
          edges={vault.snapshot.edges}
          warnings={vault.snapshot.warnings}
          taxYear={taxYear}
          onSelectNode={setSelectedNodeId}
          onSaveMarkdown={vault.saveMarkdown}
        />
      )}

      <StepNavFooter
        backLabel="← Back to Accuracy Check"
        nextLabel="Next: Cited Research →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
