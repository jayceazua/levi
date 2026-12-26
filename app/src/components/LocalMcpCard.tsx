import { type ReactElement, useState } from "react";

import {
  DEFAULT_LOCAL_BRIDGE_STATUS,
  LOCAL_MCP_TOOLS,
  buildLocalMcpConfigSnippet,
} from "../data/localMcp";
import { useTauriQuery } from "../hooks/useTauriQuery";
import {
  type LocalBridgeStatusResponse,
  getLocalAgentBridgeStatus,
  isTauriRuntime,
  setLocalAgentBridgeEnabled,
} from "../lib/ipc";

export interface LocalMcpCardProps {
  readonly workspaceRoot: string;
}

interface WorkspaceBridgeOverride {
  readonly workspaceRoot: string;
  readonly status: LocalBridgeStatusResponse;
}

/** Interactive Local MCP Server panel inside Privacy & AI so visitors can inspect and copy Claude/Cursor setup. */
export function LocalMcpCard({
  workspaceRoot,
}: LocalMcpCardProps): ReactElement {
  const [copied, setCopied] = useState(false);
  const [overrideState, setOverrideState] =
    useState<WorkspaceBridgeOverride | null>(null);
  const [bridgeError, setBridgeError] = useState<string | null>(null);

  const trimmedRoot = workspaceRoot.trim();
  const bridgeQuery = useTauriQuery<LocalBridgeStatusResponse>({
    enabled: trimmedRoot.length > 0,
    query: () => getLocalAgentBridgeStatus(trimmedRoot),
    fallback: DEFAULT_LOCAL_BRIDGE_STATUS,
    dependencies: [trimmedRoot],
  });

  const activeStatus =
    overrideState?.workspaceRoot === trimmedRoot
      ? overrideState.status
      : bridgeQuery.data;
  const snippet = buildLocalMcpConfigSnippet(
    activeStatus.enabled,
    trimmedRoot.length > 0 ? trimmedRoot : "~/Taxes",
  );

  const handleCopyConfig = (): void => {
    if (typeof navigator !== "undefined" && "clipboard" in navigator) {
      void navigator.clipboard.writeText(snippet);
    }
    setCopied(true);
  };

  const handleToggleSharedSession = (): void => {
    const nextEnabled = !activeStatus.enabled;
    setBridgeError(null);
    if (!isTauriRuntime() || trimmedRoot.length === 0) {
      setOverrideState({
        workspaceRoot: trimmedRoot,
        status: { ...activeStatus, enabled: nextEnabled },
      });
      return;
    }
    void setLocalAgentBridgeEnabled(trimmedRoot, nextEnabled)
      .then((updatedStatus) => {
        setOverrideState({ workspaceRoot: trimmedRoot, status: updatedStatus });
      })
      .catch((error: unknown) => {
        const message =
          error instanceof Error
            ? error.message
            : "Could not update local channel";
        setBridgeError(message);
      });
  };

  return (
    <div className="preview-box stack-sm" aria-label="Local MCP Server setup">
      <div className="row-between">
        <div>
          <strong>Local MCP Server (Claude, Cursor &amp; AI tools)</strong>
          <p className="muted">
            Connect your own AI assistant directly to Levi on your computer so
            it calls verified local tax tools instead of guessing.
          </p>
        </div>
        <button
          type="button"
          className="btn-secondary"
          onClick={handleCopyConfig}
        >
          {copied ? "✓ Config copied" : "Copy MCP config"}
        </button>
      </div>

      <div className="row-between">
        <div>
          <strong>Share this open session with local AI tools</strong>
          <p className="muted">{activeStatus.transport_label}</p>
        </div>
        <button
          type="button"
          className="btn-secondary"
          onClick={handleToggleSharedSession}
        >
          {activeStatus.enabled
            ? "Session sharing on"
            : "Enable session sharing"}
        </button>
      </div>

      {bridgeError !== null && <p className="muted">{bridgeError}</p>}

      <div className="grid-2">
        <div className="stack-xs">
          {LOCAL_MCP_TOOLS.map((tool) => (
            <div key={tool.name} className="row-between">
              <code className="mono-sm">{tool.name}</code>
              <span className="muted">{tool.summary}</span>
            </div>
          ))}
        </div>
        <pre className="code-pre">{snippet}</pre>
      </div>
    </div>
  );
}
