//! Rule-pack inheritance resolver, SHA-256 verifier, filing gate, and IRC catalog loader.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value};

use crate::error::{LeviError, Result};
use crate::validation;

use super::parser::{
    parse_credits, parse_decimal_str, parse_dependent_rules, parse_mileage_periods,
    parse_ordinary_brackets, parse_payroll_fica, parse_provision_overrides, parse_schedule_c_lines,
    parse_self_employment, parse_sources, parse_standard_deductions,
};
use super::schema::{
    IrcProvision, IrcProvisionsCatalog, SourceCheckEntry, SourceCheckStatus, SourcesLock,
    TaxYearRules,
};

const MIN_SUPPORTED_TAX_YEAR: i32 = 2018;
const MAX_SUPPORTED_TAX_YEAR: i32 = 2100;
const MINIMUM_EFFECTIVE_YEAR_LEN: usize = 4;
const EFFECTIVE_WINDOW_SEPARATOR: &str = "..";

fn canonicalize_value(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted_entries: BTreeMap<&String, Value> = map
                .iter()
                .map(|(key, entry_value)| (key, canonicalize_value(entry_value)))
                .collect();
            let mut canonical_object = Map::new();
            for (key, entry_value) in sorted_entries {
                canonical_object.insert(key.clone(), entry_value);
            }
            Value::Object(canonical_object)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonicalize_value).collect()),
        primitive => primitive.clone(),
    }
}

/// Computes a deterministic SHA-256 hex digest of a rule-pack JSON object using sorted keys.
///
/// # Errors
///
/// Returns [`LeviError::RulePack`] if canonical JSON serialization fails.
pub fn compute_resolved_pack_sha256(map: &Map<String, Value>) -> Result<String> {
    let canonical = canonicalize_value(&Value::Object(map.clone()));
    let encoded = serde_json::to_vec(&canonical).map_err(|encode_error| {
        LeviError::RulePack(format!(
            "failed to serialize canonical pack: {encode_error}"
        ))
    })?;
    Ok(validation::sha256_hex(&encoded))
}

fn merge_rule_objects(
    base: &Map<String, Value>,
    overlay: &Map<String, Value>,
) -> Map<String, Value> {
    let mut merged = base.clone();
    for (key, overlay_value) in overlay {
        if key == "sources" {
            let mut combined_sources = Vec::new();
            let mut seen_sources = BTreeSet::new();
            for candidate_array in [base.get("sources"), Some(overlay_value)] {
                if let Some(items) = candidate_array.and_then(Value::as_array) {
                    for item in items {
                        if let Some(text) = item.as_str()
                            && seen_sources.insert(text.to_owned())
                        {
                            combined_sources.push(Value::String(text.to_owned()));
                        }
                    }
                }
            }
            merged.insert(key.clone(), Value::Array(combined_sources));
            continue;
        }
        if let (Some(Value::Object(base_nested)), Value::Object(overlay_nested)) =
            (merged.get(key), overlay_value)
        {
            merged.insert(
                key.clone(),
                Value::Object(merge_rule_objects(base_nested, overlay_nested)),
            );
            continue;
        }
        merged.insert(key.clone(), overlay_value.clone());
    }
    merged
}

/// Resolves an optional single-hop `"extends"` reference relative to `rules_dir`.
///
/// Rejects path traversal and nested `"extends"` chains so every tax-year pack
/// depends on at most one shared baseline file.
///
/// # Errors
///
/// Returns [`LeviError::RulePack`] if `"extends"` escapes `rules_dir`, is not a
/// non-empty string, or points to a file that itself declares `"extends"`.
pub fn resolve_rule_pack_json(
    rules_dir: &Path,
    overlay: &Map<String, Value>,
) -> Result<Map<String, Value>> {
    let Some(raw_extends) = overlay.get("extends") else {
        return Ok(overlay.clone());
    };
    let extends_target = raw_extends
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| LeviError::RulePack("'extends' must be a non-empty string".into()))?;
    let relative_file = if Path::new(extends_target)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
        extends_target.to_owned()
    } else {
        format!("{extends_target}.json")
    };
    let baseline_path =
        validation::resolve_contained_path(rules_dir, &relative_file, LeviError::RulePack)?;
    let baseline_map = validation::read_json_object(&baseline_path, LeviError::RulePack)?;
    if baseline_map.contains_key("extends") {
        return Err(LeviError::RulePack(format!(
            "nested 'extends' is forbidden in '{relative_file}'; only single-hop inheritance from common/ is allowed"
        )));
    }
    Ok(merge_rule_objects(&baseline_map, overlay))
}

