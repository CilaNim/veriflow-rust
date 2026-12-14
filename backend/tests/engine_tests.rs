use std::path::Path;
use std::time::Instant;

use veriflow_backend::engine::rules::{default_rules, evaluate_rules};
use veriflow_backend::engine::scorer::{convert_to_usd, score_transaction};
use veriflow_backend::ml::features::TransactionFeatures;
use veriflow_backend::ml::model::FraudModel;
use veriflow_backend::models::UserSettings;

fn clean_features() -> TransactionFeatures {
    TransactionFeatures {
        amount_usd: 64.50,
        geo_mismatch: false,
        is_new_device: false,
        account_age_days: 420,
        transaction_hour: 14,
        merchant_category: "retail".to_string(),
        velocity_10m: 0,
        user_email: "customer@gmail.com".to_string(),
    }
}

fn high_risk_features() -> TransactionFeatures {
    TransactionFeatures {
        amount_usd: 1850.0,
        geo_mismatch: true,
        is_new_device: true,
        account_age_days: 2,
        transaction_hour: 3,
        merchant_category: "crypto_exchange".to_string(),
        velocity_10m: 5,
        user_email: "burner99@tempmail.com".to_string(),
    }
}

#[test]
fn deterministic_training_and_roc_auc() {
    let t0 = Instant::now();
    let model_a = FraudModel::train_from_seed(42, 3000);
    let elapsed = t0.elapsed();
    let model_b = FraudModel::train_from_seed(42, 3000);

    assert!(
        (model_a.roc_auc() - model_b.roc_auc()).abs() < 1e-12,
        "ROC-AUC must be deterministic for seed 42"
    );
    assert!(
        model_a.roc_auc() >= 0.85,
        "Expected ROC-AUC >= 0.85, got {}",
        model_a.roc_auc()
    );
    assert!(
        elapsed.as_secs_f64() < 1.0,
        "Training unexpectedly slow: {:?}",
        elapsed
    );

    let sample = high_risk_features();
    let pred_a = model_a.predict(&sample);
    let pred_b = model_b.predict(&sample);
    assert!(
        (pred_a.ml_score - pred_b.ml_score).abs() < 1e-12,
        "ML predictions must be deterministic"
    );
    assert!((0.0..=100.0).contains(&pred_a.ml_score));
}

#[test]
fn load_or_train_handles_persistence_and_readonly_fallback() {
    let temp_path = std::env::temp_dir().join("veriflow_test_model_weights.json");
    let _ = std::fs::remove_file(&temp_path);

    let first = FraudModel::load_or_train(&temp_path);
    assert!(temp_path.exists());
    let second = FraudModel::load_or_train(&temp_path);
    assert!((first.roc_auc() - second.roc_auc()).abs() < 1e-12);
    let _ = std::fs::remove_file(&temp_path);

    // Non-existent nested parent on invalid device/path should safely fall back without panicking
    let unwritable = Path::new("/nonexistent_root_dir_veriflow/sub/model.json");
    let fallback = FraudModel::load_or_train(unwritable);
    assert!(fallback.roc_auc() >= 0.85);
}

#[test]
fn feature_helpers_and_to_vec() {
    assert!(TransactionFeatures::is_high_risk_category("Crypto_Exchange"));
    assert!(TransactionFeatures::is_high_risk_category("digital_goods"));
    assert!(TransactionFeatures::is_high_risk_category("electronics"));
    assert!(TransactionFeatures::is_high_risk_category("gaming"));
    assert!(!TransactionFeatures::is_high_risk_category("groceries"));

    assert!(TransactionFeatures::is_disposable_email("user@tempmail.com"));
    assert!(TransactionFeatures::is_disposable_email("x@mailinator.com"));
    assert!(TransactionFeatures::is_disposable_email("a@sub.yopmail.com"));
    assert!(!TransactionFeatures::is_disposable_email("user@gmail.com"));
    assert!(!TransactionFeatures::is_disposable_email("invalid-email"));

    let mut f = clean_features();
    f.account_age_days = -5;
    f.transaction_hour = 2;
    f.merchant_category = "gaming".to_string();
    f.user_email = "test@10minutemail.com".to_string();
    let v = f.to_vec();
    assert_eq!(v, [64.5, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0]);
}

