use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Extension, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    engine::dual_scorer::score_dual_url_check,
    error::AppError,
    firebase::{
        auth::AuthUser,
        firestore::{Filter, StructuredQuery},
    },
    ml::features::compute_discount_percent,
    models::{
        AnalyzeBuyerCheckRequest, BuyerCheckRecord, BuyerFeedbackRequest, BuyerStatsResponse,
        InspectedSiteData, PublicReportRequest, PublicReportResponse,
    },
    services::{
        ai_evidence,
        community_store::canonical_seller_key,
        ip_service::resolve_client_ip,
        url_inspector,
    },
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListBuyerChecksQuery {
    pub verdict: Option<String>,
    pub search: Option<String>,
}

async fn enrich_with_ai_evidence(
    state: &AppState,
    inspected: &mut InspectedSiteData,
    req: &mut AnalyzeBuyerCheckRequest,
) {
    let Some(ai_res) = ai_evidence::analyze_evidence(
        &state.http,
        &state.config,
        &inspected.normalized_url,
        &inspected.platform,
        req.evidence_text.as_deref(),
        req.screenshot_base64.as_deref(),
        req.screenshot_mime.as_deref(),
    )
    .await
    else {
        return;
    };

    inspected.ai_analysis_used = true;
    inspected.ai_risk_score = Some(ai_res.risk_score);
    inspected.ai_summary_ru = Some(ai_res.summary_ru);
    inspected.ai_summary_en = Some(ai_res.summary_en);
    inspected.ai_red_flags = ai_res.red_flags;

    if ai_res.detected_prepayment {
        inspected.has_prepayment_signals = true;
        if req.requires_full_prepayment.is_none() {
            req.requires_full_prepayment = Some(true);
        }
    }
    if ai_res.detected_personal_card && req.uses_personal_card_transfer.is_none() {
        req.uses_personal_card_transfer = Some(true);
    }
    if ai_res.detected_refuses_pickup && req.refuses_pickup.is_none() {
        req.refuses_pickup = Some(true);
    }
}

pub async fn public_inspect(
    State(state): State<AppState>,
    Json(mut req): Json<AnalyzeBuyerCheckRequest>,
) -> Result<Json<BuyerCheckRecord>, AppError> {
    if req.target_input.trim().is_empty() {
        return Err(AppError::BadRequest(
            "target_input (URL, domain, or handle) is required".into(),
        ));
    }

    let mut inspected =
        url_inspector::inspect_url_enriched(&state.http, &req.target_input, Some(&state.threat_intel))
            .await;

    enrich_with_ai_evidence(&state, &mut inspected, &mut req).await;

    let normalized = canonical_seller_key(
        &inspected.platform,
        inspected.seller_id.as_deref(),
        &inspected.normalized_url,
        &inspected.registrable_domain,
    );

    let community_complaints = state.community_store.get_complaints(&normalized).await;
    let scored = score_dual_url_check(&state.buyer_model, &inspected, &req, community_complaints);

    let seller_price = req.seller_price.or(inspected.detected_price).unwrap_or(0.0);
    let market_price = req
        .market_price
        .or(inspected.detected_market_price)
        .unwrap_or(0.0);
    let discount_percent = if seller_price > 0.0 && market_price > 0.0 {
        (compute_discount_percent(seller_price, market_price) * 10.0).round() / 10.0
    } else {
        0.0
    };

    let record = BuyerCheckRecord {
        id: format!("PUB-{}", &Uuid::new_v4().simple().to_string()[..8].to_uppercase()),
        owner_uid: "public".to_string(),
        target_input: req.target_input.trim().to_string(),
        normalized_seller: normalized,
        platform: req.platform.unwrap_or_else(|| inspected.platform.clone()),
        seller_price,
        market_price,
        currency: req
            .currency
            .or_else(|| inspected.detected_currency.clone())
            .unwrap_or_else(|| "KGS".to_string()),
        discount_percent,
        account_age_days: req
            .account_age_days
            .or(inspected.domain_age_days)
            .unwrap_or(0),
        review_count: req
            .review_count
            .or(inspected.detected_reviews)
            .unwrap_or(0),
        rating: req.rating.or(inspected.detected_rating).unwrap_or(0.0),
        requires_full_prepayment: req
            .requires_full_prepayment
            .unwrap_or(inspected.has_prepayment_signals),
        refuses_pickup: req.refuses_pickup.unwrap_or(false),
        uses_personal_card_transfer: req.uses_personal_card_transfer.unwrap_or(false),
        stock_photos_suspected: req.stock_photos_suspected.unwrap_or(false),
        contact_email: req.contact_email.unwrap_or_default(),
        community_complaints,
        ml_score: scored.ml_score,
        rule_score: scored.rule_score,
        risk_score: scored.risk_score,
        trust_score: scored.trust_score,
        verdict: scored.verdict,
        reasons: scored.reasons,
        recommendations_ru: scored.recommendations_ru,
        recommendations_en: scored.recommendations_en,
        user_feedback: None,
        latency_ms: scored.latency_ms,
        created_at: Utc::now().to_rfc3339(),
        extracted_summary: inspected,
        buyer_risks: scored.buyer_risks,
        seller_risks: scored.seller_risks,
        buyer_risk_score: scored.buyer_risk_score,
        seller_risk_score: scored.seller_risk_score,
    };

    Ok(Json(record))
}

