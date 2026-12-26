import type {
  KnowledgeEdge,
  KnowledgeNode,
  KnowledgeNodeKind,
} from "../types/levi";
export { buildPillEdgeGeometry } from "./knowledgeGraphForces";

export interface PositionedGraphNode {
  readonly node: KnowledgeNode;
  readonly title: string;
  readonly posX: number;
  readonly posY: number;
  readonly pillWidth: number;
  readonly pillHeight: number;
  readonly degree: number;
}

export interface EdgePresentation {
  readonly className: string;
  readonly markerUrl: string;
}

export const GRAPH_WIDTH = 920;
export const GRAPH_HEIGHT = 420;
export const PILL_HEIGHT = 34;

const PILL_MIN_WIDTH = 124;
const PILL_MAX_WIDTH = 236;
const PILL_CHAR_WIDTH = 7.6;
const PILL_HORIZONTAL_PADDING = 44;
const MAX_LABEL_LENGTH = 25;
const TRUNCATED_LABEL_LENGTH = 24;
const COLUMN_X = [148, 460, 768] as const;
const TOP_MARGIN = 56;
const BOTTOM_MARGIN = 56;

export const MARKER_DEFINITIONS: readonly {
  readonly id: string;
  readonly fill: string;
}[] = [
  { id: "kg-arrow", fill: "var(--muted)" },
  { id: "kg-arrow-active", fill: "var(--accent-gold)" },
  { id: "kg-arrow-warn", fill: "var(--warning)" },
];

export const LEGEND_ITEMS: readonly {
  readonly kind: KnowledgeNodeKind;
  readonly label: string;
}[] = [
  { kind: "merchant", label: "Vendor" },
  { kind: "category", label: "Category" },
  { kind: "policy", label: "Standing Policy" },
  { kind: "year_rule", label: "Year Rule" },
];

export function resolveEdgePresentation(
  isWarning: boolean,
  isActive: boolean,
): EdgePresentation {
  if (isWarning) {
    return { className: "kg-edge warn", markerUrl: "url(#kg-arrow-warn)" };
  }
  if (isActive) {
    return { className: "kg-edge active", markerUrl: "url(#kg-arrow-active)" };
  }
  return { className: "kg-edge", markerUrl: "url(#kg-arrow)" };
}

/** Converts internal edge relation identifiers into plain English tags. */
export function formatRelationLabel(relation: string): string {
  return relation.replaceAll("_", " ");
}

/** Truncates long graph node labels cleanly so pill badges stay crisp. */
export function formatNodeTitle(title: string): string {
  if (title.length <= MAX_LABEL_LENGTH) {
    return title;
  }
  return `${title.slice(0, TRUNCATED_LABEL_LENGTH)}…`;
}

/** Computes a generous SVG pill width so bold text never clips the right border. */
export function measurePillWidth(label: string): number {
  const estimated = Math.round(
    label.length * PILL_CHAR_WIDTH + PILL_HORIZONTAL_PADDING,
  );
  return Math.max(PILL_MIN_WIDTH, Math.min(PILL_MAX_WIDTH, estimated));
}

function resolveColumnIndex(kind: KnowledgeNodeKind): 0 | 1 | 2 {
  if (kind === "merchant") {
    return 0;
  }
  if (kind === "category") {
    return 1;
  }
  return 2;
}

function computeDegrees(
  nodes: readonly KnowledgeNode[],
  edges: readonly KnowledgeEdge[],
): Map<string, number> {
  const degrees = new Map<string, number>();
  for (const node of nodes) {
    degrees.set(node.id, 0);
  }
  for (const edge of edges) {
    if (degrees.has(edge.fromId) && degrees.has(edge.toId)) {
      degrees.set(edge.fromId, (degrees.get(edge.fromId) ?? 0) + 1);
      degrees.set(edge.toId, (degrees.get(edge.toId) ?? 0) + 1);
    }
  }
  return degrees;
}

function distributeColumnY(count: number, index: number): number {
  if (count <= 1) {
    return Math.round(GRAPH_HEIGHT / 2);
  }
  const usableHeight = GRAPH_HEIGHT - TOP_MARGIN - BOTTOM_MARGIN;
  const step = usableHeight / (count - 1);
  return Math.round(TOP_MARGIN + index * step);
}

/** Computes a clean 3-column layered layout (Vendors -> Categories -> Policies & Year Rules). */
export function layoutConstellationGraph(
  nodes: readonly KnowledgeNode[],
  edges: readonly KnowledgeEdge[],
): {
  readonly positionedNodes: readonly PositionedGraphNode[];
  readonly nodesById: ReadonlyMap<string, PositionedGraphNode>;
} {
  if (nodes.length === 0) {
    return { positionedNodes: [], nodesById: new Map() };
  }
  const degrees = computeDegrees(nodes, edges);
  const columns: [KnowledgeNode[], KnowledgeNode[], KnowledgeNode[]] = [
    [],
    [],
    [],
  ];
  for (const node of nodes) {
    columns[resolveColumnIndex(node.kind)].push(node);
  }

  const positionedNodes: PositionedGraphNode[] = [];
  const nodesById = new Map<string, PositionedGraphNode>();

  columns.forEach((columnNodes, colIdx) => {
    const posX = COLUMN_X[colIdx] ?? COLUMN_X[1];
    columnNodes.forEach((node, rowIdx) => {
      const title = formatNodeTitle(node.title);
      const positioned: PositionedGraphNode = {
        node,
        title,
        posX,
        posY: distributeColumnY(columnNodes.length, rowIdx),
        pillWidth: measurePillWidth(title),
        pillHeight: PILL_HEIGHT,
        degree: degrees.get(node.id) ?? 0,
      };
      positionedNodes.push(positioned);
      nodesById.set(node.id, positioned);
    });
  });

  return { positionedNodes, nodesById };
}
