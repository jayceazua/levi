import type {
  AiProvider,
  BusinessProfile,
  DependentProfile,
  FilingStatus,
  LifestyleItem,
  PrivacyMode,
  StorageChoice,
} from "../../types/levi";

/** Full onboarding state shared cleanly across all 6 guided wizard steps. */
export interface OnboardingDraft {
  readonly taxYear: number;
  readonly storageChoice: StorageChoice;
  readonly workspaceRoot: string;
  readonly filingStatus: FilingStatus;
  readonly taxpayerAge65OrOlder: boolean;
  readonly spouseAge65OrOlder: boolean;
  readonly taxpayerBlind: boolean;
  readonly spouseBlind: boolean;
  readonly canBeClaimedAsDependent: boolean;
  readonly hasIpPin: boolean;
  readonly hasForm8862: boolean;
  readonly street: string;
  readonly aptUnit: string;
  readonly city: string;
  readonly mailingState: string;
  readonly postalCode: string;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
  readonly moveDate: string;
  readonly overrideNote: string;
  readonly hasDependents: boolean;
  readonly dependents: readonly DependentProfile[];
  readonly hasDependentCareExpenses: boolean;
  readonly selectedLifestyleItems: ReadonlySet<LifestyleItem>;
  readonly businessProfiles: readonly BusinessProfile[];
  readonly digitalAssetsDisposed: boolean | null;
  readonly hasEducationExpenses: boolean;
  readonly hasHsa: boolean;
  readonly hasMarketplace1095a: boolean;
  readonly hasStudentLoanInterest: boolean;
  readonly hasRetirementContributions: boolean;
  readonly hasEstimatedTaxPayments: boolean;
  readonly privacyMode: PrivacyMode;
  readonly aiProvider: AiProvider;
}

export interface OnboardingHandlers {
  readonly onSelectTaxYear: (year: number) => void;
  readonly onStorageChoiceChange: (choice: StorageChoice) => void;
  readonly onWorkspaceRootChange: (root: string) => void;
  readonly onFilingStatusChange: (status: FilingStatus) => void;
  readonly onUpdateField: <FieldKey extends keyof OnboardingDraft>(
    fieldKey: FieldKey,
    fieldValue: OnboardingDraft[FieldKey],
  ) => void;
  readonly onToggleLifestyle: (item: LifestyleItem) => void;
  readonly onPrivacyModeChange: (mode: PrivacyMode) => void;
  readonly onAiProviderChange: (provider: AiProvider) => void;
}

export function createBlankBusinessProfile(): BusinessProfile {
  return {
    business_name: "",
    principal_activity: "",
    naics_code: null,
    accounting_method: "cash",
    owner: "primary",
    paid_contractors_over_600: false,
    uses_home_office: false,
    uses_vehicle_standard_mileage: true,
  };
}
