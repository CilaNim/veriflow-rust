use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{Duration, Timelike, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    engine::scorer::{convert_to_usd, score_transaction},
    error::AppError,
    firebase::{
        auth::AuthUser,
        firestore::{Filter, StructuredQuery},
    },
    handlers::settings::load_settings_or_default,
    handlers::webhooks::dispatch_webhook_if_configured,
    ml::features::TransactionFeatures,
    models::{
        AnalyzeTransactionRequest, OverrideDecisionRequest, PublicSellerAnalyzeRequest,
        TransactionRecord, UserSettings,
    },
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListTransactionsQuery {
    pub status: Option<String>,
    pub search: Option<String>,
    pub min_score: Option<f64>,
    pub max_score: Option<f64>,
}

pub async fn analyze_transaction(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<AnalyzeTransactionRequest>,
) -> Result<Json<TransactionRecord>, AppError> {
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

    let settings = load_settings_or_default(&state, &auth.uid, &auth.id_token).await?;

    let ten_mins_ago = (Utc::now() - Duration::minutes(10)).to_rfc3339();
    let recent_query = StructuredQuery::collection("transactions")
        .with_filter(Filter::and(vec![
            Filter::eq("owner_uid", json!(auth.uid)),
            Filter::gte("created_at", json!(ten_mins_ago)),
        ]))
        .order_by_desc("created_at")
        .with_limit(100);

    let recent_txs: Vec<TransactionRecord> = state
        .firestore
        .run_query(recent_query, &auth.id_token)
        .await?;

    let email_norm = req.user_email.trim().to_lowercase();
    let device_norm = req.device_id.trim();
    let ip_norm = req.ip_address.trim();

    let real_velocity = recent_txs
        .iter()
        .filter(|tx| {
            tx.user_email.eq_ignore_ascii_case(&email_norm)
                || (!device_norm.is_empty() && tx.device_id == device_norm)
                || (!ip_norm.is_empty() && tx.ip_address == ip_norm)
        })
        .count() as u32;

    let velocity_10m = real_velocity
        .max(req.simulated_velocity_10m.unwrap_or(0))
        .max(req.failed_attempts);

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

    let features = TransactionFeatures {
        amount_usd,
        geo_mismatch,
        is_new_device: req.is_new_device,
        account_age_days: req.account_age_days,
        transaction_hour,
        merchant_category: merchant_category.clone(),
        velocity_10m,
        user_email: email_norm.clone(),
    };

    let scored = score_transaction(&state.model, &features, &settings);

    let uuid_v4 = Uuid::new_v4();
    let tx_id = format!(
        "TXN-{}",
        &uuid_v4.simple().to_string()[..10].to_uppercase()
    );
    let order_number = if req.order_number.trim().is_empty() {
        let num = 10483 + (uuid_v4.as_u128() % 9000) as u32;
        format!("#{num}")
    } else {
        let trimmed = req.order_number.trim();
        if trimmed.starts_with('#') {
            trimmed.to_string()
        } else {
            format!("#{trimmed}")
        }
    };
    let items_count = req.items_count.max(1);
    let delivery_city = if req.delivery_city.trim().is_empty() {
        "г. Бишкек".to_string()
    } else {
        req.delivery_city.trim().to_string()
    };
    let payment_method = if req.payment_method.trim().is_empty() {
        "Банковская карта".to_string()
    } else {
        req.payment_method.trim().to_string()
    };

    let record = TransactionRecord {
        id: tx_id.clone(),
        owner_uid: auth.uid.clone(),
        amount: req.amount,
        currency,
        amount_usd,
        card_bin: req.card_bin.trim().to_string(),
        card_last4: req.card_last4.trim().to_string(),
        card_country,
        ip_address: ip_norm.to_string(),
        ip_country,
        geo_mismatch,
        device_id: device_norm.to_string(),
        is_new_device: req.is_new_device,
        user_email: email_norm,
        account_age_days: req.account_age_days,
        merchant_category,
        merchant_name,
        transaction_hour,
        velocity_10m,
        order_number,
        items_count,
        delivery_city,
        payment_method,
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

    state
        .firestore
        .set_document("transactions", &record.id, &record, &auth.id_token)
        .await?;

    dispatch_webhook_if_configured(state.http.clone(), settings, record.clone());

    Ok(Json(record))
}

pub async fn public_analyze_transaction(
    State(state): State<AppState>,
    Json(payload): Json<PublicSellerAnalyzeRequest>,
) -> Result<Json<TransactionRecord>, AppError> {
    let req = payload.transaction;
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

    let mut settings = UserSettings::default();
    if let Some(bt) = payload.block_threshold {
        settings.block_threshold = bt.clamp(10, 100);
        if settings.review_threshold >= settings.block_threshold {
            settings.review_threshold = settings.block_threshold.saturating_sub(10);
        }
    }
    if let Some(ab) = payload.auto_block_high_risk {
        settings.auto_block_high_risk = ab;
    }
    if let Some(sr) = payload.send_medium_to_review {
        settings.send_medium_to_review = sr;
    }
    if let Some(weights) = payload.rule_weights {
        for r in &mut settings.rules_config {
            if let Some(&w) = weights.get(&r.code) {
                if w.is_finite() {
                    r.weight = w.clamp(0.0, 100.0);
                }
            }
        }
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

    let scored = score_transaction(&state.model, &features, &settings);
    let uuid_v4 = Uuid::new_v4();
    let tx_id = format!(
        "PUBTX-{}",
        &uuid_v4.simple().to_string()[..8].to_uppercase()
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

    Ok(Json(TransactionRecord {
        id: tx_id,
        owner_uid: "public".to_string(),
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
            "Банковская карта".to_string()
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
    }))
}

pub async fn list_transactions(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<ListTransactionsQuery>,
) -> Result<Json<Vec<TransactionRecord>>, AppError> {
    let query = StructuredQuery::collection("transactions")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(200);

    let txs: Vec<TransactionRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let status_filter = params
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("ALL"))
        .map(str::to_uppercase);

    let search_filter = params
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let filtered: Vec<TransactionRecord> = txs
        .into_iter()
        .filter(|tx| {
            if let Some(ref st) = status_filter {
                if !tx.final_status.eq_ignore_ascii_case(st) {
                    return false;
                }
            }
            if let Some(min_s) = params.min_score {
                if tx.risk_score < min_s {
                    return false;
                }
            }
            if let Some(max_s) = params.max_score {
                if tx.risk_score > max_s {
                    return false;
                }
            }
            if let Some(ref q) = search_filter {
                let matches = tx.id.to_lowercase().contains(q)
                    || tx.order_number.to_lowercase().contains(q)
                    || tx.delivery_city.to_lowercase().contains(q)
                    || tx.user_email.to_lowercase().contains(q)
                    || tx.card_bin.to_lowercase().contains(q)
                    || tx.card_last4.to_lowercase().contains(q)
                    || tx.ip_address.to_lowercase().contains(q)
                    || tx.ip_country.to_lowercase().contains(q)
                    || tx.card_country.to_lowercase().contains(q)
                    || tx.merchant_name.to_lowercase().contains(q)
                    || tx.merchant_category.to_lowercase().contains(q);
                if !matches {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(Json(filtered))
}

pub async fn override_decision(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<OverrideDecisionRequest>,
) -> Result<Json<TransactionRecord>, AppError> {
    let raw_decision = req.decision.trim().to_uppercase();
    let decision = match raw_decision.as_str() {
        "APPROVE" => "APPROVE".to_string(),
        "BLOCK" => "BLOCK".to_string(),
        "REVIEW" | "HOLD" => "REVIEW".to_string(),
        _ => {
            return Err(AppError::BadRequest(
                "decision must be APPROVE, REVIEW, HOLD, or BLOCK".into(),
            ));
        }
    };

    let mut tx: TransactionRecord = state
        .firestore
        .get_document("transactions", &id, &auth.id_token)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Transaction {id} not found")))?;

    if tx.owner_uid != auth.uid {
        return Err(AppError::Forbidden(
            "You do not have permission to modify this transaction".into(),
        ));
    }

    tx.final_status = decision;
    tx.is_overridden = true;
    tx.override_note = if req.note.trim().is_empty() {
        None
    } else {
        Some(req.note.trim().to_string())
    };
    tx.overridden_by = Some(auth.email.clone());

    state
        .firestore
        .set_document("transactions", &id, &tx, &auth.id_token)
        .await?;

    Ok(Json(tx))
}

pub async fn export_transactions_csv(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let query = StructuredQuery::collection("transactions")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(500);

    let txs: Vec<TransactionRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let mut csv = String::from("\u{FEFF}");
    csv.push_str(
        "ID,Created At,Email,Amount,Currency,Amount USD,Card BIN,Last4,Card Country,IP Address,IP Country,Geo Mismatch,Device ID,New Device,Merchant Category,Merchant Name,Velocity 10m,ML Score,Rule Score,Risk Score,Verdict,Final Status,Overridden,Override Note,Latency ms\r\n",
    );

    for tx in txs {
        let row = [
            csv_escape(&tx.id),
            csv_escape(&tx.created_at),
            csv_escape(&tx.user_email),
            format!("{:.2}", tx.amount),
            csv_escape(&tx.currency),
            format!("{:.2}", tx.amount_usd),
            csv_escape(&tx.card_bin),
            csv_escape(&tx.card_last4),
            csv_escape(&tx.card_country),
            csv_escape(&tx.ip_address),
            csv_escape(&tx.ip_country),
            tx.geo_mismatch.to_string(),
            csv_escape(&tx.device_id),
            tx.is_new_device.to_string(),
            csv_escape(&tx.merchant_category),
            csv_escape(&tx.merchant_name),
            tx.velocity_10m.to_string(),
            format!("{:.1}", tx.ml_score),
            format!("{:.1}", tx.rule_score),
            format!("{:.1}", tx.risk_score),
            csv_escape(&tx.verdict),
            csv_escape(&tx.final_status),
            tx.is_overridden.to_string(),
            csv_escape(tx.override_note.as_deref().unwrap_or("")),
            format!("{:.2}", tx.latency_ms),
        ];
        csv.push_str(&row.join(","));
        csv.push_str("\r\n");
    }

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"veriflow_transactions.csv\"",
            ),
        ],
        csv,
    ))
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        let escaped = field.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        field.to_string()
    }
}