/// Validates a parsed (already resolved) JSON rule-pack object and converts numbers to [`Decimal`].
///
/// # Errors
///
/// Returns [`LeviError::RulePack`] if required keys are missing, citations are
/// empty, bracket arrays mismatch, or any numeric constant is not encoded as a decimal string.
pub fn validate_rule_pack(map: &Map<String, Value>) -> Result<TaxYearRules> {
    let raw_year = map
        .get("tax_year")
        .and_then(Value::as_i64)
        .ok_or_else(|| LeviError::RulePack("'tax_year' must be an integer".into()))?;
    let year_i32 = i32::try_from(raw_year)
        .map_err(|_| LeviError::RulePack(format!("tax_year out of range: {raw_year}")))?;
    let tax_year = validation::validate_tax_year(
        year_i32,
        MIN_SUPPORTED_TAX_YEAR,
        MAX_SUPPORTED_TAX_YEAR,
        LeviError::RulePack,
    )?;

    let status = map
        .get("status")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| LeviError::RulePack("'status' must be a non-empty string".into()))?;

    let mileage_value = map
        .get("standard_mileage_rate_business")
        .ok_or_else(|| LeviError::RulePack("missing 'standard_mileage_rate_business'".into()))?;

    let extends = map
        .get("extends")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);

    let resolved_sha256 = compute_resolved_pack_sha256(map)?;

    Ok(TaxYearRules {
        tax_year,
        extends,
        status,
        sources: parse_sources(map.get("sources"))?,
        standard_deduction: parse_standard_deductions(map)?,
        standard_mileage_rate_business: parse_decimal_str(
            mileage_value,
            "standard_mileage_rate_business",
        )?,
        mileage_rate_periods: parse_mileage_periods(map.get("mileage_rate_periods"))?,
        self_employment: parse_self_employment(map)?,
        payroll_fica: parse_payroll_fica(map)?,
        ordinary_brackets: parse_ordinary_brackets(map)?,
        schedule_c_lines: parse_schedule_c_lines(map)?,
        provision_overrides: parse_provision_overrides(map.get("provision_overrides"))?,
        credits: parse_credits(map)?,
        dependent_rules: parse_dependent_rules(map)?,
        resolved_sha256,
    })
}

/// Loads, resolves single-hop `"extends"`, and validates `<rules_dir>/<tax_year>.json`.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or
/// [`LeviError::RulePack`] if the file cannot be read, resolved, decoded, or
/// mismatches `tax_year`.
pub fn load_rule_pack(rules_dir: &Path, tax_year: i32) -> Result<TaxYearRules> {
    let path = rules_dir.join(format!("{tax_year}.json"));
    let raw_map = validation::read_json_object(&path, LeviError::RulePack)?;
    let resolved_map = resolve_rule_pack_json(rules_dir, &raw_map)?;
    let rules = validate_rule_pack(&resolved_map)?;
    if rules.tax_year != tax_year {
        return Err(LeviError::RulePack(format!(
            "rule pack year mismatch: filename={tax_year}, body={}",
            rules.tax_year
        )));
    }
    Ok(rules)
}

/// Loads `<rules_dir>/<tax_year>.json` and enforces that `status == "final"`.
///
/// # Errors
///
/// Returns [`LeviError::RulePack`] if the pack is missing, invalid, or not
/// marked `"final"`.
pub fn load_rule_pack_for_filing(rules_dir: &Path, tax_year: i32) -> Result<TaxYearRules> {
    let rules = load_rule_pack(rules_dir, tax_year)?;
    if !rules.is_final() {
        return Err(LeviError::RulePack(format!(
            "tax year {tax_year} rule pack has status '{}'; only 'final' packs may back filing-ready output",
            rules.status
        )));
    }
    Ok(rules)
}

fn effective_window_covers_year(effective_window: &str, tax_year: i32) -> bool {
    let Some((start_date, end_date)) = effective_window.split_once(EFFECTIVE_WINDOW_SEPARATOR)
    else {
        return false;
    };
    if start_date.len() < MINIMUM_EFFECTIVE_YEAR_LEN || end_date.len() < MINIMUM_EFFECTIVE_YEAR_LEN
    {
        return false;
    }
    let Ok(start_year) = start_date[..MINIMUM_EFFECTIVE_YEAR_LEN].parse::<i32>() else {
        return false;
    };
    let Ok(end_year) = end_date[..MINIMUM_EFFECTIVE_YEAR_LEN].parse::<i32>() else {
        return false;
    };
    start_year <= tax_year && tax_year <= end_year
}

