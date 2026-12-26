//! Cross-validated convex Super Learner (van der Laan et al., 2007) and
//! out-of-fold confidence threshold calibrator.

use std::collections::{BTreeMap, BTreeSet};

use crate::decision::ThresholdConfig;
use crate::error::{LeviError, Result};
use crate::rsi::{LabeledSample, LearnerKind, LearnerMetrics, SuperLearnerReport};

const FRANK_WOLFE_STEPS: usize = 120;
const MIN_SAMPLES_REQUIRED: usize = 2;
const ABSTAIN_PROBABILITY: f64 = 0.5;
const LINE_SEARCH_MIN_DENOMINATOR: f64 = 1e-12;
const LINE_SEARCH_MIN_STEP: f64 = 1e-9;
const PERCENT_DIVISOR: f64 = 100.0;
const DEFAULT_HIGH_THRESHOLD_PERCENT: i32 = 90;
const HIGH_THRESHOLD_MIN_PERCENT: i32 = 65;
const HIGH_THRESHOLD_MAX_PERCENT: i32 = 98;
const THRESHOLD_GAP_PERCENT: i32 = 10;
const LOW_THRESHOLD_MIN_PERCENT: i32 = 15;
const LOW_THRESHOLD_MAX_PERCENT: i32 = 55;
const DEFAULT_LOW_THRESHOLD_PERCENT: i32 = 40;

/// Result of out-of-fold precision-floored threshold calibration.
#[derive(Debug, Clone, PartialEq)]
pub struct ThresholdCalibration {
    /// Calibrated high/low confidence thresholds.
    pub config: ThresholdConfig,
    /// Out-of-fold precision achieved at `config.high_threshold`.
    pub auto_tag_precision: f64,
    /// Out-of-fold fraction of samples auto-tagged at `config.high_threshold`.
    pub auto_tag_coverage: f64,
}

struct ScoreMatrix {
    rows: Vec<Vec<f64>>,
    targets: Vec<f64>,
}

fn validate_probability(value: f64, context: &str) -> Result<f64> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(LeviError::Verification(format!(
            "invalid probability {value} for {context}; expected finite value in [0.0, 1.0]"
        )));
    }
    Ok(value)
}

fn collect_learners(samples: &[LabeledSample]) -> Result<Vec<LearnerKind>> {
    if samples.len() < MIN_SAMPLES_REQUIRED {
        return Err(LeviError::Verification(format!(
            "Super Learner requires at least {MIN_SAMPLES_REQUIRED} labeled samples (received {})",
            samples.len()
        )));
    }
    let mut learners = BTreeSet::new();
    for sample in samples {
        for (&learner, &score) in &sample.learner_scores {
            validate_probability(score, &format!("{}:{:?}", sample.sample_id, learner))?;
            learners.insert(learner);
        }
    }
    if learners.is_empty() {
        return Err(LeviError::Verification(
            "labeled samples contain zero candidate learner predictions".into(),
        ));
    }
    Ok(learners.into_iter().collect())
}

fn build_score_matrix(samples: &[LabeledSample], learners: &[LearnerKind]) -> ScoreMatrix {
    let mut rows = Vec::with_capacity(samples.len());
    let mut targets = Vec::with_capacity(samples.len());
    for sample in samples {
        let row = learners
            .iter()
            .map(|learner| {
                sample
                    .learner_scores
                    .get(learner)
                    .copied()
                    .unwrap_or(ABSTAIN_PROBABILITY)
            })
            .collect();
        rows.push(row);
        targets.push(if sample.is_deductible { 1.0 } else { 0.0 });
    }
    ScoreMatrix { rows, targets }
}

fn dot_predict(row: &[f64], weights: &[f64]) -> f64 {
    row.iter()
        .zip(weights.iter())
        .map(|(score, weight)| score * weight)
        .sum::<f64>()
        .clamp(0.0, 1.0)
}

