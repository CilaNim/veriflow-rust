use std::cmp::Ordering;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::ml::features::TransactionFeatures;
use crate::ml::model::FraudModel;
use crate::models::{ReasonItem, UserSettings};

use super::rules::evaluate_rules;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScoreResult {
    pub ml_score: f64,
    pub rule_score: f64,
    pub risk_score: f64,
    pub verdict: String,
    pub reasons: Vec<ReasonItem>,
    pub latency_ms: f64,
}

pub fn convert_to_usd(amount: f64, currency: &str) -> f64 {
    if !amount.is_finite() {
        return 0.0;
    }
    let clean_amount = amount.max(0.0);
    let rate = match currency.trim().to_ascii_uppercase().as_str() {
        "USD" => 1.0,
        "EUR" => 1.08,
        "GBP" => 1.27,
        "KZT" => 0.0021,
        "RUB" => 0.011,
        "KGS" => 0.0115,
        "CHF" => 1.13,
        "CAD" => 0.73,
        "AUD" => 0.66,
        "JPY" => 0.0067,
        "CNY" => 0.14,
        "TRY" => 0.031,
        "AED" => 0.272,
        "UZS" => 0.000079,
        "UAH" => 0.024,
        _ => 1.0,
    };
    clean_amount * rate
}

pub fn score_transaction(
    model: &FraudModel,
    features: &TransactionFeatures,
    settings: &UserSettings,
) -> ScoreResult {
    let start = Instant::now();

    let ml_pred = model.predict(features);
    let (rule_score, rule_reasons) = evaluate_rules(features, settings);

    let raw_score = (ml_pred.ml_score * settings.ml_weight + rule_score * settings.rule_weight)
        .clamp(0.0, 100.0);

    let block_threshold = f64::from(settings.block_threshold);
    let review_threshold = f64::from(settings.review_threshold);

    let risk_score = if rule_score >= 75.0 || ml_pred.ml_score >= 88.0 {
        raw_score.max(block_threshold).min(100.0)
    } else {
        raw_score
    };

    let verdict = if risk_score >= block_threshold {
        "BLOCK".to_string()
    } else if risk_score >= review_threshold {
        "REVIEW".to_string()
    } else {
        "APPROVE".to_string()
    };

    let mut reasons = Vec::with_capacity(ml_pred.reasons.len() + rule_reasons.len());
    reasons.extend(rule_reasons);
    reasons.extend(ml_pred.reasons);
    reasons.sort_by(|a, b| b.impact.partial_cmp(&a.impact).unwrap_or(Ordering::Equal));

    let latency_ms = start.elapsed().as_secs_f64() * 1000.0;

    ScoreResult {
        ml_score: ml_pred.ml_score,
        rule_score,
        risk_score,
        verdict,
        reasons,
        latency_ms,
    }
}
