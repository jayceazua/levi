import type { ReactElement } from "react";

import type { DependentProfile, TinKind } from "../../types/levi";

export interface DependentItemCardProps {
  readonly dependent: DependentProfile;
  readonly onUpdateField: <FieldKey extends keyof DependentProfile>(
    fieldKey: FieldKey,
    fieldValue: DependentProfile[FieldKey],
  ) => void;
  readonly onRemove: () => void;
}

function parseTinKind(rawValue: string): TinKind {
  if (rawValue === "itin" || rawValue === "atin" || rawValue === "none") {
    return rawValue;
  }
  return "work_valid_ssn";
}

/** Single editable dependent entry card capturing IRS residency, support, and ID tests. */
export function DependentItemCard({
  dependent,
  onUpdateField,
  onRemove,
}: DependentItemCardProps): ReactElement {
  return (
    <div className="preview-box stack-sm">
      <div className="row-between">
        <strong>{dependent.label}</strong>
        <button type="button" className="btn-secondary" onClick={onRemove}>
          Remove
        </button>
      </div>
      <div className="grid-3">
        <label className="field">
          <span className="muted">Relationship</span>
          <select
            className="select-full"
            value={dependent.relationship}
            onChange={(event) => {
              onUpdateField("relationship", event.target.value);
            }}
          >
            <option value="child">Child / Stepchild</option>
            <option value="sibling">Sibling</option>
            <option value="parent">Parent</option>
            <option value="other_relative">Other relative</option>
            <option value="unrelated">Unrelated household member</option>
          </select>
        </label>
        <label className="field">
          <span className="muted">Age on Dec 31</span>
          <input
            type="number"
            min={0}
            max={110}
            value={dependent.age_at_year_end}
            onChange={(event) => {
              onUpdateField("age_at_year_end", Number(event.target.value));
            }}
          />
        </label>
        <label className="field">
          <span className="muted">ID Type</span>
          <select
            className="select-full"
            value={dependent.tin_kind}
            onChange={(event) => {
              onUpdateField("tin_kind", parseTinKind(event.target.value));
            }}
          >
            <option value="work_valid_ssn">Work-valid SSN</option>
            <option value="itin">ITIN (ODC only)</option>
            <option value="atin">ATIN</option>
            <option value="none">Missing</option>
          </select>
        </label>
      </div>
      <div className="grid-3">
        <label className="field">
          <span className="muted">Nights lived with you</span>
          <input
            type="number"
            min={0}
            max={366}
            value={dependent.nights_with_taxpayer}
            onChange={(event) => {
              onUpdateField("nights_with_taxpayer", Number(event.target.value));
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Taxable gross income ($)</span>
          <input
            type="number"
            min={0}
            value={dependent.taxable_gross_income_dollars}
            onChange={(event) => {
              onUpdateField(
                "taxable_gross_income_dollars",
                Number(event.target.value),
              );
            }}
          />
        </label>
        <div className="stack-xs">
          <label className="muted check-inline">
            <input
              type="checkbox"
              checked={dependent.is_full_time_student}
              onChange={(event) => {
                onUpdateField("is_full_time_student", event.target.checked);
              }}
            />{" "}
            Full-time student (5+ mos)
          </label>
          <label className="muted check-inline">
            <input
              type="checkbox"
              checked={dependent.has_form_8332_release}
              onChange={(event) => {
                onUpdateField("has_form_8332_release", event.target.checked);
              }}
            />{" "}
            Form 8332 custody release
          </label>
        </div>
      </div>
    </div>
  );
}
