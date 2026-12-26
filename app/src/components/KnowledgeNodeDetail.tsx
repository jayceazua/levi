import { type ReactElement, useState } from "react";

import { buildNeighborIds, nodeKindLabel } from "../lib/knowledge";
import type {
  KnowledgeEdge,
  KnowledgeNode,
  KnowledgeWarning,
} from "../types/levi";

export interface KnowledgeNodeDetailProps {
  readonly node: KnowledgeNode;
  readonly allNodes: readonly KnowledgeNode[];
  readonly edges: readonly KnowledgeEdge[];
  readonly warnings: readonly KnowledgeWarning[];
  readonly taxYear: number;
  readonly onSelectNode: (nodeId: string) => void;
  readonly onSaveMarkdown?:
    | ((node: KnowledgeNode, updatedMarkdown: string) => Promise<boolean>)
    | undefined;
}

function buildSaveNoticeMessage(
  relativePath: string,
  savedLive: boolean | null,
): string {
  if (savedLive === null) {
    return `Updated in this preview. In the desktop app, changes save directly to your ${relativePath} note.`;
  }
  if (savedLive) {
    return `Saved to your notes (${relativePath}).`;
  }
  return "Updated in preview only (could not save to disk).";
}

/** Detail pane showing editable local note contents, connected topics, and year checks. */
export function KnowledgeNodeDetail({
  node,
  allNodes,
  edges,
  warnings,
  taxYear,
  onSelectNode,
  onSaveMarkdown,
}: KnowledgeNodeDetailProps): ReactElement {
  const neighborIds = buildNeighborIds(node.id, edges);
  const nodeWarnings = warnings.filter(
    (warning) => warning.fromId === node.id || warning.targetId === node.id,
  );
  const [isEditing, setIsEditing] = useState(false);
  const [markdownDraft, setMarkdownDraft] = useState(node.summary);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  async function handleSaveChanges(): Promise<void> {
    setIsEditing(false);
    if (!onSaveMarkdown) {
      setSavedNotice(buildSaveNoticeMessage(node.relativePath, null));
      return;
    }
    const savedLive = await onSaveMarkdown(node, markdownDraft);
    setSavedNotice(buildSaveNoticeMessage(node.relativePath, savedLive));
  }

  function handlePrimaryButtonClick(): void {
    if (!isEditing) {
      setIsEditing(true);
      setSavedNotice(null);
      return;
    }
    void handleSaveChanges();
  }

  const scopeLabel =
    node.taxYear !== null ? `TY ${String(node.taxYear)}` : "All years";

  return (
    <div className="kg-detail">
      <div className="kg-detail-header">
        <div>
          <span className="pill">
            {nodeKindLabel(node.kind)} · {scopeLabel}
          </span>
          <h3>{node.title}</h3>
          <p className="muted mono-sm">Saved note: {node.relativePath}</p>
        </div>
        <div className="pills pills-nowrap">
          <button
            type="button"
            className="pill-btn"
            onClick={handlePrimaryButtonClick}
          >
            {isEditing ? "Save Note" : "Edit Note"}
          </button>
          {nodeWarnings.length > 0 ? (
            <span className="sev-pill sev-warn">Year mismatch</span>
          ) : (
            <span className="sev-pill sev-green">Fresh for TY {taxYear}</span>
          )}
        </div>
      </div>

      {savedNotice !== null && (
        <div className="kg-banner" role="status">
          {savedNotice}
        </div>
      )}

      {nodeWarnings.map((warning) => (
        <div
          key={`${warning.fromId}-${warning.targetId}-${warning.kind}`}
          className="kg-warning-box"
        >
          <strong>⚠ Freshness Guard:</strong> {warning.message}
        </div>
      ))}

      {isEditing ? (
        <textarea
          className="kg-markdown"
          rows={9}
          aria-label="Edit node Markdown"
          value={markdownDraft}
          onChange={(event) => {
            setMarkdownDraft(event.target.value);
          }}
        />
      ) : (
        <pre className="kg-markdown">{markdownDraft}</pre>
      )}

      <div className="kg-neighbors">
        <span className="label-sm">Connected notes</span>
        <div className="pills">
          {neighborIds.length === 0 ? (
            <span className="muted">No linked neighbors yet.</span>
          ) : (
            neighborIds.map((neighborId) => {
              const targetNode = allNodes.find(
                (candidate) => candidate.id === neighborId,
              );
              if (!targetNode) {
                return null;
              }
              return (
                <button
                  key={neighborId}
                  type="button"
                  className="pill-btn"
                  onClick={() => {
                    onSelectNode(targetNode.id);
                  }}
                >
                  {targetNode.title}
                </button>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
