export interface RsiStepItem {
  readonly step: string;
  readonly title: string;
  readonly summary: string;
}

export interface SuperLearnerSignalBar {
  readonly label: string;
  readonly percent: number;
  readonly role: string;
}

export const LANDING_RSI_STEPS: readonly RsiStepItem[] = [
  {
    step: "Recursive Self-Improvement (RSI)",
    title: "Every fix you make teaches Levi permanently",
    summary:
      "Confirm a vendor or deduction once and Levi writes it into your local knowledge graph. Future statements match locally on your device without calling AI again.",
  },
  {
    step: "Safety Gate",
    title: "Tested against your prior rules before saving",
    summary:
      "Before saving a new rule, Levi checks it against your past verified returns. Mixed stores like Amazon, Walmart, Venmo, and Zelle stay blocked from auto-tagging so receipts remain required.",
  },
  {
    step: "Local Super Learner",
    title: "Balances your graph, IRS rules, and any AI you pick",
    summary:
      "Instead of trusting one vendor's model, Levi's local Super Learner combines your saved notes, year-pinned IRS rules, and any model you choose (local Ollama, Gemini, Claude, or OpenAI) with 1-click undo.",
  },
];

const DEFAULT_SIGNAL_BARS: readonly SuperLearnerSignalBar[] = [
  {
    label: "Your Saved Knowledge Graph",
    percent: 45,
    role: "Prior verified notes",
  },
  {
    label: "Your Chosen AI Model",
    percent: 40,
    role: "Local Ollama or your key",
  },
  {
    label: "Year-Pinned IRS Rules",
    percent: 15,
    role: "Statutory baseline",
  },
];

const NODE_SIGNAL_PROFILES: Readonly<
  Record<string, readonly SuperLearnerSignalBar[]>
> = {
  cloud: [
    {
      label: "Your Saved Knowledge Graph",
      percent: 85,
      role: "Instant local match ($0)",
    },
    {
      label: "Year-Pinned IRS Rules",
      percent: 15,
      role: "IRC §162(a) verified",
    },
    {
      label: "Your Chosen AI Model",
      percent: 0,
      role: "Skipped (already learned)",
    },
  ],
  legal: [
    {
      label: "Your Saved Knowledge Graph",
      percent: 80,
      role: "Prior return match ($0)",
    },
    {
      label: "Year-Pinned IRS Rules",
      percent: 20,
      role: "Schedule C Line 17",
    },
    {
      label: "Your Chosen AI Model",
      percent: 0,
      role: "Skipped (already learned)",
    },
  ],
  "meals-2021": [
    {
      label: "Year-Pinned IRS Rules",
      percent: 90,
      role: "Blocks expired 2021 rule",
    },
    {
      label: "Your Saved Knowledge Graph",
      percent: 10,
      role: "Flags 50% limit instead",
    },
    {
      label: "Your Chosen AI Model",
      percent: 0,
      role: "Overridden by tax law",
    },
  ],
};

/** Returns interactive example Super Learner signal weights for the selected preview node. */
export function resolveSignalBarsForNode(
  nodeId: string,
): readonly SuperLearnerSignalBar[] {
  return NODE_SIGNAL_PROFILES[nodeId] ?? DEFAULT_SIGNAL_BARS;
}
