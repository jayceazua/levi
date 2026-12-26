/** TypeScript contracts for Levi's grounded, IRC-cited Tax Research Q&A engine. */

import type { FilingStatus } from "./profile";

export interface TaxResearchRequest {
  readonly tax_year: number;
  readonly question: string;
  readonly filing_status: FilingStatus;
  readonly schedule_c_net_profit: string | null;
  readonly w2_wages: string | null;
  readonly domicile_state: string | null;
  readonly prior_year_residence_state: string | null;
  readonly save_to_knowledge_vault: boolean;
}

export interface AuthorityCitation {
  readonly citation: string;
  readonly title: string;
  readonly effective_window: string;
  readonly status: string;
  readonly summary: string;
}

export interface CalculationBreakdownLine {
  readonly label: string;
  readonly formula: string;
  readonly amount: string;
}

export interface TaxResearchAnswer {
  readonly answer_id: string;
  readonly tax_year: number;
  readonly rule_pack_status: string;
  readonly scrubbed_question: string;
  readonly pii_redacted_count: number;
  readonly summary: string;
  readonly key_points: readonly string[];
  readonly calculations: readonly CalculationBreakdownLine[];
  readonly citations: readonly AuthorityCitation[];
  readonly warnings: readonly string[];
  readonly privacy_mode_label: string;
  readonly outbound_bytes: number;
  readonly verified: boolean;
  readonly saved_note_path: string | null;
}
