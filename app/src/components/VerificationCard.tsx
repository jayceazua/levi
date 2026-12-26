import type { ReactElement } from "react";

import { CitationTrapCheckerCard } from "./CitationTrapCheckerCard";
import { VerificationPipelineCard } from "./VerificationPipelineCard";

export interface VerificationCardProps {
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Composes the 4-layer pipeline overview and interactive citation-trap checker. */
export function VerificationCard({
  onBack,
  onNext,
}: VerificationCardProps): ReactElement {
  return (
    <div className="stack">
      <VerificationPipelineCard />
      <CitationTrapCheckerCard onBack={onBack} onNext={onNext} />
    </div>
  );
}
