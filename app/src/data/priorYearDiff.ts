import type { YearDiffReportResponse, YearSnapshotPayload } from "../lib/ipc";
import type { DriftFinding } from "../types/levi";

/** Purely synthetic prior-year drift findings illustrating FR-8 checks. */
export function getDemoYearDiffFindings(
  priorYear: number,
  currentYear: number,
): readonly DriftFinding[] {
  return [
    {
      severity: "critical",
      kind: "apt_unit_changed",
      key: "mailing_address.apt_unit",
      priorValue: "none",
      currentValue: "4B",
      deltaLabel: null,
      message: `Apartment/unit changed from 'none' to '4B' between TY ${String(priorYear)} and TY ${String(currentYear)}. Confirm rollover did not alter your address.`,
    },
    {
      severity: "critical",
      kind: "bank_account_changed",
      key: "direct_deposit",
      priorValue: "routing …1234 / acct …9876",
      currentValue: "routing …1234 / acct …4321",
      deltaLabel: null,
      message:
        "Direct-deposit account last-4 changed. Double-check Form 1040 Lines 35b–35d before filing.",
    },
    {
      severity: "critical",
      kind: "schedule_l_beginning_mismatch",
      key: "Schedule L Rollforward",
      priorValue: "$50,000.00",
      currentValue: "$49,500.00",
      deltaLabel: "-$500.00",
      message: `Schedule L mismatch: TY ${String(priorYear)} ending balance ($50,000.00) does not match TY ${String(currentYear)} beginning balance ($49,500.00).`,
    },
    {
      severity: "warning",
      kind: "missing_income_form",
      key: "1099-INT · First Bank",
      priorValue: "present",
      currentValue: "missing",
      deltaLabel: null,
      message: `Form 1099-INT from First Bank appeared in TY ${String(priorYear)} but is missing in TY ${String(currentYear)}.`,
    },
    {
      severity: "warning",
      kind: "category_variance",
      key: "Sch C · Hosting",
      priorValue: "$120.00",
      currentValue: "$185.00",
      deltaLabel: "+$65.00 (+54.2%)",
      message:
        "'Sch C · Hosting' shifted by +54.2% — confirm no duplicate cloud invoices were imported.",
    },
    {
      severity: "warning",
      kind: "carryforward_mismatch",
      key: "QBI Loss Carryforward",
      priorValue: "-$3,200.00",
      currentValue: "$0.00",
      deltaLabel: "+$3,200.00",
      message: `QBI loss carryforward exited TY ${String(priorYear)} at -$3,200.00 but entered TY ${String(currentYear)} at $0.00.`,
    },
    {
      severity: "info",
      kind: "new_merchant",
      key: "Harbor Legal Counsel LLP",
      priorValue: "$0.00",
      currentValue: "$1,250.00",
      deltaLabel: "+$1,250.00",
      message: `New material vendor 'Harbor Legal Counsel LLP' recorded in TY ${String(currentYear)}.`,
    },
  ];
}

export function buildDemoYearSnapshots(
  priorYear: number,
  currentYear: number,
): {
  readonly prior: YearSnapshotPayload;
  readonly current: YearSnapshotPayload;
} {
  return {
    prior: {
      tax_year: priorYear,
      routing_last4: "1234",
      account_last4: "9876",
      income_forms: ["1099-INT:first-bank-demo"],
      category_totals: { "Sch C · Hosting": "120.00" },
      merchant_totals: {},
      schedule_l_ending: "50000.00",
      carryforwards_in: {},
      carryforwards_out: { qbi_loss: "-3200.00" },
    },
    current: {
      tax_year: currentYear,
      routing_last4: "1234",
      account_last4: "4321",
      income_forms: [],
      category_totals: { "Sch C · Hosting": "185.00" },
      merchant_totals: { "Harbor Legal Counsel LLP": "1250.00" },
      schedule_l_beginning: "49500.00",
      carryforwards_in: { qbi_loss: "0.00" },
      carryforwards_out: {},
    },
  };
}

export function mapYearDiffFindings(
  report: YearDiffReportResponse,
): readonly DriftFinding[] {
  return report.findings.map((finding) => {
    let deltaLabel: string | null = null;
    if (finding.delta !== null) {
      deltaLabel =
        finding.pct_delta !== null
          ? `${finding.delta} (${finding.pct_delta}%)`
          : finding.delta;
    }
    return {
      severity: finding.severity,
      kind: finding.kind,
      key: finding.key,
      priorValue: finding.prior_value,
      currentValue: finding.current_value,
      deltaLabel,
      message: finding.message,
    };
  });
}
