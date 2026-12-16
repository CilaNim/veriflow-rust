use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::config::Config;
use crate::models::ReasonItem;

const GEMINI_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_BASE64_LEN: usize = 4_000_000;

#[derive(Clone, Debug, Default)]
pub struct AiEvidenceResult {
    pub used_llm: bool,
    pub risk_score: f64,
    pub summary_ru: String,
    pub summary_en: String,
    pub red_flags: Vec<String>,
    pub reasons: Vec<ReasonItem>,
    pub detected_prepayment: bool,
    pub detected_personal_card: bool,
    pub detected_refuses_pickup: bool,
    pub detected_fake_engagement: bool,
    pub detected_price_dump: bool,
}

#[derive(Deserialize)]
struct GeminiResponsePayload {
    #[serde(default)]
    risk_score: f64,
    #[serde(default)]
    summary_ru: String,
    #[serde(default)]
    summary_en: String,
    #[serde(default)]
    red_flags: Vec<String>,
    #[serde(default)]
    detected_prepayment: bool,
    #[serde(default)]
    detected_personal_card: bool,
    #[serde(default)]
    detected_refuses_pickup: bool,
    #[serde(default)]
    detected_fake_engagement: bool,
    #[serde(default)]
    detected_price_dump: bool,
}

pub async fn analyze_evidence(
    http: &reqwest::Client,
    config: &Config,
    target_url: &str,
    platform: &str,
    evidence_text: Option<&str>,
    screenshot_base64: Option<&str>,
    screenshot_mime: Option<&str>,
) -> Option<AiEvidenceResult> {
    let text_clean = evidence_text.map(str::trim).unwrap_or("");
    let b64_clean = screenshot_base64
        .map(str::trim)
        .map(strip_data_url_prefix)
        .unwrap_or("");

    if text_clean.is_empty() && b64_clean.is_empty() {
        return None;
    }

    let has_screenshot = !b64_clean.is_empty();
    if b64_clean.len() > MAX_BASE64_LEN {
        let mut res = analyze_evidence_heuristics(text_clean, has_screenshot);
        res.summary_ru =
            "Скриншот превышает лимит 3 МБ; выполнен эвристический разбор текста.".to_string();
        res.summary_en =
            "Screenshot exceeds 3 MB limit; heuristic text analysis completed.".to_string();
        return Some(res);
    }

    if let Some(ref api_key) = config.gemini_api_key {
        match call_gemini_vision(
            http,
            api_key,
            &config.gemini_model,
            target_url,
            platform,
            text_clean,
            b64_clean,
            screenshot_mime.unwrap_or("image/jpeg"),
        )
        .await
        {
            Ok(llm_res) => return Some(llm_res),
            Err(err_msg) => {
                tracing::warn!(error = %err_msg, "Gemini Vision call failed, falling back to heuristics");
                let mut res = analyze_evidence_heuristics(text_clean, has_screenshot);
                res.summary_ru = format!(
                    "Vision API не ответил ({err_msg}); выполнен локальный разбор текста."
                );
                res.summary_en = format!(
                    "Vision API unavailable ({err_msg}); local text heuristics completed."
                );
                return Some(res);
            }
        }
    }

    Some(analyze_evidence_heuristics(text_clean, has_screenshot))
}

fn strip_data_url_prefix(raw: &str) -> &str {
    if let Some((_, payload)) = raw.split_once(";base64,") {
        payload.trim()
    } else {
        raw
    }
}

pub fn gemini_endpoint_for_key(api_key: &str, model: &str) -> String {
    if api_key.trim().starts_with("AQ.") {
        format!(
            "https://aiplatform.googleapis.com/v1/publishers/google/models/{model}:generateContent"
        )
    } else {
        format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
        )
    }
}

