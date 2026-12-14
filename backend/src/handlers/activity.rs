use std::collections::{BTreeSet, HashMap};
use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Extension, State},
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use serde_json::json;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::{
    error::AppError,
    firebase::{
        auth::AuthUser,
        firestore::{Filter, StructuredQuery},
    },
    models::{
        ActivityLogRecord, ActivityReportResponse, CreateActivityRequest, DeleteActivityResponse,
        ModuleUsageStat,
    },
    services::ip_service,
    AppState,
};

pub async fn create_activity(
    auth: AuthUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(req): Json<CreateActivityRequest>,
) -> Result<Json<ActivityLogRecord>, AppError> {
    if req.module.trim().is_empty() || req.action.trim().is_empty() {
        return Err(AppError::BadRequest(
            "module and action are required".into(),
        ));
    }

    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let ip_info = ip_service::resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;

    let record = ActivityLogRecord {
        id: Uuid::new_v4().to_string(),
        uid: auth.uid.clone(),
        user_email: auth.email.clone(),
        session_id: req.session_id.trim().to_string(),
        module: req.module.trim().to_lowercase(),
        action: req.action.trim().to_string(),
        details: req.details.trim().to_string(),
        ip_address: ip_info.ip,
        ip_country: ip_info.country_code,
        created_at: Utc::now().to_rfc3339(),
    };

    state
        .firestore
        .set_document("activity_logs", &record.id, &record, &auth.id_token)
        .await?;

    Ok(Json(record))
}

pub async fn get_activity_report(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ActivityReportResponse>, AppError> {
    let query = StructuredQuery::collection("activity_logs")
        .with_filter(Filter::eq("uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(300);

    let logs: Vec<ActivityLogRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let total_events = logs.len();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut ips: BTreeSet<String> = BTreeSet::new();

    for log in &logs {
        *counts.entry(log.module.clone()).or_insert(0) += 1;
        if !log.ip_address.is_empty() {
            ips.insert(log.ip_address.clone());
        }
    }

    let mut module_stats: Vec<ModuleUsageStat> = counts
        .into_iter()
        .map(|(module, count)| {
            let share_percent = if total_events > 0 {
                ((count as f64 / total_events as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            ModuleUsageStat {
                module,
                count,
                share_percent,
            }
        })
        .collect();

    module_stats.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.module.cmp(&b.module)));

    Ok(Json(ActivityReportResponse {
        total_events,
        module_stats,
        known_ips: ips.into_iter().collect(),
        logs,
    }))
}

pub async fn delete_activity(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<DeleteActivityResponse>, AppError> {
    let query = StructuredQuery::collection("activity_logs")
        .with_filter(Filter::eq("uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(500);

    let logs: Vec<ActivityLogRecord> = state.firestore.run_query(query, &auth.id_token).await?;
    let total = logs.len();

    let mut join_set = JoinSet::new();
    for log in logs {
        let firestore = state.firestore.clone();
        let token = auth.id_token.clone();
        join_set.spawn(async move {
            firestore
                .delete_document("activity_logs", &log.id, &token)
                .await
        });
    }

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => return Err(AppError::Internal(format!("Delete activity task failed: {e}"))),
        }
    }

    Ok(Json(DeleteActivityResponse {
        deleted_count: total,
    }))
}
