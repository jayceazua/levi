import type { ReactElement } from "react";

import { LEGEND_ITEMS } from "../lib/knowledgeGraphLayout";

export interface KnowledgeGraphToolbarProps {
  readonly onZoomOut: () => void;
  readonly onZoomIn: () => void;
  readonly onReset: () => void;
}

/** Legend and zoom/reset control strip for the interactive Tax RSI Intel canvas. */
export function KnowledgeGraphToolbar({
  onZoomOut,
  onZoomIn,
  onReset,
}: KnowledgeGraphToolbarProps): ReactElement {
  return (
    <div className="kg-toolbar-bar">
      <div className="kg-legend" aria-label="Node types">
        {LEGEND_ITEMS.map((item) => (
          <span key={item.kind} className="kg-legend-item">
            <span className={`kg-legend-dot kind-${item.kind}`} />
            <span>{item.label}</span>
          </span>
        ))}
      </div>
      <div className="kg-zoom-controls">
        <span className="muted">Drag nodes to explore</span>
        <button
          type="button"
          className="pill-btn"
          aria-label="Zoom out"
          onClick={onZoomOut}
        >
          −
        </button>
        <button
          type="button"
          className="pill-btn"
          aria-label="Zoom in"
          onClick={onZoomIn}
        >
          +
        </button>
        <button type="button" className="pill-btn" onClick={onReset}>
          Reset
        </button>
      </div>
    </div>
  );
}
