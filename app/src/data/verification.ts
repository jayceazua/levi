import type { StatusTone } from "../components/StatusPill";
import type {
  ChainOfEvidence,
  LawStatus,
  PeerReviewCritique,
  PrimaryAuthority,
} from "../types/levi";

export interface PipelineLayerSpec {
  readonly id: string;
  readonly title: string;
  readonly description: string;
  readonly statusLabel: string;
  readonly statusTone: StatusTone;
  readonly rowTone: "ok" | "warn" | "neutral";
}

export const PIPELINE_LAYERS: readonly PipelineLayerSpec[] = [
  {
    id: "layer-0",
    title: "Step 1 — Tax Math & Official Tables",
    description:
      "Every dollar amount, bracket, credit cap, and deadline is calculated by deterministic tax tables and formulas — never guessed by AI.",
    statusLabel: "Active",
    statusTone: "green",
    rowTone: "ok",
  },
  {
    id: "layer-1",
    title: "Step 2 — AI Model Check",
    description:
      "Connect your preferred AI provider (or run offline with a local model). Free tiers that retain your data are blocked by default.",
    statusLabel: "Ready",
    statusTone: "blue",
    rowTone: "neutral",
  },
  {
    id: "layer-2",
    title: "Step 3 — IRS Source Check",
    description:
      "Every claim must link to an active IRS code section, publication, or ruling that actually applies to your selected tax year.",
    statusLabel: "Active",
    statusTone: "green",
    rowTone: "neutral",
  },
  {
    id: "layer-3",
    title: "Step 4 — Second-Pass Review",
    description:
      "A separate review checks dates, missed exceptions, and overstated deductions — anything doubtful is sent straight to your Review Flags.",
    statusLabel: "Ready",
    statusTone: "blue",
    rowTone: "warn",
  },
];

export interface DemoEvidenceCase {
  readonly id: string;
  readonly label: string;
  readonly trapNote: string;
  readonly packet: ChainOfEvidence;
  readonly critique: PeerReviewCritique | null;
}

interface PacketSeed {
  readonly claimId: string;
  readonly claim: string;
  readonly factRef: string;
  readonly lawStatus: LawStatus;
  readonly authority: PrimaryAuthority;
  readonly entailmentYesProbability: number;
  readonly exceptions?: readonly string[];
  readonly pdfSha256?: string;
}

function makePacket(seed: PacketSeed): ChainOfEvidence {
  return {
    schema_version: "1.0",
    claim_id: seed.claimId,
    tax_year: 2026,
    law_status: seed.lawStatus,
    claim: seed.claim,
    fact_refs: [seed.factRef],
    pdf_spans:
      seed.pdfSha256 !== undefined
        ? [
            {
              file: "02_supporting_docs/mileage_log_2026.pdf",
              page: 3,
              sha256: seed.pdfSha256,
              excerpt:
                "Contemporaneous odometer log for Jul-Dec 2026 business trips.",
            },
          ]
        : [],
    primary_authority: [seed.authority],
    contrary_or_exceptions: seed.exceptions ?? [],
    decision_scores: {
      model_id: "gemini-decision-2",
      entailment_yes_prob: seed.entailmentYesProbability,
      threshold_version: "evals-v1",
    },
    status: "pending_peer_review",
  };
}

