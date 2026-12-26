/** Stateful in-memory Tauri v2 backend simulator running in Node for deterministic E2E evals. */

import {
  type MockStatementFile,
  parseMockCsvStatements,
} from "./csvReconciler";
import {
  type BackfillCommitItem,
  type VaultYearEntry,
  buildMockVaultRecords,
  commitMockBackfill,
  planMockBackfill,
} from "./mockVaultHelpers";
import { evaluateMockTaxResearch } from "./mockResearchEvaluator";
import { MockRsiStore } from "./mockRsiEvaluator";
import { evaluateMockEvidencePacket } from "./packetEvaluator";

export interface MockDesktopSeed {
  readonly initialWorkspaceRoot?: string;
  readonly initialVaultYears?: readonly number[];
  readonly dialogPickedFolder?: string;
  readonly dialogPickedFiles?: readonly string[];
}

type IpcArgs = Readonly<Record<string, unknown>>;
type CommandHandler = (args: IpcArgs) => unknown;

function readStringArg(args: IpcArgs, key: string, fallback: string): string {
  const raw = args[key];
  return typeof raw === "string" ? raw : fallback;
}

function readNumberArg(args: IpcArgs, key: string, fallback: number): number {
  const raw = args[key];
  return typeof raw === "number" && Number.isFinite(raw) ? raw : fallback;
}

/** Deterministic stateful backend replacing raw Tauri commands during Playwright E2E evals. */
export class MockDesktopBackend {
  private readonly seed: MockDesktopSeed;
  private readonly vaultMap = new Map<number, VaultYearEntry>();
  private readonly seenHashes = new Set<string>();
  private readonly auditEvents: Record<string, unknown>[] = [];
  private readonly rsiStore = new MockRsiStore();
  private readonly handlers: Readonly<Record<string, CommandHandler>>;
  private savedProfile: Record<string, unknown> | null = null;

  constructor(seed: MockDesktopSeed = {}) {
    this.seed = seed;
    for (const year of seed.initialVaultYears ?? []) {
      this.vaultMap.set(year, {
        year,
        fileCount: 1,
        files: [`${String(year)}_initial_record.pdf`],
      });
    }
    this.handlers = this.buildHandlers();
  }

  getSavedProfile(): Record<string, unknown> | null {
    return this.savedProfile;
  }

  invoke(command: string, args: IpcArgs = {}): unknown {
    const handler = this.handlers[command];
    return handler ? handler(args) : {};
  }

  private handleInitWorkspace(args: IpcArgs): Record<string, unknown> {
    const taxYear = readNumberArg(args, "taxYear", 2025);
    const root = readStringArg(args, "root", "/tmp/levi-e2e-vault");
    this.savedProfile = (args["userProfile"] ?? {}) as Record<string, unknown>;
    if (!this.vaultMap.has(taxYear)) {
      this.vaultMap.set(taxYear, {
        year: taxYear,
        fileCount: 1,
        files: ["_levi/profile.json"],
      });
    }
    return {
      profile_path: `${root}/_levi/profile.json`,
      classifier_memory_path: `${root}/_levi/classifier.json`,
      knowledge_dir: `${root}/_levi/knowledge`,
      active_forms: ["Form 1040"],
      scope_warnings: [],
    };
  }

  private buildHandlers(): Readonly<Record<string, CommandHandler>> {
    return {
      "plugin:dialog|open": (args) => {
        const options = (args["options"] ?? {}) as IpcArgs;
        return options["directory"] === true
          ? (this.seed.dialogPickedFolder ?? "/tmp/levi-e2e-vault")
          : (this.seed.dialogPickedFiles ?? []);
      },
      init_workspace: (args) => this.handleInitWorkspace(args),
      load_workspace_profile: () => {
        if (this.savedProfile === null) {
          throw new Error("Profile not initialized yet");
        }
        return this.savedProfile;
      },
      scan_vault_years: () => buildMockVaultRecords(this.vaultMap),
      create_tax_year_folder: (args) => {
        const year = readNumberArg(args, "taxYear", 2025);
        if (!this.vaultMap.has(year)) {
          this.vaultMap.set(year, { year, fileCount: 0, files: [] });
        }
        return `${readStringArg(args, "root", "/tmp")}/${String(year)} Taxes`;
      },
      plan_backfill_import: (args) =>
        planMockBackfill(
          Array.isArray(args["sourcePaths"])
            ? (args["sourcePaths"] as string[])
            : [],
          this.seenHashes,
        ),
      commit_backfill_import: (args) =>
        commitMockBackfill(
          Array.isArray(args["items"])
            ? (args["items"] as BackfillCommitItem[])
            : [],
          this.vaultMap,
          this.seenHashes,
        ),
      ingest_statements: (args) =>
        parseMockCsvStatements(
          readStringArg(args, "beginningBalance", "0"),
          readStringArg(args, "statementEndingBalance", "0"),
          (args["files"] ?? []) as MockStatementFile[],
        ),
      evaluate_evidence_packet: (args) =>
        evaluateMockEvidencePacket(
          args["packet"] ?? {},
          args["forFiling"] !== false,
        ),
      get_network_audit_summary: () => ({
        total_bytes_sent: 0,
        request_count: 0,
        recent_entries: [],
      }),
      load_audit_sign_offs: () => {
        const lastEvent = this.auditEvents[this.auditEvents.length - 1];
        return {
          effective_status:
            lastEvent !== undefined
              ? readStringArg(lastEvent, "status", "draft")
              : "draft",
          events: this.auditEvents,
        };
      },
      record_audit_sign_off: (args) => {
        const event = (args["event"] ?? {}) as Record<string, unknown>;
        this.auditEvents.push(event);
        return {
          effective_status: readStringArg(event, "status", "reviewed"),
          events: this.auditEvents,
        };
      },
      load_first_pass_return: () => null,
      load_knowledge_graph: () => ({
        nodes: [],
        stats: {
          node_count: 0,
          edge_count: 0,
          timeless_count: 0,
          year_scoped_count: 0,
          estimated_tokens_saved: 0,
        },
        warnings: [],
      }),
      load_classifier_policies: () => [],
      load_carryforward_ledger: () => ({
        schema_version: 1,
        through_tax_year: 2025,
        balances: {},
        shareholder_basis: [],
        fixed_assets: [],
      }),
      federal_deadlines: (args) => [
        {
          due_date: `${String(readNumberArg(args, "taxYear", 2025) + 1)}-04-15`,
          label: "Federal Form 1040 Filing & Payment Due",
          form_ref: "Form 1040",
        },
      ],
      plan_pdf_inbox: () => [],
      compute_sha256_hex: () =>
        "e2e0000000000000000000000000000000000000000000000000000000000001",
      load_rsi_state: () => this.rsiStore.loadState(),
      run_rsi_cycle: (args) => {
        const req = (args["request"] ?? {}) as Record<string, unknown>;
        return this.rsiStore.runCycle(readNumberArg(req, "tax_year", 2025));
      },
      rollback_rsi_cycle: (args) =>
        this.rsiStore.rollbackCycle(readStringArg(args, "cycleId", "")),
      run_tax_research: (args) => evaluateMockTaxResearch(args),
    };
  }
}
