//! Strict JSON parsers converting raw federal rule-pack objects into typed structs.

use std::collections::BTreeMap;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde_json::{Map, Value};

use crate::error::{LeviError, Result};
use crate::profile::FilingStatus;

use super::schema::{
    ChildTaxCreditRules, CreditRules, DependentRules, EITC_CHILD_TIERS, EducationCreditRules,
    EitcRules, FILING_STATUS_KEYS, MileageRatePeriod, PayrollFicaRules, ProvisionOverride,
    SelfEmploymentRules, TaxBracket,
};

const REQUIRED_SELF_EMPLOYMENT_KEYS: &[&str] = &[
    "net_earnings_factor",
    "social_security_rate",
    "medicare_rate",
    "social_security_wage_base",
];

const OPTIONAL_SURVIVING_SPOUSE_KEY: &str = "qualifying_surviving_spouse";

pub(super) fn parse_decimal_str(value: &Value, field_name: &str) -> Result<Decimal> {
    let raw = value.as_str().ok_or_else(|| {
        LeviError::RulePack(format!(
            "rule field '{field_name}' must be a decimal string (no floats), got {value}"
        ))
    })?;
    let parsed_decimal = Decimal::from_str(raw).map_err(|parse_error| {
        LeviError::RulePack(format!("invalid decimal in '{field_name}': {parse_error}"))
    })?;
    if parsed_decimal.is_sign_negative() {
        return Err(LeviError::RulePack(format!(
            "rule field '{field_name}' must be non-negative, got {raw}"
        )));
    }
    Ok(parsed_decimal)
}

fn require_object<'map>(
    map: &'map Map<String, Value>,
    field_name: &str,
) -> Result<&'map Map<String, Value>> {
    map.get(field_name)
        .and_then(Value::as_object)
        .ok_or_else(|| LeviError::RulePack(format!("'{field_name}' must be an object")))
}

pub(super) fn parse_sources(value: Option<&Value>) -> Result<Vec<String>> {
    let array = value
        .and_then(Value::as_array)
        .ok_or_else(|| LeviError::RulePack("'sources' must be a non-empty array".into()))?;
    if array.is_empty() {
        return Err(LeviError::RulePack("'sources' must be non-empty".into()));
    }
    array
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| LeviError::RulePack("each source must be a non-empty string".into()))
        })
        .collect()
}

pub(super) fn parse_mileage_periods(value: Option<&Value>) -> Result<Vec<MileageRatePeriod>> {
    let Some(raw_periods) = value else {
        return Ok(Vec::new());
    };
    let array = raw_periods
        .as_array()
        .ok_or_else(|| LeviError::RulePack("'mileage_rate_periods' must be an array".into()))?;
    let mut periods = Vec::with_capacity(array.len());
    for (period_index, item) in array.iter().enumerate() {
        let period_object = item.as_object().ok_or_else(|| {
            LeviError::RulePack(format!(
                "mileage_rate_periods[{period_index}] must be an object"
            ))
        })?;
        let start_date = period_object
            .get("start_date")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "mileage_rate_periods[{period_index}].start_date must be a string"
                ))
            })?;
        let end_date = period_object
            .get("end_date")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "mileage_rate_periods[{period_index}].end_date must be a string"
                ))
            })?;
        if start_date > end_date {
            return Err(LeviError::RulePack(format!(
                "mileage_rate_periods[{period_index}]: start_date '{start_date}' exceeds end_date '{end_date}'"
            )));
        }
        let rate_value = period_object.get("rate").ok_or_else(|| {
            LeviError::RulePack(format!(
                "mileage_rate_periods[{period_index}] missing 'rate'"
            ))
        })?;
        let rate = parse_decimal_str(
            rate_value,
            &format!("mileage_rate_periods[{period_index}].rate"),
        )?;
        let source = period_object
            .get("source")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "mileage_rate_periods[{period_index}].source must be a non-empty string"
                ))
            })?;
        periods.push(MileageRatePeriod {
            start_date: start_date.to_owned(),
            end_date: end_date.to_owned(),
            rate,
            source: source.to_owned(),
        });
    }
    Ok(periods)
}

