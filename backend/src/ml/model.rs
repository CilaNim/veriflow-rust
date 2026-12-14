use std::cmp::Ordering;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::models::ReasonItem;

use super::dataset::{generate_dataset, LabeledSample};
use super::features::{TransactionFeatures, FEATURE_COUNT};

const DEFAULT_SEED: u64 = 42;
const DEFAULT_SAMPLE_COUNT: usize = 3000;
const STUMP_COUNT: usize = 24;
const GBDT_LEARNING_RATE: f64 = 0.25;
const GBDT_REG_LAMBDA: f64 = 1.0;
const GBDT_BLEND_WEIGHT: f64 = 0.65;

#[derive(Clone, Debug)]
pub struct MlPrediction {
    pub ml_score: f64,
    pub reasons: Vec<ReasonItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DecisionStump {
    feature_idx: usize,
    threshold: f64,
    left_value: f64,
    right_value: f64,
    mean_offset: f64,
}

impl DecisionStump {
    #[inline]
    fn eval(&self, features: &[f64; FEATURE_COUNT]) -> f64 {
        if features[self.feature_idx] <= self.threshold {
            self.left_value
        } else {
            self.right_value
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FraudModel {
    seed: u64,
    sample_count: usize,
    roc_auc: f64,
    gbdt_base: f64,
    gbdt_blend_weight: f64,
    stumps: Vec<DecisionStump>,
    lr_means: Vec<f64>,
    lr_stds: Vec<f64>,
    lr_weights: Vec<f64>,
    lr_bias: f64,
}

impl FraudModel {
    pub fn train_from_seed(seed: u64, sample_count: usize) -> Self {
        let safe_count = sample_count.max(50);
        let samples = generate_dataset(seed, safe_count);
        let split_idx = ((samples.len() * 4) / 5).max(10).min(samples.len() - 1);
        let (train, test) = samples.split_at(split_idx);

        let (gbdt_base, stumps) = train_gbdt_stumps(train, STUMP_COUNT);
        let (lr_means, lr_stds, lr_weights, lr_bias) = train_logistic_regression(train);

        let mut model = Self {
            seed,
            sample_count: safe_count,
            roc_auc: 0.5,
            gbdt_base,
            gbdt_blend_weight: GBDT_BLEND_WEIGHT,
            stumps,
            lr_means,
            lr_stds,
            lr_weights,
            lr_bias,
        };

        let mut test_pairs = Vec::with_capacity(test.len());
        for sample in test {
            let prob = model.predict_probability(&sample.features);
            test_pairs.push((prob, sample.label));
        }
        model.roc_auc = compute_roc_auc(&test_pairs);
        model
    }

    pub fn load_or_train(weights_path: &Path) -> Self {
        if let Ok(raw) = std::fs::read_to_string(weights_path) {
            if let Ok(model) = serde_json::from_str::<Self>(&raw) {
                if !model.stumps.is_empty()
                    && model.lr_weights.len() == FEATURE_COUNT
                    && model.lr_means.len() == FEATURE_COUNT
                    && model.lr_stds.len() == FEATURE_COUNT
                    && model.lr_stds.iter().all(|&s| s > 0.0)
                {
                    return model;
                }
            }
        }

        let model = Self::train_from_seed(DEFAULT_SEED, DEFAULT_SAMPLE_COUNT);
        if let Some(parent) = weights_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        if let Ok(json) = serde_json::to_string(&model) {
            let _ = std::fs::write(weights_path, json);
        }
        model
    }

    pub fn roc_auc(&self) -> f64 {
        self.roc_auc
    }

    pub fn predict(&self, features: &TransactionFeatures) -> MlPrediction {
        let vec = features.to_vec();
        let prob = self.predict_probability(&vec);
        let ml_score = (prob * 100.0).clamp(0.0, 100.0);
        let reasons = self.explain_top_reasons(features, &vec, ml_score);

        MlPrediction { ml_score, reasons }
    }

    fn predict_probability(&self, vec: &[f64; FEATURE_COUNT]) -> f64 {
        let mut gbdt_logit = self.gbdt_base;
        for stump in &self.stumps {
            gbdt_logit += stump.eval(vec);
        }
        let p_gbdt = sigmoid(gbdt_logit);

        let mut lr_logit = self.lr_bias;
        for j in 0..FEATURE_COUNT {
            let z = (vec[j] - self.lr_means[j]) / self.lr_stds[j];
            lr_logit += self.lr_weights[j] * z;
        }
        let p_lr = sigmoid(lr_logit);

        (self.gbdt_blend_weight * p_gbdt + (1.0 - self.gbdt_blend_weight) * p_lr).clamp(0.0, 1.0)
    }

    fn explain_top_reasons(
        &self,
        raw: &TransactionFeatures,
        vec: &[f64; FEATURE_COUNT],
        ml_score: f64,
    ) -> Vec<ReasonItem> {
        let mut contribs = [0.0_f64; FEATURE_COUNT];

        for stump in &self.stumps {
            let delta = stump.eval(vec) - stump.mean_offset;
            contribs[stump.feature_idx] += self.gbdt_blend_weight * delta;
        }

        for j in 0..FEATURE_COUNT {
            let z = (vec[j] - self.lr_means[j]) / self.lr_stds[j];
            contribs[j] += (1.0 - self.gbdt_blend_weight) * (self.lr_weights[j] * z);
        }

        // Keep only positive risk drivers that reflect actual risky feature states
        let mut ranked: Vec<(usize, f64)> = contribs
            .iter()
            .enumerate()
            .filter(|&(idx, &val)| val > 0.02 && feature_is_risk_active(idx, raw, vec))
            .map(|(idx, &val)| (idx, val))
            .collect();

        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
        ranked.truncate(2);

        let total_positive: f64 = ranked.iter().map(|(_, v)| *v).sum();
        let scale_budget = (ml_score * 0.55).clamp(4.0, 55.0);

        ranked
            .into_iter()
            .map(|(idx, raw_contrib)| {
                let impact = if total_positive > 1e-9 {
                    ((raw_contrib / total_positive) * scale_budget * 10.0).round() / 10.0
                } else {
                    0.0
                };
                build_ml_reason(idx, raw, impact.max(0.5))
            })
            .collect()
    }
}

fn feature_is_risk_active(
    idx: usize,
    raw: &TransactionFeatures,
    vec: &[f64; FEATURE_COUNT],
) -> bool {
    match idx {
        0 => raw.amount_usd >= 200.0,
        1 => raw.geo_mismatch,
        2 => raw.is_new_device,
        3 => raw.account_age_days <= 30,
        4 => vec[4] > 0.5,
        5 => vec[5] > 0.5,
        6 => raw.velocity_10m >= 1,
        7 => vec[7] > 0.5,
        _ => false,
    }
}

fn build_ml_reason(idx: usize, raw: &TransactionFeatures, impact: f64) -> ReasonItem {
    let (code, title_ru, title_en, description_ru, description_en) = match idx {
        0 => (
            "ML_AMOUNT_PATTERN",
            "Аномальная сумма платежа".to_string(),
            "Unusual Payment Amount".to_string(),
            format!(
                "Сумма ${:.0} отклоняется от типичного профиля легитимных покупок.",
                raw.amount_usd
            ),
            format!(
                "Amount of ${:.0} deviates from typical legitimate spend patterns.",
                raw.amount_usd
            ),
        ),
        1 => (
            "ML_GEO_SIGNAL",
            "Географическое расхождение".to_string(),
            "Cross-Border Geo Signal".to_string(),
            "Модель зафиксировала повышенный риск из-за несовпадения страны IP и карты."
                .to_string(),
            "Model flagged elevated risk due to card issuer and IP country mismatch.".to_string(),
        ),
        2 => (
            "ML_NEW_DEVICE",
            "Неизвестное устройство".to_string(),
            "Unrecognized Device".to_string(),
            "Оплата с нового устройства повышает вероятность компрометации сессии.".to_string(),
            "Payment from a new device increases session takeover probability.".to_string(),
        ),
        3 => (
            "ML_ACCOUNT_AGE",
            "Малый возраст аккаунта".to_string(),
            "Young Account Age".to_string(),
            format!(
                "Аккаунт создан {} дн. назад; история подтверждённых операций ограничена.",
                raw.account_age_days.max(0)
            ),
            format!(
                "Account is {} days old with limited verified transaction history.",
                raw.account_age_days.max(0)
            ),
        ),
        4 => (
            "ML_NIGHT_ACTIVITY",
            "Ночное время операции".to_string(),
            "Off-Hours Activity".to_string(),
            format!(
                "Платеж в {:02}:00 UTC попадает в ночное окно с повышенной долей фрода.",
                raw.transaction_hour
            ),
            format!(
                "Transaction at {:02}:00 UTC falls within a higher-risk overnight window.",
                raw.transaction_hour
            ),
        ),
        5 => (
            "ML_HIGH_RISK_MCC",
            "Высокорисковая категория".to_string(),
            "High-Risk Category".to_string(),
            format!(
                "Категория «{}» статистически чаще связана с чарджбэками и мошенничеством.",
                raw.merchant_category
            ),
            format!(
                "Merchant category \"{}\" carries elevated chargeback and fraud rates.",
                raw.merchant_category
            ),
        ),
        6 => (
            "ML_VELOCITY_BURST",
            "Всплеск частоты операций".to_string(),
            "Transaction Velocity Burst".to_string(),
            format!(
                "Зафиксировано {} попыток оплаты за 10 минут — признак перебора карт.",
                raw.velocity_10m
            ),
            format!(
                "{} payment attempts in 10 minutes match automated card-testing behavior.",
                raw.velocity_10m
            ),
        ),
        _ => (
            "ML_DISPOSABLE_EMAIL",
            "Одноразовый email-домен".to_string(),
            "Disposable Email Domain".to_string(),
            "Временный почтовый домен сильно коррелирует с мошенническими заказами."
                .to_string(),
            "Temporary email provider strongly correlates with fraudulent checkouts.".to_string(),
        ),
    };

    ReasonItem {
        code: code.to_string(),
        source: "ML".to_string(),
        impact,
        title_ru,
        title_en,
        description_ru,
        description_en,
    }
}

fn train_gbdt_stumps(train: &[LabeledSample], num_stumps: usize) -> (f64, Vec<DecisionStump>) {
    let n = train.len();
    let pos_count = train.iter().filter(|s| s.label == 1).count() as f64;
    let p_pos = (pos_count / n as f64).clamp(0.01, 0.99);
    let base_score = (p_pos / (1.0 - p_pos)).ln();

    let mut raw_preds = vec![base_score; n];
    let mut grads = vec![0.0_f64; n];
    let mut hess = vec![0.0_f64; n];

    // Pre-sort sample indices once for the 3 continuous/count features (0, 3, 6).
    let continuous_features = [0usize, 3, 6];
    let binary_features = [1usize, 2, 4, 5, 7];
    let sorted_by_feat: Vec<(usize, Vec<usize>)> = continuous_features
        .iter()
        .map(|&f| {
            let mut idxs: Vec<usize> = (0..n).collect();
            idxs.sort_by(|&a, &b| {
                train[a].features[f]
                    .partial_cmp(&train[b].features[f])
                    .unwrap_or(Ordering::Equal)
            });
            (f, idxs)
        })
        .collect();

    let mut stumps = Vec::with_capacity(num_stumps);

    for _ in 0..num_stumps {
        let mut total_g = 0.0_f64;
        let mut total_h = 0.0_f64;
        for i in 0..n {
            let p = sigmoid(raw_preds[i]);
            let g = f64::from(train[i].label) - p;
            let h = (p * (1.0 - p)).max(1e-6);
            grads[i] = g;
            hess[i] = h;
            total_g += g;
            total_h += h;
        }

        let parent_score = (total_g * total_g) / (total_h + GBDT_REG_LAMBDA);
        let mut best_gain = 0.0_f64;
        let mut best_stump: Option<(usize, f64, f64, f64, usize)> = None;

        // Binary features: single split at 0.5
        for &f in &binary_features {
            let mut g_right = 0.0_f64;
            let mut h_right = 0.0_f64;
            let mut count_right = 0usize;
            for i in 0..n {
                if train[i].features[f] > 0.5 {
                    g_right += grads[i];
                    h_right += hess[i];
                    count_right += 1;
                }
            }
            if count_right == 0 || count_right == n {
                continue;
            }
            let g_left = total_g - g_right;
            let h_left = total_h - h_right;
            let gain = 0.5
                * ((g_left * g_left) / (h_left + GBDT_REG_LAMBDA)
                    + (g_right * g_right) / (h_right + GBDT_REG_LAMBDA)
                    - parent_score);
            if gain > best_gain {
                best_gain = gain;
                let left_val = GBDT_LEARNING_RATE * (g_left / (h_left + GBDT_REG_LAMBDA));
                let right_val = GBDT_LEARNING_RATE * (g_right / (h_right + GBDT_REG_LAMBDA));
                best_stump = Some((f, 0.5, left_val, right_val, n - count_right));
            }
        }

        // Continuous features: single linear scan on pre-sorted indices
        for (f, idxs) in &sorted_by_feat {
            let mut g_left = 0.0_f64;
            let mut h_left = 0.0_f64;
            for pos in 0..(n - 1) {
                let idx = idxs[pos];
                let next_idx = idxs[pos + 1];
                g_left += grads[idx];
                h_left += hess[idx];

                let curr_val = train[idx].features[*f];
                let next_val = train[next_idx].features[*f];
                if (next_val - curr_val).abs() <= 1e-12 {
                    continue;
                }

                let g_right = total_g - g_left;
                let h_right = total_h - h_left;
                let gain = 0.5
                    * ((g_left * g_left) / (h_left + GBDT_REG_LAMBDA)
                        + (g_right * g_right) / (h_right + GBDT_REG_LAMBDA)
                        - parent_score);
                if gain > best_gain {
                    best_gain = gain;
                    let threshold = 0.5 * (curr_val + next_val);
                    let left_val = GBDT_LEARNING_RATE * (g_left / (h_left + GBDT_REG_LAMBDA));
                    let right_val = GBDT_LEARNING_RATE * (g_right / (h_right + GBDT_REG_LAMBDA));
                    best_stump = Some((*f, threshold, left_val, right_val, pos + 1));
                }
            }
        }

        let Some((feature_idx, threshold, left_value, right_value, left_count)) = best_stump else {
            break;
        };

        let right_count = n - left_count;
        let mean_offset =
            (left_count as f64 * left_value + right_count as f64 * right_value) / n as f64;

        let stump = DecisionStump {
            feature_idx,
            threshold,
            left_value,
            right_value,
            mean_offset,
        };

        for i in 0..n {
            raw_preds[i] += stump.eval(&train[i].features);
        }
        stumps.push(stump);
    }

    (base_score, stumps)
}

fn train_logistic_regression(
    train: &[LabeledSample],
) -> (Vec<f64>, Vec<f64>, Vec<f64>, f64) {
    let n = train.len();
    let inv_n = 1.0 / n as f64;

    let mut means = vec![0.0_f64; FEATURE_COUNT];
    for sample in train {
        for j in 0..FEATURE_COUNT {
            means[j] += sample.features[j];
        }
    }
    for m in &mut means {
        *m *= inv_n;
    }

    let mut vars = vec![0.0_f64; FEATURE_COUNT];
    for sample in train {
        for j in 0..FEATURE_COUNT {
            let d = sample.features[j] - means[j];
            vars[j] += d * d;
        }
    }
    let stds: Vec<f64> = vars
        .into_iter()
        .map(|v| (v * inv_n).sqrt().max(1e-6))
        .collect();

    let mut x_std = vec![0.0_f64; n * FEATURE_COUNT];
    for (i, sample) in train.iter().enumerate() {
        let base = i * FEATURE_COUNT;
        for j in 0..FEATURE_COUNT {
            x_std[base + j] = (sample.features[j] - means[j]) / stds[j];
        }
    }

    let mut weights = vec![0.0_f64; FEATURE_COUNT];
    let mut bias = 0.0_f64;

    // Adam optimizer over 65 full-batch epochs
    let mut m_w = vec![0.0_f64; FEATURE_COUNT];
    let mut v_w = vec![0.0_f64; FEATURE_COUNT];
    let mut m_b = 0.0_f64;
    let mut v_b = 0.0_f64;

    let lr = 0.2;
    let l2 = 0.005;
    let beta1 = 0.9_f64;
    let beta2 = 0.999_f64;
    let eps = 1e-8_f64;

    for epoch in 1..=65 {
        let mut grad_w = [0.0_f64; FEATURE_COUNT];
        let mut grad_b = 0.0_f64;

        for (i, sample) in train.iter().enumerate() {
            let base = i * FEATURE_COUNT;
            let mut z = bias;
            for j in 0..FEATURE_COUNT {
                z += weights[j] * x_std[base + j];
            }
            let err = sigmoid(z) - f64::from(sample.label);
            grad_b += err;
            for j in 0..FEATURE_COUNT {
                grad_w[j] += err * x_std[base + j];
            }
        }

        grad_b *= inv_n;
        for j in 0..FEATURE_COUNT {
            grad_w[j] = grad_w[j] * inv_n + l2 * weights[j];
        }

        let b1_corr = 1.0 - beta1.powi(epoch);
        let b2_corr = 1.0 - beta2.powi(epoch);

        m_b = beta1 * m_b + (1.0 - beta1) * grad_b;
        v_b = beta2 * v_b + (1.0 - beta2) * grad_b * grad_b;
        let mb_hat = m_b / b1_corr;
        let vb_hat = v_b / b2_corr;
        bias -= lr * mb_hat / (vb_hat.sqrt() + eps);

        for j in 0..FEATURE_COUNT {
            m_w[j] = beta1 * m_w[j] + (1.0 - beta1) * grad_w[j];
            v_w[j] = beta2 * v_w[j] + (1.0 - beta2) * grad_w[j] * grad_w[j];
            let mw_hat = m_w[j] / b1_corr;
            let vw_hat = v_w[j] / b2_corr;
            weights[j] -= lr * mw_hat / (vw_hat.sqrt() + eps);
        }
    }

    (means, stds, weights, bias)
}

fn compute_roc_auc(scores_and_labels: &[(f64, u8)]) -> f64 {
    let total_pos = scores_and_labels.iter().filter(|&&(_, y)| y == 1).count() as f64;
    let total_neg = scores_and_labels.iter().filter(|&&(_, y)| y == 0).count() as f64;
    if total_pos == 0.0 || total_neg == 0.0 {
        return 0.5;
    }

    let mut sorted = scores_and_labels.to_vec();
    sorted.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));

    let mut tp = 0.0_f64;
    let mut fp = 0.0_f64;
    let mut prev_tp = 0.0_f64;
    let mut prev_fp = 0.0_f64;
    let mut area = 0.0_f64;

    let mut i = 0;
    while i < sorted.len() {
        let score = sorted[i].0;
        while i < sorted.len() && (sorted[i].0 - score).abs() <= 1e-12 {
            if sorted[i].1 == 1 {
                tp += 1.0;
            } else {
                fp += 1.0;
            }
            i += 1;
        }
        area += 0.5 * (tp + prev_tp) * (fp - prev_fp);
        prev_tp = tp;
        prev_fp = fp;
    }

    (area / (total_pos * total_neg)).clamp(0.0, 1.0)
}

#[inline]
fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + (-x).exp())
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}