#[allow(clippy::cast_precision_loss)]
fn brier_loss(predictions: &[f64], targets: &[f64]) -> f64 {
    if predictions.is_empty() {
        return 0.0;
    }
    let squared_error_sum: f64 = predictions
        .iter()
        .zip(targets.iter())
        .map(|(prediction, target)| {
            let error = prediction - target;
            error * error
        })
        .sum();
    squared_error_sum / (predictions.len() as f64)
}

#[allow(clippy::cast_precision_loss)]
fn binary_accuracy(predictions: &[f64], targets: &[f64]) -> f64 {
    if predictions.is_empty() {
        return 0.0;
    }
    let correct_count = predictions
        .iter()
        .zip(targets.iter())
        .filter(|(prediction, target)| {
            (**prediction >= ABSTAIN_PROBABILITY) == (**target >= ABSTAIN_PROBABILITY)
        })
        .count();
    (correct_count as f64) / (predictions.len() as f64)
}

/// Fits non-negative simplex weights (`weight >= 0`, `sum == 1`) minimizing Brier
/// loss via deterministic Frank-Wolfe with exact quadratic line search.
#[allow(clippy::cast_precision_loss)]
fn fit_simplex_weights(rows: &[&[f64]], targets: &[f64], learner_count: usize) -> Vec<f64> {
    let mut best_single_index = 0usize;
    let mut best_single_loss = f64::INFINITY;
    for learner_index in 0..learner_count {
        let learner_predictions: Vec<f64> = rows.iter().map(|row| row[learner_index]).collect();
        let loss = brier_loss(&learner_predictions, targets);
        if loss < best_single_loss {
            best_single_loss = loss;
            best_single_index = learner_index;
        }
    }

    let mut weights = vec![0.0; learner_count];
    weights[best_single_index] = 1.0;

    let sample_count = rows.len() as f64;
    if sample_count == 0.0 || learner_count <= 1 {
        return weights;
    }

    for _ in 0..FRANK_WOLFE_STEPS {
        let predictions: Vec<f64> = rows.iter().map(|row| dot_predict(row, &weights)).collect();
        let mut best_vertex = 0usize;
        let mut best_gradient = f64::INFINITY;
        for learner_index in 0..learner_count {
            let gradient: f64 = rows
                .iter()
                .zip(predictions.iter().zip(targets.iter()))
                .map(|(row, (prediction, target))| 2.0 * (prediction - target) * row[learner_index])
                .sum::<f64>()
                / sample_count;
            if gradient < best_gradient {
                best_gradient = gradient;
                best_vertex = learner_index;
            }
        }

        // Exact line search for quadratic Brier loss along direction (vertex - weights).
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for (row, (prediction, target)) in rows.iter().zip(predictions.iter().zip(targets.iter())) {
            let delta = row[best_vertex] - prediction;
            numerator += (target - prediction) * delta;
            denominator += delta * delta;
        }
        if denominator <= LINE_SEARCH_MIN_DENOMINATOR {
            break;
        }
        let step_size = (numerator / denominator).clamp(0.0, 1.0);
        if step_size <= LINE_SEARCH_MIN_STEP {
            break;
        }
        for (weight_index, weight) in weights.iter_mut().enumerate() {
            let vertex_value = if weight_index == best_vertex {
                1.0
            } else {
                0.0
            };
            *weight += step_size * (vertex_value - *weight);
        }
    }

    let total_weight: f64 = weights.iter().sum();
    if total_weight > 0.0 {
        for weight in &mut weights {
            *weight = (*weight / total_weight).max(0.0);
        }
    }
    weights
}