pub(super) fn parse_standard_deductions(
    map: &Map<String, Value>,
) -> Result<BTreeMap<FilingStatus, Decimal>> {
    let deduction_object = require_object(map, "standard_deduction")?;
    let mut deductions = BTreeMap::new();
    for &(filing_status, json_key) in FILING_STATUS_KEYS {
        let raw_amount = deduction_object
            .get(json_key)
            .ok_or_else(|| LeviError::RulePack(format!("missing standard_deduction.{json_key}")))?;
        deductions.insert(
            filing_status,
            parse_decimal_str(raw_amount, &format!("standard_deduction.{json_key}"))?,
        );
    }
    let surviving_spouse_amount =
        if let Some(raw_value) = deduction_object.get(OPTIONAL_SURVIVING_SPOUSE_KEY) {
            parse_decimal_str(
                raw_value,
                &format!("standard_deduction.{OPTIONAL_SURVIVING_SPOUSE_KEY}"),
            )?
        } else {
            *deductions
                .get(&FilingStatus::MarriedFilingJointly)
                .ok_or_else(|| {
                    LeviError::RulePack("missing standard_deduction.married_filing_jointly".into())
                })?
        };
    deductions.insert(
        FilingStatus::QualifyingSurvivingSpouse,
        surviving_spouse_amount,
    );
    Ok(deductions)
}

pub(super) fn parse_self_employment(map: &Map<String, Value>) -> Result<SelfEmploymentRules> {
    let self_employment_object = require_object(map, "self_employment")?;
    for required_key in REQUIRED_SELF_EMPLOYMENT_KEYS {
        if !self_employment_object.contains_key(*required_key) {
            return Err(LeviError::RulePack(format!(
                "missing self_employment.{required_key}"
            )));
        }
    }
    let read_field = |field_key: &str| -> Result<Decimal> {
        let raw_value = self_employment_object
            .get(field_key)
            .ok_or_else(|| LeviError::RulePack(format!("missing self_employment.{field_key}")))?;
        parse_decimal_str(raw_value, &format!("self_employment.{field_key}"))
    };
    Ok(SelfEmploymentRules {
        net_earnings_factor: read_field("net_earnings_factor")?,
        social_security_rate: read_field("social_security_rate")?,
        medicare_rate: read_field("medicare_rate")?,
        social_security_wage_base: read_field("social_security_wage_base")?,
    })
}

pub(super) fn parse_payroll_fica(map: &Map<String, Value>) -> Result<Option<PayrollFicaRules>> {
    let Some(raw_fica) = map.get("payroll_fica") else {
        return Ok(None);
    };
    let fica_object = raw_fica
        .as_object()
        .ok_or_else(|| LeviError::RulePack("'payroll_fica' must be an object".into()))?;
    let read_field = |field_key: &str| -> Result<Decimal> {
        let raw_value = fica_object
            .get(field_key)
            .ok_or_else(|| LeviError::RulePack(format!("missing payroll_fica.{field_key}")))?;
        parse_decimal_str(raw_value, &format!("payroll_fica.{field_key}"))
    };
    let threshold_object = require_object(fica_object, "additional_medicare_thresholds")?;
    let mut additional_medicare_thresholds = BTreeMap::new();
    for &(filing_status, json_key) in FILING_STATUS_KEYS {
        let raw_threshold = threshold_object.get(json_key).ok_or_else(|| {
            LeviError::RulePack(format!(
                "missing payroll_fica.additional_medicare_thresholds.{json_key}"
            ))
        })?;
        additional_medicare_thresholds.insert(
            filing_status,
            parse_decimal_str(
                raw_threshold,
                &format!("payroll_fica.additional_medicare_thresholds.{json_key}"),
            )?,
        );
    }
    let surviving_spouse_threshold = if let Some(raw_value) =
        threshold_object.get(OPTIONAL_SURVIVING_SPOUSE_KEY)
    {
        parse_decimal_str(
            raw_value,
            &format!("payroll_fica.additional_medicare_thresholds.{OPTIONAL_SURVIVING_SPOUSE_KEY}"),
        )?
    } else {
        *additional_medicare_thresholds
            .get(&FilingStatus::MarriedFilingJointly)
            .ok_or_else(|| {
                LeviError::RulePack(
                    "missing payroll_fica.additional_medicare_thresholds.married_filing_jointly"
                        .into(),
                )
            })?
    };
    additional_medicare_thresholds.insert(
        FilingStatus::QualifyingSurvivingSpouse,
        surviving_spouse_threshold,
    );
    let employer_raw = threshold_object
        .get("employer_withholding")
        .ok_or_else(|| {
            LeviError::RulePack(
                "missing payroll_fica.additional_medicare_thresholds.employer_withholding".into(),
            )
        })?;
    Ok(Some(PayrollFicaRules {
        employee_social_security_rate: read_field("employee_social_security_rate")?,
        employee_medicare_rate: read_field("employee_medicare_rate")?,
        additional_medicare_rate: read_field("additional_medicare_rate")?,
        additional_medicare_thresholds,
        employer_withholding_threshold: parse_decimal_str(
            employer_raw,
            "payroll_fica.additional_medicare_thresholds.employer_withholding",
        )?,
    }))
}

