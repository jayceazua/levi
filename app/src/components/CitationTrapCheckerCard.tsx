import { type ReactElement, useState } from "react";

import { DEMO_EVIDENCE_CASES } from "../data/verification";
import { formatErrorMessage } from "../lib/errors";
import { evaluateEvidencePacket, isTauriRuntime } from "../lib/ipc";
import { evaluateEvidenceLocally } from "../lib/verificationFallback";
import type { VerificationReport } from "../types/levi";
import { EvidencePacketPreview } from "./EvidencePacketPreview";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";
import { VerificationReportBox } from "./VerificationReportBox";

export interface CitationTrapCheckerCardProps {
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Interactive harness evaluating synthetic citation-trap packets through Layers 1–3. */
export function CitationTrapCheckerCard({
  onBack,
  onNext,
}: CitationTrapCheckerCardProps): ReactElement {
  const [caseId, setCaseId] = useState<string>(
    DEMO_EVIDENCE_CASES[0]?.id ?? "valid-2026-h2-mileage",
  );
  const [forFiling, setForFiling] = useState<boolean>(true);
  const [report, setReport] = useState<VerificationReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [engineLabel, setEngineLabel] = useState<string>("Not run yet");

  const activeCase =
    DEMO_EVIDENCE_CASES.find((item) => item.id === caseId) ??
    DEMO_EVIDENCE_CASES[0];

  const handleRun = async (): Promise<void> => {
    if (activeCase === undefined) {
      return;
    }
    setError(null);
    try {
      if (isTauriRuntime()) {
        const verificationReport = await evaluateEvidencePacket(
          activeCase.packet,
          forFiling,
          activeCase.critique,
        );
        setReport(verificationReport);
        setEngineLabel("Live Check");
      } else {
        const verificationReport = evaluateEvidenceLocally(
          activeCase.packet,
          forFiling,
          activeCase.critique,
        );
        setReport(verificationReport);
        setEngineLabel("Local Check");
      }
    } catch (caughtError: unknown) {
      setError(formatErrorMessage(caughtError));
    }
  };

  return (
    <SectionCard
      id="trap-tester-heading"
      title="Citation Verification Gate"
      description="Verify how Levi blocks outdated rules, wrong tax years, or missing IRS sources before anything enters your return."
      badge={<span className="pill">{engineLabel}</span>}
    >
      <div className="wf-toolbar">
        <select
          aria-label="Select tax claim to verify"
          className="select-full"
          value={caseId}
          onChange={(event) => {
            setCaseId(event.target.value);
            setReport(null);
          }}
        >
          {DEMO_EVIDENCE_CASES.map((item) => (
            <option key={item.id} value={item.id}>
              {item.label}
            </option>
          ))}
        </select>
        <label className="check-inline">
          <input
            type="checkbox"
            checked={forFiling}
            onChange={(event) => {
              setForFiling(event.target.checked);
              setReport(null);
            }}
          />
          <span className="muted">Filing Gate (enacted only)</span>
        </label>
        <button
          type="button"
          className="btn-primary"
          onClick={() => {
            void handleRun();
          }}
        >
          Run Verification
        </button>
      </div>

      {activeCase !== undefined && <EvidencePacketPreview item={activeCase} />}
      {error !== null && <div className="notice">{error}</div>}
      {report !== null && <VerificationReportBox report={report} />}

      <StepNavFooter
        backLabel="← Back to Review Flags"
        nextLabel="Continue to Check & Export →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
