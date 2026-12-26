//! Deterministic year-over-year diff engine comparing two resolved tax-year rule packs.

use std::collections::{BTreeMap, BTreeSet};

use super::schema::{
    FILING_STATUS_KEYS, MileageRatePeriod, RuleChange, RuleChangeKind, TaxBracket, TaxYearRules,
};

fn push_change_if_different(
    changes: &mut Vec<RuleChange>,
    field: impl Into<String>,
    prior_value: Option<String>,
    current_value: Option<String>,
) {
    if prior_value == current_value {
        return;
    }
    let change_kind = match (&prior_value, &current_value) {
        (None, Some(_)) => RuleChangeKind::Added,
        (Some(_), None) => RuleChangeKind::Removed,
        _ => RuleChangeKind::Changed,
    };
    changes.push(RuleChange {
        field: field.into(),
        change_kind,
        prior_value,
        current_value,
    });
}

fn format_mileage_periods(periods: &[MileageRatePeriod]) -> Option<String> {
    if periods.is_empty() {
        return None;
    }
    let formatted: Vec<String> = periods
        .iter()
        .map(|period| {
            format!(
                "{}..{}: {}",
                period.start_date, period.end_date, period.rate
            )
        })
        .collect();
    Some(formatted.join("; "))
}

fn format_brackets(brackets: &[TaxBracket]) -> Option<String> {
    if brackets.is_empty() {
        return None;
    }
    let formatted: Vec<String> = brackets
        .iter()
        .map(|bracket| {
            let cap = bracket
                .upper_bound
                .map_or_else(|| "inf".to_owned(), |bound| bound.to_string());
            format!("{cap}@{}", bracket.rate)
        })
        .collect();
    Some(formatted.join(", "))
}

fn diff_string_map(
    changes: &mut Vec<RuleChange>,
    prefix: &str,
    prior_map: &BTreeMap<String, String>,
    current_map: &BTreeMap<String, String>,
) {
    let keys: BTreeSet<&String> = prior_map.keys().chain(current_map.keys()).collect();
    for key in keys {
        push_change_if_different(
            changes,
            format!("{prefix}.{key}"),
            prior_map.get(key).cloned(),
            current_map.get(key).cloned(),
        );
    }
}

fn diff_numeric_parameters(
    changes: &mut Vec<RuleChange>,
    prior: &TaxYearRules,
    current: &TaxYearRules,
) {
    for &(filing_status, json_key) in FILING_STATUS_KEYS {
        push_change_if_different(
            changes,
            format!("standard_deduction.{json_key}"),
            prior
                .standard_deduction
                .get(&filing_status)
                .map(ToString::to_string),
            current
                .standard_deduction
                .get(&filing_status)
                .map(ToString::to_string),
        );
    }
    push_change_if_different(
        changes,
        "standard_mileage_rate_business",
        Some(prior.standard_mileage_rate_business.to_string()),
        Some(current.standard_mileage_rate_business.to_string()),
    );
    push_change_if_different(
        changes,
        "mileage_rate_periods",
        format_mileage_periods(&prior.mileage_rate_periods),
        format_mileage_periods(&current.mileage_rate_periods),
    );
    for (field_name, prior_decimal, current_decimal) in [
        (
            "self_employment.net_earnings_factor",
            prior.self_employment.net_earnings_factor,
            current.self_employment.net_earnings_factor,
        ),
        (
            "self_employment.social_security_rate",
            prior.self_employment.social_security_rate,
            current.self_employment.social_security_rate,
        ),
        (
            "self_employment.medicare_rate",
            prior.self_employment.medicare_rate,
            current.self_employment.medicare_rate,
        ),
        (
            "self_employment.social_security_wage_base",
            prior.self_employment.social_security_wage_base,
            current.self_employment.social_security_wage_base,
        ),
    ] {
        push_change_if_different(
            changes,
            field_name,
            Some(prior_decimal.to_string()),
            Some(current_decimal.to_string()),
        );
    }
    if prior.payroll_fica != current.payroll_fica {
        push_change_if_different(
            changes,
            "payroll_fica",
            prior.payroll_fica.as_ref().map(|fica| format!("{fica:?}")),
            current
                .payroll_fica
                .as_ref()
                .map(|fica| format!("{fica:?}")),
        );
    }
}

fn diff_brackets(changes: &mut Vec<RuleChange>, prior: &TaxYearRules, current: &TaxYearRules) {
    for &(filing_status, json_key) in FILING_STATUS_KEYS {
        push_change_if_different(
            changes,
            format!("ordinary_brackets.{json_key}"),
            prior
                .ordinary_brackets
                .get(&filing_status)
                .and_then(|brackets| format_brackets(brackets)),
            current
                .ordinary_brackets
                .get(&filing_status)
                .and_then(|brackets| format_brackets(brackets)),
        );
    }
}

/// Computes a deterministic list of rule differences between `prior` and `current`,
/// omitting inherited fields that remained identical.
#[must_use]
pub fn diff_rule_packs(prior: &TaxYearRules, current: &TaxYearRules) -> Vec<RuleChange> {
    let mut changes = Vec::new();
    diff_numeric_parameters(&mut changes, prior, current);
    diff_brackets(&mut changes, prior, current);
    diff_string_map(
        &mut changes,
        "schedule_c_lines",
        &prior.schedule_c_lines,
        &current.schedule_c_lines,
    );
    let prior_overrides: BTreeMap<String, String> = prior
        .provision_overrides
        .iter()
        .map(|entry| (entry.citation.clone(), entry.note.clone()))
        .collect();
    let current_overrides: BTreeMap<String, String> = current
        .provision_overrides
        .iter()
        .map(|entry| (entry.citation.clone(), entry.note.clone()))
        .collect();
    diff_string_map(
        &mut changes,
        "provision_overrides",
        &prior_overrides,
        &current_overrides,
    );
    if prior.credits != current.credits {
        push_change_if_different(
            &mut changes,
            "credits",
            prior.credits.as_ref().map(|credits| format!("{credits:?}")),
            current
                .credits
                .as_ref()
                .map(|credits| format!("{credits:?}")),
        );
    }
    if prior.dependent_rules != current.dependent_rules {
        push_change_if_different(
            &mut changes,
            "dependent_rules",
            prior
                .dependent_rules
                .as_ref()
                .map(|dependents| format!("{dependents:?}")),
            current
                .dependent_rules
                .as_ref()
                .map(|dependents| format!("{dependents:?}")),
        );
    }
    changes
}
