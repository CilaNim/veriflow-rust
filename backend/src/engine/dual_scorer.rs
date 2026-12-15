use std::cmp::Ordering;
use std::collections::HashSet;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::ml::features::{
    compute_discount_percent, has_suspicious_target_pattern, BuyerFeatures, TransactionFeatures,
};
use crate::ml::model::BuyerFraudModel;
use crate::models::{AnalyzeBuyerCheckRequest, InspectedSiteData, ReasonItem};

use super::buyer_rules::evaluate_buyer_rules;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DualScoreResult {
    pub ml_score: f64,
    pub rule_score: f64,
    pub buyer_risk_score: f64,
    pub seller_risk_score: f64,
    pub risk_score: f64,
    pub trust_score: u8,
    pub verdict: String,
    pub buyer_risks: Vec<ReasonItem>,
    pub seller_risks: Vec<ReasonItem>,
    pub reasons: Vec<ReasonItem>,
    pub recommendations_ru: Vec<String>,
    pub recommendations_en: Vec<String>,
    pub latency_ms: f64,
}

pub fn score_dual_url_check(
    model: &BuyerFraudModel,
    inspected: &InspectedSiteData,
    req: &AnalyzeBuyerCheckRequest,
    community_complaints: u32,
) -> DualScoreResult {
    let start = Instant::now();

    let platform = req
        .platform
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if inspected.platform.is_empty() {
                "website"
            } else {
                inspected.platform.as_str()
            }
        });

    let is_major_marketplace = matches!(
        platform,
        "wildberries" | "ozon" | "kaspi" | "aliexpress"
    );

    let target_url = if !inspected.normalized_url.is_empty() {
        inspected.normalized_url.as_str()
    } else {
        req.target_input.as_str()
    };

    let seller_price = req.seller_price.or(inspected.detected_price);
    let market_price = req.market_price;
    let discount_percent = match (seller_price, market_price) {
        (Some(sp), Some(mp)) => compute_discount_percent(sp, mp),
        _ => 0.0,
    };

    let account_age_days = req
        .account_age_days
        .or(inspected.domain_age_days)
        .unwrap_or_else(|| {
            if is_major_marketplace {
                365
            } else if inspected.fetch_status == "UNREACHABLE" {
                7
            } else {
                45
            }
        });

    let review_count = req
        .review_count
        .or(inspected.detected_reviews)
        .unwrap_or_else(|| {
            if let Some(followers) = inspected.detected_followers {
                ((followers / 60).max(1)).min(500) as u32
            } else if is_major_marketplace {
                85
            } else if inspected.has_legal_entity_signals {
                18
            } else {
                2
            }
        });

    let rating = req
        .rating
        .or(inspected.detected_rating)
        .unwrap_or_else(|| {
            if is_major_marketplace {
                4.7
            } else if inspected.has_buyer_protection_signals && inspected.has_legal_entity_signals
            {
                4.4
            } else if inspected.fetch_status == "UNREACHABLE" {
                2.0
            } else {
                3.5
            }
        });

    let requires_full_prepayment = req
        .requires_full_prepayment
        .unwrap_or(inspected.has_prepayment_signals);

    let refuses_pickup = req
        .refuses_pickup
        .unwrap_or(inspected.has_prepayment_signals && !inspected.has_buyer_protection_signals);

    let uses_personal_card_transfer = req
        .uses_personal_card_transfer
        .unwrap_or(inspected.has_prepayment_signals && !inspected.has_legal_entity_signals);

    let contact_email = req
        .contact_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| inspected.detected_emails.first().map(String::as_str))
        .unwrap_or("");

    let has_suspicious_url =
        has_suspicious_target_pattern(target_url) || has_suspicious_target_pattern(&req.target_input);

    let has_disposable_contact = TransactionFeatures::is_disposable_email(contact_email)
        || inspected
            .detected_emails
            .iter()
            .any(|e| TransactionFeatures::is_disposable_email(e));

    let missing_legal_contacts = inspected.fetch_status == "OK"
        && !inspected.has_legal_entity_signals
        && inspected.detected_emails.is_empty()
        && inspected.detected_phones.is_empty();

    let stock_photos = req.stock_photos_suspected.unwrap_or(false);

    let suspicious_signals = has_suspicious_url
        || !inspected.is_https
        || inspected.fetch_status == "UNREACHABLE"
        || stock_photos
        || has_disposable_contact
        || missing_legal_contacts;

    let features = BuyerFeatures {
        discount_percent,
        account_age_days,
        review_count,
        rating,
        requires_full_prepayment,
        refuses_pickup,
        community_complaints,
        suspicious_signals,
    };

    let ml_pred = model.predict(&features);

    // Build resolved request so evaluate_buyer_rules reflects inspected facts + explicit overrides
    let resolved_req = AnalyzeBuyerCheckRequest {
        target_input: req.target_input.clone(),
        platform: Some(platform.to_string()),
        seller_price,
        market_price,
        currency: req
            .currency
            .clone()
            .or_else(|| inspected.detected_currency.clone()),
        account_age_days: Some(account_age_days),
        review_count: Some(review_count),
        rating: Some(rating),
        requires_full_prepayment: Some(requires_full_prepayment),
        refuses_pickup: Some(refuses_pickup),
        uses_personal_card_transfer: Some(uses_personal_card_transfer),
        stock_photos_suspected: Some(stock_photos),
        contact_email: if contact_email.is_empty() {
            None
        } else {
            Some(contact_email.to_string())
        },
    };

    let (mut buyer_rule_score, mut buyer_risks) = evaluate_buyer_rules(&features, &resolved_req);

    // Add real HTTP / SSL / RDAP / Legal entity site-inspection risks for Buyer
    if !inspected.is_https {
        let impact = 18.0;
        buyer_rule_score += impact;
        buyer_risks.push(ReasonItem {
            code: "NO_HTTPS_ENCRYPTION".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Отсутствует HTTPS-шифрование".to_string(),
            title_en: "Missing HTTPS Encryption".to_string(),
            description_ru: "Сайт работает по незащищённому HTTP; данные карты и формы не защищены TLS."
                .to_string(),
            description_en: "Site operates over unencrypted HTTP; checkout forms lack TLS protection."
                .to_string(),
        });
    }

    if inspected.fetch_status == "UNREACHABLE" {
        let impact = 22.0;
        buyer_rule_score += impact;
        buyer_risks.push(ReasonItem {
            code: "UNREACHABLE_HOST".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Сайт недоступен или не отвечает".to_string(),
            title_en: "Website Unreachable or Offline".to_string(),
            description_ru: "Сервер не ответил или вернул ошибку соединения — типично для однодневных витрин."
                .to_string(),
            description_en: "Target host failed to respond, matching disposable or suspended scam domains."
                .to_string(),
        });
    } else if inspected.fetch_status == "RESTRICTED_BY_SITE" {
        let impact = 6.0;
        buyer_rule_score += impact;
        buyer_risks.push(ReasonItem {
            code: "RESTRICTED_FETCH".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Площадка ограничила авторазбор".to_string(),
            title_en: "Automated Fetch Restricted".to_string(),
            description_ru: "Сайт вернул защиту от ботов (401/403/429); оценка опирается на домен, DNS и RDAP."
                .to_string(),
            description_en: "Target returned bot-protection (401/403/429); scoring relies on domain, DNS, and RDAP."
                .to_string(),
        });
    }

    if has_suspicious_url {
        let impact = 22.0;
        buyer_rule_score += impact;
        buyer_risks.push(ReasonItem {
            code: "SUSPICIOUS_URL_PATTERN".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Признаки фишинга или подмены бренда".to_string(),
            title_en: "Phishing or Brand Typosquatting Signal".to_string(),
            description_ru: "Домен использует рисковую зону, IP-адрес, punycode или имитацию известного бренда."
                .to_string(),
            description_en: "Domain uses a high-risk TLD, raw IP, punycode, or known brand typosquatting."
                .to_string(),
        });
    }

    if missing_legal_contacts && !is_major_marketplace {
        let impact = 16.0;
        buyer_rule_score += impact;
        buyer_risks.push(ReasonItem {
            code: "MISSING_LEGAL_CONTACTS".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Не найдены реквизиты и контакты".to_string(),
            title_en: "Missing Legal Entity & Contacts".to_string(),
            description_ru: "На странице не обнаружены ИНН/ОГРН/ИП, телефон или email поддержки."
                .to_string(),
            description_en: "No company registration, support phone, or contact email was found on the page."
                .to_string(),
        });
    }

    let buyer_rule_clamped = buyer_rule_score.clamp(0.0, 100.0);

    // Attach ML top reasons to buyer_risks (avoid duplicate code if already present)
    for ml_reason in &ml_pred.reasons {
        if !buyer_risks.iter().any(|r| r.code == ml_reason.code) {
            buyer_risks.push(ml_reason.clone());
        }
    }
    buyer_risks.sort_by(|a, b| b.impact.partial_cmp(&a.impact).unwrap_or(Ordering::Equal));

    let raw_buyer_risk = (ml_pred.ml_score * 0.45 + buyer_rule_clamped * 0.55).clamp(0.0, 100.0);
    let buyer_risk_score = if community_complaints >= 2 || buyer_rule_clamped >= 70.0 {
        raw_buyer_risk.max(72.0).min(100.0)
    } else {
        raw_buyer_risk
    };

    // Evaluate Seller / Acquirer / Marketplace Risks
    let (seller_rule_score, mut seller_risks) = evaluate_seller_side_risks(
        inspected,
        platform,
        is_major_marketplace,
        uses_personal_card_transfer,
        has_suspicious_url,
        community_complaints,
        seller_price,
        review_count,
    );
    seller_risks.sort_by(|a, b| b.impact.partial_cmp(&a.impact).unwrap_or(Ordering::Equal));

    let seller_risk_score =
        (seller_rule_score * 0.75 + ml_pred.ml_score * 0.25).clamp(0.0, 100.0);

    let raw_total_risk = (buyer_risk_score * 0.80 + seller_risk_score * 0.20).clamp(0.0, 100.0);
    let risk_score = if community_complaints >= 2 || buyer_rule_clamped >= 70.0 {
        raw_total_risk.max(72.0).min(100.0)
    } else {
        raw_total_risk
    };

    let trust_score = (100.0 - risk_score).round().clamp(0.0, 100.0) as u8;
    let verdict = if trust_score >= 70 {
        "SAFE".to_string()
    } else if trust_score >= 40 {
        "CAUTION".to_string()
    } else {
        "SCAM".to_string()
    };

    let mut reasons = Vec::with_capacity(buyer_risks.len() + seller_risks.len());
    let mut seen_codes = HashSet::new();
    for item in buyer_risks.iter().chain(seller_risks.iter()) {
        if seen_codes.insert(item.code.clone()) {
            reasons.push(item.clone());
        }
    }
    reasons.sort_by(|a, b| b.impact.partial_cmp(&a.impact).unwrap_or(Ordering::Equal));

    let (recommendations_ru, recommendations_en) = build_dual_recommendations(
        inspected,
        &features,
        uses_personal_card_transfer,
        has_suspicious_url,
        &verdict,
    );

    let latency_ms = start.elapsed().as_secs_f64() * 1000.0;

    DualScoreResult {
        ml_score: ml_pred.ml_score,
        rule_score: buyer_rule_clamped,
        buyer_risk_score,
        seller_risk_score,
        risk_score,
        trust_score,
        verdict,
        buyer_risks,
        seller_risks,
        reasons,
        recommendations_ru,
        recommendations_en,
        latency_ms,
    }
}