/// Calibrates [`ThresholdConfig`] (`high_threshold`, `low_threshold`) on
/// out-of-fold ensemble probabilities to maximize auto-tag coverage while
/// enforcing `precision >= min_precision`.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if `min_precision` is outside `(0.5, 1.0]`
/// or `predictions` and `targets` differ in length.
#[allow(clippy::cast_precision_loss)]
pub fn calibrate_thresholds(
    predictions: &[f64],
    targets: &[f64],
    min_precision: f64,
) -> Result<ThresholdCalibration> {
    if predictions.len() != targets.len() {
        return Err(LeviError::Verification(
            "predictions and targets must have equal length for calibration".into(),
        ));
    }
    if !min_precision.is_finite() || min_precision <= ABSTAIN_PROBABILITY || min_precision > 1.0 {
        return Err(LeviError::Verification(format!(
            "min_precision {min_precision} must be in (0.5, 1.0]"
        )));
    }
    if predictions.is_empty() {
        return Ok(ThresholdCalibration {
            config: ThresholdConfig::default(),
            auto_tag_precision: 1.0,
            auto_tag_coverage: 0.0,
        });
    }

    let mut chosen_high_step = DEFAULT_HIGH_THRESHOLD_PERCENT;
    let mut best_coverage = 0.0;
    let mut best_precision = 1.0;

    for step_percent in HIGH_THRESHOLD_MIN_PERCENT..=HIGH_THRESHOLD_MAX_PERCENT {
        let candidate = f64::from(step_percent) / PERCENT_DIVISOR;
        let mut tagged_count = 0usize;
        let mut true_positives = 0usize;
        for (prediction, target) in predictions.iter().zip(targets.iter()) {
            if *prediction >= candidate {
                tagged_count += 1;
                if *target >= ABSTAIN_PROBABILITY {
                    true_positives += 1;
                }
            }
        }
        if tagged_count == 0 {
            continue;
        }
        let precision = (true_positives as f64) / (tagged_count as f64);
        let coverage = (tagged_count as f64) / (predictions.len() as f64);
        if precision >= min_precision && coverage > best_coverage {
            best_coverage = coverage;
            best_precision = precision;
            chosen_high_step = step_percent;
        }
    }

    let max_low_step = (chosen_high_step - THRESHOLD_GAP_PERCENT)
        .clamp(LOW_THRESHOLD_MIN_PERCENT, LOW_THRESHOLD_MAX_PERCENT);
    let mut chosen_low_step = DEFAULT_LOW_THRESHOLD_PERCENT.min(max_low_step);
    let mut best_negative_coverage = 0.0;
    for step_percent in LOW_THRESHOLD_MIN_PERCENT..=max_low_step {
        let candidate = f64::from(step_percent) / PERCENT_DIVISOR;
        let mut defaulted_count = 0usize;
        let mut true_negatives = 0usize;
        for (prediction, target) in predictions.iter().zip(targets.iter()) {
            if *prediction < candidate {
                defaulted_count += 1;
                if *target < ABSTAIN_PROBABILITY {
                    true_negatives += 1;
                }
            }
        }
        if defaulted_count == 0 {
            continue;
        }
        let negative_precision = (true_negatives as f64) / (defaulted_count as f64);
        let coverage = (defaulted_count as f64) / (predictions.len() as f64);
        if negative_precision >= min_precision && coverage > best_negative_coverage {
            best_negative_coverage = coverage;
            chosen_low_step = step_percent;
        }
    }

    let config = ThresholdConfig {
        high_threshold: f64::from(chosen_high_step) / PERCENT_DIVISOR,
        low_threshold: f64::from(chosen_low_step) / PERCENT_DIVISOR,
    };
    config.validate()?;
    Ok(ThresholdCalibration {
        config,
        auto_tag_precision: best_precision,
        auto_tag_coverage: best_coverage,
    })
}

