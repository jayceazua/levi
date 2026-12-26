import type { ReactElement } from "react";

import { useExportBinderActions } from "../hooks/useExportBinderActions";
import type { FirstPassSummary } from "../types/firstPass";
import type { IngestReport, ReturnStatus } from "../types/levi";
import { BinderSignOffPanel } from "./BinderSignOffPanel";
import { CarryforwardPanel } from "./CarryforwardPanel";
import { PreFilingChecksPanel } from "./PreFilingChecksPanel";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";

export interface ExportCardProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | undefined;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly firstPassSummary?: FirstPassSummary | null | undefined;
  readonly returnStatus?: ReturnStatus | undefined;
  readonly onReturnStatusChange?: ((status: ReturnStatus) => void) | undefined;
  readonly street: string;
  readonly aptUnit: string;
  readonly city?: string | undefined;
  readonly mailingState?: string | undefined;
  readonly postalCode?: string | undefined;
  readonly domicileState?: string | undefined;
  readonly priorYearResidenceState?: string | undefined;
  readonly hasIpPin?: boolean | undefined;
  readonly onBack: () => void;
  readonly onOpenDiff?: () => void;
}

const STATUS_LABELS: Record<ReturnStatus, string> = {
  draft: "Draft",
  reviewed: "Reviewed",
  approved: "Approved",
};

/** Pre-filing mistake catcher, hash-locked sign-off workflow, and local PDF/XFDF export panel. */
export function ExportCard({
  taxYear,
  workspaceRoot = "",
  ingestReport = null,
  firstPassSummary = null,
  returnStatus,
  onReturnStatusChange,
  street,
  aptUnit,
  city = "",
  mailingState = "",
  postalCode = "",
  domicileState = "",
  priorYearResidenceState = "",
  hasIpPin = false,
  onBack,
  onOpenDiff,
}: ExportCardProps): ReactElement {
  const actions = useExportBinderActions({
    taxYear,
    workspaceRoot,
    ingestReport,
    firstPassSummary,
    controlledStatus: returnStatus,
    onControlledStatusChange: onReturnStatusChange,
    street,
    aptUnit,
    city,
    mailingState,
    postalCode,
  });

  return (
    <SectionCard
      id="export-heading"
      title="Pre-Filing Check & Export Binder"
      description="Catch mistakes before you file, track your Draft → Reviewed → Approved status, and export a clean packet or filled IRS PDF."
      badge={
        <span className="badge">
          {actions.isLive ? "Live · " : ""}Status:{" "}
          {STATUS_LABELS[actions.status]}
        </span>
      }
    >
      <PreFilingChecksPanel
        taxYear={taxYear}
        street={street}
        aptUnit={aptUnit}
        ingestReport={ingestReport}
        hasIpPin={hasIpPin}
        mailingState={mailingState}
        domicileState={domicileState}
        priorYearResidenceState={priorYearResidenceState}
      />
      <CarryforwardPanel taxYear={taxYear} workspaceRoot={workspaceRoot} />
      <BinderSignOffPanel
        taxYear={taxYear}
        status={actions.status}
        statusLabel={STATUS_LABELS[actions.status]}
        canPersist={actions.canPersist}
        pdfTemplatePath={actions.pdfTemplatePath}
        actionError={actions.actionError}
        exportedPath={actions.exportedPath}
        onPdfTemplatePathChange={actions.setPdfTemplatePath}
        onPickPdfTemplate={() => {
          void actions.pickPdfTemplate();
        }}
        onTransitionStatus={(nextStatus) => {
          void actions.transitionStatus(nextStatus);
        }}
        onExportWorkbook={() => {
          void actions.exportWorkbook();
        }}
        onExportBinder={() => {
          void actions.exportBinder();
        }}
        onFillPdfForm={() => {
          void actions.fillPdfForm();
        }}
        onOpenDiff={onOpenDiff}
      />
      <StepNavFooter backLabel="← Back" onBack={onBack} />
    </SectionCard>
  );
}
