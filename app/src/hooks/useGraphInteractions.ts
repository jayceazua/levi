import { type PointerEvent, useRef, useState } from "react";

import {
  GRAPH_HEIGHT,
  GRAPH_WIDTH,
  type PositionedGraphNode,
} from "../lib/knowledgeGraphLayout";

interface NodeOffset {
  readonly dx: number;
  readonly dy: number;
}

interface ActiveDrag {
  readonly nodeId: string;
  readonly startClientX: number;
  readonly startClientY: number;
  readonly originOffset: NodeOffset;
}

const MIN_ZOOM = 0.8;
const MAX_ZOOM = 1.6;
const ZOOM_STEP = 0.2;

export interface GraphInteractionState {
  readonly hoveredId: string | null;
  readonly viewBox: string;
  readonly setHoveredId: (nodeId: string | null) => void;
  readonly getCoords: (nodeId: string) => { posX: number; posY: number };
  readonly handlePointerDown: (
    event: PointerEvent<SVGGElement>,
    nodeId: string,
  ) => void;
  readonly handlePointerMove: (event: PointerEvent<SVGSVGElement>) => void;
  readonly handlePointerUp: () => void;
  readonly zoomOut: () => void;
  readonly zoomIn: () => void;
  readonly resetView: () => void;
}

/** Manages zoom, node drag offsets, and SVG viewBox geometry for KnowledgeGraphView. */
export function useGraphInteractions(
  nodesById: ReadonlyMap<string, PositionedGraphNode>,
  onSelectNode: (nodeId: string) => void,
): GraphInteractionState {
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);
  const [offsets, setOffsets] = useState<Record<string, NodeOffset>>({});
  const dragRef = useRef<ActiveDrag | null>(null);

  const getCoords = (nodeId: string): { posX: number; posY: number } => {
    const base = nodesById.get(nodeId);
    if (!base) {
      return { posX: GRAPH_WIDTH / 2, posY: GRAPH_HEIGHT / 2 };
    }
    const delta = offsets[nodeId];
    return {
      posX: base.posX + (delta?.dx ?? 0),
      posY: base.posY + (delta?.dy ?? 0),
    };
  };

  const handlePointerDown = (
    event: PointerEvent<SVGGElement>,
    nodeId: string,
  ): void => {
    event.stopPropagation();
    onSelectNode(nodeId);
    dragRef.current = {
      nodeId,
      startClientX: event.clientX,
      startClientY: event.clientY,
      originOffset: offsets[nodeId] ?? { dx: 0, dy: 0 },
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const handlePointerMove = (event: PointerEvent<SVGSVGElement>): void => {
    const activeDrag = dragRef.current;
    if (!activeDrag) {
      return;
    }
    const bounds = event.currentTarget.getBoundingClientRect();
    if (bounds.width <= 0 || bounds.height <= 0) {
      return;
    }
    const viewWidth = GRAPH_WIDTH / zoom;
    const viewHeight = GRAPH_HEIGHT / zoom;
    const deltaX =
      ((event.clientX - activeDrag.startClientX) / bounds.width) * viewWidth;
    const deltaY =
      ((event.clientY - activeDrag.startClientY) / bounds.height) * viewHeight;

    setOffsets((previous) => ({
      ...previous,
      [activeDrag.nodeId]: {
        dx: Math.round(activeDrag.originOffset.dx + deltaX),
        dy: Math.round(activeDrag.originOffset.dy + deltaY),
      },
    }));
  };

  const handlePointerUp = (): void => {
    dragRef.current = null;
  };

  const zoomOut = (): void => {
    setZoom((current) =>
      Math.max(MIN_ZOOM, Number((current - ZOOM_STEP).toFixed(2))),
    );
  };

  const zoomIn = (): void => {
    setZoom((current) =>
      Math.min(MAX_ZOOM, Number((current + ZOOM_STEP).toFixed(2))),
    );
  };

  const resetView = (): void => {
    setZoom(1);
    setOffsets({});
  };

  const viewWidth = Math.round(GRAPH_WIDTH / zoom);
  const viewHeight = Math.round(GRAPH_HEIGHT / zoom);
  const viewOriginX = Math.round((GRAPH_WIDTH - viewWidth) / 2);
  const viewOriginY = Math.round((GRAPH_HEIGHT - viewHeight) / 2);
  const viewBox = `${String(viewOriginX)} ${String(viewOriginY)} ${String(viewWidth)} ${String(viewHeight)}`;

  return {
    hoveredId,
    viewBox,
    setHoveredId,
    getCoords,
    handlePointerDown,
    handlePointerMove,
    handlePointerUp,
    zoomOut,
    zoomIn,
    resetView,
  };
}
