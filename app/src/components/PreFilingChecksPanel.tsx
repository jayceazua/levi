import type { ReactElement } from "react";

import { getLocalSnapshot } from "../lib/localSnapshot";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { IngestReport } from "../types/levi";

const FIRST_DRAFT_RULE_YEAR = 2025;

interface PreFilingCheck {
  readonly title: string;
  readonly detail: string;
  readonly badge: string;
  readonly badgeClass: string;
  readonly rowClass: string;
}

function buildAddressCheck(street: string, aptUnit: string): PreFilingCheck {
  const trimmedStreet = street.trim();
  const trimmedUnit = aptUnit.trim();
  let detail =
    "Mailing address not entered yet — complete Guided Setup before filing.";
  if (trimmedStreet.length > 0) {
    detail =
      trimmedUnit.length > 0
        ? `${trimmedStreet} · Unit: ${trimmedUnit}`
        : `${trimmedStreet} · No apartment or unit listed`;
  }
  return {
    title: "Mailing address & apartment check",
    detail,
    badge: trimmedStreet.length > 0 ? "Verify" : "Pending",
    badgeClass: "pill status-warn",
    rowClass: "check-row check-warn",
  };
}

function buildResidencyCheck(
  mailingState: string,
  domicileState: string,
  priorYearResidenceState: string,
): PreFilingCheck | null {
  const effectiveDomicile = domicileState || mailingState;
  const hasStateOverride =
    effectiveDomicile.length > 0 &&
    priorYearResidenceState.length > 0 &&
    effectiveDomicile !== priorYearResidenceState;
  if (hasStateOverride) {
    return {
      title: "Domicile vs. prior-year state of residence",
      detail: `Current domicile is ${effectiveDomicile}, while prior-year residence is overridden to ${priorYearResidenceState}. Confirm state filings use the right year's state.`,
      badge: "Override",
      badgeClass: "pill status-warn",
      rowClass: "check-row check-warn",
    };
  }
  const hasMailingMismatch =
    mailingState.length > 0 &&
    domicileState.length > 0 &&
    mailingState !== domicileState;
  if (!hasMailingMismatch) {
    return null;
  }
  return {
    title: "Domicile vs. prior-year state of residence",
    detail: `Mailing state (${mailingState}) differs from state of domicile (${domicileState}). Confirm notices and state returns point to the intended state.`,
    badge: "Check State",
    badgeClass: "pill status-warn",
    rowClass: "check-row check-warn",
  };
}

function buildRuleStatusCheck(taxYear: number): PreFilingCheck {
  const isDraftYear = taxYear >= FIRST_DRAFT_RULE_YEAR;
  return {
    title: `${String(taxYear)} tax rules status`,
    detail: isDraftYear
      ? `These ${String(taxYear)} limits are still draft numbers. Double-check against official IRS publications before filing.`
      : `Official ${String(taxYear)} tax brackets, mileage, and wage-base rules are loaded.`,
    badge: isDraftYear ? "Draft" : "Ready",
    badgeClass: `pill ${isDraftYear ? "status-warn" : "status-ok"}`,
    rowClass: "check-row",
  };
}

function buildFeedCheck(ingestReport: IngestReport | null): PreFilingCheck {
  if (ingestReport !== null) {
    const deltaNum = Math.abs(Number(ingestReport.reconciliation.delta));
    const isBalanced = Number.isFinite(deltaNum) && deltaNum === 0;
    return {
      title: "Reconciled transaction feed",
      detail: `${String(ingestReport.transactions.length)} transactions imported (${ingestReport.reconciliation.delta} difference).`,
      badge: isBalanced ? "Balanced" : "Out of balance",
      badgeClass: isBalanced ? "pill status-ok" : "pill status-warn",
      rowClass: isBalanced ? "check-row" : "check-row check-warn",
    };
  }
  const inSampleMode = isSamplePreviewMode();
  const sampleSnapshot = inSampleMode ? getLocalSnapshot() : null;
  if (inSampleMode) {
    return {
      title: "Reconciled transaction feed",
      detail:
        sampleSnapshot?.binderFeedDetail ??
        "8 sample transactions verified across primary & spouse accounts ($0.00 difference).",
      badge: sampleSnapshot?.binderFeedBadge ?? "Verified",
      badgeClass: "pill status-ok",
      rowClass: "check-row",
    };
  }
  return {
    title: "Reconciled transaction feed",
    detail:
      "No statement imported yet — add bank CSV or OFX files to balance automatically.",
    badge: "Pending",
    badgeClass: "pill status-warn",
    rowClass: "check-row",
  };
}

function buildIpPinCheck(hasIpPin: boolean): PreFilingCheck {
  return {
    title: "Identity Protection PIN & 3-year record retention",
    detail: hasIpPin
      ? "IP PIN flagged — verify current-year 6-digit PIN is entered before filing to avoid rejection."
      : "No IP PIN flagged. Keep supporting receipts, Form 8862 (if prior disallowance), and signed returns for at least 3 years.",
    badge: hasIpPin ? "IP PIN" : "Ready",
    badgeClass: `pill ${hasIpPin ? "status-warn" : "status-ok"}`,
    rowClass: "check-row",
  };
}

function buildPreFilingChecks(
  props: PreFilingChecksPanelProps,
): readonly PreFilingCheck[] {
  const residencyCheck = buildResidencyCheck(
    props.mailingState ?? "",
    props.domicileState ?? "",
    props.priorYearResidenceState ?? "",
  );
  const checks: PreFilingCheck[] = [
    buildAddressCheck(props.street, props.aptUnit),
  ];
  if (residencyCheck !== null) {
    checks.push(residencyCheck);
  }
  checks.push(
    buildRuleStatusCheck(props.taxYear),
    buildFeedCheck(props.ingestReport),
  );
  if (props.taxYear >= 2026) {
    checks.push({
      title: "TY 2026 EITC & Education Credit gates",
      detail:
        "EITC requires Schedule 3-A (Federal Public Benefit eligibility); Form 8863 (AOTC/LLC) requires work-valid SSNs for claimant and student. EITC/ACTC refunds are held until Feb 15 (IRC §6402(m)).",
      badge: "TY 2026",
      badgeClass: "pill status-warn",
      rowClass: "check-row check-warn",
    });
  }
  checks.push(buildIpPinCheck(props.hasIpPin ?? false));
  return checks;
}

export interface PreFilingChecksPanelProps {
  readonly taxYear: number;
  readonly street: string;
  readonly aptUnit: string;
  readonly ingestReport: IngestReport | null;
  readonly hasIpPin?: boolean | undefined;
  readonly mailingState?: string | undefined;
  readonly domicileState?: string | undefined;
  readonly priorYearResidenceState?: string | undefined;
}

/** Renders the pre-filing verification checklist for rollover, credit, IP PIN, and rule-pack gates. */
export function PreFilingChecksPanel(
  props: PreFilingChecksPanelProps,
): ReactElement {
  const preFilingChecks = buildPreFilingChecks(props);

  return (
    <div className="stack-sm">
      {preFilingChecks.map((checkItem) => (
        <div key={checkItem.title} className={checkItem.rowClass}>
          <div className="flag-row-body">
            <strong>{checkItem.title}</strong>
            <p className="muted">{checkItem.detail}</p>
          </div>
          <span className={checkItem.badgeClass}>{checkItem.badge}</span>
        </div>
      ))}
    </div>
  );
}
