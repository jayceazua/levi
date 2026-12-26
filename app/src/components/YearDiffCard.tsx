import { type ReactElement, useState } from "react";

import {
  buildDemoYearSnapshots,
  getDemoYearDiffFindings,
  mapYearDiffFindings,
} from "../data/priorYearDiff";
import { useTauriQuery } from "../hooks/useTauriQuery";
import { compareVaultYearsIpc, diffTaxYears, isTauriRuntime } from "../lib/ipc";
import { getLocalSnapshot } from "../lib/localSnapshot";
import {
  DIFF_SEVERITY_FILTERS,
  countFindingsBySeverity,
  mergeYearDiffFindings,
} from "../lib/priorYearDiffDisplay";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { DriftFinding, DriftSeverity } from "../types/levi";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";
import { StepNavFooter } from "./StepNavFooter";
import { YearDiffFindingsList } from "./YearDiffFindingsList";

export interface YearDiffCardProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | undefined;
  readonly vaultYears?: readonly number[] | undefined;
  readonly domicileState?: string | undefined;
  readonly priorYearResidenceState?: string | undefined;
  readonly overrideNote?: string | undefined;
  readonly loadedDocumentNames?: readonly string[] | undefined;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

const LOCAL_SNAPSHOT = getLocalSnapshot();

function resolveYearDiffBadge(isLive: boolean, sampleMode: boolean): string {
  if (isLive) {
    return "Live Check";
  }
  return sampleMode ? "Sample Preview" : "Clean Slate";
}

function resolveDiffQueryConfig(
  sampleMode: boolean,
  trimmedRoot: string,
  vaultYears: readonly number[],
  priorYear: number,
  taxYear: number,
): {
  readonly canCompareLiveVault: boolean;
  readonly enabled: boolean;
  readonly fallback: readonly DriftFinding[];
} {
  const pairKey = `${String(priorYear)}->${String(taxYear)}`;
  const localFindings = sampleMode
    ? LOCAL_SNAPSHOT?.yearDiffByPair[pairKey]
    : undefined;
  const hasBothYears =
    vaultYears.includes(priorYear) && vaultYears.includes(taxYear);
  const canCompareLiveVault =
    !sampleMode && isTauriRuntime() && trimmedRoot.length > 0 && hasBothYears;
  const fallback =
    localFindings ??
    (sampleMode ? getDemoYearDiffFindings(priorYear, taxYear) : []);
  return {
    canCompareLiveVault,
    enabled: canCompareLiveVault || (sampleMode && localFindings === undefined),
    fallback,
  };
}

/** Interactive prior-year comparison comparing real vault years `YYYY-1` against `YYYY` on desktop. */
export function YearDiffCard({
  taxYear,
  workspaceRoot = "",
  vaultYears = [],
  domicileState = "",
  priorYearResidenceState = "",
  overrideNote = "",
  loadedDocumentNames = [],
  onBack,
  onNext,
}: YearDiffCardProps): ReactElement {
  const [severityFilter, setSeverityFilter] = useState<"all" | DriftSeverity>(
    "all",
  );
  const sampleMode = isSamplePreviewMode();
  const priorYear = taxYear - 1;
  const trimmedRoot = workspaceRoot.trim();
  const diffConfig = resolveDiffQueryConfig(
    sampleMode,
    trimmedRoot,
    vaultYears,
    priorYear,
    taxYear,
  );

  const { data: baseFindings, isLive } = useTauriQuery({
    enabled: diffConfig.enabled,
    fallback: diffConfig.fallback,
    dependencies: [
      priorYear,
      taxYear,
      sampleMode,
      trimmedRoot,
      diffConfig.canCompareLiveVault,
    ],
    query: async () => {
      if (diffConfig.canCompareLiveVault) {
        return mapYearDiffFindings(
          await compareVaultYearsIpc(trimmedRoot, priorYear, taxYear),
        );
      }
      const snapshots = buildDemoYearSnapshots(priorYear, taxYear);
      return mapYearDiffFindings(
        await diffTaxYears(snapshots.prior, snapshots.current, null),
      );
    },
  });

  const allFindings = mergeYearDiffFindings(
    baseFindings,
    loadedDocumentNames,
    domicileState,
    priorYearResidenceState,
    overrideNote,
  );
  const visibleFindings = allFindings.filter(
    (finding) =>
      severityFilter === "all" || finding.severity === severityFilter,
  );
  const counts = countFindingsBySeverity(allFindings);

  return (
    <SectionCard
      id="diff-heading"
      title={`Prior-Year Check (${String(priorYear)} → ${String(taxYear)})`}
      description="Catches silent address or apartment rollovers, bank changes, missing W-2 or 1099 forms, balance sheet breaks, and unusual spending shifts."
      badge={
        <span className="badge">
          {resolveYearDiffBadge(isLive, sampleMode)}
        </span>
      }
    >
      <div className="grid-4">
        <StatBox label="Total Findings" value={allFindings.length} />
        <StatBox
          label="Critical Rollovers"
          value={counts.critical}
          tone={counts.critical > 0 ? "warn" : "ok"}
        />
        <StatBox
          label="Review Warnings"
          value={counts.warning}
          tone={counts.warning > 0 ? "warn" : "ok"}
        />
        <StatBox label="Info Notes" value={counts.info} />
      </div>

      <div
        className="pills pills-nowrap"
        role="group"
        aria-label="Severity filter"
      >
        {DIFF_SEVERITY_FILTERS.map((filterOption) => (
          <button
            key={filterOption.id}
            type="button"
            className={`pill-btn${severityFilter === filterOption.id ? " active" : ""}`}
            onClick={() => {
              setSeverityFilter(filterOption.id);
            }}
          >
            {filterOption.label}
          </button>
        ))}
      </div>

      <YearDiffFindingsList
        findings={visibleFindings}
        priorYear={priorYear}
        taxYear={taxYear}
      />

      <StepNavFooter
        backLabel="← Back to Review Flags"
        nextLabel="Next: Credits & Laws →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
