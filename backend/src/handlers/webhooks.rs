use std::net::IpAddr;
use std::time::{Duration, Instant};

use axum::{
    extract::State,
    http::HeaderMap,
    Json,
};
use chrono::{Timelike, Utc};
use serde_json::json;
use url::Url;
use uuid::Uuid;

use crate::{
    engine::scorer::{convert_to_usd, score_transaction},
    error::AppError,
    firebase::auth::AuthUser,
    handlers::settings::load_settings_or_default,
    ml::features::TransactionFeatures,
    models::{
        default_merchant_api_key, default_webhook_secret, AnalyzeTransactionRequest,
        RotateApiKeyResponse, TestWebhookRequest, TestWebhookResponse, TransactionRecord,
        UserSettings,
    },
    AppState, MerchantKeyRecord,
};

const WEBHOOK_TIMEOUT: Duration = Duration::from_secs(5);

pub fn validate_webhook_url(raw: &str) -> Result<Url, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest("Webhook URL is required".into()));
    }
    let parsed = Url::parse(trimmed)
        .map_err(|e| AppError::BadRequest(format!("Invalid webhook URL: {e}")))?;

    if !matches!(parsed.scheme(), "https" | "http") {
        return Err(AppError::BadRequest(
            "Webhook URL must use http or https".into(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::BadRequest("Webhook URL must include a host".into()))?
        .to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
    {
        return Err(AppError::BadRequest(
            "Local or internal webhook hosts are not allowed".into(),
        ));
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_or_reserved_ip(&ip) {
            return Err(AppError::BadRequest(
                "Private or loopback IP addresses are not allowed for webhooks".into(),
            ));
        }
    }

    Ok(parsed)
}

fn is_private_or_reserved_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
        }
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unspecified() || v6.is_multicast()
        }
    }
}

pub fn dispatch_webhook_if_configured(
    http: reqwest::Client,
    settings: UserSettings,
    tx: TransactionRecord,
) {
    if !settings.webhook_connected || !matches!(tx.final_status.as_str(), "BLOCK" | "REVIEW") {
        return;
    }

    let Ok(parsed) = validate_webhook_url(&settings.webhook_url) else {
        return;
    };

    let secret = settings.webhook_secret;
    tokio::spawn(async move {
        let payload = json!({
            "event": "transaction.scored",
            "sent_at": Utc::now().to_rfc3339(),
            "transaction": tx,
        });

        let res = http
            .post(parsed)
            .timeout(WEBHOOK_TIMEOUT)
            .header("X-VeriFlow-Event", "transaction.scored")
            .header("X-VeriFlow-Secret", secret)
            .json(&payload)
            .send()
            .await;

        if let Err(err) = res {
            tracing::warn!(error = %err, "Failed to deliver outbound VeriFlow webhook");
        }
    });
}

pub async fn test_webhook(
    auth: AuthUser,
    State(_state): State<AppState>,
    Json(req): Json<TestWebhookRequest>,
) -> Result<Json<TestWebhookResponse>, AppError> {
    let parsed = validate_webhook_url(&req.webhook_url)?;
    let start = Instant::now();

    let payload = json!({
        "event": "webhook.test",
        "merchant_uid": auth.uid,
        "sent_at": Utc::now().to_rfc3339(),
        "sample_order": {
            "order_number": "#TEST-10499",
            "amount": 12900,
            "currency": "KGS",
            "risk_score": 84.5,
            "verdict": "BLOCK"
        }
    });

    let client = reqwest::Client::builder()
        .timeout(WEBHOOK_TIMEOUT)
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP client error: {e}")))?;

    let mut request = client
        .post(parsed)
        .header("X-VeriFlow-Event", "webhook.test")
        .json(&payload);

    if let Some(ref secret) = req.webhook_secret {
        if !secret.trim().is_empty() {
            request = request.header("X-VeriFlow-Secret", secret.trim());
        }
    }

    match request.send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let delivered = resp.status().is_success();
            let latency_ms = (start.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
            Ok(Json(TestWebhookResponse {
                delivered,
                status_code: Some(status),
                latency_ms,
                message: if delivered {
                    format!("Webhook delivered (HTTP {status})")
                } else {
                    format!("Target responded with HTTP {status}")
                },
            }))
        }
        Err(err) => {
            let latency_ms = (start.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
            Ok(Json(TestWebhookResponse {
                delivered: false,
                status_code: None,
                latency_ms,
                message: format!("Webhook request failed: {err}"),
            }))
        }
    }
}

