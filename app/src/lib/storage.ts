import type { StorageChoice } from "../types/levi";

export function workspaceRootLabel(storage: StorageChoice): string {
  return storage === "local" ? "~/Taxes/" : "~/Dropbox/Levi_Taxes/";
}

/** Formats the exact local workspace folder structure created on the user's device. */
export function buildWorkspaceTree(
  storage: StorageChoice,
  taxYear: number,
): string {
  return [
    workspaceRootLabel(storage),
    "├── _levi/",
    "│   ├── profile.json           # Setup profile & filing preferences",
    "│   ├── pii_vault.enc          # Optional passphrase-locked tax IDs",
    "│   ├── classifier_data.md     # Saved vendor & deduction rules",
    "│   └── knowledge/             # Local Tax RSI Markdown graph",
    `└── ${String(taxYear)}/`,
    "    ├── 01_inbox/              # Drop new PDF, CSV, OFX, QIF, MT940, or XML",
    "    ├── 02_source_docs/        # Sorted statements, W-2s, 1099s & receipts",
    "    ├── 03_working/            # Reconciled ledger & working snapshots",
    "    └── 04_audit_binder/       # Exported XFDF, workbook & summary",
  ].join("\n");
}
