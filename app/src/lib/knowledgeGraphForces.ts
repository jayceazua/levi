export interface NodeCoord {
  posX: number;
  posY: number;
}

export interface PillAnchor {
  readonly posX: number;
  readonly posY: number;
  readonly halfW: number;
  readonly halfH: number;
}

const HORIZONTAL_BEZIER_MIN_GAP = 24;
const TARGET_ARROW_PADDING = 6;
const SOURCE_EDGE_PADDING = 1;

export function clampNumber(
  value: number,
  minimum: number,
  maximum: number,
): number {
  return Math.max(minimum, Math.min(maximum, value));
}

function computeBoxIntersection(
  fromX: number,
  fromY: number,
  toX: number,
  toY: number,
  halfW: number,
  halfH: number,
  padding: number,
): NodeCoord {
  const dx = toX - fromX;
  const dy = toY - fromY;
  const paddedW = halfW + padding;
  const paddedH = halfH + padding;
  const scaleX = Math.abs(dx) > 0.001 ? paddedW / Math.abs(dx) : Infinity;
  const scaleY = Math.abs(dy) > 0.001 ? paddedH / Math.abs(dy) : Infinity;
  const factor = Math.min(scaleX, scaleY, 1);
  return { posX: fromX + dx * factor, posY: fromY + dy * factor };
}

/** Builds a smooth SVG edge anchored cleanly outside the borders of two rounded pill nodes. */
export function buildPillEdgeGeometry(
  source: PillAnchor,
  target: PillAnchor,
): {
  readonly path: string;
  readonly labelX: number;
  readonly labelY: number;
} {
  const dx = target.posX - source.posX;
  const horizontalGap = Math.abs(dx) - (source.halfW + target.halfW);
  if (horizontalGap > HORIZONTAL_BEZIER_MIN_GAP) {
    const dir = dx >= 0 ? 1 : -1;
    const startX = source.posX + dir * (source.halfW + SOURCE_EDGE_PADDING);
    const startY = source.posY;
    const endX = target.posX - dir * (target.halfW + TARGET_ARROW_PADDING);
    const endY = target.posY;
    const ctrl = Math.max(36, Math.abs(endX - startX) * 0.45);
    return {
      path: `M ${String(Math.round(startX))} ${String(Math.round(startY))} C ${String(Math.round(startX + dir * ctrl))} ${String(Math.round(startY))}, ${String(Math.round(endX - dir * ctrl))} ${String(Math.round(endY))}, ${String(Math.round(endX))} ${String(Math.round(endY))}`,
      labelX: Math.round((startX + endX) / 2),
      labelY: Math.round((startY + endY) / 2),
    };
  }

  const start = computeBoxIntersection(
    source.posX,
    source.posY,
    target.posX,
    target.posY,
    source.halfW,
    source.halfH,
    SOURCE_EDGE_PADDING,
  );
  const end = computeBoxIntersection(
    target.posX,
    target.posY,
    source.posX,
    source.posY,
    target.halfW,
    target.halfH,
    TARGET_ARROW_PADDING,
  );
  return {
    path: `M ${String(Math.round(start.posX))} ${String(Math.round(start.posY))} L ${String(Math.round(end.posX))} ${String(Math.round(end.posY))}`,
    labelX: Math.round((start.posX + end.posX) / 2),
    labelY: Math.round((start.posY + end.posY) / 2),
  };
}
