import type { ReactElement } from "react";

import { CHECKLIST_BY_LIFESTYLE } from "../data/workspace";
import type { IngestReport, LifestyleItem } from "../types/levi";
import { IngestCard } from "./IngestCard";
import { ScheduleLPanel } from "./ScheduleLPanel";
import { SectionCard } from "./SectionCard";

export interface WorkspaceCardProps {
  readonly taxYear: number;
  readonly selected: ReadonlySet<LifestyleItem>;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly onIngestComplete?: ((report: IngestReport) => void) | undefined;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Combines personalized document checklist, statement ingest, and Schedule L panel. */
export function WorkspaceCard({
  taxYear,
  selected,
  ingestReport = null,
  onIngestComplete,
  onBack,
  onNext,
}: WorkspaceCardProps): ReactElement {
  const checklistItems = CHECKLIST_BY_LIFESTYLE.filter((checklistItem) =>
    selected.has(checklistItem.id),
  );

  return (
    <div className="stack">
      <SectionCard
        id="checklist-heading"
        title={`Personalized ${String(taxYear)} Document Checklist`}
        description="Built directly from your Guided Setup answers."
      >
        {checklistItems.length === 0 ? (
          <div className="empty-state-box">
            <strong>No income sources selected yet</strong>
            <p className="muted">
              Complete Guided Setup to generate your personalized document
              checklist for {taxYear}.
            </p>
          </div>
        ) : (
          <div className="grid-3">
            {checklistItems.map((checklistItem) => (
              <div key={checklistItem.id} className="stat-box">
                <strong>{checklistItem.title}</strong>
                <span className="muted">{checklistItem.detail}</span>
              </div>
            ))}
          </div>
        )}
      </SectionCard>

      <IngestCard onIngestComplete={onIngestComplete} />

      <ScheduleLPanel
        taxYear={taxYear}
        ingestReport={ingestReport}
        onBack={onBack}
        onNext={onNext}
      />
    </div>
  );
}
