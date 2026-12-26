import type { ReactElement } from "react";

import { useBackfillImport } from "../hooks/useBackfillImport";
import { BackfillAddYearBar } from "./BackfillAddYearBar";
import { BackfillHeaderBar } from "./BackfillHeaderBar";
import { BackfillPlanTable } from "./BackfillPlanTable";

export interface BackfillDropPanelProps {
  readonly workspaceRoot: string;
  readonly activeTaxYear: number;
  readonly vaultYears: readonly number[];
  readonly onVaultUpdated: () => void;
  readonly onAddDemoYear?: ((year: number) => void) | undefined;
  readonly onSelectYear: (year: number) => void;
}

/** Anytime multi-year backfill panel composing file scan, manual year add, and confirm table. */
export function BackfillDropPanel({
  workspaceRoot,
  activeTaxYear,
  vaultYears,
  onVaultUpdated,
  onAddDemoYear,
  onSelectYear,
}: BackfillDropPanelProps): ReactElement {
  const backfill = useBackfillImport(
    workspaceRoot,
    activeTaxYear,
    onVaultUpdated,
    onSelectYear,
    onAddDemoYear,
  );

  return (
    <div className="preview-box stack-sm">
      <BackfillHeaderBar
        isBusy={backfill.isBusy}
        onPickFiles={() => {
          void backfill.pickFiles();
        }}
        onPickFolder={() => {
          void backfill.pickFolder();
        }}
      />

      <BackfillAddYearBar
        vaultYears={vaultYears}
        activeTaxYear={activeTaxYear}
        isBusy={backfill.isBusy}
        onAddYear={(yearToCreate) => {
          void backfill.addEmptyYear(yearToCreate);
        }}
      />

      {backfill.rows.length > 0 && (
        <BackfillPlanTable
          rows={backfill.rows}
          isBusy={backfill.isBusy}
          onToggleRow={(rowIndex, included) => {
            backfill.updateRow(rowIndex, { included });
          }}
          onChangeYear={(rowIndex, year) => {
            backfill.updateRow(rowIndex, { year });
          }}
          onChangeKind={(rowIndex, kind) => {
            backfill.updateRow(rowIndex, { kind });
          }}
          onCancel={backfill.clearRows}
          onCommit={() => {
            void backfill.commitImport();
          }}
        />
      )}

      {backfill.errorMessage !== null && (
        <div className="notice" role="alert">
          {backfill.errorMessage}
        </div>
      )}
      {backfill.statusMessage !== null && (
        <div className="check-row check-ok" role="status">
          <strong className="status-ok">{backfill.statusMessage}</strong>
        </div>
      )}
    </div>
  );
}
