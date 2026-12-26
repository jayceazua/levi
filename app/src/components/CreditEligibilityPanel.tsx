import type { ReactElement } from "react";

import { getYearLaw } from "../data/yearLaws";
import {
  type NonProCreditRuleSummary,
  getCreditRuleSummary,
} from "../lib/creditsPreview";
import { SectionCard } from "./SectionCard";
import { StatusPill, type StatusTone } from "./StatusPill";

export interface CreditEligibilityPanelProps {
  readonly taxYear: number;
  readonly hasDependents: boolean;
  readonly hasEducationExpenses: boolean;
  readonly hasForm8862: boolean;
}

interface CreditGateRow {
  readonly title: string;
  readonly detail: string;
  readonly tone: StatusTone;
  readonly label: string;
}

function buildCreditGateRows(
  summary: NonProCreditRuleSummary,
  props: CreditEligibilityPanelProps,
): readonly CreditGateRow[] {
  const yearText = String(summary.taxYear);
  const eitcNote = summary.eitcSchedule3aRequired
    ? `TY ${yearText} requires Form 1040 Schedule 3-A (Federal Public Benefit eligibility).`
    : `Schedule 3-A is not required for TY ${yearText}.`;
  const eduNote = summary.educationSsnRequired
    ? `TY ${yearText} requires work-valid SSNs for both claimant and student.`
    : `ITIN accepted for TY ${yearText}.`;
  const ctcSsnRule =
    summary.taxYear >= 2025
      ? "Work-valid SSN required for claimant & qualifying child (OBBBA TY 2025+)."
      : "Work-valid SSN required for each qualifying child.";

  return [
    {
      title: "CTC / ACTC / ODC (Form 8812 · IRC §24)",
      detail: `Up to ${summary.ctcMaxPerChild} per qualifying child (${summary.actcRefundableCap} refundable ACTC cap), ${summary.otherDependentCredit} nonrefundable ODC. ${ctcSsnRule}`,
      tone: props.hasDependents ? "blue" : "green",
      label: props.hasDependents ? "Active" : "Optional",
    },
    {
      title: "EITC & Investment Income Cliff (IRC §32)",
      detail: `Investment income must not exceed ${summary.eitcInvestmentLimit}. ${eitcNote}`,
      tone: summary.eitcSchedule3aRequired ? "blue" : "green",
      label: summary.eitcSchedule3aRequired ? "3-A Gate" : "Standard",
    },
    {
      title: "Education Credits (Form 8863 · IRC §25A)",
      detail: `AOTC up to ${summary.aotcMaxCredit} (40% refundable, felony drug rule bars AOTC only) vs. LLC up to ${summary.llcMaxCredit}. School EIN required. ${eduNote}`,
      tone: props.hasEducationExpenses ? "blue" : "green",
      label: props.hasEducationExpenses ? "1098-T Flagged" : "Optional",
    },
    {
      title: "Qualifying Relative & HOH Home Cost (IRC §152)",
      detail: `Taxable-only gross income must be strictly under ${summary.qualifyingRelativeLimit}. HOH requires strictly >50% of qualifying upkeep (excluding clothing, vacations, education, medical, and mortgage principal).`,
      tone: props.hasForm8862 ? "red" : "green",
      label: props.hasForm8862 ? "Form 8862 Needed" : "Clear",
    },
  ];
}

/** Rule-pack-driven summary of CTC/ACTC/ODC, EITC Schedule 3-A, AOTC/LLC, and QR limits. */
export function CreditEligibilityPanel(
  props: CreditEligibilityPanelProps,
): ReactElement {
  const { taxYear } = props;
  const summary = getCreditRuleSummary(taxYear);
  const yearLaw = getYearLaw(taxYear);
  if (summary === null) {
    return (
      <SectionCard
        id="non-pro-credit-summary"
        title={`TY ${String(taxYear)} Credit & Dependent Gates`}
        description="Detailed statutory credit rule packs are currently populated for TY 2024, TY 2025, and TY 2026 (draft)."
      >
        <p className="muted">
          Switch the tax year selector to 2024, 2025, or 2026 to inspect
          verified CTC/ACTC/ODC caps, EITC investment cliffs, Schedule 3-A,
          AOTC/LLC SSN gates, and Qualifying Relative gross-income limits.
        </p>
      </SectionCard>
    );
  }

  const rows = buildCreditGateRows(summary, props);
  const statusDesc = yearLaw.isDraft
    ? `Key federal eligibility rules for TY ${String(taxYear)} (preliminary until final IRS instructions are released).`
    : `Verified federal eligibility rules for TY ${String(taxYear)}.`;

  return (
    <SectionCard
      id="non-pro-credit-summary"
      title={`TY ${String(taxYear)} Credit & Dependent Gates`}
      description={statusDesc}
      badge={
        <StatusPill
          tone={summary.eitcSchedule3aRequired ? "blue" : "green"}
          label={
            summary.eitcSchedule3aRequired
              ? "Schedule 3-A Required"
              : "Standard Rules"
          }
        />
      }
    >
      <div className="stack-sm">
        {rows.map((row) => (
          <div key={row.title} className="check-row">
            <div className="flag-row-body">
              <strong>{row.title}</strong>
              <p className="muted">{row.detail}</p>
            </div>
            <StatusPill tone={row.tone} label={row.label} />
          </div>
        ))}
      </div>
    </SectionCard>
  );
}
