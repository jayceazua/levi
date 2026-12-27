import type { LocalBridgeStatusResponse } from "../lib/ipc";

export interface LocalMcpToolSummary {
  readonly name: string;
  readonly summary: string;
}

export const LOCAL_MCP_TOOLS: readonly LocalMcpToolSummary[] = [
  {
    name: "levi_reconcile_statement",
    summary: "Balances CSV, OFX, QIF, MT940, and CAMT.053 feeds to $0.00",
  },
  {
    name: "levi_organize_first_pass",
    summary: "Sorts messy tax PDFs and extracts Form 1040 lines locally",
  },
  {
    name: "levi_evaluate_form_1120s",
    summary: "Computes S-Corp K-1s, Form 7203 basis, and salary checks",
  },
  {
    name: "levi_evaluate_form_1065",
    summary: "Computes Partnership K-1 splits, guaranteed payments & capital",
  },
  {
    name: "levi_run_tax_research",
    summary: "Answers year-pinned federal tax questions with IRS citations",
  },
  {
    name: "levi_run_rsi_cycle",
    summary:
      "Saves confirmed vendor rules to your local Tax Memory with 1-click undo",
  },
];

export const DEFAULT_LOCAL_BRIDGE_STATUS: LocalBridgeStatusResponse = {
  enabled: false,
  transport_label: "Private to your account · No open network ports",
  connected_agents_count: 0,
  stays_unlocked_until_close: true,
};

export function buildLocalMcpConfigSnippet(
  sharedSession: boolean,
  workspaceRoot: string,
): string {
  const argsLine = sharedSession
    ? `["--connect-local", ${JSON.stringify(workspaceRoot)}]`
    : "[]";
  return `{
  "mcpServers": {
    "levi": {
      "command": "levi_mcp",
      "args": ${argsLine}
    }
  }
}`;
}
