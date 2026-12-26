export interface DroppedDocumentInput {
  readonly filename: string;
  readonly text: string;
}

export interface OrganizedDocument {
  readonly filename: string;
  readonly sha256: string;
  readonly kind: string;
  readonly form_label: string;
  readonly detected_tax_year: number | null;
  readonly target_folder: string;
  readonly payer_name: string;
  readonly extracted_amount: string | null;
  readonly withholding_amount: string | null;
  readonly target_line_code: string;
  readonly source_badge: string;
  readonly is_duplicate: boolean;
  readonly needs_manual_entry: boolean;
}

export interface PreparedFormLine {
  readonly id: string;
  readonly line_code: string;
  readonly label: string;
  readonly section: string;
  readonly kind: "source" | "calculated";
  readonly amount: string;
  readonly source_badge: string | null;
  readonly source_files: readonly string[];
  readonly irs_authority: string;
  readonly excerpt: string;
}

export interface JudgmentCallFlag {
  readonly id: string;
  readonly title: string;
  readonly reason: string;
  readonly irs_authority: string;
  readonly attached_line_id: string;
  readonly options: readonly string[];
}

export interface FirstPassSummary {
  readonly tax_year: number;
  readonly files_received: number;
  readonly unique_files: number;
  readonly duplicates_skipped: number;
  readonly needs_review_count: number;
  readonly organized_documents: readonly OrganizedDocument[];
  readonly prepared_lines: readonly PreparedFormLine[];
  readonly judgment_calls: readonly JudgmentCallFlag[];
  readonly wages_total: string;
  readonly interest_total: string;
  readonly dividends_total: string;
  readonly qualified_dividends_total?: string | undefined;
  readonly capital_gains_total?: string | undefined;
  readonly other_income_total: string;
  readonly mortgage_interest_total: string;
  readonly receipts_total: string;
  readonly withholding_total: string;
  readonly total_income: string;
  readonly taxable_income: string;
}