#[test]
fn all_seven_rules_and_velocity_bonus() {
    let settings = UserSettings::default();
    assert_eq!(default_rules().len(), 7);

    // 1. GEO_MISMATCH (25.0)
    let mut f1 = clean_features();
    f1.geo_mismatch = true;
    let (s1, r1) = evaluate_rules(&f1, &settings);
    assert_eq!(s1, 25.0);
    assert_eq!(r1.len(), 1);
    assert_eq!(r1[0].code, "GEO_MISMATCH");

    // 2. VELOCITY_SPIKE (35.0 at 2, +15.0 bonus at >= 4 -> 50.0)
    let mut f2 = clean_features();
    f2.velocity_10m = 2;
    let (s2_low, r2_low) = evaluate_rules(&f2, &settings);
    assert_eq!(s2_low, 35.0);
    assert_eq!(r2_low[0].code, "VELOCITY_SPIKE");

    f2.velocity_10m = 4;
    let (s2_high, r2_high) = evaluate_rules(&f2, &settings);
    assert_eq!(s2_high, 50.0);
    assert_eq!(r2_high[0].impact, 50.0);

    // 3. HIGH_AMOUNT_ANOMALY (25.0)
    let mut f3 = clean_features();
    f3.amount_usd = 1200.0;
    let (s3, r3) = evaluate_rules(&f3, &settings);
    assert_eq!(s3, 25.0);
    assert_eq!(r3[0].code, "HIGH_AMOUNT_ANOMALY");

    // 4. NEW_ACCOUNT_HIGH_RISK (20.0)
    let mut f4 = clean_features();
    f4.account_age_days = 7;
    f4.merchant_category = "electronics".to_string();
    let (s4, r4) = evaluate_rules(&f4, &settings);
    assert_eq!(s4, 20.0);
    assert_eq!(r4[0].code, "NEW_ACCOUNT_HIGH_RISK");

    // 5. NEW_DEVICE_FOREIGN_IP (20.0) + GEO_MISMATCH (25.0) = 45.0
    let mut f5 = clean_features();
    f5.is_new_device = true;
    f5.geo_mismatch = true;
    let (s5, r5) = evaluate_rules(&f5, &settings);
    assert_eq!(s5, 45.0);
    assert!(r5.iter().any(|r| r.code == "NEW_DEVICE_FOREIGN_IP"));

    // 6. DISPOSABLE_EMAIL (20.0)
    let mut f6 = clean_features();
    f6.user_email = "fraud@guerrillamail.com".to_string();
    let (s6, r6) = evaluate_rules(&f6, &settings);
    assert_eq!(s6, 20.0);
    assert_eq!(r6[0].code, "DISPOSABLE_EMAIL");

    // 7. NIGHT_HIGH_TICKET (15.0)
    let mut f7 = clean_features();
    f7.transaction_hour = 4;
    f7.amount_usd = 450.0;
    let (s7, r7) = evaluate_rules(&f7, &settings);
    assert_eq!(s7, 15.0);
    assert_eq!(r7[0].code, "NIGHT_HIGH_TICKET");

    // Disabled rule should not contribute
    let mut custom = UserSettings::default();
    for rule in &mut custom.rules_config {
        if rule.code == "DISPOSABLE_EMAIL" {
            rule.enabled = false;
        }
    }
    let (s_disabled, _) = evaluate_rules(&f6, &custom);
    assert_eq!(s_disabled, 0.0);
}

#[test]
fn scorer_verdicts_critical_override_and_bilingual_reasons() {
    let model = FraudModel::train_from_seed(42, 3000);
    let settings = UserSettings::default();

    // Clean transaction -> APPROVE
    let clean = score_transaction(&model, &clean_features(), &settings);
    assert_eq!(clean.verdict, "APPROVE");
    assert!(clean.risk_score < f64::from(settings.review_threshold));
    assert!(clean.latency_ms >= 0.0);

    // High-risk transaction -> BLOCK with non-empty sorted RU/EN reasons
    let fraud = score_transaction(&model, &high_risk_features(), &settings);
    assert_eq!(fraud.verdict, "BLOCK");
    assert!(fraud.risk_score >= f64::from(settings.block_threshold));
    assert!(!fraud.reasons.is_empty());
    assert!(fraud.reasons.iter().any(|r| r.source == "RULE"));
    assert!(fraud.reasons.iter().any(|r| r.source == "ML"));
    for reason in &fraud.reasons {
        assert!(!reason.title_ru.trim().is_empty());
        assert!(!reason.title_en.trim().is_empty());
        assert!(!reason.description_ru.trim().is_empty());
        assert!(!reason.description_en.trim().is_empty());
    }
    for pair in fraud.reasons.windows(2) {
        assert!(pair[0].impact >= pair[1].impact);
    }

    // Critical override floor: even if ml_weight/rule_weight are low, rule_score >= 75 forces >= block_threshold
    let mut low_weight_settings = UserSettings::default();
    low_weight_settings.ml_weight = 0.05;
    low_weight_settings.rule_weight = 0.05;
    low_weight_settings.block_threshold = 75;
    let override_res = score_transaction(&model, &high_risk_features(), &low_weight_settings);
    assert!(override_res.rule_score >= 75.0);
    assert!(override_res.risk_score >= 75.0);
    assert_eq!(override_res.verdict, "BLOCK");
}

#[test]
fn currency_conversion_rates() {
    assert!((convert_to_usd(100.0, "USD") - 100.0).abs() < 1e-6);
    assert!((convert_to_usd(100.0, "eur") - 108.0).abs() < 1e-6);
    assert!((convert_to_usd(100.0, "GBP") - 127.0).abs() < 1e-6);
    assert!((convert_to_usd(1000.0, "KZT") - 2.1).abs() < 1e-6);
    assert!((convert_to_usd(1000.0, "RUB") - 11.0).abs() < 1e-6);
    assert!((convert_to_usd(1000.0, "KGS") - 11.5).abs() < 1e-6);
}
