import type { ReactElement } from "react";

import {
  countArchivedTranscripts,
  countTotalHygieneFlags,
} from "../lib/yearVault";
import type { YearVaultRecord } from "../types/levi";
import { StatBox } from "./StatBox";
import { StatusPill } from "./StatusPill";

export interface YearVaultActiveSummaryProps {
  readonly activeRecord: YearVaultRecord;
  readonly allRecords: readonly YearVaultRecord[];
}

/** Coverage stats and hygiene alert rows for the currently selected vault tax year. */
export function YearVaultActiveSummary({
  activeRecord,
  allRecords,
}: YearVaultActiveSummaryProps): ReactElement {
  const transcriptsArchived = countArchivedTranscripts(allRecords);
  const totalFlags = countTotalHygieneFlags(allRecords);

  return (
    <>
      <div className="grid-4">
        <StatBox
          label="Years Uploaded"
          value={allRecords.length}
          tone={allRecords.length > 0 ? "ok" : "default"}
        />
        <StatBox
          label="Transcripts Archived"
          value={`${String(transcriptsArchived)} / ${String(allRecords.length)} yrs`}
          tone={transcriptsArchived > 0 ? "ok" : "warn"}
        />
        <StatBox
          label="Data Checks"
          value={totalFlags}
          tone={totalFlags > 0 ? "warn" : "ok"}
        />
        <StatBox
          label={`TY ${String(activeRecord.year)} Authority`}
          value={activeRecord.authorityDocs}
        />
      </div>

      {activeRecord.hygieneFlags.length === 0 ? (
        <div className="check-row check-ok">
          <strong className="status-ok">
            No missing-form or overlap warnings for {activeRecord.year}.
          </strong>
        </div>
      ) : (
        <div className="stack-sm">
          {activeRecord.hygieneFlags.map((flag) => (
            <div key={flag} className="check-row check-warn">
              <span className="flag-row-body">{flag}</span>
              <StatusPill tone="red" label="Action" />
            </div>
          ))}
        </div>
      )}
    </>
  );
}
