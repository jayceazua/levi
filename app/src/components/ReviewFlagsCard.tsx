import { type ReactElement, useState } from "react";

import type {
  AuditTier,
  DemoMerchant,
  FlagSeverity,
  ReviewFlag,
} from "../types/levi";
import { type FlagFilter, FlagSummaryGrid } from "./FlagSummaryGrid";
import { MerchantReviewCard } from "./MerchantReviewCard";
import { ReviewFlagRow } from "./ReviewFlagRow";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";

type SubView = "flags" | "merchants";

export interface ReviewFlagsCardProps {
  readonly flags: readonly ReviewFlag[];
  readonly merchants: readonly DemoMerchant[];
  readonly onFlagSeverityChange: (flagId: string, next: FlagSeverity) => void;
  readonly onTierChange: (merchantId: number, tier: AuditTier) => void;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Coordinates the Red/Green/Cleared flags queue and grouped merchant review. */
export function ReviewFlagsCard({
  flags,
  merchants,
  onFlagSeverityChange,
  onTierChange,
  onBack,
  onNext,
}: ReviewFlagsCardProps): ReactElement {
  const [subView, setSubView] = useState<SubView>("flags");
  const [filter, setFilter] = useState<FlagFilter>("all");
  const [expandedFlagId, setExpandedFlagId] = useState<string | null>(null);

  const visibleFlags =
    filter === "all" ? flags : flags.filter((flag) => flag.severity === filter);

  const subViewToggle = (
    <div className="pills pills-nowrap">
      <button
        type="button"
        className={`pill-btn${subView === "flags" ? " active" : ""}`}
        onClick={() => {
          setSubView("flags");
        }}
      >
        Flags Queue ({flags.length})
      </button>
      <button
        type="button"
        className={`pill-btn${subView === "merchants" ? " active" : ""}`}
        onClick={() => {
          setSubView("merchants");
        }}
      >
        Grouped Merchants ({merchants.length})
      </button>
    </div>
  );

  return (
    <div className="stack">
      <SectionCard
        id="flags-heading"
        title="Review Flags & Primary Citations"
        description="Review audit risks (Red), missed deductions (Green), and sign off verified items (Cleared)."
        badge={subViewToggle}
      >
        <FlagSummaryGrid
          flags={flags}
          filter={filter}
          onSelect={(next) => {
            setSubView("flags");
            setFilter(next);
          }}
        />

        {subView === "flags" && (
          <div className="stack-sm">
            {visibleFlags.length === 0 ? (
              <div className="empty-state-box">
                <strong>
                  {flags.length === 0
                    ? "No review flags yet"
                    : "No flags match this filter"}
                </strong>
                <p className="muted">
                  {flags.length === 0
                    ? "Import bank statements, W-2s, 1099s, or prior-year filings to automatically surface audit risks and missed deductions."
                    : "Switch the filter above to see all active and cleared review items."}
                </p>
              </div>
            ) : (
              visibleFlags.map((flag) => {
                const isExpanded = expandedFlagId === flag.id;
                return (
                  <ReviewFlagRow
                    key={flag.id}
                    flag={flag}
                    expanded={isExpanded}
                    onToggleCitations={() => {
                      setExpandedFlagId(isExpanded ? null : flag.id);
                    }}
                    onToggleCleared={() => {
                      onFlagSeverityChange(
                        flag.id,
                        flag.severity === "cleared" ? "red" : "cleared",
                      );
                    }}
                  />
                );
              })
            )}

            <StepNavFooter
              backLabel="← Back"
              nextLabel="Continue to Check & Export →"
              onBack={onBack}
              onNext={onNext}
            />
          </div>
        )}
      </SectionCard>

      {subView === "merchants" && (
        <MerchantReviewCard
          merchants={merchants}
          onTierChange={onTierChange}
          onBack={onBack}
          onNext={onNext}
        />
      )}
    </div>
  );
}
