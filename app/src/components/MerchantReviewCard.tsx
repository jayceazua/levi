import { type ReactElement, useState } from "react";

import type { AuditTier, DemoMerchant } from "../types/levi";
import { MerchantProofDrawer } from "./MerchantProofDrawer";
import { MerchantReviewTable } from "./MerchantReviewTable";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";

type ReviewFilter = "all" | "needs_receipt" | "changed" | "personal";

const REVIEW_FILTER_OPTIONS: readonly {
  readonly id: ReviewFilter;
  readonly label: string;
}[] = [
  { id: "all", label: "All" },
  { id: "needs_receipt", label: "Needs Receipt" },
  { id: "changed", label: "Changed vs. Prior" },
  { id: "personal", label: "Personal" },
];

function matchesReviewFilter(
  merchant: DemoMerchant,
  activeFilter: ReviewFilter,
): boolean {
  if (activeFilter === "needs_receipt") {
    return merchant.tier === "needs_receipt";
  }
  if (activeFilter === "changed") {
    return merchant.changed;
  }
  if (activeFilter === "personal") {
    return merchant.tier === "personal";
  }
  return true;
}

export interface MerchantReviewCardProps {
  readonly merchants: readonly DemoMerchant[];
  readonly onTierChange: (merchantId: number, tier: AuditTier) => void;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Thin coordinator for grouped merchant filtering, tier overrides, and citation drawer. */
export function MerchantReviewCard({
  merchants,
  onTierChange,
  onBack,
  onNext,
}: MerchantReviewCardProps): ReactElement {
  const [activeFilter, setActiveFilter] = useState<ReviewFilter>("all");
  const [selectedProof, setSelectedProof] = useState<DemoMerchant | null>(null);

  const visibleMerchants = merchants.filter((merchant) =>
    matchesReviewFilter(merchant, activeFilter),
  );

  const filterBar = (
    <div
      className="pills pills-nowrap"
      role="group"
      aria-label="Merchant filters"
    >
      {REVIEW_FILTER_OPTIONS.map((filterOption) => (
        <button
          key={filterOption.id}
          type="button"
          className={`pill-btn${activeFilter === filterOption.id ? " active" : ""}`}
          onClick={() => {
            setActiveFilter(filterOption.id);
          }}
        >
          {filterOption.label}
        </button>
      ))}
    </div>
  );

  return (
    <SectionCard
      id="review-heading"
      title="Grouped Merchant Review"
      description="Change any Audit Tier to inspect Schedule C classification and linked proof."
      badge={filterBar}
    >
      <MerchantReviewTable
        merchants={visibleMerchants}
        onTierChange={onTierChange}
        onInspectProof={setSelectedProof}
      />

      {selectedProof !== null && (
        <MerchantProofDrawer
          merchant={selectedProof}
          onClose={() => {
            setSelectedProof(null);
          }}
        />
      )}

      <StepNavFooter
        backLabel="← Back"
        nextLabel="Continue to Check & Export →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