#[allow(clippy::too_many_arguments)]
async fn call_gemini_vision(
    http: &reqwest::Client,
    api_key: &str,
    model: &str,
    target_url: &str,
    platform: &str,
    evidence_text: &str,
    screenshot_b64: &str,
    screenshot_mime: &str,
) -> Result<AiEvidenceResult, String> {
    let compact_text: String = evidence_text.chars().take(1500).collect();
    let prompt = format!(
        "VeriFlow Anti-Fraud check. Target: {target_url} ({platform}). Text:\n{compact_text}\n\n\
Return strict JSON: {{\"risk_score\":0-100,\"summary_ru\":\"short RU\",\"summary_en\":\"short EN\",\"red_flags\":[\"RU flags\"],\"detected_prepayment\":bool,\"detected_personal_card\":bool,\"detected_refuses_pickup\":bool,\"detected_fake_engagement\":bool,\"detected_price_dump\":bool}}"
    );

    let mut parts = vec![json!({ "text": prompt })];
    if !screenshot_b64.is_empty() {
        let mime = if screenshot_mime.starts_with("image/") {
            screenshot_mime
        } else {
            "image/jpeg"
        };
        parts.push(json!({
            "inlineData": {
                "mimeType": mime,
                "data": screenshot_b64
            }
        }));
    }

    let body = json!({
        "contents": [{ "role": "user", "parts": parts }],
        "generationConfig": {
            "temperature": 0.1,
            "maxOutputTokens": 360,
            "responseMimeType": "application/json"
        }
    });

    let mut candidates = vec![model.to_string()];
    for fallback in ["gemini-2.0-flash-lite", "gemini-2.5-flash"] {
        if !candidates.iter().any(|m| m == fallback) {
            candidates.push(fallback.to_string());
        }
    }

    let clean_key = api_key.trim();
    let mut last_err = String::from("unknown error");

    for cand_model in candidates {
        let base_ep = gemini_endpoint_for_key(clean_key, &cand_model);
        let url_with_key = format!("{base_ep}?key={clean_key}");

        let resp = match http
            .post(&url_with_key)
            .header("x-goog-api-key", clean_key)
            .timeout(GEMINI_TIMEOUT)
            .json(&body)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("network: {e}");
                continue;
            }
        };

        let status = resp.status();
        if status.as_u16() == 404 {
            last_err = format!("HTTP 404 for {cand_model}");
            continue;
        }
        if !status.is_success() {
            let err_body = resp.text().await.unwrap_or_default();
            let short_err: String = err_body.chars().take(120).collect();
            return Err(format!("HTTP {}: {short_err}", status.as_u16()));
        }

        let root: Value = resp
            .json()
            .await
            .map_err(|e| format!("invalid JSON: {e}"))?;
        let raw_text = root
            .get("candidates")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|parts| {
                parts
                    .iter()
                    .find_map(|p| p.get("text").and_then(|t| t.as_str()))
            })
            .ok_or_else(|| "empty candidates in response".to_string())?;

        let cleaned = raw_text
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let parsed: GeminiResponsePayload = serde_json::from_str(cleaned)
            .map_err(|e| format!("JSON schema parse error: {e}"))?;
        let risk_score = parsed.risk_score.clamp(0.0, 100.0);

        let mut reasons = Vec::new();
        for (idx, flag) in parsed.red_flags.iter().take(5).enumerate() {
            let clean_flag = flag.trim();
            if clean_flag.is_empty() {
                continue;
            }
            reasons.push(ReasonItem {
                code: format!("AI_VISION_FLAG_{}", idx + 1),
                source: "AI".to_string(),
                impact: (risk_score / (parsed.red_flags.len().max(1) as f64)).clamp(8.0, 35.0),
                title_ru: clean_flag.to_string(),
                title_en: clean_flag.to_string(),
                description_ru: "Выявлено AI-анализом скриншота и переписки продавца.".to_string(),
                description_en: "Detected by AI Vision analysis of seller screenshot/chat."
                    .to_string(),
            });
        }

        return Ok(AiEvidenceResult {
            used_llm: true,
            risk_score,
            summary_ru: if parsed.summary_ru.trim().is_empty() {
                "AI-разбор скриншота/переписки завершён.".to_string()
            } else {
                parsed.summary_ru
            },
            summary_en: if parsed.summary_en.trim().is_empty() {
                "AI screenshot/chat inspection completed.".to_string()
            } else {
                parsed.summary_en
            },
            red_flags: parsed.red_flags,
            reasons,
            detected_prepayment: parsed.detected_prepayment,
            detected_personal_card: parsed.detected_personal_card,
            detected_refuses_pickup: parsed.detected_refuses_pickup,
            detected_fake_engagement: parsed.detected_fake_engagement,
            detected_price_dump: parsed.detected_price_dump,
        });
    }

    Err(last_err)
}

