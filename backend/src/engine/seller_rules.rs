use crate::ml::features::TransactionFeatures;
use crate::models::{ReasonItem, RuleConfig, UserSettings};

struct RuleSpec {
    code: &'static str,
    default_weight: f64,
    name_ru: &'static str,
    name_en: &'static str,
    desc_ru: &'static str,
    desc_en: &'static str,
}

const RULE_SPECS: &[RuleSpec] = &[
    RuleSpec {
        code: "GEO_MISMATCH",
        default_weight: 25.0,
        name_ru: "Несовпадение ГЕО (карта / IP)",
        name_en: "Card & IP Geo Mismatch",
        desc_ru: "Страна выпуска карты не совпадает со страной IP-адреса плательщика.",
        desc_en: "Card issuer country differs from the transaction IP geolocation.",
    },
    RuleSpec {
        code: "VELOCITY_SPIKE",
        default_weight: 35.0,
        name_ru: "Всплеск частоты операций (10 мин)",
        name_en: "10-Minute Velocity Spike",
        desc_ru: "Две и более транзакции за 10 минут; от 4 попыток добавляется +15 баллов.",
        desc_en: "Two or more transactions in 10 minutes; 4+ attempts add a +15 point penalty.",
    },
    RuleSpec {
        code: "HIGH_AMOUNT_ANOMALY",
        default_weight: 25.0,
        name_ru: "Крупная сумма операции",
        name_en: "High-Amount Anomaly",
        desc_ru: "Сумма транзакции достигла или превысила порог $1,200.",
        desc_en: "Transaction amount meets or exceeds the $1,200 high-value threshold.",
    },
    RuleSpec {
        code: "NEW_ACCOUNT_HIGH_RISK",
        default_weight: 20.0,
        name_ru: "Новый аккаунт в рисковой категории",
        name_en: "New Account in High-Risk Category",
        desc_ru: "Учётная запись младше 7 дней оплачивает высокорисковую категорию MCC.",
        desc_en: "Account aged 7 days or less purchasing in a high-risk merchant category.",
    },
    RuleSpec {
        code: "NEW_DEVICE_FOREIGN_IP",
        default_weight: 20.0,
        name_ru: "Новое устройство и зарубежный IP",
        name_en: "New Device with Foreign IP",
        desc_ru: "Платёж с нового устройства сопровождается несовпадением ГЕО.",
        desc_en: "Checkout initiated from an unrecognized device alongside a geo mismatch.",
    },
    RuleSpec {
        code: "DISPOSABLE_EMAIL",
        default_weight: 20.0,
        name_ru: "Одноразовый почтовый домен",
        name_en: "Disposable Email Provider",
        desc_ru: "Email покупателя зарегистрирован на сервисе временной почты.",
        desc_en: "Customer email belongs to a known disposable or temporary mail domain.",
    },
    RuleSpec {
        code: "NIGHT_HIGH_TICKET",
        default_weight: 15.0,
        name_ru: "Ночной высокочековый платёж",
        name_en: "Overnight High-Ticket Purchase",
        desc_ru: "Транзакция на сумму от $400 проведена в ночной интервал 00:00–05:59 UTC.",
        desc_en: "Purchase of $400 or more executed during overnight hours (00:00-05:59 UTC).",
    },
];

pub fn default_rules() -> Vec<RuleConfig> {
    RULE_SPECS
        .iter()
        .map(|spec| RuleConfig {
            code: spec.code.to_string(),
            enabled: true,
            weight: spec.default_weight,
            name_ru: spec.name_ru.to_string(),
            name_en: spec.name_en.to_string(),
            desc_ru: spec.desc_ru.to_string(),
            desc_en: spec.desc_en.to_string(),
        })
        .collect()
}

