import type { ReactElement } from "react";

import { MAX_ARCHIVE_TAX_YEAR, MIN_ARCHIVE_TAX_YEAR } from "../lib/taxYears";
import type { BackfillDocumentKind, BackfillPlanItem } from "../types/levi";
import { StatusPill } from "./StatusPill";

export const BACKFILL_KIND_OPTIONS: readonly {
  readonly id: BackfillDocumentKind;
  readonly label: string;
}[] = [
  { id: "bank_statement", label: "Bank Statement" },
  { id: "bookkeeping_workbook", label: "Bookkeeping Workbook" },
  { id: "w2", label: "Form W-2" },
  { id: "form1099_nec", label: "Form 1099-NEC" },
  { id: "form1099_broker", label: "Form 1099-INT / DIV / B" },
  { id: "schedule_k1", label: "Schedule K-1" },
  { id: "form1098", label: "Form 1098 / 5498-SA / 1095-A" },
  { id: "filed_return", label: "Completed Form 1040 / Schedule" },
  { id: "prior_year_or_transcript", label: "IRS Transcript / Prior Return" },
  { id: "receipt", label: "Receipt / Invoice" },
  { id: "unknown", label: "Unclassified" },
];

export interface EditablePlanRow {
  readonly item: BackfillPlanItem;
  readonly year: number;
  readonly kind: BackfillDocumentKind;
  readonly included: boolean;
}

interface RowStatusBadge {
  readonly tone: "green" | "blue" | "red";
  readonly label: string;
}

function resolveRowStatus(item: BackfillPlanItem): RowStatusBadge {
  if (item.is_duplicate) {
    return { tone: "blue", label: "Duplicate" };
  }
  if (item.detected_tax_year === null) {
    return { tone: "red", label: "Pick Year" };
  }
  if (item.needs_manual_entry) {
    return { tone: "red", label: "Scanned PDF" };
  }
  return { tone: "green", label: "Ready" };
}

export interface BackfillPlanRowProps {
  readonly row: EditablePlanRow;
  readonly onToggle: (included: boolean) => void;
  readonly onChangeYear: (year: number) => void;
  readonly onChangeKind: (kind: BackfillDocumentKind) => void;
}

/** Single editable backfill confirmation row with dynamic numeric year entry and status badge. */
export function BackfillPlanRow({
  row,
  onToggle,
  onChangeYear,
  onChangeKind,
}: BackfillPlanRowProps): ReactElement {
  const badge = resolveRowStatus(row.item);

  return (
    <tr>
      <td>
        <input
          type="checkbox"
          aria-label={`Include ${row.item.filename}`}
          checked={row.included}
          onChange={(event) => {
            onToggle(event.target.checked);
          }}
        />
      </td>
      <td className="mono-sm">{row.item.filename}</td>
      <td>
        <input
          type="number"
          aria-label={`Tax year for ${row.item.filename}`}
          className="year-number-input"
          min={MIN_ARCHIVE_TAX_YEAR}
          max={MAX_ARCHIVE_TAX_YEAR}
          value={row.year}
          onChange={(event) => {
            onChangeYear(Number(event.target.value));
          }}
        />
      </td>
      <td>
        <select
          aria-label={`Document type for ${row.item.filename}`}
          value={row.kind}
          onChange={(event) => {
            const matchedKind = BACKFILL_KIND_OPTIONS.find(
              (option) => option.id === event.target.value,
            )?.id;
            if (matchedKind !== undefined) {
              onChangeKind(matchedKind);
            }
          }}
        >
          {BACKFILL_KIND_OPTIONS.map((option) => (
            <option key={option.id} value={option.id}>
              {option.label}
            </option>
          ))}
        </select>
      </td>
      <td>
        <StatusPill tone={badge.tone} label={badge.label} />
      </td>
    </tr>
  );
}
