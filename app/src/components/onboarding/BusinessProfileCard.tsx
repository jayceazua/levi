import type { ReactElement } from "react";

import type { BusinessProfile } from "../../types/levi";

export interface BusinessProfileCardProps {
  readonly business: BusinessProfile;
  readonly onUpdateField: <FieldKey extends keyof BusinessProfile>(
    fieldKey: FieldKey,
    fieldValue: BusinessProfile[FieldKey],
  ) => void;
}

/** Single editable Schedule C business card for name, activity, accounting method, and flags. */
export function BusinessProfileCard({
  business,
  onUpdateField,
}: BusinessProfileCardProps): ReactElement {
  return (
    <div className="preview-box stack-sm">
      <div className="grid-3">
        <label className="field">
          <span className="muted">Business name (or Your Name)</span>
          <input
            type="text"
            placeholder="e.g., Design Studio LLC"
            value={business.business_name}
            onChange={(event) => {
              onUpdateField("business_name", event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Main activity</span>
          <input
            type="text"
            placeholder="e.g., Software consulting"
            value={business.principal_activity}
            onChange={(event) => {
              onUpdateField("principal_activity", event.target.value);
            }}
          />
        </label>
        <label className="field">
          <span className="muted">Accounting method</span>
          <select
            className="select-full"
            value={business.accounting_method}
            onChange={(event) => {
              onUpdateField(
                "accounting_method",
                event.target.value === "accrual" ? "accrual" : "cash",
              );
            }}
          >
            <option value="cash">Cash (most common)</option>
            <option value="accrual">Accrual</option>
          </select>
        </label>
      </div>
      <div className="grid-3">
        <label className="muted check-inline">
          <input
            type="checkbox"
            checked={business.uses_home_office}
            onChange={(event) => {
              onUpdateField("uses_home_office", event.target.checked);
            }}
          />{" "}
          Dedicated home office
        </label>
        <label className="muted check-inline">
          <input
            type="checkbox"
            checked={business.uses_vehicle_standard_mileage}
            onChange={(event) => {
              onUpdateField(
                "uses_vehicle_standard_mileage",
                event.target.checked,
              );
            }}
          />{" "}
          Track business mileage
        </label>
        <label className="muted check-inline">
          <input
            type="checkbox"
            checked={business.paid_contractors_over_600}
            onChange={(event) => {
              onUpdateField("paid_contractors_over_600", event.target.checked);
            }}
          />{" "}
          Paid contractors $600+ (1099-NEC)
        </label>
      </div>
    </div>
  );
}
