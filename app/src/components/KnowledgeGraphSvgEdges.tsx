import type { ReactElement } from "react";

import {
  type PositionedGraphNode,
  buildPillEdgeGeometry,
  formatRelationLabel,
  resolveEdgePresentation,
} from "../lib/knowledgeGraphLayout";
import type { KnowledgeEdge } from "../types/levi";

export interface KnowledgeGraphSvgEdgesProps {
  readonly edges: readonly KnowledgeEdge[];
  readonly nodesById: ReadonlyMap<string, PositionedGraphNode>;
  readonly focusNodeId: string;
  readonly mismatchPairs: ReadonlySet<string>;
  readonly getCoords: (nodeId: string) => { posX: number; posY: number };
}

/** Renders directed SVG Bezier edges and relationship labels anchored cleanly outside pill nodes. */
export function KnowledgeGraphSvgEdges({
  edges,
  nodesById,
  focusNodeId,
  mismatchPairs,
  getCoords,
}: KnowledgeGraphSvgEdgesProps): ReactElement {
  return (
    <>
      {edges.map((edge) => {
        const sourceBase = nodesById.get(edge.fromId);
        const targetBase = nodesById.get(edge.toId);
        if (!sourceBase || !targetBase) {
          return null;
        }
        const sourcePos = getCoords(edge.fromId);
        const targetPos = getCoords(edge.toId);
        const isWarning = mismatchPairs.has(`${edge.fromId}->${edge.toId}`);
        const isActive =
          edge.fromId === focusNodeId || edge.toId === focusNodeId;
        const isDimmed = focusNodeId.length > 0 && !isActive && !isWarning;
        const presentation = resolveEdgePresentation(isWarning, isActive);
        const geometry = buildPillEdgeGeometry(
          {
            posX: sourcePos.posX,
            posY: sourcePos.posY,
            halfW: sourceBase.pillWidth / 2,
            halfH: sourceBase.pillHeight / 2,
          },
          {
            posX: targetPos.posX,
            posY: targetPos.posY,
            halfW: targetBase.pillWidth / 2,
            halfH: targetBase.pillHeight / 2,
          },
        );
        return (
          <g
            key={`${edge.fromId}-${edge.toId}-${edge.relation}`}
            className={isDimmed ? "kg-dimmed" : undefined}
          >
            <path
              d={geometry.path}
              className={presentation.className}
              markerEnd={presentation.markerUrl}
            />
            {(isActive || isWarning) && (
              <text
                x={geometry.labelX}
                y={geometry.labelY - 7}
                textAnchor="middle"
                className={`kg-edge-label${isWarning ? " warn" : ""}`}
              >
                {formatRelationLabel(edge.relation)}
              </text>
            )}
          </g>
        );
      })}
    </>
  );
}