#[allow(clippy::too_many_arguments)]
fn evaluate_seller_side_risks(
    inspected: &InspectedSiteData,
    platform: &str,
    is_major_marketplace: bool,
    uses_personal_card_transfer: bool,
    has_suspicious_url: bool,
    community_complaints: u32,
    seller_price: Option<f64>,
    review_count: u32,
) -> (f64, Vec<ReasonItem>) {
    let mut score = 0.0_f64;
    let mut risks = Vec::new();

    if matches!(platform, "instagram" | "telegram" | "lalafo") || inspected.has_prepayment_signals
    {
        let impact = 22.0;
        score += impact;
        risks.push(ReasonItem {
            code: "SELLER_CHARGEBACK_EXPOSURE".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Высокий риск споров и чарджбэков".to_string(),
            title_en: "Elevated Chargeback & Dispute Exposure".to_string(),
            description_ru: "Канал продаж не обеспечивает встроенного эскроу и арбитража по доставке."
                .to_string(),
            description_en: "Sales channel lacks built-in escrow and delivery dispute arbitration."
                .to_string(),
        });
    }

    if uses_personal_card_transfer
        || (!inspected.has_buyer_protection_signals
            && !inspected.has_legal_entity_signals
            && !is_major_marketplace)
    {
        let impact = 20.0;
        score += impact;
        risks.push(ReasonItem {
            code: "SELLER_UNVERIFIED_ACQUIRING".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Риск блокировки эквайринга (без KYC/3-DS)".to_string(),
            title_en: "Unverified Checkout / Acquiring Risk".to_string(),
            description_ru: "Отсутствуют признаки официального эквайринга, оферты и политики возврата — высокий риск фрод-холда."
                .to_string(),
            description_en: "No official payment gateway, public offer, or refund policy detected, raising acquiring hold risk."
                .to_string(),
        });
    }

    if let Some(ref cc) = inspected.server_country {
        if !matches!(cc.as_str(), "KG" | "KZ" | "RU" | "LOCAL" | "UN" | "") {
            let impact = 16.0;
            score += impact;
            risks.push(ReasonItem {
                code: "SELLER_CROSS_BORDER_HOSTING".to_string(),
                source: "RULE".to_string(),
                impact,
                title_ru: "Трансграничное размещение сервера".to_string(),
                title_en: "Cross-Border Server Jurisdiction".to_string(),
                description_ru: format!(
                    "Сервер площадки расположен в стране {} — эквайеры повышают порог антифрод-проверки.",
                    cc
                ),
                description_en: format!(
                    "Storefront infrastructure is hosted in {} — payment gateways apply stricter cross-border checks.",
                    cc
                ),
            });
        }
    }

    if community_complaints >= 1 || has_suspicious_url || !inspected.is_https {
        let impact = 24.0;
        score += impact;
        risks.push(ReasonItem {
            code: "SELLER_GATEWAY_BLACKLIST_RISK".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Риск попадания в стоп-лист платёжных шлюзов".to_string(),
            title_en: "Payment Gateway Stop-List Risk".to_string(),
            description_ru: "Жалобы, отсутствие HTTPS или фишинговые маркеры домена ведут к автоматической блокировке мерчанта."
                .to_string(),
            description_en: "Buyer complaints, missing HTTPS, or suspicious domain markers trigger automated merchant blocks."
                .to_string(),
        });
    }

    if review_count < 15 || seller_price.unwrap_or(0.0) >= 350.0 {
        let impact = 14.0;
        score += impact;
        risks.push(ReasonItem {
            code: "SELLER_FRIENDLY_FRAUD".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Риск возвратного фрода (Friendly Fraud)".to_string(),
            title_en: "Friendly Fraud & Return Abuse Risk".to_string(),
            description_ru: "Мало публичных отзывов или высокий чек усложняют доказательную базу продавца при оспаривании."
                .to_string(),
            description_en: "Thin public review history or high ticket size complicates representment in customer disputes."
                .to_string(),
        });
    }

    if risks.is_empty() {
        let impact = 6.0;
        score += impact;
        risks.push(ReasonItem {
            code: "SELLER_STANDARD_MONITORING".to_string(),
            source: "RULE".to_string(),
            impact,
            title_ru: "Базовый операционный риск площадки".to_string(),
            title_en: "Baseline Marketplace Operational Risk".to_string(),
            description_ru: "Площадка работает в стандартном защищённом контуре; рекомендован регулярный мониторинг возвратов."
                .to_string(),
            description_en: "Storefront operates under standard checkout protection; routine return monitoring applies."
                .to_string(),
        });
    }

    (score.clamp(0.0, 100.0), risks)
}

