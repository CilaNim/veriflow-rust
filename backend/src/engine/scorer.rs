use std::cmp::Ordering;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::ml::features::{BuyerFeatures, TransactionFeatures};
use crate::ml::model::{BuyerFraudModel, FraudModel};
use crate::models::{AnalyzeBuyerCheckRequest, ReasonItem, UserSettings};

use super::buyer_rules::evaluate_buyer_rules;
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuyerScoreResult {
    pub ml_score: f64,
    pub rule_score: f64,
    pub risk_score: f64,
    pub trust_score: u8,
    pub verdict: String,
    pub reasons: Vec<ReasonItem>,
    pub recommendations_ru: Vec<String>,
    pub recommendations_en: Vec<String>,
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
        if settings.auto_block_high_risk {
            "BLOCK".to_string()
        } else if settings.send_medium_to_review {
            "REVIEW".to_string()
        } else {
            "APPROVE".to_string()
        }
    } else if risk_score >= review_threshold {
        if settings.send_medium_to_review {
            "REVIEW".to_string()
        } else {
            "APPROVE".to_string()
        }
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

pub fn score_buyer_check(
    model: &BuyerFraudModel,
    features: &BuyerFeatures,
    req: &AnalyzeBuyerCheckRequest,
) -> BuyerScoreResult {
    let start = Instant::now();

    let ml_pred = model.predict(features);
    let (rule_score, rule_reasons) = evaluate_buyer_rules(features, req);

    let raw_risk = (ml_pred.ml_score * 0.50 + rule_score * 0.50).clamp(0.0, 100.0);
    let risk_score = if features.community_complaints >= 2 || rule_score >= 70.0 {
        raw_risk.max(72.0).min(100.0)
    } else {
        raw_risk
    };

    let trust_score = (100.0 - risk_score).round().clamp(0.0, 100.0) as u8;

    let verdict = if trust_score >= 70 {
        "SAFE".to_string()
    } else if trust_score >= 40 {
        "CAUTION".to_string()
    } else {
        "SCAM".to_string()
    };

    let mut reasons = Vec::with_capacity(ml_pred.reasons.len() + rule_reasons.len());
    reasons.extend(rule_reasons);
    reasons.extend(ml_pred.reasons);
    reasons.sort_by(|a, b| b.impact.partial_cmp(&a.impact).unwrap_or(Ordering::Equal));

    let (recommendations_ru, recommendations_en) =
        build_buyer_recommendations(features, req, &verdict);

    let latency_ms = start.elapsed().as_secs_f64() * 1000.0;

    BuyerScoreResult {
        ml_score: ml_pred.ml_score,
        rule_score,
        risk_score,
        trust_score,
        verdict,
        reasons,
        recommendations_ru,
        recommendations_en,
        latency_ms,
    }
}

fn build_buyer_recommendations(
    features: &BuyerFeatures,
    req: &AnalyzeBuyerCheckRequest,
    verdict: &str,
) -> (Vec<String>, Vec<String>) {
    let mut ru = Vec::new();
    let mut en = Vec::new();

    let uses_personal_card = req.uses_personal_card_transfer.unwrap_or(false);
    let requires_prepayment = req
        .requires_full_prepayment
        .unwrap_or(features.requires_full_prepayment);
    let refuses_pickup = req.refuses_pickup.unwrap_or(features.refuses_pickup);
    let stock_photos = req.stock_photos_suspected.unwrap_or(false);

    if features.community_complaints >= 1 {
        ru.push("Не переводите деньги этому продавцу — в базе есть подтверждённые жалобы.".to_string());
        en.push("Do not send money to this seller — community scam reports already exist.".to_string());
    }

    if uses_personal_card {
        ru.push("Откажитесь от перевода на личную карту; используйте оплату через безопасную сделку или эквайринг площадки.".to_string());
        en.push("Avoid P2P transfers to personal cards; pay only via official platform checkout or escrow.".to_string());
    }

    if requires_prepayment && refuses_pickup {
        ru.push("Настаивайте на оплате при получении или проверке товара по видеосвязи с датой.".to_string());
        en.push("Insist on cash-on-delivery or live video verification of the item before paying.".to_string());
    }

    if features.discount_percent >= 40.0 {
        ru.push("Сравните цену с официальным магазином и проверьте домен на опечатки (тайпосквоттинг).".to_string());
        en.push("Compare the price with official retailers and inspect the URL for typosquatting.".to_string());
    }

    if features.suspicious_signals || stock_photos {
        ru.push("Проверьте фотографии товара через обратный поиск по картинкам и запросите фото с листком текущей даты.".to_string());
        en.push("Run a reverse image search on product photos and ask for a timestamped photo.".to_string());
    }

    if ru.is_empty() {
        if verdict == "SAFE" {
            ru.push("Признаки мошенничества минимальны. Оплачивайте через защищённую форму площадки и сохраняйте чек.".to_string());
            en.push("Fraud signals are minimal. Pay via official platform checkout and keep your receipt.".to_string());
        } else {
            ru.push("Перед оплатой проверьте юридические реквизиты продавца и условия возврата.".to_string());
            en.push("Verify the seller's legal details and return policy before completing payment.".to_string());
        }
    }

    (ru, en)
}