pub fn evaluate_rules(features: &TransactionFeatures, settings: &UserSettings) -> (f64, Vec<ReasonItem>) {
    let mut total_score = 0.0_f64;
    let mut reasons = Vec::new();

    for spec in RULE_SPECS {
        let (enabled, weight) = resolve_rule_config(spec, &settings.rules_config);
        if !enabled || weight <= 0.0 {
            continue;
        }

        let triggered = match spec.code {
            "GEO_MISMATCH" => features.geo_mismatch,
            "VELOCITY_SPIKE" => features.velocity_10m >= 2,
            "HIGH_AMOUNT_ANOMALY" => features.amount_usd >= 1200.0,
            "NEW_ACCOUNT_HIGH_RISK" => {
                features.account_age_days <= 7
                    && TransactionFeatures::is_high_risk_category(&features.merchant_category)
            }
            "NEW_DEVICE_FOREIGN_IP" => features.is_new_device && features.geo_mismatch,
            "DISPOSABLE_EMAIL" => TransactionFeatures::is_disposable_email(&features.user_email),
            "NIGHT_HIGH_TICKET" => features.transaction_hour <= 5 && features.amount_usd >= 400.0,
            _ => false,
        };

        if !triggered {
            continue;
        }

        let mut impact = weight;
        if spec.code == "VELOCITY_SPIKE" && features.velocity_10m >= 4 {
            impact += 15.0;
        }

        total_score += impact;
        reasons.push(build_rule_reason(spec, features, impact));
    }

    (total_score.clamp(0.0, 100.0), reasons)
}

fn resolve_rule_config(spec: &RuleSpec, rules_config: &[RuleConfig]) -> (bool, f64) {
    if let Some(cfg) = rules_config.iter().find(|r| r.code == spec.code) {
        let w = if cfg.weight.is_finite() {
            cfg.weight.max(0.0)
        } else {
            spec.default_weight
        };
        (cfg.enabled, w)
    } else {
        (true, spec.default_weight)
    }
}

fn build_rule_reason(
    spec: &RuleSpec,
    features: &TransactionFeatures,
    impact: f64,
) -> ReasonItem {
    let (description_ru, description_en) = match spec.code {
        "VELOCITY_SPIKE" => {
            if features.velocity_10m >= 4 {
                (
                    format!(
                        "{} операций за 10 минут (критический всплеск: базовый вес + 15.0).",
                        features.velocity_10m
                    ),
                    format!(
                        "{} transactions in 10 minutes (critical burst: base weight + 15.0).",
                        features.velocity_10m
                    ),
                )
            } else {
                (
                    format!("{} операций за последние 10 минут.", features.velocity_10m),
                    format!("{} transactions in the last 10 minutes.", features.velocity_10m),
                )
            }
        }
        "HIGH_AMOUNT_ANOMALY" => (
            format!(
                "Сумма ${:.2} превышает порог повышенного контроля ($1,200).",
                features.amount_usd
            ),
            format!(
                "Amount of ${:.2} exceeds the $1,200 high-value threshold.",
                features.amount_usd
            ),
        ),
        "NEW_ACCOUNT_HIGH_RISK" => (
            format!(
                "Возраст аккаунта {} дн., категория «{}» относится к высокорисковым.",
                features.account_age_days.max(0),
                features.merchant_category
            ),
            format!(
                "Account age is {} days in high-risk category \"{}\".",
                features.account_age_days.max(0),
                features.merchant_category
            ),
        ),
        "NIGHT_HIGH_TICKET" => (
            format!(
                "Ночной платёж в {:02}:00 UTC на сумму ${:.2}.",
                features.transaction_hour, features.amount_usd
            ),
            format!(
                "Overnight transaction at {:02}:00 UTC for ${:.2}.",
                features.transaction_hour, features.amount_usd
            ),
        ),
        _ => (spec.desc_ru.to_string(), spec.desc_en.to_string()),
    };

    ReasonItem {
        code: spec.code.to_string(),
        source: "RULE".to_string(),
        impact,
        title_ru: spec.name_ru.to_string(),
        title_en: spec.name_en.to_string(),
        description_ru,
        description_en,
    }
}
