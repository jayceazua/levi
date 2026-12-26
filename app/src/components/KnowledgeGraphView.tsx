import { type KeyboardEvent, type ReactElement, useMemo } from "react";

import { useGraphInteractions } from "../hooks/useGraphInteractions";
import { nodeKindLabel } from "../lib/knowledge";
import {
  MARKER_DEFINITIONS,
  layoutConstellationGraph,
} from "../lib/knowledgeGraphLayout";
import type {
  KnowledgeEdge,
  KnowledgeNode,
  KnowledgeWarning,
} from "../types/levi";
import { KnowledgeGraphSvgEdges } from "./KnowledgeGraphSvgEdges";
import { KnowledgeGraphToolbar } from "./KnowledgeGraphToolbar";

export interface KnowledgeGraphViewProps {
  readonly nodes: readonly KnowledgeNode[];
  readonly edges: readonly KnowledgeEdge[];
  readonly warnings: readonly KnowledgeWarning[];
  readonly selectedId: string;
  readonly onSelectNode: (nodeId: string) => void;
}

function handleNodeKey(
  event: KeyboardEvent<SVGGElement>,
  nodeId: string,
  onSelectNode: (nodeId: string) => void,
): void {
  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    onSelectNode(nodeId);
  }
}

/** Interactive 3-column knowledge graph with rounded pill nodes, drag, zoom, and 1-hop focus. */
export function KnowledgeGraphView({
  nodes,
  edges,
  warnings,
  selectedId,
  onSelectNode,
}: KnowledgeGraphViewProps): ReactElement {
  const { positionedNodes, nodesById } = useMemo(
    () => layoutConstellationGraph(nodes, edges),
    [nodes, edges],
  );
  const graph = useGraphInteractions(nodesById, onSelectNode);
  const focusNodeId = graph.hoveredId ?? selectedId;

  const connectedNodeIds = useMemo(() => {
    const connected = new Set<string>();
    if (focusNodeId.length === 0) {
      return connected;
    }
    connected.add(focusNodeId);
    for (const edge of edges) {
      if (edge.fromId === focusNodeId) {
        connected.add(edge.toId);
      } else if (edge.toId === focusNodeId) {
        connected.add(edge.fromId);
      }
    }
    return connected;
  }, [edges, focusNodeId]);

  const mismatchPairs = useMemo(
    () =>
      new Set<string>(
        warnings
          .filter((warning) => warning.kind === "year_mismatch")
          .map((warning) => `${warning.fromId}->${warning.targetId}`),
      ),
    [warnings],
  );

  return (
    <div className="kg-canvas-wrap">
      <KnowledgeGraphToolbar
        onZoomOut={graph.zoomOut}
        onZoomIn={graph.zoomIn}
        onReset={graph.resetView}
      />

      <div className="kg-svg-scroll">
        <svg
          className="kg-svg"
          viewBox={graph.viewBox}
          role="img"
          aria-label="Interactive local knowledge graph showing linked vendors, categories, policies, and tax-year rules"
          onPointerMove={graph.handlePointerMove}
          onPointerUp={graph.handlePointerUp}
          onPointerCancel={graph.handlePointerUp}
        >
          <defs>
            {MARKER_DEFINITIONS.map((markerDefinition) => (
              <marker
                key={markerDefinition.id}
                id={markerDefinition.id}
                viewBox="0 0 10 10"
                refX="8"
                refY="5"
                markerWidth="6"
                markerHeight="6"
                orient="auto-start-reverse"
              >
                <path d="M 0 0 L 10 5 L 0 10 z" fill={markerDefinition.fill} />
              </marker>
            ))}
          </defs>

          <KnowledgeGraphSvgEdges
            edges={edges}
            nodesById={nodesById}
            focusNodeId={focusNodeId}
            mismatchPairs={mismatchPairs}
            getCoords={graph.getCoords}
          />

          {positionedNodes.map((positionedNode) => {
            const { node, title, pillWidth, pillHeight } = positionedNode;
            const pos = graph.getCoords(node.id);
            const halfWidth = pillWidth / 2;
            const halfHeight = pillHeight / 2;
            const isSelected = node.id === selectedId;
            const isFocused = node.id === focusNodeId;
            const isConnected =
              focusNodeId.length === 0 || connectedNodeIds.has(node.id);
            const isYearMismatch = warnings.some(
              (warning) =>
                warning.kind === "year_mismatch" &&
                (warning.fromId === node.id || warning.targetId === node.id),
            );
            return (
              <g
                key={node.id}
                transform={`translate(${String(pos.posX)}, ${String(pos.posY)})`}
                className={`kg-node kg-pill-node kind-${node.kind}${isSelected || isFocused ? " selected" : ""}${isYearMismatch ? " warn" : ""}${isConnected ? "" : " kg-dimmed"}`}
                role="button"
                tabIndex={0}
                aria-label={`${node.title} (${nodeKindLabel(node.kind)})`}
                onPointerDown={(event) => {
                  graph.handlePointerDown(event, node.id);
                }}
                onMouseEnter={() => {
                  graph.setHoveredId(node.id);
                }}
                onMouseLeave={() => {
                  graph.setHoveredId(null);
                }}
                onKeyDown={(event) => {
                  handleNodeKey(event, node.id, onSelectNode);
                }}
              >
                <rect
                  x={-halfWidth}
                  y={-halfHeight}
                  width={pillWidth}
                  height={pillHeight}
                  rx={17}
                  className="kg-pill-box"
                />
                <circle
                  cx={-halfWidth + 15}
                  cy={0}
                  r={4.5}
                  className="kg-node-dot"
                />
                <text
                  x={-halfWidth + 27}
                  y={4}
                  textAnchor="start"
                  className="kg-pill-title"
                >
                  {title}
                </text>
              </g>
            );
          })}
        </svg>
      </div>
    </div>
  );
}