fn parse_bracket_schedule(
    json_key: &str,
    threshold_array: &[Value],
    bracket_rates: &[Decimal],
) -> Result<Vec<TaxBracket>> {
    if threshold_array.len() != bracket_rates.len() {
        return Err(LeviError::RulePack(format!(
            "ordinary_bracket_thresholds.{json_key} has {} entries, expected {} to match ordinary_bracket_rates_percent",
            threshold_array.len(),
            bracket_rates.len()
        )));
    }
    let mut previous_upper_bound: Option<Decimal> = None;
    let mut status_brackets = Vec::with_capacity(bracket_rates.len());
    for (tier_index, (raw_bound, &tier_rate)) in
        threshold_array.iter().zip(bracket_rates.iter()).enumerate()
    {
        let upper_bound = if raw_bound.is_null() {
            None
        } else {
            let bound = parse_decimal_str(
                raw_bound,
                &format!("ordinary_bracket_thresholds.{json_key}[{tier_index}]"),
            )?;
            if let Some(previous_bound) = previous_upper_bound
                && bound <= previous_bound
            {
                return Err(LeviError::RulePack(format!(
                    "ordinary_bracket_thresholds.{json_key}[{tier_index}] ({bound}) must exceed previous ceiling ({previous_bound})"
                )));
            }
            previous_upper_bound = Some(bound);
            Some(bound)
        };
        status_brackets.push(TaxBracket {
            upper_bound,
            rate: tier_rate,
        });
    }
    Ok(status_brackets)
}

pub(super) fn parse_ordinary_brackets(
    map: &Map<String, Value>,
) -> Result<BTreeMap<FilingStatus, Vec<TaxBracket>>> {
    let (Some(raw_rates), Some(raw_thresholds)) = (
        map.get("ordinary_bracket_rates_percent"),
        map.get("ordinary_bracket_thresholds"),
    ) else {
        return Ok(BTreeMap::new());
    };
    let rate_array = raw_rates.as_array().ok_or_else(|| {
        LeviError::RulePack("'ordinary_bracket_rates_percent' must be an array".into())
    })?;
    let mut bracket_rates = Vec::with_capacity(rate_array.len());
    for (rate_index, raw_rate) in rate_array.iter().enumerate() {
        let percent_integer = raw_rate.as_i64().ok_or_else(|| {
            LeviError::RulePack(format!(
                "ordinary_bracket_rates_percent[{rate_index}] must be an integer percentage"
            ))
        })?;
        if !(0..=100).contains(&percent_integer) {
            return Err(LeviError::RulePack(format!(
                "ordinary_bracket_rates_percent[{rate_index}] out of range (0..=100): {percent_integer}"
            )));
        }
        bracket_rates.push(Decimal::new(percent_integer, 2));
    }

    let threshold_object = raw_thresholds.as_object().ok_or_else(|| {
        LeviError::RulePack("'ordinary_bracket_thresholds' must be an object".into())
    })?;
    let mut schedules = BTreeMap::new();
    for &(filing_status, json_key) in FILING_STATUS_KEYS {
        let threshold_array = threshold_object
            .get(json_key)
            .and_then(Value::as_array)
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "ordinary_bracket_thresholds.{json_key} must be an array"
                ))
            })?;
        schedules.insert(
            filing_status,
            parse_bracket_schedule(json_key, threshold_array, &bracket_rates)?,
        );
    }
    if let Some(surviving_spouse_array) = threshold_object
        .get(OPTIONAL_SURVIVING_SPOUSE_KEY)
        .and_then(Value::as_array)
    {
        schedules.insert(
            FilingStatus::QualifyingSurvivingSpouse,
            parse_bracket_schedule(
                OPTIONAL_SURVIVING_SPOUSE_KEY,
                surviving_spouse_array,
                &bracket_rates,
            )?,
        );
    } else if let Some(joint_brackets) = schedules.get(&FilingStatus::MarriedFilingJointly).cloned()
    {
        schedules.insert(FilingStatus::QualifyingSurvivingSpouse, joint_brackets);
    }
    Ok(schedules)
}

