import type { OnboardingDraft } from "../components/onboarding/onboardingTypes";
import type { MailingAddress, UserProfile } from "../types/levi";
import { trimOptional } from "./errors";

function buildMailingAddress(draft: OnboardingDraft): MailingAddress | null {
  const cleanStreet = draft.street.trim();
  const cleanCity = draft.city.trim();
  const cleanState = draft.mailingState.trim().toUpperCase();
  const cleanPostal = draft.postalCode.trim();
  if (
    cleanStreet.length === 0 ||
    cleanCity.length === 0 ||
    cleanState.length !== 2 ||
    cleanPostal.length === 0
  ) {
    return null;
  }
  return {
    street: cleanStreet,
    apt_unit: trimOptional(draft.aptUnit),
    city: cleanCity,
    state: cleanState,
    postal_code: cleanPostal,
  };
}

/** Serializes the 6-step onboarding draft into the local `_levi/profile.json` payload. */
export function buildUserProfilePayload(draft: OnboardingDraft): UserProfile {
  return {
    schema_version: 1,
    filing_status: draft.filingStatus,
    has_dependents: draft.hasDependents,
    lifestyle_items: Array.from(draft.selectedLifestyleItems),
    mailing_address: buildMailingAddress(draft),
    domicile_state: trimOptional(draft.domicileState.toUpperCase()),
    prior_year_residence_state: trimOptional(
      draft.priorYearResidenceState.toUpperCase(),
    ),
    prior_year_residence_override_note: trimOptional(draft.overrideNote),
    move_date: trimOptional(draft.moveDate),
    vehicle_standard_mileage: draft.selectedLifestyleItems.has("schedule_c"),
    dependents: [...draft.dependents],
    has_ip_pin: draft.hasIpPin,
    has_education_expenses: draft.hasEducationExpenses,
    prior_disallowance: {
      eitc_disallowed: draft.hasForm8862,
      child_tax_credit_disallowed: false,
      aotc_disallowed: false,
    },
    taxpayer_age_65_or_older: draft.taxpayerAge65OrOlder,
    spouse_age_65_or_older: draft.spouseAge65OrOlder,
    taxpayer_blind: draft.taxpayerBlind,
    spouse_blind: draft.spouseBlind,
    can_be_claimed_as_dependent: draft.canBeClaimedAsDependent,
    digital_assets_disposed: draft.digitalAssetsDisposed,
    has_hsa: draft.hasHsa,
    has_marketplace_1095a: draft.hasMarketplace1095a,
    has_student_loan_interest: draft.hasStudentLoanInterest,
    has_retirement_contributions: draft.hasRetirementContributions,
    has_estimated_tax_payments: draft.hasEstimatedTaxPayments,
    has_dependent_care_expenses: draft.hasDependentCareExpenses,
    business_profiles: [...draft.businessProfiles],
  };
}