pub async fn public_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(req): Json<PublicReportRequest>,
) -> Result<Json<PublicReportResponse>, AppError> {
    let feedback = req.feedback.trim().to_uppercase();
    if !matches!(feedback.as_str(), "REPORT_SCAM" | "CONFIRM_SAFE") {
        return Err(AppError::BadRequest(
            "feedback must be REPORT_SCAM or CONFIRM_SAFE".into(),
        ));
    }

    let seller_key = req
        .normalized_seller
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .unwrap_or_else(|| {
            let (norm_url, reg_dom, platform) =
                url_inspector::normalize_and_classify_url(&req.target_input);
            canonical_seller_key(&platform, None, &norm_url, &reg_dom)
        });

    if seller_key.is_empty() {
        return Err(AppError::BadRequest(
            "target_input or normalized_seller is required".into(),
        ));
    }

    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let client_ip = resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;

    let (complaints, confirmations) = state
        .community_store
        .record_feedback(&seller_key, &client_ip.ip, &feedback)
        .await
        .map_err(AppError::BadRequest)?;

    Ok(Json(PublicReportResponse {
        normalized_seller: seller_key,
        community_complaints: complaints,
        confirmations,
        status: feedback,
    }))
}

pub async fn analyze(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(mut req): Json<AnalyzeBuyerCheckRequest>,
) -> Result<Json<BuyerCheckRecord>, AppError> {
    if req.target_input.trim().is_empty() {
        return Err(AppError::BadRequest(
            "target_input (URL, domain, or handle) is required".into(),
        ));
    }
    if let Some(p) = req.seller_price {
        if !p.is_finite() || p <= 0.0 {
            return Err(AppError::BadRequest(
                "seller_price must be a positive number".into(),
            ));
        }
    }
    if let Some(m) = req.market_price {
        if !m.is_finite() || m <= 0.0 {
            return Err(AppError::BadRequest(
                "market_price must be a positive number".into(),
            ));
        }
    }

    let mut inspected =
        url_inspector::inspect_url_enriched(&state.http, &req.target_input, Some(&state.threat_intel))
            .await;

    enrich_with_ai_evidence(&state, &mut inspected, &mut req).await;

    let normalized_seller = canonical_seller_key(
        &inspected.platform,
        inspected.seller_id.as_deref(),
        &inspected.normalized_url,
        &inspected.registrable_domain,
    );

    let fs_complaints =
        count_community_complaints(&state, &auth.uid, &normalized_seller, &auth.id_token).await;
    let shared_complaints = state.community_store.get_complaints(&normalized_seller).await;
    let community_complaints = fs_complaints.max(shared_complaints);

    let scored =
        score_dual_url_check(&state.buyer_model, &inspected, &req, community_complaints);

    let platform = req
        .platform
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .unwrap_or_else(|| inspected.platform.clone());

    let seller_price = req.seller_price.or(inspected.detected_price).unwrap_or(0.0);
    let market_price = req
        .market_price
        .or(inspected.detected_market_price)
        .unwrap_or(0.0);
    let currency = req
        .currency
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_uppercase)
        .or_else(|| inspected.detected_currency.clone())
        .unwrap_or_else(|| "KGS".to_string());

    let discount_percent = if seller_price > 0.0 && market_price > 0.0 {
        (compute_discount_percent(seller_price, market_price) * 10.0).round() / 10.0
    } else {
        0.0
    };

    let account_age_days = req
        .account_age_days
        .or(inspected.domain_age_days)
        .unwrap_or(0);
    let review_count = req.review_count.or(inspected.detected_reviews).unwrap_or(0);
    let rating = req.rating.or(inspected.detected_rating).unwrap_or(0.0);
    let requires_full_prepayment = req
        .requires_full_prepayment
        .unwrap_or(inspected.has_prepayment_signals);
    let refuses_pickup = req
        .refuses_pickup
        .unwrap_or(!inspected.has_buyer_protection_signals && inspected.has_prepayment_signals);
    let uses_personal_card_transfer = req
        .uses_personal_card_transfer
        .unwrap_or(inspected.has_prepayment_signals);
    let stock_photos_suspected = req.stock_photos_suspected.unwrap_or(false);
    let contact_email = req
        .contact_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .or_else(|| inspected.detected_emails.first().cloned())
        .unwrap_or_default();

    let check_id = format!(
        "CHK-{}",
        &Uuid::new_v4().simple().to_string()[..10].to_uppercase()
    );

    let record = BuyerCheckRecord {
        id: check_id,
        owner_uid: auth.uid.clone(),
        target_input: req.target_input.trim().to_string(),
        normalized_seller,
        platform,
        seller_price,
        market_price,
        currency,
        discount_percent,
        account_age_days,
        review_count,
        rating,
        requires_full_prepayment,
        refuses_pickup,
        uses_personal_card_transfer,
        stock_photos_suspected,
        contact_email,
        community_complaints,
        ml_score: scored.ml_score,
        rule_score: scored.rule_score,
        risk_score: scored.risk_score,
        trust_score: scored.trust_score,
        verdict: scored.verdict,
        reasons: scored.reasons,
        recommendations_ru: scored.recommendations_ru,
        recommendations_en: scored.recommendations_en,
        user_feedback: None,
        latency_ms: scored.latency_ms,
        created_at: Utc::now().to_rfc3339(),
        extracted_summary: inspected,
        buyer_risks: scored.buyer_risks,
        seller_risks: scored.seller_risks,
        buyer_risk_score: scored.buyer_risk_score,
        seller_risk_score: scored.seller_risk_score,
    };

    state
        .firestore
        .set_document("buyer_checks", &record.id, &record, &auth.id_token)
        .await?;

    Ok(Json(record))
}