fn parse_bool_field(object: &Map<String, Value>, field_key: &str, prefix: &str) -> Result<bool> {
    object
        .get(field_key)
        .and_then(Value::as_bool)
        .ok_or_else(|| LeviError::RulePack(format!("'{prefix}.{field_key}' must be a boolean")))
}

fn parse_u8_field(object: &Map<String, Value>, field_key: &str, prefix: &str) -> Result<u8> {
    let raw_number = object
        .get(field_key)
        .and_then(Value::as_u64)
        .ok_or_else(|| LeviError::RulePack(format!("'{prefix}.{field_key}' must be an integer")))?;
    u8::try_from(raw_number).map_err(|_| {
        LeviError::RulePack(format!(
            "'{prefix}.{field_key}' out of u8 range: {raw_number}"
        ))
    })
}

fn parse_decimal_tiers(
    object: &Map<String, Value>,
    field_key: &str,
    prefix: &str,
) -> Result<[Decimal; EITC_CHILD_TIERS]> {
    let array = object
        .get(field_key)
        .and_then(Value::as_array)
        .ok_or_else(|| {
            LeviError::RulePack(format!(
                "'{prefix}.{field_key}' must be an array of {EITC_CHILD_TIERS} decimal strings"
            ))
        })?;
    if array.len() != EITC_CHILD_TIERS {
        return Err(LeviError::RulePack(format!(
            "'{prefix}.{field_key}' must have exactly {EITC_CHILD_TIERS} entries, got {}",
            array.len()
        )));
    }
    let mut tiers = [Decimal::ZERO; EITC_CHILD_TIERS];
    for (tier_index, raw_value) in array.iter().enumerate() {
        tiers[tier_index] =
            parse_decimal_str(raw_value, &format!("{prefix}.{field_key}[{tier_index}]"))?;
    }
    Ok(tiers)
}

pub(super) fn parse_credits(map: &Map<String, Value>) -> Result<Option<CreditRules>> {
    let Some(raw_credits) = map.get("credits") else {
        return Ok(None);
    };
    let credits_object = raw_credits
        .as_object()
        .ok_or_else(|| LeviError::RulePack("'credits' must be an object".into()))?;

    let ctc_object = require_object(credits_object, "child_tax_credit")?;
    let read_ctc = |field_key: &str| -> Result<Decimal> {
        let value = ctc_object.get(field_key).ok_or_else(|| {
            LeviError::RulePack(format!("missing credits.child_tax_credit.{field_key}"))
        })?;
        parse_decimal_str(value, &format!("credits.child_tax_credit.{field_key}"))
    };
    let child_tax_credit = ChildTaxCreditRules {
        max_per_qualifying_child: read_ctc("max_per_qualifying_child")?,
        additional_credit_refundable_cap: read_ctc("additional_credit_refundable_cap")?,
        additional_credit_rate: read_ctc("additional_credit_rate")?,
        earned_income_threshold: read_ctc("earned_income_threshold")?,
        phase_out_single: read_ctc("phase_out_single")?,
        phase_out_married_joint: read_ctc("phase_out_married_joint")?,
        phase_out_reduction_per_thousand: read_ctc("phase_out_reduction_per_thousand")?,
        other_dependent_credit: read_ctc("other_dependent_credit")?,
        taxpayer_ssn_required: parse_bool_field(
            ctc_object,
            "taxpayer_ssn_required",
            "credits.child_tax_credit",
        )?,
        second_spouse_tin_required: parse_bool_field(
            ctc_object,
            "second_spouse_tin_required",
            "credits.child_tax_credit",
        )?,
    };

    let eitc_object = require_object(credits_object, "eitc")?;
    let investment_income_raw = eitc_object.get("investment_income_limit").ok_or_else(|| {
        LeviError::RulePack("missing credits.eitc.investment_income_limit".into())
    })?;
    let eitc = EitcRules {
        max_credit_by_children: parse_decimal_tiers(
            eitc_object,
            "max_credit_by_children",
            "credits.eitc",
        )?,
        phase_in_rates_by_children: parse_decimal_tiers(
            eitc_object,
            "phase_in_rates_by_children",
            "credits.eitc",
        )?,
        investment_income_limit: parse_decimal_str(
            investment_income_raw,
            "credits.eitc.investment_income_limit",
        )?,
        agi_limits_single: parse_decimal_tiers(eitc_object, "agi_limits_single", "credits.eitc")?,
        agi_limits_married_joint: parse_decimal_tiers(
            eitc_object,
            "agi_limits_married_joint",
            "credits.eitc",
        )?,
        childless_min_age: parse_u8_field(eitc_object, "childless_min_age", "credits.eitc")?,
        childless_max_age: parse_u8_field(eitc_object, "childless_max_age", "credits.eitc")?,
        schedule_3a_required: parse_bool_field(
            eitc_object,
            "schedule_3a_required",
            "credits.eitc",
        )?,
    };

    let education_object = require_object(credits_object, "education")?;
    let read_education = |field_key: &str| -> Result<Decimal> {
        let value = education_object
            .get(field_key)
            .ok_or_else(|| LeviError::RulePack(format!("missing credits.education.{field_key}")))?;
        parse_decimal_str(value, &format!("credits.education.{field_key}"))
    };
    let education = EducationCreditRules {
        aotc_max_credit: read_education("aotc_max_credit")?,
        aotc_refundable_fraction: read_education("aotc_refundable_fraction")?,
        aotc_refundable_cap: read_education("aotc_refundable_cap")?,
        aotc_max_years: parse_u8_field(education_object, "aotc_max_years", "credits.education")?,
        llc_rate: read_education("llc_rate")?,
        llc_max_expenses: read_education("llc_max_expenses")?,
        llc_max_credit: read_education("llc_max_credit")?,
        ssn_required: parse_bool_field(education_object, "ssn_required", "credits.education")?,
    };

    Ok(Some(CreditRules {
        child_tax_credit,
        eitc,
        education,
    }))
}

