import type { ReactElement } from "react";

import { DEMO_YEAR_VAULT, getYearVaultRecord } from "../data/yearVault";
import { useVaultYears } from "../hooks/useVaultYears";
import { getLocalSnapshot } from "../lib/localSnapshot";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { LiveYearVaultRecord, YearVaultRecord } from "../types/levi";
import { BackfillDropPanel } from "./BackfillDropPanel";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";
import { YearMatrixTable } from "./YearMatrixTable";
import { YearVaultActiveSummary } from "./YearVaultActiveSummary";

export interface YearVaultCardProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | undefined;
  readonly extraDemoYears?: readonly number[] | undefined;
  readonly vaultRefreshTick?: number | undefined;
  readonly onVaultUpdated?: (() => void) | undefined;
  readonly onAddDemoYear?: ((year: number) => void) | undefined;
  readonly onSelectYear: (year: number) => void;
  readonly onOpenBooks: () => void;
  readonly onBack: () => void;
}

const LOCAL_SNAPSHOT = getLocalSnapshot();

function mapLiveRecord(record: LiveYearVaultRecord): YearVaultRecord {
  return {
    year: record.year,
    statementPattern: record.statement_pattern,
    statementsStatus: record.statements_status,
    booksStatus: record.books_status,
    formsStatus: record.forms_status,
    returnStatus: record.return_status,
    transcriptStatus: record.transcript_status,
    authorityDocs: record.authority_docs,
    hygieneFlags: record.hygiene_flags,
  };
}

function makeEmptyDemoYearRecord(year: number): YearVaultRecord {
  return {
    year,
    statementPattern: "Ready for statements (CSV / OFX / PDF)",
    statementsStatus: "missing",
    booksStatus: "missing",
    formsStatus: "missing",
    returnStatus: "missing",
    transcriptStatus: "missing",
    authorityDocs: "No documents uploaded yet",
    hygieneFlags: [],
  };
}

function resolveVaultBadge(
  isLive: boolean,
  sampleMode: boolean,
  yearCount: number,
): string {
  const unit = yearCount === 1 ? "year" : "years";
  if (isLive) {
    return `${String(yearCount)} ${unit} on disk`;
  }
  if (sampleMode) {
    return `${String(yearCount)} ${unit} in demo`;
  }
  return "Clean Slate";
}

/** Anytime multi-year vault showing only real uploaded years on desktop (sample preview in browser). */
export function YearVaultCard({
  taxYear,
  workspaceRoot = "",
  extraDemoYears = [],
  vaultRefreshTick = 0,
  onVaultUpdated,
  onAddDemoYear,
  onSelectYear,
  onOpenBooks,
  onBack,
}: YearVaultCardProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const { records: liveRecords, isLive } = useVaultYears(
    workspaceRoot,
    sampleMode,
    vaultRefreshTick,
    extraDemoYears,
  );

  const baseSampleRecords = LOCAL_SNAPSHOT?.yearVault ?? DEMO_YEAR_VAULT;
  const existingSampleYears = new Set(
    baseSampleRecords.map((record) => record.year),
  );
  const appendedDemoRecords = extraDemoYears
    .filter((year) => !existingSampleYears.has(year))
    .map(makeEmptyDemoYearRecord);

  const vaultRecords: readonly YearVaultRecord[] = sampleMode
    ? [...baseSampleRecords, ...appendedDemoRecords].sort(
        (leftRecord, rightRecord) => rightRecord.year - leftRecord.year,
      )
    : liveRecords.map(mapLiveRecord);
  const uploadedYears = vaultRecords.map((record) => record.year);

  const activeRecord =
    vaultRecords.find((record) => record.year === taxYear) ??
    (sampleMode ? getYearVaultRecord(taxYear) : undefined);

  return (
    <div className="stack">
      <SectionCard
        id="vault-year-heading"
        title="Multi-Year Tax Vault & Backfill"
        description="Start with just this year and drop in prior returns, W-2s, bank PDFs, Excel books, or IRS transcripts anytime you find them."
        badge={
          <span className="badge">
            {resolveVaultBadge(isLive, sampleMode, vaultRecords.length)}
          </span>
        }
      >
        <BackfillDropPanel
          workspaceRoot={workspaceRoot}
          activeTaxYear={taxYear}
          vaultYears={uploadedYears}
          onVaultUpdated={() => {
            onVaultUpdated?.();
          }}
          onAddDemoYear={onAddDemoYear}
          onSelectYear={onSelectYear}
        />

        {activeRecord !== undefined && (
          <YearVaultActiveSummary
            activeRecord={activeRecord}
            allRecords={vaultRecords}
          />
        )}
      </SectionCard>

      <SectionCard
        id="vault-matrix-heading"
        title="Your Uploaded Tax Years"
        description="Only tax years you add or upload appear here. Select any year to switch your workspace to it."
      >
        {vaultRecords.length === 0 ? (
          <div className="empty-state-box">
            <strong>No tax years uploaded yet</strong>
            <p className="muted">
              Choose your vault folder in Setup or use{" "}
              <strong>Select Files (Any Year)</strong> above whenever you are
              ready to bring in current or prior-year records.
            </p>
          </div>
        ) : (
          <YearMatrixTable
            records={vaultRecords}
            selectedYear={taxYear}
            onSelectYear={onSelectYear}
          />
        )}

        <StepNavFooter
          backLabel="← Back to Overview"
          nextLabel={`Open ${String(taxYear)} Books →`}
          onBack={onBack}
          onNext={onOpenBooks}
        />
      </SectionCard>
    </div>
  );
}
