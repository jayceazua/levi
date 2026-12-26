/** Rule-pack bundle, year-over-year rule diff, and form DAG evaluation IPC wrappers. */

import { invoke } from "@tauri-apps/api/core";

export interface IrcProvisionResponse {
  readonly citation: string;
  readonly title: string;
  readonly kind: string;
  readonly effective_window: string;
  readonly status: string;
  readonly summary: string;
  readonly source_lock_key: string | null;
}

export interface RulePackBundleResponse {
  readonly tax_year: number;
  readonly extends: string | null;
  readonly status: string;
  readonly sources: readonly string[];
  readonly standard_deduction: Readonly<Record<string, string>>;
  readonly standard_mileage_rate_business: string;
  readonly mileage_rate_periods: readonly {
    readonly start_date: string;
    readonly end_date: string;
    readonly rate: string;
    readonly source: string;
  }[];
  readonly social_security_wage_base: string;
  readonly schedule_c_lines: Readonly<Record<string, string>>;
  readonly provision_overrides: readonly {
    readonly citation: string;
    readonly note: string;
  }[];
  readonly resolved_sha256: string;
  readonly irc_provisions: readonly IrcProvisionResponse[];
}

export interface RuleChangeResponse {
  readonly field: string;
  readonly change_kind: "changed" | "added" | "removed";
  readonly prior_value: string | null;
  readonly current_value: string | null;
}

export interface RuleDiffResponse {
  readonly prior_year: number;
  readonly current_year: number;
  readonly prior_sha256: string;
  readonly current_sha256: string;
  readonly changes: readonly RuleChangeResponse[];
}

export interface FormEvalResultResponse {
  readonly form_id: string;
  readonly tax_year: number;
  readonly evaluation_order: readonly string[];
  readonly values: Readonly<Record<string, string>>;
}

export function loadRulePackBundle(
  taxYear: number,
  rulesDir?: string | null,
): Promise<RulePackBundleResponse> {
  return invoke<RulePackBundleResponse>("load_rule_pack_bundle", {
    taxYear,
    rulesDir: rulesDir ?? null,
  });
}

export function diffRulePacksIpc(
  priorYear: number,
  currentYear: number,
  rulesDir?: string | null,
): Promise<RuleDiffResponse> {
  return invoke<RuleDiffResponse>("diff_rule_packs", {
    priorYear,
    currentYear,
    rulesDir: rulesDir ?? null,
  });
}

export function evaluateFormPackIpc(
  formPackFile: string,
  inputs: Readonly<Record<string, string>>,
  rulesDir?: string | null,
): Promise<FormEvalResultResponse> {
  return invoke<FormEvalResultResponse>("evaluate_form_pack", {
    formPackFile,
    inputs,
    rulesDir: rulesDir ?? null,
  });
}
