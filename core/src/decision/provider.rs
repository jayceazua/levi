//! Layer 1 discriminative decision-model trait, privacy gate, and routing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{LeviError, Result};

/// Typed question evaluated by a discriminative ("System One") decision model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DecisionQuestion {
    /// Calibrated yes/no probability question (`noul`).
    YesNo {
        /// Stable identifier matching the returned [`DecisionAnswer::id`].
        id: String,
        /// Question text evaluated over the shared input state.
        prompt: String,
    },
    /// Mutually exclusive multiple-choice question (2–255 options).
    Choice {
        /// Stable identifier matching the returned [`DecisionAnswer::id`].
        id: String,
        /// Question text evaluated over the shared input state.
        prompt: String,
        /// Allowed categorical option labels.
        options: Vec<String>,
    },
    /// Ordered rubric rating question.
    Rubric {
        /// Stable identifier matching the returned [`DecisionAnswer::id`].
        id: String,
        /// Question text evaluated over the shared input state.
        prompt: String,
        /// Ordered rubric level labels from lowest to highest.
        levels: Vec<String>,
    },
}

/// Typed answer returned by a [`DecisionProvider`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionAnswer {
    /// Identifier matching the originating [`DecisionQuestion`].
    pub id: String,
    /// Selected option label, `"yes"`/`"no"`, or rubric level.
    pub selected: String,
    /// Calibrated probability in `[0.0, 1.0]`. Model-specific; recalibrate via `evals/`.
    pub probability: f64,
    /// Optional provider-reported spread/confidence score.
    pub confidence: Option<f64>,
}

/// Pluggable discriminative decision-model interface (`gemini-decision-2`, `Jev`,
/// `OpenAI` Decisions API, or local open-weights servers like `openjev`/`gemma-to-jev`).
pub trait DecisionProvider {
    /// Returns the provider-scoped model identifier used for calibration lookup.
    fn model_id(&self) -> &str;

    /// Returns `true` only for local offline models or paid zero-training API tiers.
    fn is_zero_retention(&self) -> bool;

    /// Evaluates a batch of typed questions over one shared anonymized input state.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Verification`] if the provider call fails or returns invalid scores.
    fn decide(
        &self,
        shared_state: &str,
        questions: &[DecisionQuestion],
    ) -> Result<Vec<DecisionAnswer>>;
}

/// Deterministic offline [`DecisionProvider`] for tests and air-gapped previews.
#[derive(Debug, Clone)]
pub struct MockDecisionProvider {
    model_id: String,
    zero_retention: bool,
    canned: BTreeMap<String, DecisionAnswer>,
}

impl MockDecisionProvider {
    /// Creates a new mock provider with explicit model ID and retention flag.
    #[must_use]
    pub fn new(model_id: impl Into<String>, zero_retention: bool) -> Self {
        Self {
            model_id: model_id.into(),
            zero_retention,
            canned: BTreeMap::new(),
        }
    }

    /// Registers a canned answer for a given question ID.
    #[must_use]
    pub fn with_answer(mut self, answer: DecisionAnswer) -> Self {
        self.canned.insert(answer.id.clone(), answer);
        self
    }
}

impl DecisionProvider for MockDecisionProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn is_zero_retention(&self) -> bool {
        self.zero_retention
    }

    fn decide(
        &self,
        _shared_state: &str,
        questions: &[DecisionQuestion],
    ) -> Result<Vec<DecisionAnswer>> {
        let mut answers = Vec::with_capacity(questions.len());
        for question in questions {
            let id = match question {
                DecisionQuestion::YesNo { id, .. }
                | DecisionQuestion::Choice { id, .. }
                | DecisionQuestion::Rubric { id, .. } => id,
            };
            let answer = self
                .canned
                .get(id)
                .cloned()
                .ok_or_else(|| LeviError::Verification(format!("no mock answer for '{id}'")))?;
            answers.push(answer);
        }
        Ok(answers)
    }
}

/// Model-specific confidence cutoffs calibrated via `evals/`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThresholdConfig {
    /// Minimum probability required to auto-tag (still editable by user).
    pub high_threshold: f64,
    /// Below this probability, assign a safe default and prompt the user.
    pub low_threshold: f64,
}

impl Default for ThresholdConfig {
    fn default() -> Self {
        Self {
            high_threshold: 0.85,
            low_threshold: 0.45,
        }
    }
}

impl ThresholdConfig {
    /// Validates that `0.0 <= low_threshold < high_threshold <= 1.0`.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::Verification`] if thresholds are NaN or out of order.
    pub fn validate(&self) -> Result<()> {
        if !self.low_threshold.is_finite()
            || !self.high_threshold.is_finite()
            || self.low_threshold < 0.0
            || self.high_threshold > 1.0
            || self.low_threshold >= self.high_threshold
        {
            return Err(LeviError::Verification(format!(
                "invalid thresholds: low={}, high={}",
                self.low_threshold, self.high_threshold
            )));
        }
        Ok(())
    }
}

/// Action selected from a Layer 1 calibrated probability score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingOutcome {
    /// High-confidence pre-fill (remains editable and audit-logged).
    AutoTag,
    /// Ambiguous band escalated to Layer 2 Chain-of-Evidence + Layer 3 Peer Review.
    Escalate,
    /// Low confidence; default safely (e.g., Personal) and ask the user.
    SafeDefault,
}

/// Maps a calibrated probability in `[0.0, 1.0]` to a [`RoutingOutcome`].
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if thresholds or probability are out of range.
pub fn route_probability(probability: f64, thresholds: &ThresholdConfig) -> Result<RoutingOutcome> {
    thresholds.validate()?;
    if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
        return Err(LeviError::Verification(format!(
            "probability {probability} outside [0.0, 1.0]"
        )));
    }
    if probability >= thresholds.high_threshold {
        Ok(RoutingOutcome::AutoTag)
    } else if probability < thresholds.low_threshold {
        Ok(RoutingOutcome::SafeDefault)
    } else {
        Ok(RoutingOutcome::Escalate)
    }
}

/// Calls a [`DecisionProvider`] only after enforcing the zero-retention privacy gate
/// and validating returned probability bounds.
///
/// # Errors
///
/// Returns [`LeviError::PrivacyViolation`] if the provider is not zero-retention
/// and `allow_non_zero_retention` is `false`, or [`LeviError::Verification`] if
/// answers contain out-of-range probabilities.
pub fn decide_safely(
    provider: &dyn DecisionProvider,
    shared_state: &str,
    questions: &[DecisionQuestion],
    allow_non_zero_retention: bool,
) -> Result<Vec<DecisionAnswer>> {
    if !provider.is_zero_retention() && !allow_non_zero_retention {
        return Err(LeviError::PrivacyViolation(format!(
            "decision provider '{}' is not zero-retention; use a local model or paid zero-training tier",
            provider.model_id()
        )));
    }
    let answers = provider.decide(shared_state, questions)?;
    for ans in &answers {
        if !ans.probability.is_finite() || !(0.0..=1.0).contains(&ans.probability) {
            return Err(LeviError::Verification(format!(
                "provider '{}' returned invalid probability {} for '{}'",
                provider.model_id(),
                ans.probability,
                ans.id
            )));
        }
    }
    Ok(answers)
}
