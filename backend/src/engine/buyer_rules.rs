use crate::ml::features::{BuyerFeatures, TransactionFeatures};
use crate::models::{AnalyzeBuyerCheckRequest, ReasonItem};

pub fn evaluate_buyer_rules(
    features: &BuyerFeatures,
    req: &AnalyzeBuyerCheckRequest,
) -> (f64, Vec<ReasonItem>) {
    let mut score = 0.0_f64;
    let mut reasons = Vec::new();

    let requires_prepayment = req
        .requires_full_prepayment
        .unwrap_or(features.requires_full_prepayment);
    let refuses_pickup = req.refuses_pickup.unwrap_or(features.refuses_pickup);
    let uses_personal_card = req.uses_personal_card_transfer.unwrap_or(false);
    let review_count = req.review_count.unwrap_or(features.review_count);
    let rating = req.rating.unwrap_or(features.rating);
    let stock_photos = req.stock_photos_suspected.unwrap_or(false);
    let contact_email = req.contact_email.as_deref().unwrap_or("");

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
                "Профилю или домену всего {} дн. — высокий риск однодневной площадки.",
                features.account_age_days.max(0)
            ),
            description_en: format!(
                "Seller profile or domain is only {} days old, matching throwaway-site risk.",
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
            title_ru: "Новый аккаунт или домен".to_string(),
            title_en: "Young Seller Account or Domain".to_string(),
            description_ru: format!(
                "Возраст {} дн. — недостаточно истории подтверждённых сделок.",
                features.account_age_days.max(0)
            ),
            description_en: format!(
                "Age is {} days with limited verified fulfillment history.",
                features.account_age_days.max(0)
            ),
        });
    }

    // 3. PREPAYMENT_AND_NO_PICKUP
    if requires_prepayment && refuses_pickup {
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
    } else if requires_prepayment {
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
    if uses_personal_card {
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
    if review_count < 5 || rating < 3.4 {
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
                review_count, rating
            ),
            description_en: format!(
                "{} reviews with {:.1}/5.0 rating — seller reputation is unverified.",
                review_count, rating
            ),
        });
    }

    // 7. SUSPICIOUS_TARGET_OR_PHOTOS
    if features.suspicious_signals
        || stock_photos
        || TransactionFeatures::is_disposable_email(contact_email)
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
