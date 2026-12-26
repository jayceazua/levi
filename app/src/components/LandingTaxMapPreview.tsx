import { type ReactElement, useState } from "react";

import {
  LANDING_TAX_MAP_EDGES,
  LANDING_TAX_MAP_NODES,
  type MiniTaxMapNode,
} from "../data/landingTaxMap";

const NODE_HEIGHT = 44;

function buildSmoothCurve(
  source: MiniTaxMapNode,
  target: MiniTaxMapNode,
): string {
  const startX = source.centerX + source.width / 2;
  const endX = target.centerX - target.width / 2;
  if (endX - startX > 200) {
    const startY = source.centerY + NODE_HEIGHT / 2;
    const endY = target.centerY + NODE_HEIGHT / 2;
    return `M ${String(source.centerX)} ${String(startY)} C ${String(source.centerX)} 268, ${String(target.centerX)} 268, ${String(target.centerX)} ${String(endY)}`;
  }
  const controlOffset = Math.max(28, (endX - startX) * 0.45);
  return `M ${String(startX)} ${String(source.centerY)} C ${String(startX + controlOffset)} ${String(source.centerY)}, ${String(endX - controlOffset)} ${String(target.centerY)}, ${String(endX)} ${String(target.centerY)}`;
}

function resolveMiniEdgeClass(isWarning: boolean, isActive: boolean): string {
  if (isWarning) {
    return "kg-edge warn";
  }
  if (isActive) {
    return "kg-edge active";
  }
  return "kg-edge";
}

export interface LandingTaxMapPreviewProps {
  readonly selectedId?: string;
  readonly onSelectId?: (nodeId: string) => void;
}

/** Clean 3-column interactive knowledge graph preview with rounded pill nodes and curved edges. */
export function LandingTaxMapPreview({
  selectedId: controlledId,
  onSelectId,
}: LandingTaxMapPreviewProps): ReactElement {
  const [internalId, setInternalId] = useState("cloud");
  const selectedId = controlledId ?? internalId;
  const setSelectedId = (nodeId: string): void => {
    if (onSelectId !== undefined) {
      onSelectId(nodeId);
    } else {
      setInternalId(nodeId);
    }
  };
  const nodeById = new Map(
    LANDING_TAX_MAP_NODES.map((node) => [node.id, node]),
  );
  const activeNode = nodeById.get(selectedId) ?? LANDING_TAX_MAP_NODES[0];

  const isConnected = (nodeId: string): boolean =>
    nodeId === selectedId ||
    LANDING_TAX_MAP_EDGES.some(
      (edge) =>
        (edge.from === selectedId && edge.to === nodeId) ||
        (edge.to === selectedId && edge.from === nodeId),
    );

  return (
    <div className="kg-mini-wrap">
      <div className="kg-mini-legend" aria-hidden="true">
        <span className="kg-legend-item">
          <i className="kg-legend-dot" /> Vendor
        </span>
        <span className="kg-legend-item">
          <i className="kg-legend-dot kind-category" /> Category
        </span>
        <span className="kg-legend-item">
          <i className="kg-legend-dot kind-policy" /> Policy
        </span>
        <span className="kg-legend-item">
          <i className="kg-legend-dot kind-warn" /> Blocked Rule
        </span>
      </div>

      <svg
        className="kg-mini-svg"
        viewBox="0 0 562 276"
        role="img"
        aria-label="Interactive knowledge graph preview showing linked vendors, categories, safety policy, and blocked expired rules"
      >
        {LANDING_TAX_MAP_EDGES.map((edge) => {
          const source = nodeById.get(edge.from);
          const target = nodeById.get(edge.to);
          if (!source || !target) {
            return null;
          }
          const active = edge.from === selectedId || edge.to === selectedId;
          const baseClass = resolveMiniEdgeClass(Boolean(edge.warn), active);
          const dimmedSuffix = active || edge.warn ? "" : " kg-dimmed";
          return (
            <path
              key={`${edge.from}-${edge.to}`}
              d={buildSmoothCurve(source, target)}
              className={`${baseClass}${dimmedSuffix}`}
            />
          );
        })}

        {LANDING_TAX_MAP_NODES.map((node) => {
          const selected = node.id === selectedId;
          const connected = isConnected(node.id);
          const halfWidth = node.width / 2;
          const halfHeight = NODE_HEIGHT / 2;
          return (
            <g
              key={node.id}
              transform={`translate(${String(node.centerX)}, ${String(node.centerY)})`}
              className={`kg-node kg-pill-node kind-${node.kind}${selected ? " selected" : ""}${node.kind === "year_rule" ? " warn" : ""}${connected ? "" : " kg-dimmed"}`}
              role="button"
              tabIndex={0}
              aria-label={node.label}
              onClick={() => {
                setSelectedId(node.id);
              }}
              onMouseEnter={() => {
                setSelectedId(node.id);
              }}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  setSelectedId(node.id);
                }
              }}
            >
              <rect
                x={-halfWidth}
                y={-halfHeight}
                width={node.width}
                height={NODE_HEIGHT}
                rx={12}
                className="kg-pill-box"
              />
              <circle
                cx={-halfWidth + 16}
                cy={0}
                r={5}
                className="kg-node-dot"
              />
              <text
                x={-halfWidth + 28}
                y={-3}
                textAnchor="start"
                className="kg-pill-title"
              >
                {node.label}
              </text>
              <text
                x={-halfWidth + 28}
                y={12}
                textAnchor="start"
                className="kg-pill-sub"
              >
                {node.sublabel}
              </text>
            </g>
          );
        })}
      </svg>

      {activeNode !== undefined && (
        <div className="kg-mini-caption">
          <strong>{activeNode.label}</strong>
          <span className="muted">{activeNode.detail}</span>
        </div>
      )}
    </div>
  );
}
