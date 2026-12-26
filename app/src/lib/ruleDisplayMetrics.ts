import { lookupStandardDeduction } from "../data/yearLaws";
import type { FilingStatus, YearLawSummary } from "../types/levi";
import type { RulePackBundleResponse } from "./ipc";
import { formatWholeDollarString } from "./workspaceDataFlow";

export interface RuleDisplayMetrics {
  readonly standardDeductionLabel: string;
  readonly wageBaseLabel: string;
  readonly jointDeduction: number;
  readonly activeMileageLabel: string;
  readonly isDraft: boolean;
  readonly badgeLabel: string;
  readonly headerDescription: string;
}

function resolveMileageLabel(
  law: YearLawSummary,
  bundle: RulePackBundleResponse | null,
): string {
  if (bundle === null) {
    return law.mileageLabel;
  }
  if (bundle.mileage_rate_periods.length > 1) {
    const firstRate =
      bundle.mileage_rate_periods[0]?.rate ??
      bundle.standard_mileage_rate_business;
    const secondRate = bundle.mileage_rate_periods[1]?.rate ?? "";
    return `${firstRate} / ${secondRate} per mi`;
  }
  return `$${bundle.standard_mileage_rate_business}/mi`;
}

/** Resolves display-ready statutory metrics from a live rule pack with verified fallback. */
export function resolveRuleDisplayMetrics(
  taxYear: number,
  law: YearLawSummary,
  bundle: RulePackBundleResponse | null,
  filing: FilingStatus,
  isLive: boolean,
): RuleDisplayMetrics {
  const liveStd = bundle?.standard_deduction[filing];
  const liveJoint = bundle?.standard_deduction["married_filing_jointly"];
  const isDraft = bundle !== null ? bundle.status !== "final" : law.isDraft;
  const headerDescription =
    isLive && bundle !== null
      ? `${String(taxYear)} federal rule set · ${String(bundle.irc_provisions.length)} active tax code sections`
      : law.note;

  return {
    standardDeductionLabel: formatWholeDollarString(
      liveStd ?? String(lookupStandardDeduction(law, filing)),
    ),
    wageBaseLabel: formatWholeDollarString(
      bundle?.social_security_wage_base ?? String(law.ssWageBase),
    ),
    jointDeduction:
      liveJoint !== undefined
        ? Number(liveJoint)
        : law.standardDeduction.married_filing_jointly,
    activeMileageLabel: resolveMileageLabel(law, bundle),
    isDraft,
    badgeLabel: `${isLive ? "Live · " : ""}${isDraft ? "Preliminary" : "Official"}`,
    headerDescription,
  };
}
