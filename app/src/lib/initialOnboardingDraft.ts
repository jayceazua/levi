import type { OnboardingDraft } from "../components/onboarding/onboardingTypes";
import type { LifestyleItem, UserProfile } from "../types/levi";
import { getLocalSnapshot } from "./localSnapshot";
import { DEMO_DEFAULT_TAX_YEAR, DESKTOP_DEFAULT_TAX_YEAR } from "./runtimeMode";
import { loadWorkspaceRoot } from "./workspaceDataFlow";
import { DEFAULT_DEMO_STREET, INITIAL_LIFESTYLE_ITEMS } from "./workspaceShell";

const LOCAL_SNAPSHOT = getLocalSnapshot();

function buildBaseDraft(savedRoot: string): OnboardingDraft {
  return {
    taxYear: DESKTOP_DEFAULT_TAX_YEAR,
    storageChoice: "local",
    workspaceRoot: savedRoot,
    filingStatus: "single",
    taxpayerAge65OrOlder: false,
    spouseAge65OrOlder: false,
    taxpayerBlind: false,
    spouseBlind: false,
    canBeClaimedAsDependent: false,
    hasIpPin: false,
    hasForm8862: false,
    street: "",
    aptUnit: "",
    city: "",
    mailingState: "",
    postalCode: "",
    domicileState: "",
    priorYearResidenceState: "",
    moveDate: "",
    overrideNote: "",
    hasDependents: false,
    dependents: [],
    hasDependentCareExpenses: false,
    selectedLifestyleItems: new Set<LifestyleItem>(),
    businessProfiles: [],
    digitalAssetsDisposed: null,
    hasEducationExpenses: false,
    hasHsa: false,
    hasMarketplace1095a: false,
    hasStudentLoanInterest: false,
    hasRetirementContributions: false,
    hasEstimatedTaxPayments: false,
    privacyMode: "air_gapped_local",
    aiProvider: "ollama",
  };
}

/** Creates either a completely clean desktop onboarding draft or a sample preview draft. */
export function createInitialOnboardingDraft(
  sampleMode: boolean,
): OnboardingDraft {
  const baseDraft = buildBaseDraft(loadWorkspaceRoot());
  if (!sampleMode) {
    return baseDraft;
  }
  return {
    ...baseDraft,
    taxYear: LOCAL_SNAPSHOT?.defaultTaxYear ?? DEMO_DEFAULT_TAX_YEAR,
    workspaceRoot:
      baseDraft.workspaceRoot.trim().length > 0
        ? baseDraft.workspaceRoot
        : "~/Documents/Levi Taxes",
    filingStatus: "married_filing_jointly",
    street: LOCAL_SNAPSHOT?.street ?? DEFAULT_DEMO_STREET,
    aptUnit: LOCAL_SNAPSHOT?.aptUnit ?? "Apt 4B",
    city: "Springfield",
    mailingState: "OR",
    postalCode: "97401",
    domicileState: "OR",
    hasDependents: LOCAL_SNAPSHOT?.hasDependents ?? false,
    selectedLifestyleItems: new Set<LifestyleItem>(INITIAL_LIFESTYLE_ITEMS),
    digitalAssetsDisposed: false,
  };
}

function hydrateMailingAddress(
  previous: OnboardingDraft,
  profile: UserProfile,
): Pick<
  OnboardingDraft,
  "street" | "aptUnit" | "city" | "mailingState" | "postalCode"
> {
  const address = profile.mailing_address;
  if (address === null) {
    return {
      street: previous.street,
      aptUnit: "",
      city: previous.city,
      mailingState: previous.mailingState,
      postalCode: previous.postalCode,
    };
  }
  return {
    street: address.street || previous.street,
    aptUnit: address.apt_unit ?? "",
    city: address.city || previous.city,
    mailingState: address.state || previous.mailingState,
    postalCode: address.postal_code || previous.postalCode,
  };
}

function hydrateResidencyOverride(
  profile: UserProfile,
): Pick<
  OnboardingDraft,
  "domicileState" | "priorYearResidenceState" | "moveDate" | "overrideNote"
> {
  const fallbackState = profile.mailing_address?.state ?? "";
  return {
    domicileState: profile.domicile_state ?? fallbackState,
    priorYearResidenceState: profile.prior_year_residence_state ?? "",
    moveDate: profile.move_date ?? "",
    overrideNote: profile.prior_year_residence_override_note ?? "",
  };
}

function hydrateHouseholdFlags(
  profile: UserProfile,
): Pick<
  OnboardingDraft,
  | "hasIpPin"
  | "hasEducationExpenses"
  | "hasForm8862"
  | "taxpayerAge65OrOlder"
  | "spouseAge65OrOlder"
  | "taxpayerBlind"
  | "spouseBlind"
  | "canBeClaimedAsDependent"
> {
  return {
    hasIpPin: profile.has_ip_pin ?? false,
    hasEducationExpenses: profile.has_education_expenses ?? false,
    hasForm8862: profile.prior_disallowance?.eitc_disallowed ?? false,
    taxpayerAge65OrOlder: profile.taxpayer_age_65_or_older ?? false,
    spouseAge65OrOlder: profile.spouse_age_65_or_older ?? false,
    taxpayerBlind: profile.taxpayer_blind ?? false,
    spouseBlind: profile.spouse_blind ?? false,
    canBeClaimedAsDependent: profile.can_be_claimed_as_dependent ?? false,
  };
}

function hydrateDeductionFlags(
  profile: UserProfile,
): Pick<
  OnboardingDraft,
  | "digitalAssetsDisposed"
  | "hasHsa"
  | "hasMarketplace1095a"
  | "hasStudentLoanInterest"
  | "hasRetirementContributions"
  | "hasEstimatedTaxPayments"
  | "hasDependentCareExpenses"
  | "businessProfiles"
> {
  return {
    digitalAssetsDisposed: profile.digital_assets_disposed ?? null,
    hasHsa: profile.has_hsa ?? false,
    hasMarketplace1095a: profile.has_marketplace_1095a ?? false,
    hasStudentLoanInterest: profile.has_student_loan_interest ?? false,
    hasRetirementContributions: profile.has_retirement_contributions ?? false,
    hasEstimatedTaxPayments: profile.has_estimated_tax_payments ?? false,
    hasDependentCareExpenses: profile.has_dependent_care_expenses ?? false,
    businessProfiles: profile.business_profiles ?? [],
  };
}

/** Merges a loaded `_levi/profile.json` payload cleanly into the current onboarding draft. */
export function hydrateDraftFromProfile(
  previous: OnboardingDraft,
  profile: UserProfile,
): OnboardingDraft {
  return {
    ...previous,
    filingStatus: profile.filing_status,
    hasDependents: profile.has_dependents,
    dependents: profile.dependents ?? [],
    selectedLifestyleItems: new Set<LifestyleItem>(profile.lifestyle_items),
    ...hydrateMailingAddress(previous, profile),
    ...hydrateResidencyOverride(profile),
    ...hydrateHouseholdFlags(profile),
    ...hydrateDeductionFlags(profile),
  };
}