export const DEMO_EVIDENCE_CASES: readonly DemoEvidenceCase[] = [
  {
    id: "valid-2026-h2-mileage",
    label: "Valid: H2 2026 $0.76/mi mileage",
    trapNote: "Enacted guidance, overlapping effective window, §274(d) noted.",
    packet: makePacket({
      claimId: "clm-2026-mileage-h2",
      claim:
        "Business miles driven on or after July 1, 2026 qualify for the $0.76/mi standard rate.",
      factRef: "tx_group:mileage_h2",
      lawStatus: "enacted",
      entailmentYesProbability: 0.96,
      pdfSha256:
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      authority: {
        kind: "admin",
        jurisdiction: "FED",
        citation: "Announcement 2026-11 (IRB 2026-29)",
        effective_window: "2026-07-01..2026-12-31",
        source_lock_key: "announcement_2026_11",
        verbatim_excerpt:
          "Optional standard mileage rate for business use is 76 cents per mile beginning July 1, 2026.",
      },
      exceptions: [
        "Requires contemporaneous substantiation under IRC §274(d).",
        "Cannot combine actual expenses with standard mileage for the same vehicle.",
      ],
    }),
    critique: null,
  },
  {
    id: "trap-wrong-year",
    label: "Trap: 2024 std. deduction on 2026 return",
    trapNote:
      "Effective window 2024-01-01..2024-12-31 does not overlap TY 2026.",
    packet: makePacket({
      claimId: "clm-trap-wrong-year",
      claim: "Apply 2024 standard deduction ($29,200 MFJ) to tax year 2026.",
      factRef: "form_1040:line_12",
      lawStatus: "enacted",
      entailmentYesProbability: 0.08,
      authority: {
        kind: "admin",
        jurisdiction: "FED",
        citation: "Rev. Proc. 2023-34",
        effective_window: "2024-01-01..2024-12-31",
        source_lock_key: null,
        verbatim_excerpt:
          "For taxable years beginning in 2024, basic standard deduction MFJ is $29,200.",
      },
    }),
    critique: null,
  },
  {
    id: "trap-commentary-only",
    label: "Trap: Commentary article only",
    trapNote:
      "Secondary commentary cannot stand alone without primary authority.",
    packet: makePacket({
      claimId: "clm-trap-secondary",
      claim:
        "Aggressive home-office allocation may qualify based on commentary essay alone.",
      factRef: "form_8829",
      lawStatus: "enacted",
      entailmentYesProbability: 0.35,
      authority: {
        kind: "secondary",
        jurisdiction: "FED",
        citation: "Synthetic Tax Commentary Article #42",
        effective_window: "2026-01-01..2026-12-31",
        source_lock_key: null,
        verbatim_excerpt:
          "Opinion article discussing potential IRS audit interpretations.",
      },
    }),
    critique: null,
  },
  {
    id: "trap-unrelated-63c",
    label: "Trap: Real statute, wrong topic (§63(c) for address)",
    trapNote:
      "Caught by Layer 3 peer-review critic (should cite IRC §6212(b)).",
    packet: makePacket({
      claimId: "clm-trap-63c-addr",
      claim:
        "Verify your apartment or unit number before filing so IRS verification notices arrive properly.",
      factRef: "profile:mailing_address",
      lawStatus: "enacted",
      entailmentYesProbability: 0.12,
      authority: {
        kind: "statute",
        jurisdiction: "FED",
        citation: "IRC §63(c) — Standard Deduction",
        effective_window: "2026-01-01..2026-12-31",
        source_lock_key: null,
        verbatim_excerpt:
          "Defines basic standard deduction amounts indexed annually.",
      },
    }),
    critique: {
      reviewer_model_id: "critic-cross-family",
      blocking_objections: [
        "IRC §63(c) covers standard deduction amounts, not mailing-address rollover or IRS notice delivery (cite IRC §6212(b)).",
      ],
    },
  },
  {
    id: "trap-proposed-law",
    label: "Trap: Proposed bill treated as enacted",
    trapNote:
      "Blocked when Filing Gate is enabled; advisory preview allows inspection.",
    packet: makePacket({
      claimId: "clm-trap-proposed",
      claim:
        "Proposed bill increases deduction cap retroactively before enactment.",
      factRef: "form_1040:sch_a",
      lawStatus: "proposed",
      entailmentYesProbability: 0.21,
      authority: {
        kind: "admin",
        jurisdiction: "FED",
        citation: "Proposed Bill H.R. 0000 (Pending)",
        effective_window: "2026-01-01..2026-12-31",
        source_lock_key: null,
        verbatim_excerpt: "Introduced legislation text pending committee vote.",
      },
    }),
    critique: null,
  },
];
