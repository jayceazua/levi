import type { JudgmentCallFlag } from "../types/firstPass";
import type { IncomeBuckets } from "./firstPassLines";

/** Builds inline red Attention alerts requiring user confirmation on Form 1040. */
export function buildJudgmentCalls(
  buckets: IncomeBuckets,
  standardDeduction: number,
  hasDependents: boolean,
  reviewFiles: readonly string[],
): JudgmentCallFlag[] {
  const calls: JudgmentCallFlag[] = [
    {
      id: "call-dependent-eligibility",
      title: "Attention: dependent eligibility",
      reason: hasDependents
        ? "Confirm each dependent's residency (>6 months), SSN validity, and support test before claiming CTC / ODC."
        : "Confirm whether any qualifying child or relative can be claimed on this return before locking credits.",
      irs_authority: "IRC §152 · IRC §24",
      attached_line_id: "1040-15",
      options: [
        "Confirm profile dependents",
        "No dependents this year",
        "Flag for CPA review",
      ],
    },
  ];
  if (buckets.hasHomeOfficeSignal) {
    calls.push({
      id: "call-home-office",
      title: "Attention: home office deduction",
      reason:
        "Self-employment / pass-through income or workspace receipts detected. Confirm exclusive-use space before claiming Simplified ($5/sq ft) or Form 8829.",
      irs_authority: "IRC §280A(c) · Form 8829",
      attached_line_id: "1040-8",
      options: [
        "Use simplified method ($5/sq ft)",
        "Skip home office deduction",
        "Defer to CPA",
      ],
    });
  }
  if (buckets.mortgageInterest > 0) {
    calls.push({
      id: "call-standard-vs-itemized",
      title: "Attention: standard vs. itemized deduction",
      reason: `Form 1098 mortgage interest ($${buckets.mortgageInterest.toLocaleString("en-US", { minimumFractionDigits: 2 })}) detected vs. $${standardDeduction.toLocaleString("en-US")}.00 standard deduction.`,
      irs_authority: "IRC §63 · Schedule A · Form 1098",
      attached_line_id: "1040-12",
      options: [
        "Keep standard deduction",
        "Switch to itemized (Schedule A)",
        "Flag for CPA review",
      ],
    });
  }
  if (reviewFiles.length > 0) {
    calls.push({
      id: "call-manual-doc-review",
      title: `Attention: review ${String(reviewFiles.length)} unreadable or unclassified file(s)`,
      reason: `Levi never guesses missing box figures: verify ${reviewFiles.join(", ")} manually or run local OCR.`,
      irs_authority: "IRC §6001 Substantiation",
      attached_line_id: "1040-9",
      options: ["Reviewed & entered manually", "Exclude from this year"],
    });
  }
  return calls;
}
