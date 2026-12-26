import type { ReactElement } from "react";

import { buildCreditsForYear, getYearLaw } from "../data/yearLaws";
import { useTauriQuery } from "../hooks/useTauriQuery";
import { filingStatusLabel } from "../lib/creditsPreview";
import { diffRulePacksIpc, loadRulePackBundle } from "../lib/ipc";
import { getLocalSnapshot } from "../lib/localSnapshot";
import { resolveRuleDisplayMetrics } from "../lib/ruleDisplayMetrics";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { CreditEligibility, FilingStatus } from "../types/levi";
import { CreditEligibilityPanel } from "./CreditEligibilityPanel";
import { RulePackDiffPanel } from "./RulePackDiffPanel";
import { SectionCard } from "./SectionCard";
import { StatBox } from "./StatBox";
import { StatusPill, type StatusTone } from "./StatusPill";
import { StepNavFooter } from "./StepNavFooter";

export interface CreditsAndLawsCardProps {
  readonly taxYear: number;
  readonly filing: FilingStatus;
  readonly hasDependents: boolean;
  readonly hasEducationExpenses?: boolean | undefined;
  readonly hasForm8862?: boolean | undefined;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

const ELIGIBILITY_META: Record<
  CreditEligibility,
  {
    readonly label: string;
    readonly tone: StatusTone;
    readonly rowClass: string;
  }
> = {
  qualified: {
    label: "Qualified",
    tone: "green",
    rowClass: "check-row check-ok",
  },
  check: {
    label: "Verify Eligibility",
    tone: "blue",
    rowClass: "check-row check-warn",
  },
  ineligible: {
    label: "Not Eligible",
    tone: "red",
    rowClass: "check-row",
  },
};

/** Year-pinned IRS codes, statutory thresholds, and write-off / credit eligibility checklist. */
export function CreditsAndLawsCard({
  taxYear,
  filing,
  hasDependents,
  hasEducationExpenses = false,
  hasForm8862 = false,
  onBack,
  onNext,
}: CreditsAndLawsCardProps): ReactElement {
  const law = getYearLaw(taxYear);
  const priorYear = taxYear - 1;
  const { data: liveRuleBundle, isLive } = useTauriQuery({
    enabled: true,
    fallback: null,
    dependencies: [taxYear],
    query: () => loadRulePackBundle(taxYear),
  });
  const { data: ruleDiff } = useTauriQuery({
    enabled: priorYear < taxYear,
    fallback: null,
    dependencies: [priorYear, taxYear],
    query: () => diffRulePacksIpc(priorYear, taxYear),
  });

  const metrics = resolveRuleDisplayMetrics(
    taxYear,
    law,
    liveRuleBundle,
    filing,
    isLive,
  );
  const credits = buildCreditsForYear(
    taxYear,
    metrics.standardDeductionLabel,
    metrics.activeMileageLabel,
    hasDependents,
    filingStatusLabel(filing),
    filing === "married_filing_jointly",
  );
  const sampleDescription = isSamplePreviewMode()
    ? getLocalSnapshot()?.creditsDescription
    : undefined;

  return (
    <div className="stack">
      <SectionCard
        id="laws-heading"
        title={`${String(taxYear)} Federal Tax Laws & Codes`}
        description={metrics.headerDescription}
        badge={
          <StatusPill
            tone={metrics.isDraft ? "red" : "green"}
            label={metrics.badgeLabel}
          />
        }
      >
        <div className="grid-4">
          <StatBox
            label="Std. Deduction"
            value={metrics.standardDeductionLabel}
          />
          <StatBox
            label="Business Mileage"
            value={metrics.activeMileageLabel}
          />
          <StatBox label="SS Wage Base" value={metrics.wageBaseLabel} />
          <StatBox
            label="Tax Year Rules"
            value={`${String(taxYear)} (${metrics.isDraft ? "Draft" : "Final"})`}
          />
        </div>
        <div className="preview-box">
          <div className="row-between">
            <span className="muted">Official IRS Primary Source</span>
            <a
              className="source-link"
              href={law.sourceUrl}
              target="_blank"
              rel="noreferrer"
            >
              {law.sourceLabel} ↗
            </a>
          </div>
        </div>
        {ruleDiff !== null && (
          <RulePackDiffPanel
            priorYear={priorYear}
            taxYear={taxYear}
            changes={ruleDiff.changes}
          />
        )}
      </SectionCard>
      <CreditEligibilityPanel
        taxYear={taxYear}
        hasDependents={hasDependents}
        hasEducationExpenses={hasEducationExpenses}
        hasForm8862={hasForm8862}
      />
      <SectionCard
        id="credits-heading"
        title="Qualified Credits & Write-Offs"
        description={
          sampleDescription ??
          "Based on your onboarding profile and selected tax year."
        }
      >
        <div className="stack-sm">
          {credits.map((item) => {
            const meta = ELIGIBILITY_META[item.status];
            return (
              <div key={item.id} className={meta.rowClass}>
                <div className="flag-row-body">
                  <div className="pills">
                    <span className="pill">{item.formRef}</span>
                    <a
                      className="source-link mono-sm"
                      href={item.url}
                      target="_blank"
                      rel="noreferrer"
                    >
                      {item.citation} ↗
                    </a>
                  </div>
                  <strong>{item.title}</strong>
                  <p className="muted">{item.summary}</p>
                </div>
                <StatusPill tone={meta.tone} label={meta.label} />
              </div>
            );
          })}
        </div>
        <StepNavFooter
          backLabel="← Back to Prior-Year Check"
          nextLabel="Next: Accuracy Check →"
          onBack={onBack}
          onNext={onNext}
        />
      </SectionCard>
    </div>
  );
}