pub fn analyze_evidence_heuristics(evidence_text: &str, has_screenshot: bool) -> AiEvidenceResult {
    let lower = evidence_text.trim().to_lowercase();
    let mut score = 0.0_f64;
    let mut red_flags = Vec::new();
    let mut reasons = Vec::new();

    let mut detected_prepayment = false;
    let mut detected_personal_card = false;
    let mut detected_refuses_pickup = false;
    let mut detected_fake_engagement = false;
    let mut detected_price_dump = false;

    let urgency_markers = [
        "срочно",
        "последний",
        "бронь только после оплаты",
        "прямо сейчас",
        "акция до вечера",
        "urgent",
        "last item",
        "only today",
    ];
    if urgency_markers.iter().any(|m| lower.contains(m)) {
        let imp = 16.0;
        score += imp;
        let msg = "Искусственное давление и срочность («только сейчас / бронь после оплаты»)";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_URGENCY_PRESSURE".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Artificial urgency & payment pressure".to_string(),
            description_ru: "Мошенники торопят с переводом, чтобы покупатель не проверил репутацию."
                .to_string(),
            description_en: "Scammers rush buyers so they skip seller verification.".to_string(),
        });
    }

    let prepay_markers = [
        "100% предоплата",
        "полная предоплата",
        "оплата сразу",
        "сначала оплата",
        "предоплата 50%",
        "только по предоплате",
        "full prepayment",
    ];
    if prepay_markers.iter().any(|m| lower.contains(m)) {
        detected_prepayment = true;
        let imp = 24.0;
        score += imp;
        let msg = "Требование предоплаты до получения или осмотра товара";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_PREPAYMENT_DEMAND".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Upfront prepayment demanded in chat".to_string(),
            description_ru: "В переписке зафиксировано требование денег до отправки/осмотра."
                .to_string(),
            description_en: "Chat text demands upfront payment before shipment or inspection."
                .to_string(),
        });
    }

    let p2p_markers = [
        "на карту",
        "перевод на карту",
        "mbank",
        "мбанк",
        "о!деньги",
        "odengi",
        "элсом",
        "elsom",
        "kaspi gold",
        "сбер по номеру",
        "на номер телефона",
        "реквизиты карты",
    ];
    if p2p_markers.iter().any(|m| lower.contains(m)) {
        detected_personal_card = true;
        let imp = 22.0;
        score += imp;
        let msg = "Оплата переводом на личную карту / кошелёк (P2P без чека)";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_PERSONAL_CARD_P2P".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Personal P2P card/wallet transfer in chat".to_string(),
            description_ru: "При переводе на карту физлица или кошелёк нет чарджбэка и защиты сделки."
                .to_string(),
            description_en: "P2P transfers to personal cards/wallets cannot be charged back."
                .to_string(),
        });
    }

    let no_pickup_markers = [
        "самовывоза нет",
        "без самовывоза",
        "только доставка",
        "наложенного нет",
        "оплата при получении нет",
        "склад в другом городе",
        "личной встречи нет",
        "no pickup",
    ];
    if no_pickup_markers.iter().any(|m| lower.contains(m)) {
        detected_refuses_pickup = true;
        let imp = 20.0;
        score += imp;
        let msg = "Отказ от самовывоза и личной проверки товара";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_REFUSES_PICKUP".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Refusal of local pickup / inspection".to_string(),
            description_ru: "Продавец исключает встречу, наложенный платёж и проверку товара."
                .to_string(),
            description_en: "Seller refuses local pickup, inspection, or cash-on-delivery."
                .to_string(),
        });
    }

    let phishing_markers = [
        "код из смс",
        "cvv",
        "свв",
        "перейдите по ссылке для оплаты",
        "безопасная сделка по ссылке",
        "оформить доставку по ссылке",
        "баланс карты",
    ];
    if phishing_markers.iter().any(|m| lower.contains(m)) {
        let imp = 45.0;
        score += imp;
        let msg = "КРИТИЧНО: фишинг карты (запрос CVV/SMS или левая ссылка оплаты)";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_CARD_PHISHING".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "CRITICAL: Card phishing / off-platform payment link".to_string(),
            description_ru: "Явная схема кражи данных карты или ввода CVV/SMS-кода.".to_string(),
            description_en: "Explicit card-stealing pattern (CVV/SMS code or spoofed checkout link)."
                .to_string(),
        });
    }

    let bait_markers = [
        "конфискат",
        "таможенный конфискат",
        "скидка 70",
        "скидка 80",
        "оригинал за 30%",
        "закрытие склада",
        "люкс копия",
    ];
    if bait_markers.iter().any(|m| lower.contains(m)) {
        detected_price_dump = true;
        let imp = 20.0;
        score += imp;
        let msg = "Приманка нереальной выгодой («конфискат / -70%»)";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_PRICE_BAIT".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Unrealistic bait discount / customs story".to_string(),
            description_ru: "Легенды про конфискат и скидки 70-80% типичны для фейковых витрин."
                .to_string(),
            description_en: "Customs clearance or -70% bait stories signal non-delivery scams."
                .to_string(),
        });
    }

    let engagement_markers = [
        "комментарии закрыты",
        "закрытые комментарии",
        "накрученные",
        "нет отзывов",
        "отзывы отключены",
    ];
    if engagement_markers.iter().any(|m| lower.contains(m)) {
        detected_fake_engagement = true;
        let imp = 18.0;
        score += imp;
        let msg = "Закрытые комментарии или признаки накрутки";
        red_flags.push(msg.to_string());
        reasons.push(ReasonItem {
            code: "AI_FAKE_ENGAGEMENT".to_string(),
            source: "AI".to_string(),
            impact: imp,
            title_ru: msg.to_string(),
            title_en: "Disabled comments or fake engagement".to_string(),
            description_ru: "Ограничение комментариев мешает пострадавшим предупреждать других."
                .to_string(),
            description_en: "Closed comments prevent defrauded buyers from warning others."
                .to_string(),
        });
    }

    let clamped = score.clamp(0.0, 100.0);
    let (summary_ru, summary_en) = if red_flags.is_empty() {
        if has_screenshot {
            (
                "Скриншот получен. Для глубокого Vision-анализа картинки задайте GEMINI_API_KEY на Render; в тексте критических угроз не найдено.".to_string(),
                "Screenshot received. Set GEMINI_API_KEY on Render for full Vision inspection; no critical red flags found in text.".to_string(),
            )
        } else {
            (
                "В переданном тексте явных скам-фраз не найдено, но проверяйте реквизиты перед оплатой.".to_string(),
                "No explicit scam phrases found in text, but still verify merchant details before paying.".to_string(),
            )
        }
    } else if has_screenshot {
        (
            format!(
                "Обнаружено {} тревожных признаков в данных сделки (текст + контекст скриншота).",
                red_flags.len()
            ),
            format!(
                "Detected {} risk flags in deal evidence (text + screenshot context).",
                red_flags.len()
            ),
        )
    } else {
        (
            format!(
                "В переписке/описании выявлено {} признаков мошенничества.",
                red_flags.len()
            ),
            format!(
                "Detected {} fraud indicators in seller text/chat.",
                red_flags.len()
            ),
        )
    };

    AiEvidenceResult {
        used_llm: false,
        risk_score: clamped,
        summary_ru,
        summary_en,
        red_flags,
        reasons,
        detected_prepayment,
        detected_personal_card,
        detected_refuses_pickup,
        detected_fake_engagement,
        detected_price_dump,
    }
}