pub async fn rotate_api_key(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<RotateApiKeyResponse>, AppError> {
    let mut settings = load_settings_or_default(&state, &auth.uid, &auth.id_token).await?;
    let old_key = settings.merchant_api_key.clone();
    let new_key = default_merchant_api_key();
    let new_secret = default_webhook_secret();

    settings.merchant_api_key = new_key.clone();
    settings.webhook_secret = new_secret.clone();

    state
        .firestore
        .set_document("settings", &auth.uid, &settings, &auth.id_token)
        .await?;

    {
        let mut keys = state.merchant_keys.write().await;
        if !old_key.is_empty() {
            keys.remove(&old_key);
        }
        keys.insert(
            new_key.clone(),
            MerchantKeyRecord {
                uid: auth.uid.clone(),
                settings,
            },
        );
    }

    Ok(Json(RotateApiKeyResponse {
        merchant_api_key: new_key,
        webhook_secret: new_secret,
    }))
}

pub async fn ingest_webhook_order(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AnalyzeTransactionRequest>,
) -> Result<Json<TransactionRecord>, AppError> {
    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("Missing X-API-Key header".into()))?;

    let merchant = {
        let keys = state.merchant_keys.read().await;
        keys.get(api_key).cloned()
    }
    .ok_or_else(|| {
        AppError::Unauthorized(
            "Unknown or expired X-API-Key. Sign into Seller Console to activate your key.".into(),
        )
    })?;

    if !req.amount.is_finite() || req.amount <= 0.0 {
        return Err(AppError::BadRequest(
            "Transaction amount must be a positive number".into(),
        ));
    }
    if req.currency.trim().is_empty() || req.user_email.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Currency and user_email are required".into(),
        ));
    }

    let currency = req.currency.trim().to_uppercase();
    let amount_usd = convert_to_usd(req.amount, &currency);
    let card_country = req.card_country.trim().to_uppercase();
    let ip_country = req.ip_country.trim().to_uppercase();
    let geo_mismatch = !card_country.is_empty()
        && !ip_country.is_empty()
        && ip_country != "LOCAL"
        && ip_country != "UN"
        && card_country != ip_country;

    let transaction_hour = req
        .transaction_hour
        .unwrap_or_else(|| Utc::now().hour() as u8)
        .min(23);
    let merchant_category = req.merchant_category.trim().to_lowercase();
    let merchant_name = if req.merchant_name.trim().is_empty() {
        format!("Merchant ({})", merchant_category)
    } else {
        req.merchant_name.trim().to_string()
    };

    let velocity_10m = req
        .simulated_velocity_10m
        .unwrap_or(0)
        .max(req.failed_attempts);

    let features = TransactionFeatures {
        amount_usd,
        geo_mismatch,
        is_new_device: req.is_new_device,
        account_age_days: req.account_age_days,
        transaction_hour,
        merchant_category: merchant_category.clone(),
        velocity_10m,
        user_email: req.user_email.trim().to_lowercase(),
    };

    let scored = score_transaction(&state.model, &features, &merchant.settings);
    let uuid_v4 = Uuid::new_v4();
    let tx_id = format!(
        "WHK-{}",
        &uuid_v4.simple().to_string()[..10].to_uppercase()
    );
    let order_number = if req.order_number.trim().is_empty() {
        let num = 10500 + (uuid_v4.as_u128() % 9000) as u32;
        format!("#{num}")
    } else {
        let trimmed = req.order_number.trim();
        if trimmed.starts_with('#') {
            trimmed.to_string()
        } else {
            format!("#{trimmed}")
        }
    };

    let record = TransactionRecord {
        id: tx_id,
        owner_uid: merchant.uid,
        amount: req.amount,
        currency,
        amount_usd,
        card_bin: req.card_bin.trim().to_string(),
        card_last4: req.card_last4.trim().to_string(),
        card_country,
        ip_address: req.ip_address.trim().to_string(),
        ip_country,
        geo_mismatch,
        device_id: req.device_id.trim().to_string(),
        is_new_device: req.is_new_device,
        user_email: req.user_email.trim().to_lowercase(),
        account_age_days: req.account_age_days,
        merchant_category,
        merchant_name,
        transaction_hour,
        velocity_10m,
        order_number,
        items_count: req.items_count.max(1),
        delivery_city: if req.delivery_city.trim().is_empty() {
            "г. Бишкек".to_string()
        } else {
            req.delivery_city.trim().to_string()
        },
        payment_method: if req.payment_method.trim().is_empty() {
            "Webhook API".to_string()
        } else {
            req.payment_method.trim().to_string()
        },
        failed_attempts: req.failed_attempts,
        ml_score: scored.ml_score,
        rule_score: scored.rule_score,
        risk_score: scored.risk_score,
        verdict: scored.verdict.clone(),
        final_status: scored.verdict,
        is_overridden: false,
        override_note: None,
        overridden_by: None,
        reasons: scored.reasons,
        latency_ms: scored.latency_ms,
        created_at: Utc::now().to_rfc3339(),
    };

    dispatch_webhook_if_configured(state.http.clone(), merchant.settings, record.clone());

    Ok(Json(record))
}
