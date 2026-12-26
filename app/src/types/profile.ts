/** Taxpayer profile, filing status, residency, dependents, and privacy contracts. */

export type AuditTier =
  "tier_a_conservative" | "tier_b_expanded" | "needs_receipt" | "personal";

export type PrivacyMode =
  "air_gapped_local" | "redacted_merchant_lookup" | "aggregates_only_strategy";

export type FilingStatus =
  | "single"
  | "married_filing_jointly"
  | "married_filing_separately"
  | "head_of_household"
  | "qualifying_surviving_spouse";

export type TinKind = "work_valid_ssn" | "itin" | "atin" | "none";

export interface DependentProfile {
  label: string;
  relationship: string;
  age_at_year_end: number;
  is_full_time_student: boolean;
  student_calendar_months: number;
  is_permanently_disabled: boolean;
  tin_kind: TinKind;
  nights_with_taxpayer: number;
  temporary_absence_nights: number;
  provided_over_half_own_support: boolean;
  taxpayer_provided_over_half_support: boolean;
  has_multiple_support_agreement_2120: boolean;
  taxable_gross_income_dollars: number;
  filed_joint_return_refund_only: boolean;
  filed_joint_return: boolean;
  has_form_8332_release: boolean;
  qualifies_as_hoh_person: boolean;
}

export interface HomeCostSummary {
  taxpayer_paid_dollars: number;
  others_paid_dollars: number;
  excluded_personal_dollars: number;
}

export interface PriorDisallowanceFlags {
  eitc_disallowed: boolean;
  child_tax_credit_disallowed: boolean;
  aotc_disallowed: boolean;
}

export type LifestyleItem =
  | "w2"
  | "schedule_c"
  | "entity_corp_partnership"
  | "stocks_rsus"
  | "crypto"
  | "rental_homeowner"
  | "sales_tax_seller";

export interface MailingAddress {
  street: string;
  apt_unit: string | null;
  city: string;
  state: string;
  postal_code: string;
}

export interface BusinessProfile {
  business_name: string;
  principal_activity: string;
  naics_code: string | null;
  accounting_method: "cash" | "accrual";
  owner: "primary" | "spouse";
  paid_contractors_over_600: boolean;
  uses_home_office: boolean;
  uses_vehicle_standard_mileage: boolean;
}

export interface UserProfile {
  schema_version: number;
  filing_status: FilingStatus;
  has_dependents: boolean;
  lifestyle_items: LifestyleItem[];
  mailing_address: MailingAddress | null;
  domicile_state?: string | null | undefined;
  prior_year_residence_state?: string | null | undefined;
  prior_year_residence_override_note?: string | null | undefined;
  move_date?: string | null | undefined;
  vehicle_standard_mileage: boolean;
  dependents?: DependentProfile[] | undefined;
  home_costs?: HomeCostSummary | null | undefined;
  has_ip_pin?: boolean | undefined;
  ip_pin_entered?: boolean | undefined;
  has_education_expenses?: boolean | undefined;
  taxpayer_tin_kind?: TinKind | undefined;
  spouse_tin_kind?: TinKind | undefined;
  prior_disallowance?: PriorDisallowanceFlags | undefined;
  taxpayer_age_65_or_older?: boolean | undefined;
  spouse_age_65_or_older?: boolean | undefined;
  taxpayer_blind?: boolean | undefined;
  spouse_blind?: boolean | undefined;
  can_be_claimed_as_dependent?: boolean | undefined;
  digital_assets_disposed?: boolean | null | undefined;
  has_hsa?: boolean | undefined;
  has_marketplace_1095a?: boolean | undefined;
  has_student_loan_interest?: boolean | undefined;
  has_retirement_contributions?: boolean | undefined;
  has_estimated_tax_payments?: boolean | undefined;
  has_dependent_care_expenses?: boolean | undefined;
  business_profiles?: BusinessProfile[] | undefined;
}