pub(super) fn parse_dependent_rules(map: &Map<String, Value>) -> Result<Option<DependentRules>> {
    let Some(raw_dependents) = map.get("dependent_rules") else {
        return Ok(None);
    };
    let dependents_object = raw_dependents
        .as_object()
        .ok_or_else(|| LeviError::RulePack("'dependent_rules' must be an object".into()))?;
    let income_limit_raw = dependents_object
        .get("qualifying_relative_gross_income_limit")
        .ok_or_else(|| {
            LeviError::RulePack(
                "missing dependent_rules.qualifying_relative_gross_income_limit".into(),
            )
        })?;
    Ok(Some(DependentRules {
        qualifying_relative_gross_income_limit: parse_decimal_str(
            income_limit_raw,
            "dependent_rules.qualifying_relative_gross_income_limit",
        )?,
        qualifying_child_max_age: parse_u8_field(
            dependents_object,
            "qualifying_child_max_age",
            "dependent_rules",
        )?,
        qualifying_child_student_max_age: parse_u8_field(
            dependents_object,
            "qualifying_child_student_max_age",
            "dependent_rules",
        )?,
        student_min_calendar_months: parse_u8_field(
            dependents_object,
            "student_min_calendar_months",
            "dependent_rules",
        )?,
    }))
}

pub(super) fn parse_schedule_c_lines(map: &Map<String, Value>) -> Result<BTreeMap<String, String>> {
    let lines_object = require_object(map, "schedule_c_lines")?;
    if lines_object.is_empty() {
        return Err(LeviError::RulePack(
            "'schedule_c_lines' must be non-empty".into(),
        ));
    }
    let mut lines = BTreeMap::new();
    for (line_code, raw_label) in lines_object {
        let label = raw_label.as_str().ok_or_else(|| {
            LeviError::RulePack(format!("schedule_c_lines.{line_code} must be a string"))
        })?;
        lines.insert(line_code.clone(), label.to_owned());
    }
    Ok(lines)
}

pub(super) fn parse_provision_overrides(value: Option<&Value>) -> Result<Vec<ProvisionOverride>> {
    let Some(raw_overrides) = value else {
        return Ok(Vec::new());
    };
    let array = raw_overrides
        .as_array()
        .ok_or_else(|| LeviError::RulePack("'provision_overrides' must be an array".into()))?;
    let mut overrides = Vec::with_capacity(array.len());
    for (override_index, item) in array.iter().enumerate() {
        let override_object = item.as_object().ok_or_else(|| {
            LeviError::RulePack(format!(
                "provision_overrides[{override_index}] must be an object"
            ))
        })?;
        let citation = override_object
            .get("citation")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "provision_overrides[{override_index}].citation must be a non-empty string"
                ))
            })?;
        let note = override_object
            .get("note")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| {
                LeviError::RulePack(format!(
                    "provision_overrides[{override_index}].note must be a non-empty string"
                ))
            })?;
        overrides.push(ProvisionOverride {
            citation: citation.to_owned(),
            note: note.to_owned(),
        });
    }
    Ok(overrides)
}
