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
      title="Tax Memory"
      description="Your saved vendor, deduction, and tax-year rules stored as plain-text notes on your computer. Switch between Gemini, Claude, OpenAI, or local Ollama anytime without starting over."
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
          label="Local Matches"
          value={`~${formattedTokensSaved}`}
          tone="ok"
        />
      </div>

      <div className="kg-banner">
        <strong>How Levi learns:</strong> Every confirmed vendor and rule is
        saved locally so repeat transactions match on your computer with zero AI
        calls. When a new vendor appears, Levi sends only scrubbed context to
        whichever model you pick and blocks expired tax-year rules
        automatically.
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
          <strong>Your Tax Memory is empty</strong>
          <p className="muted">
            Finish Guided Setup to initialize your vault folder. Levi builds
            your saved tax rules automatically as you confirm vendors,
            categories, and policies.
          </p>
        </div>
      ) : (
        <>
          <div className="wf-toolbar">
            <input
              type="search"
              className="wf-search"
              aria-label="Search Tax Memory notes"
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
