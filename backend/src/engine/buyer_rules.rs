use crate::ml::features::{BuyerFeatures, TransactionFeatures};
use crate::models::{AnalyzeBuyerCheckRequest, ReasonItem};

pub fn evaluate_buyer_rules(
    features: &BuyerFeatures,
    req: &AnalyzeBuyerCheckRequest,
) -> (f64, Vec<ReasonItem>) {
    let mut score = 0.0_f64;
    let mut reasons = Vec::new();

    // 1. PRICE_ANOMALY
    if features.discount_percent >= 60.0 {
        let impact = 34.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "PRICE_ANOMALY".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Аномально низкая цена".to_string(),
            title_en: "Extreme Price Anomaly".to_string(),
            description_ru: format!(
                "Цена ниже рыночной на {:.0}% — типичный признак фейкового предложения.",
                features.discount_percent
            ),
            description_en: format!(
                "Price is {:.0}% below market value, a classic bait-listing pattern.",
                features.discount_percent
            ),
        });
    } else if features.discount_percent >= 40.0 {
        let impact = 22.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "PRICE_ANOMALY".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Подозрительная скидка".to_string(),
            title_en: "Suspicious Discount".to_string(),
            description_ru: format!(
                "Скидка {:.0}% от средней цены по рынку требует дополнительной проверки.",
                features.discount_percent
            ),
            description_en: format!(
                "Discount of {:.0}% below market price warrants closer verification.",
                features.discount_percent
            ),
        });
    }

    // 2. FRESH_SELLER_ACCOUNT
    if features.account_age_days <= 7 {
        let impact = 28.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "FRESH_SELLER_ACCOUNT".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Только что созданный профиль".to_string(),
            title_en: "Newly Created Seller Account".to_string(),
            description_ru: format!(
                "Профилю продавца всего {} дн. — высокий риск однодневного аккаунта.",
                features.account_age_days.max(0)
            ),
            description_en: format!(
                "Seller profile is only {} days old, matching throwaway-account risk.",
                features.account_age_days.max(0)
            ),
        });
    } else if features.account_age_days <= 30 {
        let impact = 20.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "FRESH_SELLER_ACCOUNT".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Новый аккаунт продавца".to_string(),
            title_en: "Young Seller Account".to_string(),
            description_ru: format!(
                "Возраст аккаунта {} дн. — недостаточно истории подтверждённых сделок.",
                features.account_age_days.max(0)
            ),
            description_en: format!(
                "Account age is {} days with limited verified fulfillment history.",
                features.account_age_days.max(0)
            ),
        });
    }

    // 3. PREPAYMENT_AND_NO_PICKUP
    if req.requires_full_prepayment && req.refuses_pickup {
        let impact = 25.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "PREPAYMENT_AND_NO_PICKUP".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "100% предоплата без самовывоза".to_string(),
            title_en: "Full Prepayment & No Pickup".to_string(),
            description_ru:
                "Продавец требует полную предоплату и отказывает в личной встрече или самовывозе."
                    .to_string(),
            description_en:
                "Seller demands 100% upfront payment while refusing local pickup or inspection."
                    .to_string(),
        });
    } else if req.requires_full_prepayment {
        let impact = 10.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "PREPAYMENT_AND_NO_PICKUP".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Требование полной предоплаты".to_string(),
            title_en: "Full Prepayment Required".to_string(),
            description_ru: "Оплата 100% заранее повышает риск при отсутствии защиты сделки."
                .to_string(),
            description_en: "100% upfront payment increases risk without buyer escrow protection."
                .to_string(),
        });
    }

    // 4. PERSONAL_CARD_TRANSFER
    if req.uses_personal_card_transfer {
        let impact = 20.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "PERSONAL_CARD_TRANSFER".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Перевод на личную карту".to_string(),
            title_en: "Personal Card P2P Transfer".to_string(),
            description_ru:
                "Оплата переводом на карту физлица лишает покупателя чарджбэка и чека."
                    .to_string(),
            description_en:
                "Direct P2P transfer to a personal card removes chargeback and receipt protection."
                    .to_string(),
        });
    }

    // 5. COMMUNITY_COMPLAINTS
    if features.community_complaints >= 1 {
        let bonus = ((features.community_complaints as f64) * 8.0).min(25.0);
        let impact = 20.0 + bonus;
        score += impact;
        reasons.push(ReasonItem {
            code: "COMMUNITY_COMPLAINTS".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Жалобы покупателей в базе VeriFlow".to_string(),
            title_en: "VeriFlow Community Scam Reports".to_string(),
            description_ru: format!(
                "Другие пользователи уже отправляли жалобы на этого продавца ({} шт.).",
                features.community_complaints
            ),
            description_en: format!(
                "Other buyers have already reported this seller ({} scam complaints).",
                features.community_complaints
            ),
        });
    }

    // 6. LOW_OR_EMPTY_REVIEWS
    if req.review_count < 5 || req.rating < 3.4 {
        let impact = 15.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "LOW_OR_EMPTY_REVIEWS".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Мало отзывов или низкий рейтинг".to_string(),
            title_en: "Low Rating or Missing Reviews".to_string(),
            description_ru: format!(
                "Отзывов: {}, рейтинг: {:.1}/5.0 — репутация продавца не подтверждена.",
                req.review_count, req.rating
            ),
            description_en: format!(
                "{} reviews with {:.1}/5.0 rating — seller reputation is unverified.",
                req.review_count, req.rating
            ),
        });
    }

    // 7. SUSPICIOUS_TARGET_OR_PHOTOS
    if features.suspicious_signals
        || req.stock_photos_suspected
        || TransactionFeatures::is_disposable_email(&req.contact_email)
    {
        let impact = 18.0;
        score += impact;
        reasons.push(ReasonItem {
            code: "SUSPICIOUS_TARGET_OR_PHOTOS".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Подозрительный домен, почта или фото".to_string(),
            title_en: "Suspicious Domain, Email, or Photos".to_string(),
            description_ru:
                "Найдены признаки фишингового URL/домена, одноразового email или чужих фото товара."
                    .to_string(),
            description_en:
                "Detected risky domain/URL pattern, disposable contact email, or suspected stock photos."
                    .to_string(),
        });
    }

    (score.clamp(0.0, 100.0), reasons)
}
