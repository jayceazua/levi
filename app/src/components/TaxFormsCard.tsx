import { type ReactElement, useState } from "react";

import type { TaxFormId } from "../data/taxFormsPreview";
import { getYearLaw, lookupStandardDeduction } from "../data/yearLaws";
import { organizeDroppedDocumentsLocal } from "../lib/firstPassOrganizer";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import {
  buildMergedK1Docs,
  resolveActiveSheets,
  resolveJudgmentCalls,
  resolveOverrideBadge,
  resolveTaxFormBadge,
} from "../lib/taxFormsState";
import type {
  DroppedDocumentInput,
  FirstPassSummary,
} from "../types/firstPass";
import type { FilingStatus, IngestReport } from "../types/levi";
import type { K1TransferPayload } from "../types/passthrough";
import { EmptyTaxFormsState } from "./EmptyTaxFormsState";
import { MessyUploadOrganizer } from "./MessyUploadOrganizer";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";
import { TaxFormsWorkspaceBody } from "./TaxFormsWorkspaceBody";

export interface TaxFormsCardProps {
  readonly taxYear: number;
  readonly workspaceRoot?: string | undefined;
  readonly filingStatus: FilingStatus;
  readonly hasDependents?: boolean | undefined;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly firstPass?: FirstPassSummary | null | undefined;
  readonly onFirstPassChange?:
    ((summary: FirstPassSummary | null) => void) | undefined;
  readonly onBack: () => void;
  readonly onGoExport: () => void;
}

/** Interactive Form 1040, Schedule C, Form 1120-S & Form 1065 workspace with messy upload and K-1 flow. */
export function TaxFormsCard({
  taxYear,
  workspaceRoot = "",
  filingStatus,
  hasDependents = false,
  domicileState,
  priorYearResidenceState,
  ingestReport = null,
  firstPass: controlledFirstPass,
  onFirstPassChange,
  onBack,
  onGoExport,
}: TaxFormsCardProps): ReactElement {
  const sampleMode = isSamplePreviewMode();
  const [internalFirstPass, setInternalFirstPass] =
    useState<FirstPassSummary | null>(null);
  const [droppedDocs, setDroppedDocs] = useState<
    readonly DroppedDocumentInput[]
  >([]);
  const [callResolutions, setCallResolutions] = useState<
    Readonly<Record<string, string>>
  >({});
  const [activeFormId, setActiveFormId] = useState<TaxFormId>("1040");
  const [selectedLineId, setSelectedLineId] = useState<string>("1040-1a");

  const firstPass =
    controlledFirstPass !== undefined ? controlledFirstPass : internalFirstPass;
  const setFirstPass = (nextSummary: FirstPassSummary | null): void => {
    setInternalFirstPass(nextSummary);
    onFirstPassChange?.(nextSummary);
  };
  const hasRealData =
    ingestReport !== null && ingestReport.transactions.length > 0;
  const isBalanced =
    ingestReport === null ||
    Math.abs(Number(ingestReport.reconciliation.delta)) === 0;
  const standardDeduction = lookupStandardDeduction(
    getYearLaw(taxYear),
    filingStatus,
  );
  const overrideLabel = resolveOverrideBadge(
    domicileState,
    priorYearResidenceState,
  );
  const sheets = resolveActiveSheets(
    firstPass,
    sampleMode,
    ingestReport,
    taxYear,
    standardDeduction,
  );
  const judgmentCalls = resolveJudgmentCalls(firstPass, sampleMode);

  const handleSelectSheet = (
    sheetId: TaxFormId,
    firstLineId?: string,
  ): void => {
    setActiveFormId(sheetId);
    if (firstLineId !== undefined) {
      setSelectedLineId(firstLineId);
    }
  };

  const handleFirstPassPrepared = (
    summary: FirstPassSummary,
    docs: readonly DroppedDocumentInput[],
  ): void => {
    setFirstPass(summary);
    setDroppedDocs(docs);
    setCallResolutions({});
    setActiveFormId("1040");
    setSelectedLineId(summary.prepared_lines[0]?.id ?? "1040-9");
  };

  const handleFlowK1To1040 = (payload: K1TransferPayload): void => {
    const mergedDocs = buildMergedK1Docs(
      payload,
      taxYear,
      droppedDocs,
      firstPass,
      sampleMode,
    );
    const prepared = organizeDroppedDocumentsLocal(
      mergedDocs,
      taxYear,
      standardDeduction,
      hasDependents,
    );
    handleFirstPassPrepared(prepared, mergedDocs);
    setSelectedLineId("1040-8");
  };

  const handleResolveCall = (callId: string, choice: string): void => {
    setCallResolutions((previous) => ({ ...previous, [callId]: choice }));
  };

  const isEntityTab = activeFormId === "1120s" || activeFormId === "1065";
  const showEmpty =
    !isEntityTab && !sampleMode && !hasRealData && firstPass === null;

  return (
    <SectionCard
      id="tax-forms-heading"
      title={`Interactive Tax Forms (${String(taxYear)})`}
      description="Drop messy tax documents for a sourced Form 1040 first pass, or prepare Form 1120-S (S-Corp) and Form 1065 (Partnership) K-1 and basis worksheets."
      badge={
        <span className="badge">
          {resolveTaxFormBadge(sampleMode, firstPass !== null, hasRealData)}
        </span>
      }
    >
      <MessyUploadOrganizer
        taxYear={taxYear}
        workspaceRoot={workspaceRoot}
        standardDeduction={standardDeduction}
        hasDependents={hasDependents}
        summary={firstPass}
        onPrepared={handleFirstPassPrepared}
        onReset={() => {
          setFirstPass(null);
          setDroppedDocs([]);
          setCallResolutions({});
        }}
      />

      {showEmpty ? (
        <EmptyTaxFormsState
          taxYear={taxYear}
          activeFormId={activeFormId}
          overrideLabel={overrideLabel}
          onSelectEntityForm={setActiveFormId}
        />
      ) : (
        <TaxFormsWorkspaceBody
          taxYear={taxYear}
          sheets={sheets}
          activeFormId={activeFormId}
          selectedLineId={selectedLineId}
          isBalanced={isBalanced}
          overrideLabel={overrideLabel}
          judgmentCalls={judgmentCalls}
          callResolutions={callResolutions}
          onSelectSheet={handleSelectSheet}
          onSelectLine={setSelectedLineId}
          onResolveCall={handleResolveCall}
          onFlowK1To1040={handleFlowK1To1040}
        />
      )}

      <StepNavFooter
        backLabel="← Back to Books"
        nextLabel="Continue to Review →"
        onBack={onBack}
        onNext={onGoExport}
      />
    </SectionCard>
  );
}
