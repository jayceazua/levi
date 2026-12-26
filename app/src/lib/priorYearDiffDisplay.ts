import type { DriftFinding, DriftSeverity } from "../types/levi";
import { humanizeIdentifier } from "./formatLabels";

export const DIFF_SEVERITY_FILTERS: readonly {
  readonly id: "all" | DriftSeverity;
  readonly label: string;
}[] = [
  { id: "all", label: "All" },
  { id: "critical", label: "Critical" },
  { id: "warning", label: "Warnings" },
  { id: "info", label: "Info" },
];

export const DIFF_SEVERITY_CLASS: Readonly<Record<DriftSeverity, string>> = {
  critical: "sev-pill sev-red",
  warning: "sev-pill sev-warn",
  info: "sev-pill sev-cleared",
};

export const DIFF_SEVERITY_BORDER: Readonly<Record<DriftSeverity, string>> = {
  critical: "var(--danger)",
  warning: "var(--warning)",
  info: "var(--info-ink)",
};

const DIFF_KEY_LABELS: Readonly<Record<string, string>> = {
  "mailing_address.apt_unit": "Apartment / Unit",
  "mailing_address.street": "Street Address",
  "mailing_address.city": "City",
  "mailing_address.state": "State",
  "mailing_address.postal_code": "ZIP Code",
  "residency.state": "State of Residence",
  "residency.override": "Domicile vs. Prior-Year Override",
  "direct_deposit.routing": "Bank Routing Number",
  "direct_deposit.account": "Bank Account Number",
  filing_status: "Filing Status",
  dependents: "Dependents",
};

/** Formats a prior-year comparison key into a plain human-readable heading. */
export function formatDiffKey(fieldKey: string): string {
  return DIFF_KEY_LABELS[fieldKey] ?? humanizeIdentifier(fieldKey);
}

function buildResidencyFinding(
  domicileState: string,
  priorYearResidenceState: string,
  overrideNote: string,
): DriftFinding | null {
  if (
    domicileState.length === 0 ||
    priorYearResidenceState.length === 0 ||
    domicileState === priorYearResidenceState
  ) {
    return null;
  }
  const trimmedNote = overrideNote.trim();
  const message =
    trimmedNote.length > 0
      ? `Prior-year residence overridden to ${priorYearResidenceState} while current domicile is ${domicileState}. Note: ${trimmedNote}`
      : `Prior-year residence is overridden to ${priorYearResidenceState} while current domicile is ${domicileState}. Verify each year's state return independently.`;
  return {
    severity: "warning",
    kind: "state_override_active",
    key: "residency.override",
    priorValue: priorYearResidenceState,
    currentValue: domicileState,
    deltaLabel: "Override Active",
    message,
  };
}

function hasLoadedFirstBank1099Int(
  loadedDocumentNames: readonly string[],
): boolean {
  return loadedDocumentNames.some((filename) => {
    const lower = filename.toLowerCase();
    return lower.includes("1099int") || lower.includes("1099-int");
  });
}

/** Filters resolved missing-form alerts and prepends active domicile overrides cleanly. */
export function mergeYearDiffFindings(
  baseFindings: readonly DriftFinding[],
  loadedDocumentNames: readonly string[],
  domicileState: string,
  priorYearResidenceState: string,
  overrideNote: string,
): readonly DriftFinding[] {
  const filteredBase = hasLoadedFirstBank1099Int(loadedDocumentNames)
    ? baseFindings.filter((finding) => finding.kind !== "missing_income_form")
    : baseFindings;
  const liveResidency = buildResidencyFinding(
    domicileState,
    priorYearResidenceState,
    overrideNote,
  );
  return liveResidency !== null
    ? [liveResidency, ...filteredBase]
    : filteredBase;
}

/** Counts critical, warning, and info findings for Prior-Year Check summary cards. */
export function countFindingsBySeverity(findings: readonly DriftFinding[]): {
  readonly critical: number;
  readonly warning: number;
  readonly info: number;
} {
  return {
    critical: findings.filter((item) => item.severity === "critical").length,
    warning: findings.filter((item) => item.severity === "warning").length,
    info: findings.filter((item) => item.severity === "info").length,
  };
}
