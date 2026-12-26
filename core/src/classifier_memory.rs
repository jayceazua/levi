//! Editable local-only LLM steering memory (`_levi/classifier_data.md`).

use std::path::Path;

use crate::error::{LeviError, Result};
use crate::privacy::{self, PrivacyMode};
use crate::profile::{LifestyleItem, UserProfile};
use crate::validation;

/// Default character budget for memory injected into a model prompt.
pub const DEFAULT_MAX_CONTEXT_CHARS: usize = 2000;

/// Renders a starter `classifier_data.md` tailored to `profile`.
#[must_use]
pub fn render_template(profile: &UserProfile) -> String {
    let mut policies = vec![
        "- Default to conservative (Tier A) classifications when documentation is missing.",
        "- Flag mixed retailers (e.g., big-box stores, convenience stores) as `needs_receipt`.",
        "- Never classify person-to-person transfers (Zelle, Venmo, Cash App) without a note.",
    ];
    if profile.vehicle_standard_mileage {
        policies.push(
            "- Standard mileage rate is active: exclude fuel/gas, oil, and routine repair charges from Schedule C.",
        );
    }
    if profile.lifestyle_items.contains(&LifestyleItem::Crypto) {
        policies.push(
            "- Treat own-wallet transfers and loan proceeds as non-taxable unless explicitly marked as a disposal.",
        );
    }

    let mut lines = vec![
        "# Levi Classifier Memory (`classifier_data.md`)",
        "",
        "> User-owned, editable standing policies for ambiguous merchants.",
        "> For exact recurring vendors, prefer `_levi/user_rules.json`.",
        "",
        "## Standing Policies",
    ];
    lines.extend(policies);
    lines.extend([
        "",
        "## Corrected Edge Cases",
        "<!-- Add concise generic examples, e.g.: -->",
        "<!-- - `EXAMPLE HOSTING CO` -> Schedule C Line 27a (cloud) -->",
        "",
    ]);
    lines.join("\n")
}

/// Creates `classifier_data.md` only if missing (preserves user edits).
///
/// # Errors
///
/// Returns [`LeviError::Io`] if writing the template fails.
pub fn ensure_classifier_memory(path: &Path, profile: &UserProfile) -> Result<()> {
    if !path.exists() {
        validation::atomic_write_text(path, &render_template(profile))?;
    }
    Ok(())
}

/// Parses concise bullet-point lines from `classifier_data.md`.
///
/// HTML comment blocks (`<!-- ... -->`) are skipped cleanly.
///
/// # Errors
///
/// Returns [`LeviError::Io`] if `path` exists but cannot be read as UTF-8.
pub fn load_standing_policies(path: &Path) -> Result<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = validation::read_text(path)?;

    let mut bullets = Vec::new();
    let mut in_comment = false;
    for raw in content.lines() {
        let line = raw.trim();
        if line.contains("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let trimmed = rest.trim();
            if !trimmed.is_empty() {
                bullets.push(trimmed.to_owned());
            }
        }
    }
    Ok(bullets)
}

/// Builds a bounded, privacy-enforced context block from `classifier_data.md`.
///
/// # Errors
///
/// Returns [`LeviError::ClassifierMemory`] if `max_chars` is zero or
/// [`LeviError::Io`] if `path` cannot be read.
pub fn build_memory_context(path: &Path, mode: PrivacyMode, max_chars: usize) -> Result<String> {
    if max_chars == 0 {
        return Err(LeviError::ClassifierMemory(
            "max_chars must be positive".into(),
        ));
    }
    if mode == PrivacyMode::AggregatesOnlyStrategy {
        return Ok(String::new());
    }

    let bullets = load_standing_policies(path)?;
    let mut packed = Vec::new();
    let mut used = 0usize;

    for bullet in bullets {
        let candidate = match mode {
            PrivacyMode::AirGappedLocal => bullet,
            PrivacyMode::RedactedMerchantLookup => privacy::scrub_text(&bullet, None),
            PrivacyMode::AggregatesOnlyStrategy => continue,
        };
        if candidate.is_empty() {
            continue;
        }
        let entry = format!("- {candidate}");
        let added = entry.len() + usize::from(!packed.is_empty());
        if used + added > max_chars {
            break;
        }
        used += added;
        packed.push(entry);
    }
    Ok(packed.join("\n"))
}