fn build_dual_recommendations(
    inspected: &InspectedSiteData,
    features: &BuyerFeatures,
    uses_personal_card: bool,
    has_suspicious_url: bool,
    verdict: &str,
) -> (Vec<String>, Vec<String>) {
    let mut ru = Vec::new();
    let mut en = Vec::new();

    if features.community_complaints >= 1 {
        ru.push("Не переводите средства этому продавцу — в базе VeriFlow уже есть подтверждённые жалобы.".to_string());
        en.push("Do not send funds to this seller — VeriFlow already holds confirmed scam complaints.".to_string());
    }
    if !inspected.is_https {
        ru.push("Не вводите данные карты на странице без HTTPS-шифрования.".to_string());
        en.push("Never enter card credentials on a page lacking HTTPS encryption.".to_string());
    }
    if has_suspicious_url {
        ru.push("Проверьте домен на опечатки (тайпосквоттинг) и откройте официальный сайт вручную.".to_string());
        en.push("Inspect the domain for typosquatting and navigate to the official retailer manually.".to_string());
    }
    if uses_personal_card {
        ru.push("Откажитесь от прямого перевода на карту физлица; используйте защищённый эквайринг площадки или наложенный платёж.".to_string());
        en.push("Avoid direct P2P card transfers; use official platform escrow or cash-on-delivery.".to_string());
    }
    if inspected.fetch_status == "UNREACHABLE" {
        ru.push("Ресурс не отвечает по сети — отложите покупку до подтверждения подлинности магазина.".to_string());
        en.push("The host is unreachable — hold off on payment until store authenticity is verified.".to_string());
    }

    if ru.is_empty() {
        if verdict == "SAFE" {
            ru.push("Технические и поведенческие риски низкие. Оплачивайте через защищённую кассу площадки и сохраняйте чек.".to_string());
            en.push("Technical and behavioral risks are low. Complete payment through official checkout and retain your receipt.".to_string());
        } else {
            ru.push("Перед оплатой запросите юридические реквизиты продавца, условия возврата и подтверждение наличия товара.".to_string());
            en.push("Request company details, return policy, and live item verification before paying.".to_string());
        }
    }

    (ru, en)
}