/// Fits a deterministic K-fold cross-validated Super Learner over candidate
/// learners and returns out-of-fold Brier loss, convex weights, and calibrated
/// [`ThresholdConfig`].
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if fewer than 2 samples are provided or
/// any probability score is invalid.
pub fn fit_super_learner(
    samples: &[LabeledSample],
    folds: usize,
    min_precision: f64,
) -> Result<SuperLearnerReport> {
    let learners = collect_learners(samples)?;
    let score_matrix = build_score_matrix(samples, &learners);
    let fold_count = folds.clamp(MIN_SAMPLES_REQUIRED, samples.len());

    let mut out_of_fold_predictions = vec![0.0; samples.len()];
    for fold_index in 0..fold_count {
        let mut training_rows = Vec::new();
        let mut training_targets = Vec::new();
        for (sample_index, row) in score_matrix.rows.iter().enumerate() {
            if sample_index % fold_count != fold_index {
                training_rows.push(row.as_slice());
                training_targets.push(score_matrix.targets[sample_index]);
            }
        }
        let fold_weights = fit_simplex_weights(&training_rows, &training_targets, learners.len());
        for (sample_index, row) in score_matrix.rows.iter().enumerate() {
            if sample_index % fold_count == fold_index {
                out_of_fold_predictions[sample_index] = dot_predict(row, &fold_weights);
            }
        }
    }

    let all_rows: Vec<&[f64]> = score_matrix.rows.iter().map(Vec::as_slice).collect();
    let final_weights = fit_simplex_weights(&all_rows, &score_matrix.targets, learners.len());

    let mut weights_map = BTreeMap::new();
    let mut learner_metrics = Vec::with_capacity(learners.len());
    let mut best_single_learner = learners[0];
    let mut best_single_brier = f64::INFINITY;

    for (learner_index, &learner) in learners.iter().enumerate() {
        let column_predictions: Vec<f64> = score_matrix
            .rows
            .iter()
            .map(|row| row[learner_index])
            .collect();
        let loss = brier_loss(&column_predictions, &score_matrix.targets);
        let accuracy = binary_accuracy(&column_predictions, &score_matrix.targets);
        let weight = final_weights[learner_index];
        weights_map.insert(learner, weight);
        learner_metrics.push(LearnerMetrics {
            learner,
            weight,
            brier_score: loss,
            accuracy,
        });
        if loss < best_single_brier {
            best_single_brier = loss;
            best_single_learner = learner;
        }
    }

    let super_learner_brier = brier_loss(&out_of_fold_predictions, &score_matrix.targets);
    let super_learner_accuracy = binary_accuracy(&out_of_fold_predictions, &score_matrix.targets);
    let brier_gain = best_single_brier - super_learner_brier;
    let calibration = calibrate_thresholds(
        &out_of_fold_predictions,
        &score_matrix.targets,
        min_precision,
    )?;

    Ok(SuperLearnerReport {
        sample_count: samples.len(),
        fold_count,
        weights: weights_map,
        learner_metrics,
        super_learner_brier,
        super_learner_accuracy,
        best_single_learner,
        best_single_brier,
        brier_gain,
        calibrated_thresholds: calibration.config,
        auto_tag_precision: calibration.auto_tag_precision,
        auto_tag_coverage: calibration.auto_tag_coverage,
    })
}

/// Computes a stacked ensemble probability from learned Super Learner weights.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if `weights` is empty or any input score
/// is outside `[0.0, 1.0]`.
pub fn predict_stacked(
    weights: &BTreeMap<LearnerKind, f64>,
    scores: &BTreeMap<LearnerKind, f64>,
) -> Result<f64> {
    if weights.is_empty() {
        return Err(LeviError::Verification(
            "Super Learner weights map cannot be empty".into(),
        ));
    }
    let mut weighted_sum = 0.0;
    let mut weight_total = 0.0;
    for (&learner, &weight) in weights {
        if !weight.is_finite() || weight < 0.0 {
            return Err(LeviError::Verification(format!(
                "invalid learner weight {weight} for {learner:?}"
            )));
        }
        if let Some(&score) = scores.get(&learner) {
            validate_probability(score, &format!("{learner:?}"))?;
            weighted_sum += weight * score;
            weight_total += weight;
        }
    }
    if weight_total <= 0.0 {
        return Err(LeviError::Verification(
            "no matching learner scores supplied for Super Learner prediction".into(),
        ));
    }
    Ok((weighted_sum / weight_total).clamp(0.0, 1.0))
}