async fn count_community_complaints(
    state: &AppState,
    owner_uid: &str,
    normalized_seller: &str,
    id_token: &str,
) -> u32 {
    if normalized_seller.is_empty() {
        return 0;
    }

    let own_query = StructuredQuery::collection("buyer_checks")
        .with_filter(Filter::eq("owner_uid", json!(owner_uid)))
        .order_by_desc("created_at")
        .with_limit(200);

    state
        .firestore
        .run_query::<BuyerCheckRecord>(own_query, id_token)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|r| {
            r.normalized_seller == normalized_seller
                && r.user_feedback.as_deref() == Some("REPORT_SCAM")
        })
        .count() as u32
}

pub async fn list(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<ListBuyerChecksQuery>,
) -> Result<Json<Vec<BuyerCheckRecord>>, AppError> {
    let query = StructuredQuery::collection("buyer_checks")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(200);

    let checks: Vec<BuyerCheckRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let verdict_filter = params
        .verdict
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

    let filtered: Vec<BuyerCheckRecord> = checks
        .into_iter()
        .filter(|c| {
            if let Some(ref v) = verdict_filter {
                if !c.verdict.eq_ignore_ascii_case(v) {
                    return false;
                }
            }
            if let Some(ref q) = search_filter {
                let matches = c.id.to_lowercase().contains(q)
                    || c.target_input.to_lowercase().contains(q)
                    || c.normalized_seller.to_lowercase().contains(q)
                    || c.platform.to_lowercase().contains(q)
                    || c.contact_email.to_lowercase().contains(q);
                if !matches {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(Json(filtered))
}

pub async fn report_feedback(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<BuyerFeedbackRequest>,
) -> Result<Json<BuyerCheckRecord>, AppError> {
    let feedback = req.feedback.trim().to_uppercase();
    if !matches!(feedback.as_str(), "REPORT_SCAM" | "CONFIRM_SAFE") {
        return Err(AppError::BadRequest(
            "feedback must be REPORT_SCAM or CONFIRM_SAFE".into(),
        ));
    }

    let mut record: BuyerCheckRecord = state
        .firestore
        .get_document("buyer_checks", &id, &auth.id_token)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Buyer check {id} not found")))?;

    if record.owner_uid != auth.uid {
        return Err(AppError::Forbidden(
            "You do not have permission to update this buyer check".into(),
        ));
    }

    record.user_feedback = Some(feedback.clone());
    state
        .firestore
        .set_document("buyer_checks", &id, &record, &auth.id_token)
        .await?;

    let _ = state
        .community_store
        .record_feedback(&record.normalized_seller, &auth.uid, &feedback)
        .await;

    Ok(Json(record))
}

pub async fn export_csv(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let query = StructuredQuery::collection("buyer_checks")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(500);

    let checks: Vec<BuyerCheckRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let mut csv = String::from("\u{FEFF}");
    csv.push_str(
        "ID,Created At,Target Input,Normalized Seller,Platform,Seller Price,Market Price,Currency,Discount %,Account Age Days,Reviews,Rating,Prepayment,Refuses Pickup,Personal Card,Stock Photos,Complaints,ML Score,Rule Score,Buyer Risk Score,Seller Risk Score,Risk Score,Trust Score,Verdict,User Feedback,Latency ms\r\n",
    );

    for item in checks {
        let row = [
            csv_escape(&item.id),
            csv_escape(&item.created_at),
            csv_escape(&item.target_input),
            csv_escape(&item.normalized_seller),
            csv_escape(&item.platform),
            format!("{:.2}", item.seller_price),
            format!("{:.2}", item.market_price),
            csv_escape(&item.currency),
            format!("{:.1}", item.discount_percent),
            item.account_age_days.to_string(),
            item.review_count.to_string(),
            format!("{:.1}", item.rating),
            item.requires_full_prepayment.to_string(),
            item.refuses_pickup.to_string(),
            item.uses_personal_card_transfer.to_string(),
            item.stock_photos_suspected.to_string(),
            item.community_complaints.to_string(),
            format!("{:.1}", item.ml_score),
            format!("{:.1}", item.rule_score),
            format!("{:.1}", item.buyer_risk_score),
            format!("{:.1}", item.seller_risk_score),
            format!("{:.1}", item.risk_score),
            item.trust_score.to_string(),
            csv_escape(&item.verdict),
            csv_escape(item.user_feedback.as_deref().unwrap_or("")),
            format!("{:.2}", item.latency_ms),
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
                "attachment; filename=\"veriflow_buyer_checks.csv\"",
            ),
        ],
        csv,
    ))
}

pub async fn stats(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<BuyerStatsResponse>, AppError> {
    let query = StructuredQuery::collection("buyer_checks")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(500);

    let checks: Vec<BuyerCheckRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let total_checks = checks.len();
    let mut safe_count = 0usize;
    let mut caution_count = 0usize;
    let mut scam_count = 0usize;
    let mut reported_scams_count = 0usize;
    let mut trust_sum = 0.0f64;
    let mut latency_sum = 0.0f64;

    for item in &checks {
        match item.verdict.as_str() {
            "SAFE" => safe_count += 1,
            "CAUTION" => caution_count += 1,
            "SCAM" => scam_count += 1,
            _ => {}
        }
        if item.user_feedback.as_deref() == Some("REPORT_SCAM") {
            reported_scams_count += 1;
        }
        trust_sum += f64::from(item.trust_score);
        latency_sum += item.latency_ms;
    }

    let (avg_trust_score, avg_latency_ms) = if total_checks > 0 {
        let n = total_checks as f64;
        (trust_sum / n, latency_sum / n)
    } else {
        (0.0, 0.0)
    };

    Ok(Json(BuyerStatsResponse {
        total_checks,
        safe_count,
        caution_count,
        scam_count,
        reported_scams_count,
        avg_trust_score: (avg_trust_score * 10.0).round() / 10.0,
        avg_latency_ms: (avg_latency_ms * 100.0).round() / 100.0,
        ml_roc_auc: state.buyer_model.roc_auc(),
    }))
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        let escaped = field.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        field.to_string()
    }
}