/// Loads core federal IRC provisions from `<rules_dir>/common/irc_provisions.json`
/// filtered to those whose `effective_window` overlaps `tax_year`.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or
/// [`LeviError::RulePack`] if the catalog cannot be read or decoded.
pub fn load_irc_provisions(rules_dir: &Path, tax_year: i32) -> Result<Vec<IrcProvision>> {
    let catalog_path = rules_dir.join("common").join("irc_provisions.json");
    let map = validation::read_json_object(&catalog_path, LeviError::RulePack)?;
    let catalog: IrcProvisionsCatalog =
        serde_json::from_value(Value::Object(map)).map_err(|decode_error| {
            LeviError::RulePack(format!(
                "invalid IRC provisions catalog '{}': {decode_error}",
                catalog_path.display()
            ))
        })?;
    Ok(catalog
        .provisions
        .into_iter()
        .filter(|provision| effective_window_covers_year(&provision.effective_window, tax_year))
        .collect())
}

/// Loads and validates a lockfile at `<rules_dir>/<relative_path>`.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or
/// [`LeviError::RulePack`] if the lockfile cannot be parsed or escapes `rules_dir`.
pub fn load_sources_lock_at(rules_dir: &Path, relative_path: &str) -> Result<SourcesLock> {
    let path = validation::resolve_contained_path(rules_dir, relative_path, LeviError::RulePack)?;
    let map = validation::read_json_object(&path, LeviError::RulePack)?;
    serde_json::from_value(Value::Object(map)).map_err(|decode_error| {
        LeviError::RulePack(format!(
            "invalid sources lockfile '{}': {decode_error}",
            path.display()
        ))
    })
}

/// Loads and validates `<rules_dir>/<tax_year>.sources.lock.json`.
///
/// # Errors
///
/// Returns [`LeviError::Io`], [`LeviError::JsonParse`], or
/// [`LeviError::RulePack`] if the lockfile cannot be parsed or mismatches `tax_year`.
pub fn load_sources_lock(rules_dir: &Path, tax_year: i32) -> Result<SourcesLock> {
    let lock = load_sources_lock_at(rules_dir, &format!("{tax_year}.sources.lock.json"))?;
    if lock.tax_year != tax_year {
        return Err(LeviError::RulePack(format!(
            "sources lock year mismatch: filename={tax_year}, body={}",
            lock.tax_year
        )));
    }
    Ok(lock)
}

fn sha256_file_hex(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|source| LeviError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(validation::sha256_hex(&bytes))
}

/// Verifies every entry in `lock` against locally archived files under `base_dir`.
///
/// Purely local and offline-safe: no network requests are made.
///
/// # Errors
///
/// Returns [`LeviError::Io`] or [`LeviError::RulePack`] if a referenced local
/// path escapes `base_dir` or cannot be read.
pub fn verify_sources_lock(lock: &SourcesLock, base_dir: &Path) -> Result<Vec<SourceCheckEntry>> {
    let mut results = Vec::with_capacity(lock.sources.len());
    for entry in &lock.sources {
        let status = match entry
            .sha256
            .as_deref()
            .map(str::trim)
            .filter(|digest| !digest.is_empty())
        {
            None => SourceCheckStatus::Unpinned,
            Some(expected) => {
                let candidate = match entry.local_path.as_deref() {
                    Some(relative_path) => Some(validation::resolve_contained_path(
                        base_dir,
                        relative_path,
                        LeviError::RulePack,
                    )?),
                    None => None,
                };
                match candidate {
                    Some(path) if path.is_file() => {
                        let actual = sha256_file_hex(&path)?;
                        if actual.eq_ignore_ascii_case(expected) {
                            SourceCheckStatus::Verified
                        } else {
                            SourceCheckStatus::HashMismatch { actual }
                        }
                    }
                    _ => SourceCheckStatus::MissingLocal,
                }
            }
        };
        results.push(SourceCheckEntry {
            name: entry.name.clone(),
            url: entry.url.clone(),
            expected_sha256: entry.sha256.clone(),
            status,
        });
    }
    Ok(results)
}
